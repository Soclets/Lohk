//! trace: D194. What an editor's cursor can be given, worked out by the same reading and checking as a run: the
//! script is read with [`crate::syntax::lexer::CURSOR`] where the cursor is ([`crate::syntax::parser::parse_for_cursor`]),
//! and wherever the checker meets it, it notes what can stand there, the type wanted when it's known, and the
//! names in reach, with their types. So the editor suggests exactly what a run would accept there, and nothing
//! it would refuse.

use super::Checker;
use super::types::{Type, TypeId};
use crate::syntax::lexer::CURSOR;
use crate::syntax::tree as syntax;

/// A name in reach where the cursor is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameInReach {
    pub name: String,
    /// Its type, as a script writes it.
    pub type_text: String,
    /// Made with `mut`, so a line can change it (D2).
    pub mutable: bool,
}

/// A member of a value: after its `'`, a field or a fact (D263); after `|>`, a method (D233).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    /// A field's or fact's type, or a method's first line.
    pub detail: String,
    pub kind: MemberKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberKind {
    /// A record's field (D27).
    Field,
    /// A fact, read with no `( )`, as `'len` (D28), or after its `.`, what a text's length counts (D66).
    Fact,
    /// A method, called after `|>` (D164, D233), or one of Lohk's own, as `add`; whether it takes values beyond the
    /// one on the left of `|>`.
    Method { takes_values: bool },
}

/// What can stand where the cursor is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CursorKind {
    /// A value: the names in reach, the procedures, doors and built-ins that give one, and the values written out
    /// that fit the wanted type. Inside a call's brackets, where an argument starts, the labels still to give too.
    Value { labels: Vec<String> },
    /// The start of a line: these words, the names in reach, and the procedures, doors and built-ins.
    LineStart { words: Vec<&'static str> },
    /// After `break`: the names of the loops around it, innermost first (D283).
    Loops(Vec<String>),
    /// Only these words, as a block's closers on a line at its depth (D20, D37).
    Words(Vec<&'static str>),
    /// After a value's `'`: its fields and facts (D233, D263).
    Members(Vec<Member>),
    /// After a value and `|>`: its type's methods, then the procedures, doors and built-ins that can take it first
    /// (D233).
    Piped(Vec<Member>),
    /// After a procedure's or door's word and `.`: its narrowings, named `word.…` (D13, D43).
    Narrowings { word: String },
    /// A `one_of`'s cases, each with the names of the values it carries: after its type and `.`, or after `case` in
    /// a `match`, those not handled yet (D35, D37).
    /// `building` after the type's `.`, where a case is built naming every value; not after `case`, where only the
    /// values a case reads are taken out (D61).
    Cases { of: String, cases: Vec<(String, Vec<String>)>, building: bool },
    /// A record's or case's fields not given yet, inside its `{ }` where a field starts (D27, D228).
    Fields { of: String, fields: Vec<(String, String)> },
    /// A type: Lohk's, the script's and the host's, by their names (D262).
    Type { types: Vec<String> },
    /// Inside text's braces: a name, followed by its fields and facts (D12, D28).
    Braces,
    /// Inside text's braces after a name's `'`: its fields and facts.
    BracesMembers(Vec<Member>),
}

/// Where an editor's cursor is, as checking a script read with the cursor in it found it (D194).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorPlace {
    pub kind: CursorKind,
    /// The type wanted there, as a script writes it, when it's known: what fits goes first.
    pub wanted: Option<String>,
    /// The names in reach there, innermost first.
    pub names: Vec<NameInReach>,
    /// When the cursor is one of a call's arguments: the procedure, door or built-in called, by its full name, and
    /// the parameter the argument is, counting from 0, for an editor's signature help.
    pub call: Option<(String, usize)>,
}

/// Lohk's own types, as a type's place offers them (D262).
pub const LOHK_TYPES: [&str; 9] = ["Int", "BinRat", "Text", "Bool", "Decimal", "List", "Array", "Dict", "Maybe"];

impl<'a> Checker<'a> {
    /// Notes where the cursor is, keeping a place that knows the type wanted over one that doesn't, since an
    /// expression can be checked more than once.
    #[cold]
    fn note_cursor(&mut self, kind: CursorKind, wanted: Option<TypeId>) {
        let wanted = self.wanted_text(wanted);
        if self.cursor.as_ref().is_some_and(|known| known.wanted.is_some() || wanted.is_none()) {
            return;
        }
        let names = self.names_in_reach();
        let call = self.cursor_call.take().or_else(|| self.cursor.as_mut().and_then(|known| known.call.take()));
        self.cursor = Some(CursorPlace { kind, wanted, names, call });
    }

    #[cold]
    fn wanted_text(&self, wanted: Option<TypeId>) -> Option<String> {
        let wanted = wanted?;
        match self.program.types.get(wanted) {
            Type::Variable(_) | Type::Error => None,
            _ => Some(self.program.types.written(wanted)),
        }
    }

    /// The names a statement here can read, innermost first, each once.
    #[cold]
    fn names_in_reach(&self) -> Vec<NameInReach> {
        let mut found: Vec<NameInReach> = Vec::new();
        let scopes = self.context.scopes.iter().rev().flat_map(super::names::NameTable::iter);
        let globals = self.context.procedure.is_some().then(|| self.globals.iter()).into_iter().flatten();
        // A name goes by what it's called here, which one taken out of another file can choose (D276).
        for (&name, &id) in scopes.chain(globals) {
            let Some(variable) = self.variable(id) else { continue };
            if variable.marked_unused || found.iter().any(|known| known.name == name) {
                continue;
            }
            found.push(NameInReach {
                name: name.to_owned(),
                type_text: self.program.types.written(variable.type_id),
                // trace: D277. What another file made, only that file changes.
                mutable: variable.mutable && !self.taken.contains_key(name),
            });
        }
        found
    }

    /// The cursor where a value goes.
    #[cold]
    pub(super) fn cursor_value(&mut self, wanted: Option<TypeId>) {
        let labels = self.cursor_labels.take().unwrap_or_default();
        self.note_cursor(CursorKind::Value { labels }, wanted);
    }

    /// The cursor on a line of its own in a block's body: the words that can start a line there.
    #[cold]
    pub(super) fn cursor_line_start(&mut self) {
        let mut words = vec!["mut", "unused", "if", "while", "for", "for_each", "match", "comment"];
        match self.context.procedure {
            None => words.extend(["proc", "record", "one_of", "kinds", "group", "requirement", "priv"]),
            Some(_) => words.extend(["return", "fail"]),
        }
        if !self.context.loops.is_empty() {
            words.push("break");
        }
        // trace: D157. Inside an `otherwise`'s case, `instead` gives a value in the failed call's place.
        if !self.context.use_types.is_empty() {
            words.push("instead");
        }
        self.note_cursor(CursorKind::LineStart { words }, None);
    }

    /// The cursor after `break`.
    #[cold]
    pub(super) fn cursor_loops(&mut self, names: Vec<String>) {
        self.note_cursor(CursorKind::Loops(names), None);
    }

    /// The cursor where a type goes.
    #[cold]
    pub(super) fn cursor_type(&mut self) {
        let mut types: Vec<String> = LOHK_TYPES.iter().map(|name| (*name).to_owned()).collect();
        for name in self.record_names.keys().chain(self.one_of_names.keys()) {
            let name: &str = name;
            if !types.iter().any(|known| known == name) {
                types.push(name.to_owned());
            }
        }
        self.note_cursor(CursorKind::Type { types }, None);
    }

    /// The cursor after `receiver.`, a type's cases, a procedure's narrowings or what a text's length counts, or after
    /// `receiver'` when it's a `part`, a value's fields and facts (D263).
    #[cold]
    pub(super) fn cursor_member(&mut self, receiver: &syntax::Expression<'a>, part: bool) {
        if let syntax::ExpressionKind::TypeName(word) = &receiver.kind {
            let cases = self.cases_of(word.text);
            if let Some(cases) = cases {
                self.note_cursor(CursorKind::Cases { of: word.text.to_owned(), cases, building: true }, None);
            }
            return;
        }
        if !self.is_value(receiver) {
            if let Some(path) = super::expressions::name_path(receiver) {
                self.note_cursor(CursorKind::Narrowings { word: path.join(".") }, None);
            }
            return;
        }
        let checked = self.expression(receiver, None);
        let members =
            if part { self.members_of(checked.type_id, Reached::Part) } else { Self::kinds_of_length(receiver) };
        self.note_cursor(CursorKind::Members(members), None);
    }

    /// trace: D66. What a text's length can count, after `'len.`.
    #[cold]
    fn kinds_of_length(receiver: &syntax::Expression<'a>) -> Vec<Member> {
        let syntax::ExpressionKind::Member { name, .. } = &receiver.kind else { return Vec::new() };
        if name.text != "len" {
            return Vec::new();
        }
        [
            ("egc", "graphemes, what a person sees as one character"),
            ("ucp", "Unicode code points"),
            ("bytes", "UTF-8 bytes"),
        ]
        .into_iter()
        .map(|(name, detail)| Member { name: name.to_owned(), detail: detail.to_owned(), kind: MemberKind::Fact })
        .collect()
    }

    /// trace: D233. The cursor as a `|>` step, after `value`: its type's methods.
    #[cold]
    pub(super) fn cursor_piped(&mut self, value: &syntax::Expression<'a>) {
        let checked = self.expression(value, None);
        let methods = self.members_of(checked.type_id, Reached::Pipe);
        self.note_cursor(CursorKind::Piped(methods), None);
    }

    /// A `one_of`'s cases, each with the names of what it carries; `Maybe`'s two, too.
    #[cold]
    fn cases_of(&self, type_name: &str) -> Option<Vec<(String, Vec<String>)>> {
        if type_name == "Maybe" {
            return Some(vec![("none".to_owned(), Vec::new()), ("some".to_owned(), vec!["value".to_owned()])]);
        }
        let &one_of = self.one_of_names.get(type_name)?;
        let declared = self.program.types.one_ofs.get(one_of as usize)?;
        Some(
            declared
                .cases
                .iter()
                .map(|case| (case.name.clone(), case.fields.iter().map(|(field, _)| field.clone()).collect()))
                .collect(),
        )
    }

    /// The cursor after `case` in a `match`: the cases of the value's `one_of` not handled yet (D37).
    #[cold]
    pub(super) fn cursor_cases(&mut self, subject: TypeId, handled: &[&str]) {
        let base = match self.program.types.get(subject) {
            Type::Maybe(_) => "Maybe".to_owned(),
            _ => self.program.types.type_name(subject),
        };
        let Some(cases) = self.cases_of(&base) else { return };
        let cases = cases.into_iter().filter(|(name, _)| !handled.contains(&name.as_str())).collect();
        self.note_cursor(CursorKind::Cases { of: base, cases, building: false }, None);
    }

    /// The cursor where a field starts in a record's or case's `{ }`: the fields not given yet (D27, D228).
    #[cold]
    pub(super) fn cursor_fields(&mut self, of: &str, fields: &[(String, TypeId)], given: &[&str]) {
        let fields = fields
            .iter()
            .filter(|(name, _)| !given.contains(&name.as_str()))
            .map(|(name, type_id)| (name.clone(), self.program.types.written(*type_id)))
            .collect();
        self.note_cursor(CursorKind::Fields { of: of.to_owned(), fields }, None);
    }

    /// A value's members as `reached` reaches them: after `'`, and in text's braces, a record's fields and the facts
    /// Lohk gives its type (D12, D28); after `|>`, its methods, the script's own and Lohk's (D233).
    #[cold]
    pub(super) fn members_of(&self, type_id: TypeId, reached: Reached) -> Vec<Member> {
        let in_text = reached != Reached::Pipe;
        let types = &self.program.types;
        let mut members = Vec::new();
        let mut type_id = type_id;
        // A ranged number or one with a unit has its base's members.
        for _ in 0..4 {
            match types.get(type_id) {
                Type::Ranged { base, .. } | Type::Measured { base, .. } => type_id = *base,
                _ => break,
            }
        }
        let fact = |name: &str, detail: &str| Member {
            name: name.to_owned(),
            detail: detail.to_owned(),
            kind: MemberKind::Fact,
        };
        let method = |name: &str, detail: &str, takes_values: bool| Member {
            name: name.to_owned(),
            detail: detail.to_owned(),
            kind: MemberKind::Method { takes_values },
        };
        match types.get(type_id) {
            Type::Record(record) if reached != Reached::Pipe => {
                if let Some(record) = types.records.get(*record as usize) {
                    for (name, field_type) in &record.fields {
                        members.push(Member {
                            name: name.clone(),
                            detail: types.written(*field_type),
                            kind: MemberKind::Field,
                        });
                    }
                }
            }
            // trace: D65, D66. A text's facts and methods.
            Type::Text => {
                if in_text {
                    members.push(fact("len", "how many characters it holds"));
                } else {
                    members.push(method("split", "the pieces between each `by:`", true));
                }
            }
            Type::List { .. } => {
                if in_text {
                    members.push(fact("len", "how many items it holds"));
                } else {
                    members.push(method("add", "adds an item at the end", true));
                    members.push(method("remove", "takes an item out", true));
                }
            }
            Type::Array { .. } if in_text => members.push(fact("len", "how many items it holds")),
            // trace: D34
            Type::Dict { .. } => {
                if in_text {
                    members.push(fact("len", "how many keys it holds"));
                } else {
                    members.push(method("has", "whether it holds `key:`", true));
                    members.push(method("remove", "takes `key:` out", true));
                }
            }
            _ => {}
        }
        if !in_text {
            // trace: D222. A filled-in generic type has the methods of the one declared.
            let owner = types.template_of(type_id);
            for ((method_owner, name), procedure) in &self.methods {
                if types.resolve(*method_owner) != owner || members.iter().any(|known| known.name == *name) {
                    continue;
                }
                let takes_values = self.program.procedure(*procedure).is_some_and(|found| found.parameters.len() > 1);
                let detail = self.program.procedure(*procedure).map_or_else(String::new, |found| {
                    if types.is_error(found.result) || found.result == super::types::NOTHING {
                        "a method".to_owned()
                    } else {
                        types.written(found.result)
                    }
                });
                members.push(method(name, &detail, takes_values));
            }
        }
        members
    }

    /// The cursor inside text's braces, after what's written there so far: a name, or after a name's `'`, its
    /// fields and facts (D12, D28).
    #[cold]
    pub(super) fn cursor_in_braces(&mut self, inside: &str) {
        let before = inside.split(CURSOR).next().unwrap_or("");
        let Some(path) = before.strip_suffix('\'') else {
            self.note_cursor(CursorKind::Braces, None);
            return;
        };
        let mut words = path.split('\'');
        let Some(first) = words.next() else { return };
        let Some(id) = self.visible(first) else { return };
        let mut type_id = self.variable_type(id);
        for word in words {
            let next = self
                .members_of(type_id, Reached::Braces)
                .into_iter()
                .find(|member| member.name == word && member.kind == MemberKind::Field)
                .and_then(|_| match self.program.types.get(type_id) {
                    Type::Record(record) => self.program.types.records.get(*record as usize).and_then(|record| {
                        record.fields.iter().find(|(name, _)| name == word).map(|(_, found)| *found)
                    }),
                    _ => None,
                });
            let Some(next) = next else { return };
            type_id = next;
        }
        let members = self.members_of(type_id, Reached::Braces);
        self.note_cursor(CursorKind::BracesMembers(members), None);
    }

    /// Whether an expression is the editor's cursor, read as a name.
    pub(super) fn is_cursor(expression: &syntax::Expression) -> bool {
        matches!(&expression.kind, syntax::ExpressionKind::Name(name) if *name == CURSOR)
    }
}

/// How a value's members are reached where the cursor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reached {
    /// After its `'` (D263).
    Part,
    /// After its `'` in text's braces.
    Braces,
    /// After it and `|>` (D233).
    Pipe,
}

/// How the cursor's line reads up to the cursor: whether it's in a comment, in plain text, and what's left open.
struct Before {
    comment: bool,
    in_text: bool,
    in_braces: bool,
    /// The brackets and `<`s still open, innermost last.
    open: Vec<char>,
}

fn read_before(before: &str) -> Before {
    let mut found = Before { comment: false, in_text: false, in_braces: false, open: Vec::new() };
    let characters: Vec<char> = before.chars().collect();
    let mut index = 0;
    while let Some(&character) = characters.get(index) {
        let next = characters.get(index + 1).copied();
        if found.in_text {
            match character {
                '\\' => index += 1,
                '{' if !found.in_braces => found.in_braces = true,
                '}' if found.in_braces => found.in_braces = false,
                '"' if !found.in_braces => found.in_text = false,
                _ => {}
            }
        } else {
            match character {
                '/' if next == Some('/') => {
                    found.comment = true;
                    return found;
                }
                '"' => found.in_text = true,
                '(' | '[' | '{' => found.open.push(character),
                // A type's `<` comes right after its name; a comparison's has a space before it (D63).
                '<' if index > 0 && characters.get(index - 1).is_some_and(char::is_ascii_alphanumeric) => {
                    found.open.push('<');
                }
                ')' | ']' | '}' | '>' => {
                    let opener = match character {
                        ')' => '(',
                        ']' => '[',
                        '}' => '{',
                        _ => '<',
                    };
                    if found.open.last() == Some(&opener) {
                        found.open.pop();
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }
    found
}

/// Whether a line opens a block that closes with `end`.
fn opens_block(line: &str) -> bool {
    let line = line.trim_start();
    let first = line.strip_prefix("priv ").unwrap_or(line).split([' ', '(', '[', '{', '.', '<']).next().unwrap_or("");
    matches!(
        first,
        "proc"
            | "if"
            | "while"
            | "for"
            | "for_each"
            | "match"
            | "record"
            | "one_of"
            | "kinds"
            | "group"
            | "requirement"
    ) || line.trim_end().ends_with(" otherwise")
}

fn replace_line(lines: &mut [String], index: usize, text: String) {
    if let Some(line) = lines.get_mut(index) {
        *line = text;
    }
}

/// trace: D194. What can stand at a place in a script, its line and column counting from 0 in characters, by the
/// same reading and checking as a run. The word being typed there is left out, since the editor narrows its list
/// by it; the rest of the cursor's line is left out, and what it leaves open closed: its brackets, `< >`, braces and
/// text. A line that opens a block gets an `end` when it has none yet, and a name's type a value after it, so the
/// line reads; any other line that doesn't read is set aside in turn, so a script half typed elsewhere still gives
/// its names. `whole` is the script with the files it uses, when it's in several (D277). `None` inside a comment or plain text, or where nothing can be suggested, as a new name.
#[must_use]
pub fn at(
    source: &str,
    line: u32,
    column: u32,
    doors: &[crate::signature::DoorSignature],
    host_types: &[crate::signature::HostType],
    host_units: &[crate::signature::HostUnitGroup],
    whole: Option<&crate::WholeScript>,
) -> Option<CursorPlace> {
    let lines: Vec<String> =
        source.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned()).collect();
    let index = line as usize;
    let written = lines.get(index)?.clone();
    let up_to: String = written.chars().take(column as usize).collect();
    let typed_from = up_to
        .char_indices()
        .rev()
        .take_while(|(_, character)| character.is_ascii_alphanumeric() || *character == '_')
        .last()
        .map_or(up_to.len(), |(at, _)| at);
    let before = up_to.get(..typed_from).unwrap_or("");
    let read = read_before(before);
    if read.comment || (read.in_text && !read.in_braces) {
        return None;
    }
    let mut cursor_line = format!("{before}{CURSOR}");
    if read.in_text {
        cursor_line.push_str("}\"");
    }
    for opener in read.open.iter().rev() {
        cursor_line.push(match opener {
            '(' => ')',
            '[' => ']',
            '{' => '}',
            _ => '>',
        });
    }
    let depth = written.len() - written.trim_start().len();
    let mut attempts: Vec<Vec<String>> = Vec::new();
    // As it is; then with a value after a name's type; then with an `end` for a block the line opens.
    let mut plain = lines.clone();
    replace_line(&mut plain, index, cursor_line.clone());
    attempts.push(plain.clone());
    let mut valued = plain.clone();
    replace_line(&mut valued, index, format!("{cursor_line} = 0"));
    attempts.push(valued);
    if opens_block(&cursor_line) {
        let mut ended = plain.clone();
        ended.insert(index + 1, format!("{}end", " ".repeat(depth)));
        attempts.push(ended);
    }
    for mut attempt in attempts {
        // Other lines that don't read are set aside in turn, as comments at their own depth (D63).
        for _ in 0..64 {
            let text = attempt.join("\n");
            let inspected = match whole {
                None => crate::syntax::parser::parse_for_cursor(&text, 0)
                    .map(|script| super::inspect(&script, doors, host_types, host_units)),
                Some(whole) => whole.checked_with(
                    false,
                    |first_id| crate::syntax::parser::parse_for_cursor(&text, first_id),
                    |files| super::inspect_files(files, doors, host_types, host_units),
                ),
            };
            match inspected {
                Ok(inspection) => {
                    if let Some(place) = inspection.cursor {
                        return Some(place);
                    }
                    break;
                }
                Err(message) => {
                    let broken = message.place.line as usize;
                    if broken == 0 || broken - 1 == index || broken > attempt.len() {
                        break;
                    }
                    let own_depth = attempt.get(broken - 1).map_or(0, |line| line.len() - line.trim_start().len());
                    replace_line(&mut attempt, broken - 1, format!("{}// set aside", " ".repeat(own_depth)));
                }
            }
        }
    }
    None
}
