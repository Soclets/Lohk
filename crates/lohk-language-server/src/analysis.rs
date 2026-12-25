//! One script, as the language server knows it: read and checked by Lohk's own library against its doors, so the
//! editor and a run never disagree (D196, D199), with every name it makes and uses, each name's kind and type.

use lohk::check::Inspection;
use lohk::check::tree::{Program, VariableKind};
use lohk::syntax::tree::Script;
use lohk::{Concern, Description, DoorSignature, FileProblem, HostType, Message, WholeScript};

use crate::files::{Around, OtherFile};
use crate::text::{self, Piece};

/// The doors a script is checked against: a host's description, or the `lohk` command's own (D189, D200).
#[derive(Clone, Debug)]
pub struct Doorset {
    pub description: Description,
    /// The description as written, for its lines on hover and going to a door's definition (D190, D201).
    pub text: String,
    /// The `.d.lohk` file it comes from, or `None` for the `lohk` command's doors, or doors a host handed over (D199).
    pub path: Option<String>,
}

impl Doorset {
    /// A description's text, as read from a `.d.lohk` file.
    ///
    /// # Errors
    ///
    /// When it doesn't read as a description.
    pub fn read(path: Option<String>, text: String) -> Result<Doorset, Message> {
        let description = Description::read(&text)?;
        Ok(Doorset { description, text, path })
    }

    /// Doors a host hands the language server directly, from memory (D199).
    #[must_use]
    pub fn from_doors(doors: &lohk::Doors) -> Doorset {
        let text = doors.description(&["*.lohk"]);
        let description = Description::read(&text).unwrap_or_default();
        Doorset { description, text, path: None }
    }

    /// The `lohk` command's own doors, which `lohk run` runs a script with, and which a script no description covers
    /// is checked against, as the Run button runs it (D200, tests/README.md).
    #[must_use]
    pub fn command() -> Doorset {
        let output = std::sync::Arc::new(std::sync::Mutex::new(lohk_command::Output::default()));
        match lohk_command::test_doors(&output, Vec::new()) {
            Ok(doors) => Doorset::from_doors(&doors),
            Err(_) => Doorset { description: Description::default(), text: String::new(), path: None },
        }
    }
}

/// What a name is, for colouring (D7), suggestions (D194) and hover (D195).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Variable,
    MutVariable,
    Parameter,
    /// A `for` line's counter (D172).
    Counter,
    /// A `for_each` line's item.
    Item,
    /// A `for_each` line's `at pos` position.
    Position,
    CaseValue,
    Procedure,
    Method,
    /// A procedure with a narrowing in its name, as `show_msg.same_line` (D13, D43).
    Narrowing,
    Door,
    Record,
    OneOf,
    Case,
    Field,
    BuiltIn,
    /// A file on a `uses` line (D276).
    File,
}

impl Kind {
    /// How hover names it (D195).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Kind::Variable => "variable",
            Kind::MutVariable => "mutable variable",
            Kind::Parameter => "parameter",
            // The standard's own words for them (chapter 5).
            Kind::Counter => "counter",
            Kind::Item => "item",
            Kind::Position => "position",
            Kind::CaseValue => "case value",
            Kind::Procedure => "procedure",
            Kind::Method => "method",
            Kind::Narrowing => "narrowing",
            Kind::Door => "door",
            Kind::Record => "record",
            Kind::OneOf => "one_of",
            Kind::Case => "case",
            Kind::Field => "field",
            Kind::BuiltIn => "built in",
            Kind::File => "file",
        }
    }

    #[must_use]
    pub fn is_name(self) -> bool {
        matches!(
            self,
            Kind::Variable
                | Kind::MutVariable
                | Kind::Parameter
                | Kind::Counter
                | Kind::Item
                | Kind::Position
                | Kind::CaseValue
        )
    }

    #[must_use]
    pub fn is_procedure(self) -> bool {
        matches!(self, Kind::Procedure | Kind::Method | Kind::Narrowing | Kind::Door | Kind::BuiltIn)
    }
}

/// Where something is written: in the script, in another file it uses, or in its doors' description; its line and first character, counting
/// from 0, and how many characters long it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub in_description: bool,
    /// For something in another file, where that is among [`Analysis::files`] (D276).
    pub file: Option<usize>,
    pub line: u32,
    pub start: u32,
    pub length: u32,
}

impl Spot {
    /// Whether it's in the script itself.
    #[must_use]
    pub fn is_own(&self) -> bool {
        !self.in_description && self.file.is_none()
    }
}

/// Something a script can name.
#[derive(Clone, Debug)]
pub struct Definition {
    /// The full name, narrowings included, as `show_msg.same_line`.
    pub name: String,
    pub kind: Kind,
    /// A name's type, as Lohk writes it (D195).
    pub type_text: Option<String>,
    pub spot: Option<Spot>,
    /// A procedure's, door's, record's or `one_of`'s first line, as written (D195).
    pub first_line: Option<String>,
    /// Its `///` note (D91, D195).
    pub note: Option<String>,
    /// Whether calling it can pause the script (D52).
    pub can_pause: bool,
    /// For a field, a case or a method: the type it belongs to.
    pub owner: Option<String>,
    /// For a name: the lines, counting from 0, where it can be used (D56).
    pub reach: Option<(u32, u32)>,
    /// For a procedure or door: each value's label, or none (D41).
    pub labels: Vec<Option<String>>,
    /// For something taken out of another file under another name: the one it has there (D276).
    pub original: Option<String>,
}

impl Definition {
    /// What it's called where it's made.
    #[must_use]
    pub fn own_name(&self) -> &str {
        self.original.as_deref().unwrap_or(&self.name)
    }
}

/// A place in the script where a definition is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Use {
    pub line: u32,
    pub start: u32,
    pub length: u32,
    pub definition: usize,
}

/// Lohk's built-ins, from the standard's chapter 8 (D22, D107, D109, D114): each name, and what it does.
const BUILT_INS: [(&str, &str); 13] = [
    ("sqrt", "a number's square root, stopping on a negative number (D22)"),
    ("abs", "a number's distance from zero (D107)"),
    ("min", "the smaller of two values of the same type (D107)"),
    ("max", "the larger of two values of the same type (D107)"),
    ("clamp", "`x`, pulled up to `low` or down to `high` if it's past either: `clamp(x, low:, high:)` (D107)"),
    ("sin", "an angle's sine (D109, D113)"),
    ("cos", "an angle's cosine (D109, D113)"),
    ("tan", "an angle's tangent (D109, D113)"),
    ("asin", "the angle for a sine, in radians (D109)"),
    ("acos", "the angle for a cosine, in radians (D109)"),
    ("atan2", "the angle for a point: `atan2(y:, x:)` (D109, D133)"),
    ("pi", "π, as near as a number written with a point gets (D109)"),
    ("lerp", "the number part of the way from `a` to `b`: `lerp(a, to: b, by: t)` (D114)"),
];

/// The members Lohk's own types have (the standard's chapter 8, D22, Unio D77 to D80).
pub const BUILT_IN_MEMBERS: [(&str, &str, &str); 7] = [
    ("List", "add", "adds an item at the end"),
    ("List", "remove", "takes an item out"),
    ("List", "len", "how many items it holds"),
    ("Array", "len", "how many items it holds"),
    ("Text", "len", "how many characters it holds"),
    ("Dict", "len", "how many entries it holds"),
    ("Dict", "remove", "takes an entry out"),
];

/// A script as the language server knows it.
#[derive(Debug, Default)]
pub struct Analysis {
    /// The script as the editor holds it, saved or not (D196).
    pub text: String,
    /// Every message, as Lohk gives it.
    pub messages: Vec<Message>,
    /// Each line whose spacing Lohk would put right, counting from 0, with the line put right (D196).
    pub spacing: Vec<(u32, String)>,
    /// trace: D271. Each comma left out at a line's end, before the next line's item: the line, and the character it
    /// goes at, counting from 0.
    pub commas: Vec<(u32, u32)>,
    pub definitions: Vec<Definition>,
    pub uses: Vec<Use>,
    /// Each `end`'s line, counting from 0, with the note naming its block (D102, D208).
    pub end_notes: Vec<(u32, String)>,
    /// Each line that makes a name, counting from 0, with the name's definition (D208).
    pub makings: Vec<(u32, usize)>,
    /// Whether the script read as Lohk, so its names are known.
    pub read: bool,
    /// Each block's first line and its `end`'s, counting from 0, as the parser read them, for the outline and folding.
    pub blocks: Vec<(u32, u32)>,
    /// trace: D225. Each argument a call lends a `mut` parameter, so can change: its line and first character,
    /// counting from 0, and its length.
    pub changes: Vec<(u32, u32, u32)>,
    /// The other files of its script, straight or through others, by their places (D277).
    pub files: Vec<OtherFile>,
    /// The script with everything it uses, for suggestions (D194), when it uses anything.
    pub whole: Option<WholeScript>,
}

/// A line with a message's fix written into it: the fix line itself, or the line indented as it says (D63).
fn fixed_line(message: &Message, line: &str) -> Option<String> {
    if let Some(fix) = &message.fix {
        return Some(fix.clone());
    }
    message.fix_indentation.map(|spaces| format!("{}{}", " ".repeat(spaces as usize), line.trim_start()))
}

/// A script's blocks, each its first line and its `end`'s, counting from 0.
/// trace: D225. Where each argument lent to a `mut` parameter is, counting lines and characters from 0.
fn changes_of(program: &Program) -> Vec<(u32, u32, u32)> {
    lohk::check::lent_places(program)
        .into_iter()
        .filter(|place| place.line > 0)
        .map(|place| (place.line - 1, place.column.saturating_sub(1), place.width))
        .collect()
}

fn blocks_of(script: &lohk::syntax::tree::Script) -> Vec<(u32, u32)> {
    script.block_lines.iter().map(|&(start, end)| (start.saturating_sub(1), end.saturating_sub(1))).collect()
}

/// Replaces one line of a text, counting from 0.
fn replace_line(text: &str, number: u32, with: &str) -> String {
    let mut pieces: Vec<&str> = text.split('\n').collect();
    if let Some(line) = pieces.get_mut(number as usize) {
        *line = with;
    }
    pieces.join("\n")
}

/// The `///` lines right above a line, counting from 0, joined (D91).
fn note_above(lines: &[&str], line: u32) -> Option<String> {
    let mut found = Vec::new();
    let mut index = line as usize;
    while index > 0 {
        index -= 1;
        let trimmed = lines.get(index).map_or("", |text| text.trim_start());
        match trimmed.strip_prefix("///") {
            Some(note) => found.push(note.strip_prefix(' ').unwrap_or(note).to_owned()),
            None => break,
        }
    }
    found.reverse();
    if found.is_empty() { None } else { Some(found.join("\n")) }
}

/// Where `word` first stands as a whole word on a line, from character `from`, counting characters.
fn find_word(line: &str, word: &str, from: u32) -> Option<u32> {
    text::scan(line)
        .into_iter()
        .filter(|span| span.piece == Piece::Word && span.start >= from)
        .find(|span| text::piece_text(line, *span) == word)
        .map(|span| span.start)
}

/// Checks a script with its files, `taken_from` being whether another file can take out what it makes.
fn inspect(whole: &WholeScript, doorset: &Doorset, taken_from: bool) -> Inspection {
    let description = &doorset.description;
    whole
        .checked(taken_from, |files| {
            lohk::check::inspect_files(files, &description.doors, &description.types, &description.unit_groups)
        })
        .unwrap_or_default()
}

/// trace: D277. A script's own messages, and one on its `uses` line for each file with some of its own, or that uses one
/// with some.
fn split_messages(messages: Vec<Message>, whole: &WholeScript, script: &Script) -> (Vec<Message>, Vec<Message>) {
    let name = whole.parts.first().map_or("", |part| part.name.as_str());
    let end_of_own = whole.parts.get(1).map_or(u32::MAX, |part| part.lines_before);
    let mut own = Vec::new();
    let mut theirs: Vec<(usize, Message)> = Vec::new();
    for mut message in messages {
        let line = message.place.line;
        if whole.parts.len() > 1 {
            message.locate_in(&whole.parts, name, &whole.text);
        }
        if line <= end_of_own {
            own.push(message);
        } else {
            let part = whole.parts.iter().rposition(|part| part.lines_before < line).unwrap_or(0);
            theirs.push((part, message));
        }
    }
    let mut on_line = Vec::new();
    for (used, &first) in script.uses.iter().zip(whole.used_by(0)) {
        // Everything this one uses, straight or through others.
        let mut reached = vec![first];
        let mut next = 0;
        while let Some(&part) = reached.get(next) {
            next += 1;
            for &used in whole.used_by(part) {
                if !reached.contains(&used) {
                    reached.push(used);
                }
            }
        }
        let Some(word) = used.path.last() else { continue };
        if let Some((_, message)) = theirs.iter().find(|(part, _)| reached.contains(part)) {
            let file: Vec<&str> = used.path.iter().map(|word| word.text).collect();
            on_line.push(refused_elsewhere(word.place, &file.join("/"), message));
        }
    }
    (own, on_line)
}

/// A script read with every line that doesn't read set aside as a comment in turn, so the rest still gives its names, and
/// the first refusal; the text itself when it all reads.
fn set_aside(script_text: &str) -> (String, Option<Message>) {
    let Err(first) = lohk::syntax::parser::parse(script_text) else { return (script_text.to_owned(), None) };
    let mut salvaged = script_text.to_owned();
    let mut line = first.place.line;
    for _ in 0..64 {
        if line == 0 {
            break;
        }
        // A comment at the line's own depth, since a blank line can be one too many (D63).
        let depth = text::lines(&salvaged).get(line as usize - 1).map_or(0, |written| text::indentation(written));
        salvaged = replace_line(&salvaged, line - 1, &format!("{}// set aside", " ".repeat(depth as usize)));
        match lohk::syntax::parser::parse(&salvaged) {
            Ok(_) => return (salvaged, Some(first)),
            Err(next) => line = next.place.line,
        }
    }
    (String::new(), Some(first))
}

/// Something wrong in a file a script uses, marked on the script's own `uses` line, since that file isn't the one open here.
fn refused_elsewhere(at: lohk::Place, file: &str, found: &Message) -> Message {
    let what = found.what.clone().or_else(|| found.fix.as_ref().map(|fix| format!("it's written `{}`", fix.trim())));
    Message::refused(at, format!("`{file}` is refused, so nothing that uses it runs")).with_why(format!(
        "`{}`, line {}: {}",
        found.file,
        found.place.line,
        what.unwrap_or_else(|| "it can't be read".to_owned())
    ))
}

impl Analysis {
    /// Reads and checks a script against its doors, on its own.
    #[must_use]
    pub fn new(script_text: &str, doorset: &Doorset) -> Analysis {
        let around =
            Around { path: vec!["script".to_owned()], find: &|_| Err(FileProblem::Missing), is_used: &|| false };
        Analysis::of(script_text, doorset, &around)
    }

    /// trace: D277. Reads and checks a script against its doors, with the files it uses.
    #[must_use]
    pub fn of(script_text: &str, doorset: &Doorset, around: &Around) -> Analysis {
        let mut analysis = Analysis { text: script_text.to_owned(), ..Analysis::default() };
        let (checked, mut messages) = analysis.put_spacing_right(script_text);
        analysis.add_doors_and_built_ins(doorset);
        // A script half typed still gives its names, so suggestions and hover work; the marks are as it's written.
        let (readable, broken) = set_aside(&checked);
        analysis.read = broken.is_none();
        let Ok(script) = lohk::syntax::parser::parse(&readable) else { return analysis };
        analysis.blocks = blocks_of(&script);
        if analysis.read {
            analysis.end_notes =
                script.end_notes.iter().map(|(line, note)| (line.saturating_sub(1), note.clone())).collect();
        }
        let (whole, elsewhere) = analysis.with_files(&readable, &script, around);
        let mut inspection = inspect(&whole, doorset, false);
        let not_used_at_top = |message: &Message| {
            let written = text::lines(&readable).get(message.place.line.wrapping_sub(1) as usize).copied();
            message.concern == Concern::NotUsedYet && written.is_some_and(|written| text::indentation(written) == 0)
        };
        // trace: D276. What another file can take out isn't refused for never being read here.
        if inspection.messages.iter().any(not_used_at_top) && (around.is_used)() {
            inspection = inspect(&whole, doorset, true);
        }
        if let Some(broken) = broken {
            messages.push(broken);
        } else if elsewhere.is_empty() {
            let (own, theirs) = split_messages(inspection.messages, &whole, &script);
            messages.extend(own);
            messages.extend(theirs);
        } else {
            messages.extend(elsewhere);
        }
        analysis.messages = messages;
        analysis.add_program(&inspection.program, None, &whole);
        let line_count = u32::try_from(text::lines(script_text).len()).unwrap_or(u32::MAX);
        analysis.changes =
            changes_of(&inspection.program).into_iter().filter(|&(line, ..)| line < line_count).collect();
        let in_uses = analysis.take_out(&script, &inspection.program, &whole);
        analysis.find_uses(in_uses);
        if !whole.used_by(0).is_empty() {
            analysis.whole = Some(whole);
        }
        analysis
    }

    /// trace: D196. Spacing put right on a copy, line by line, so one line's spacing never hides the rest, with a message for
    /// each.
    fn put_spacing_right(&mut self, script_text: &str) -> (String, Vec<Message>) {
        let mut checked = script_text.to_owned();
        let mut messages = Vec::new();
        for _ in 0..512 {
            // The spacing of a `:`, and of a `{` after a name, is the parser's to check, since only it knows what they
            // are (D228, D262).
            let message = match lohk::syntax::lexer::lex(&checked) {
                Err(message) => message,
                Ok(_) => match lohk::syntax::parser::parse(&checked) {
                    Err(message) => message,
                    Ok(_) => break,
                },
            };
            if !matches!(message.concern, Concern::Spacing | Concern::Comma) || message.place.line == 0 {
                break;
            }
            let number = message.place.line - 1;
            let original = text::lines(&checked).get(number as usize).map_or(String::new(), |line| (*line).to_owned());
            let Some(fixed) = fixed_line(&message, &original) else { break };
            if fixed == original {
                break;
            }
            if message.concern == Concern::Comma {
                self.commas.push((number, message.place.column.saturating_sub(1)));
            } else {
                self.spacing.push((number, fixed.clone()));
            }
            checked = replace_line(&checked, number, &fixed);
            messages.push(message);
        }
        (checked, messages)
    }

    /// trace: D277. The script with everything it uses, each file with what doesn't read in it set aside, and what a run would
    /// refuse before it checks anything: a file that isn't there, a circle, or one that doesn't read.
    fn with_files(&mut self, readable: &str, script: &Script, around: &Around) -> (WholeScript, Vec<Message>) {
        let name = format!("{}.lohk", around.path.join("/"));
        let exactly = |path: &[&str]| (around.find)(path).map(|(_, text)| text);
        let mut refused = Vec::new();
        if let Err(message) = WholeScript::read_as(around.path.clone(), &name, readable, Some(&exactly)) {
            if message.file == name {
                refused.push(message);
            } else {
                // Which of the files used it comes through: the first whose own files don't all read.
                for used in &script.uses {
                    let Some(last) = used.path.last() else { continue };
                    let path: Vec<&str> = used.path.iter().map(|word| word.text).collect();
                    let Ok(text) = exactly(&path) else { continue };
                    let own: Vec<String> = path.iter().map(|word| (*word).to_owned()).collect();
                    let file = path.join("/");
                    if WholeScript::read_as(own, &format!("{file}.lohk"), &text, Some(&exactly)).is_err() {
                        refused.push(refused_elsewhere(last.place, &file, &message));
                        break;
                    }
                }
                if refused.is_empty() {
                    refused.push(message);
                }
            }
        }
        let forgiving = |path: &[&str]| Ok(exactly(path).map_or_else(|_| String::new(), |text| set_aside(&text).0));
        let whole = WholeScript::read_as(around.path.clone(), &name, readable, Some(&forgiving))
            // Files in a circle: each is only itself.
            .or_else(|_| WholeScript::read_as(around.path.clone(), &name, readable, Some(&|_| Ok(String::new()))))
            .unwrap_or_default();
        for part in whole.parts.iter().skip(1) {
            let path: Vec<&str> = part.path.iter().map(String::as_str).collect();
            let (uri, text) = (around.find)(&path).unwrap_or_default();
            self.files.push(OtherFile { uri, path: part.path.clone(), text });
        }
        (whole, refused)
    }

    /// trace: D276. What the script takes out of other files, with their types' fields, cases and methods, which come with a
    /// value wherever it's from; and each word on the `uses` line, with what it names. Gives how many lines that takes.
    fn take_out(&mut self, script: &Script, program: &Program, whole: &WholeScript) -> u32 {
        let line_count = u32::try_from(text::lines(&self.text).len()).unwrap_or(u32::MAX);
        let mut theirs: Vec<Vec<Definition>> = Vec::with_capacity(self.files.len());
        for file in 0..self.files.len() {
            let mut one = Analysis::default();
            std::mem::swap(&mut one.files, &mut self.files);
            one.add_program(program, Some(file), whole);
            std::mem::swap(&mut one.files, &mut self.files);
            theirs.push(one.definitions);
        }
        for definition in theirs.iter().flatten() {
            if matches!(definition.kind, Kind::Field | Kind::Case | Kind::Method) {
                self.definitions.push(definition.clone());
            }
        }
        let mut lines_taken = 0;
        let as_use = |word: &lohk::syntax::tree::Word, definition: usize| Use {
            line: word.place.line.saturating_sub(1),
            start: word.place.column.saturating_sub(1),
            length: u32::try_from(word.text.chars().count()).unwrap_or(0),
            definition,
        };
        for (used, &part) in script.uses.iter().zip(whole.used_by(0)) {
            let Some(file) = part.checked_sub(1).filter(|&file| file < self.files.len()) else { continue };
            if let Some(word) = used.path.last() {
                self.definitions.push(Definition {
                    name: self.files.get(file).map_or_else(String::new, |file| file.path.join("/")),
                    kind: Kind::File,
                    type_text: None,
                    spot: Some(Spot { in_description: false, file: Some(file), line: 0, start: 0, length: 0 }),
                    first_line: None,
                    note: None,
                    can_pause: false,
                    owner: None,
                    reach: None,
                    labels: Vec::new(),
                    original: None,
                });
                self.uses.push(as_use(word, self.definitions.len() - 1));
            }
            for taken in &used.taken {
                let here = taken.here();
                lines_taken = lines_taken.max(here.place.line);
                let prefix = format!("{}.", taken.name.text);
                for definition in theirs.get(file).into_iter().flatten() {
                    // A word brings its narrowings (D43).
                    let narrowing =
                        definition.name.strip_prefix(&prefix).filter(|_| definition.kind == Kind::Narrowing);
                    let own = matches!(
                        definition.kind,
                        Kind::Variable | Kind::MutVariable | Kind::Procedure | Kind::Record | Kind::OneOf
                    ) && definition.name == taken.name.text;
                    if !own && narrowing.is_none() {
                        continue;
                    }
                    let name = narrowing.map_or_else(|| here.text.to_owned(), |rest| format!("{}.{rest}", here.text));
                    self.definitions.push(Definition {
                        original: (name != definition.name).then(|| definition.name.clone()),
                        name,
                        reach: definition.kind.is_name().then_some((0, line_count)),
                        ..definition.clone()
                    });
                    if own {
                        let index = self.definitions.len() - 1;
                        self.uses.push(as_use(&taken.name, index));
                        if let Some(alias) = &taken.alias {
                            self.uses.push(as_use(alias, index));
                        }
                    }
                }
            }
        }
        lines_taken
    }

    fn add_doors_and_built_ins(&mut self, doorset: &Doorset) {
        let description_lines = text::lines(&doorset.text);
        for door in &doorset.description.doors {
            self.add_door(door, &doorset.description, &description_lines);
        }
        for (name, what) in BUILT_INS {
            self.definitions.push(Definition {
                name: name.to_owned(),
                kind: Kind::BuiltIn,
                type_text: None,
                spot: None,
                first_line: None,
                note: Some(what.to_owned()),
                can_pause: false,
                owner: None,
                reach: None,
                labels: Vec::new(),
                original: None,
            });
        }
        for host_type in &doorset.description.types {
            self.add_host_type(host_type, &doorset.description, &description_lines);
        }
    }

    fn add_door(&mut self, door: &DoorSignature, description: &Description, lines: &[&str]) {
        let line =
            description.lines.iter().find(|(name, _)| *name == door.name).map(|(_, line)| line.saturating_sub(1));
        let spot = line.and_then(|line| {
            let written = lines.get(line as usize)?;
            let last = door.name.rsplit('.').next().unwrap_or(&door.name);
            let start = written.find(&door.name).or_else(|| written.find(last))?;
            let start = u32::try_from(written.get(..start)?.chars().count()).ok()?;
            Some(Spot {
                in_description: true,
                file: None,
                line,
                start,
                length: u32::try_from(door.name.chars().count()).unwrap_or(0),
            })
        });
        self.definitions.push(Definition {
            name: door.name.clone(),
            kind: Kind::Door,
            type_text: None,
            spot,
            first_line: line.and_then(|line| lines.get(line as usize)).map(|line| line.trim().to_owned()),
            note: line.and_then(|line| note_above(lines, line)),
            can_pause: door.can_pause,
            owner: None,
            reach: None,
            labels: door.parameters.iter().map(|parameter| parameter.label.clone()).collect(),
            original: None,
        });
    }

    fn add_host_type(&mut self, host_type: &HostType, description: &Description, lines: &[&str]) {
        let (name, kind) = match host_type {
            HostType::Record { name, .. } => (name, Kind::Record),
            HostType::OneOf { name, .. } => (name, Kind::OneOf),
            _ => return,
        };
        let line =
            description.lines.iter().find(|(written, _)| written == name).map(|(_, line)| line.saturating_sub(1));
        let spot = line.and_then(|line| {
            let start = find_word(lines.get(line as usize)?, name, 0)?;
            Some(Spot {
                in_description: true,
                file: None,
                line,
                start,
                length: u32::try_from(name.chars().count()).unwrap_or(0),
            })
        });
        self.definitions.push(Definition {
            name: name.clone(),
            kind,
            type_text: None,
            spot,
            first_line: line.and_then(|line| lines.get(line as usize)).map(|line| line.trim().to_owned()),
            note: line.and_then(|line| note_above(lines, line)),
            can_pause: false,
            owner: None,
            reach: None,
            labels: Vec::new(),
            original: None,
        });
        let members: Vec<(&String, Option<String>, Kind)> = match host_type {
            HostType::Record { fields, .. } => fields
                .iter()
                .map(|(field, field_type)| (field, Some(lohk::host::description::type_text(field_type)), Kind::Field))
                .collect(),
            HostType::OneOf { cases, .. } => cases.iter().map(|(case, _)| (case, None, Kind::Case)).collect(),
            _ => Vec::new(),
        };
        for (member, type_text, member_kind) in members {
            let spot = line.and_then(|line| {
                let (offset, written) = lines
                    .iter()
                    .enumerate()
                    .skip(line as usize + 1)
                    .find(|(_, text)| text.trim_start().starts_with(member.as_str()))?;
                Some(Spot {
                    in_description: true,
                    file: None,
                    line: u32::try_from(offset).ok()?,
                    start: text::indentation(written),
                    length: u32::try_from(member.chars().count()).unwrap_or(0),
                })
            });
            self.definitions.push(Definition {
                name: member.clone(),
                kind: member_kind,
                type_text,
                spot,
                first_line: None,
                note: None,
                can_pause: false,
                owner: Some(name.clone()),
                reach: None,
                labels: Vec::new(),
                original: None,
            });
        }
    }

    #[allow(clippy::too_many_lines)] // each kind of name the checked program has, in turn
    fn add_program(&mut self, program: &Program, part: Option<usize>, whole: &WholeScript) {
        let source = part.map_or_else(
            || self.text.clone(),
            |file| self.files.get(file).map_or_else(String::new, |file| file.text.clone()),
        );
        let lines = text::lines(&source);
        let line_count = u32::try_from(lines.len()).unwrap_or(u32::MAX);
        // trace: D277. A place is a line of the whole script's text, so each file has its own stretch of them.
        let before = whole.parts.get(part.map_or(0, |file| file + 1)).map_or(0, |part| part.lines_before);
        let after = whole.parts.get(part.map_or(1, |file| file + 2)).map_or(u32::MAX, |part| part.lines_before);
        let own_line = |line: u32| (before < line && line <= after).then(|| line - before - 1);
        for procedure in &program.procedures {
            if procedure.instance_of.is_some() || procedure.requirement.is_some() {
                continue;
            }
            let Some(line) = own_line(procedure.place.line) else { continue };
            let written = lines.get(line as usize).copied().unwrap_or("");
            let last = procedure.name.rsplit('.').next().unwrap_or(&procedure.name);
            let start = written.find(procedure.name.as_str()).or_else(|| written.find(last));
            let spot = start.and_then(|start| {
                Some(Spot {
                    in_description: false,
                    file: part,
                    line,
                    start: u32::try_from(written.get(..start)?.chars().count()).ok()?,
                    length: u32::try_from(if written.contains(procedure.name.as_str()) {
                        procedure.name.chars().count()
                    } else {
                        last.chars().count()
                    })
                    .ok()?,
                })
            });
            let kind = if procedure.method {
                Kind::Method
            } else if procedure.name.contains('.') {
                Kind::Narrowing
            } else {
                Kind::Procedure
            };
            let owner = if procedure.method {
                procedure
                    .parameters
                    .first()
                    .and_then(|first| program.variable(*first))
                    .map(|first| program.types.type_name(first.type_id))
            } else {
                None
            };
            let name = if procedure.method { last.to_owned() } else { procedure.name.clone() };
            self.definitions.push(Definition {
                name,
                kind,
                type_text: Some(program.types.written(procedure.result)),
                spot,
                first_line: Some(written.trim().to_owned()),
                note: note_above(&lines, line),
                can_pause: procedure.can_pause,
                owner,
                reach: None,
                labels: procedure.labels.clone(),
                original: None,
            });
        }
        for &(_, index, line) in program.type_lines.iter().filter(|(is_record, ..)| *is_record) {
            let Some(record) = program.types.records.get(index as usize) else { continue };
            let Some(line) = own_line(line) else { continue };
            self.push_declared_type(&lines, (part, line), &record.name, Kind::Record);
            for (field, field_type) in &record.fields {
                let spot = (line as usize + 1..lines.len())
                    .take_while(|&index| {
                        lines.get(index).is_some_and(|text| text::indentation(text) > 0 || text::is_blank(text))
                    })
                    .find(|&index| {
                        lines.get(index).is_some_and(|text| text.trim_start().starts_with(&format!("{field} ")))
                    })
                    .and_then(|index| {
                        Some(Spot {
                            in_description: false,
                            file: part,
                            line: u32::try_from(index).ok()?,
                            start: text::indentation(lines.get(index)?),
                            length: u32::try_from(field.chars().count()).ok()?,
                        })
                    });
                self.definitions.push(Definition {
                    name: field.clone(),
                    kind: Kind::Field,
                    type_text: Some(program.types.written(*field_type)),
                    spot,
                    first_line: None,
                    note: spot.and_then(|spot| note_above(&lines, spot.line)),
                    can_pause: false,
                    owner: Some(record.name.clone()),
                    reach: None,
                    labels: Vec::new(),
                    original: None,
                });
            }
        }
        for &(_, index, line) in program.type_lines.iter().filter(|(is_record, ..)| !*is_record) {
            let Some(one_of) = program.types.one_ofs.get(index as usize) else { continue };
            let Some(line) = own_line(line) else { continue };
            self.push_declared_type(&lines, (part, line), &one_of.name, Kind::OneOf);
            for case in &one_of.cases {
                let spot = (line as usize + 1..lines.len())
                    .take_while(|&index| {
                        lines.get(index).is_some_and(|text| text::indentation(text) > 0 || text::is_blank(text))
                    })
                    .find(|&index| {
                        lines.get(index).is_some_and(|text| {
                            let trimmed = text.trim_start();
                            trimmed == case.name || trimmed.starts_with(&format!("{}{{", case.name))
                        })
                    })
                    .and_then(|index| {
                        Some(Spot {
                            in_description: false,
                            file: part,
                            line: u32::try_from(index).ok()?,
                            start: text::indentation(lines.get(index)?),
                            length: u32::try_from(case.name.chars().count()).ok()?,
                        })
                    });
                self.definitions.push(Definition {
                    name: case.name.clone(),
                    kind: Kind::Case,
                    type_text: None,
                    spot,
                    first_line: None,
                    note: None,
                    can_pause: false,
                    owner: Some(one_of.name.clone()),
                    reach: None,
                    labels: Vec::new(),
                    original: None,
                });
            }
        }
        for variable in &program.variables {
            let Some(line) = own_line(variable.place.line) else { continue };
            if !variable.name.starts_with(|first: char| first.is_ascii_lowercase())
                || (part.is_some() && !variable.top_level)
            {
                continue;
            }
            let kind = match variable.kind {
                VariableKind::Named if variable.mutable => Kind::MutVariable,
                VariableKind::Named => Kind::Variable,
                VariableKind::Parameter => Kind::Parameter,
                VariableKind::LoopItem => Kind::Item,
                VariableKind::LoopCounter => Kind::Counter,
                VariableKind::LoopPosition => Kind::Position,
                VariableKind::CaseValue => Kind::CaseValue,
            };
            // trace: D56. A top-level name can be used anywhere, procedures included (D4); one made in a block, from
            // its line to the block's end; a parameter or a loop's name, in the block its line opens.
            let reach = if variable.top_level
                || (variable.kind == VariableKind::Named
                    && text::indentation(lines.get(line as usize).copied().unwrap_or("")) == 0)
            {
                (0, line_count)
            } else if variable.kind == VariableKind::Named {
                text::block_around(&lines, line).map_or((line, line_count), |(_, end)| (line, end))
            } else {
                text::block_opened_by(&lines, line).unwrap_or((line, line))
            };
            let making = variable.kind == VariableKind::Named;
            self.definitions.push(Definition {
                name: variable.name.clone(),
                kind,
                type_text: Some(program.types.written(variable.type_id)),
                spot: Some(Spot {
                    in_description: false,
                    file: part,
                    line,
                    start: variable.place.column.saturating_sub(1),
                    length: variable.place.width,
                }),
                first_line: None,
                note: None,
                can_pause: false,
                owner: None,
                reach: Some(reach),
                labels: Vec::new(),
                original: None,
            });
            if making {
                self.makings.push((line, self.definitions.len() - 1));
            }
        }
    }

    fn push_declared_type(&mut self, lines: &[&str], (part, line): (Option<usize>, u32), name: &str, kind: Kind) {
        let written = lines.get(line as usize).copied().unwrap_or("");
        let start = find_word(written, name, 0).unwrap_or(0);
        self.definitions.push(Definition {
            name: name.to_owned(),
            kind,
            type_text: None,
            spot: Some(Spot {
                in_description: false,
                file: part,
                line,
                start,
                length: u32::try_from(name.chars().count()).unwrap_or(0),
            }),
            first_line: Some(written.trim().to_owned()),
            note: note_above(lines, line),
            can_pause: false,
            owner: None,
            reach: None,
            labels: Vec::new(),
            original: None,
        });
    }

    /// The definition a word at a place on a line means: a name in reach, then a procedure, door or built-in, then a
    /// type. Lohk refuses shadowing (D71), so at most one name in reach can match.
    fn resolve_word(&self, word: &str, line: u32) -> Option<usize> {
        let in_reach = self.definitions.iter().position(|definition| {
            definition.kind.is_name()
                && definition.name == word
                && definition.reach.is_some_and(|(from, to)| from <= line && line <= to)
        });
        in_reach
            .or_else(|| {
                self.definitions.iter().position(|definition| {
                    matches!(definition.kind, Kind::Procedure | Kind::Narrowing | Kind::Door | Kind::BuiltIn)
                        && definition.name == word
                })
            })
            .or_else(|| {
                self.definitions.iter().position(|definition| {
                    matches!(definition.kind, Kind::Record | Kind::OneOf) && definition.name == word
                })
            })
    }

    /// The type of a name used on a line, as Lohk writes it.
    fn type_of_word(&self, word: &str, line: u32) -> Option<String> {
        let found = self.resolve_word(word, line)?;
        self.definitions.get(found)?.type_text.clone()
    }

    /// A member, `owner.member`, of a record or `one_of`: a field, a method or a case.
    fn member_of(&self, owner: &str, member: &str) -> Option<usize> {
        let base = owner.split(['<', '[']).next().unwrap_or(owner);
        // A type taken out of another file under another name has its members under the one it's made with.
        let base = self
            .definitions
            .iter()
            .find(|definition| matches!(definition.kind, Kind::Record | Kind::OneOf) && definition.name == base)
            .map_or(base, Definition::own_name);
        self.definitions.iter().position(|definition| {
            matches!(definition.kind, Kind::Field | Kind::Case | Kind::Method)
                && definition.name == member
                && definition.owner.as_deref() == Some(base)
        })
    }

    /// Finds every word in the script that names something it knows, after the `uses` line's `in_uses` lines, whose words are
    /// found already.
    #[allow(clippy::too_many_lines)] // one pass over a line's words, each way a word can name something in turn
    fn find_uses(&mut self, in_uses: u32) {
        let source = self.text.clone();
        let lines = text::lines(&source);
        let mut uses = std::mem::take(&mut self.uses);
        for (number, line) in lines.iter().enumerate().skip(in_uses as usize) {
            let number = u32::try_from(number).unwrap_or(u32::MAX);
            let spans = text::scan(line);
            let mut index = 0;
            let mut last_owner: Option<String> = None;
            while index < spans.len() {
                let Some(&span) = spans.get(index) else { break };
                index += 1;
                if span.piece != Piece::Word {
                    continue;
                }
                let word = text::piece_text(line, span);
                if lohk::syntax::lexer::Keyword::is_keyword(&word) {
                    continue;
                }
                let after_mark = index >= 2
                    && spans.get(index - 2).is_some_and(|before| {
                        before.piece == Piece::Symbol
                            && matches!(text::piece_text(line, *before).as_str(), "." | "'")
                            && before.start + 1 == span.start
                    });
                if after_mark {
                    continue;
                }
                // trace: D233. After `|>`, a method: of the type of the value before it where that's a name or a part of
                // one, and otherwise the only method of that name.
                let piped = index >= 2
                    && spans.get(index - 2).is_some_and(|before| text::piece_text(line, *before).ends_with('>'))
                    && line.chars().skip(span.start.saturating_sub(3) as usize).take(3).eq("|> ".chars());
                if piped {
                    let mut methods = self
                        .definitions
                        .iter()
                        .enumerate()
                        .filter(|(_, definition)| definition.kind == Kind::Method && definition.name == word)
                        .map(|(found, _)| found);
                    let before = spans.get(index.wrapping_sub(4)).filter(|before| before.piece == Piece::Word);
                    let known = before.and(last_owner.as_deref()).and_then(|owner| self.member_of(owner, &word));
                    let found = known.or_else(|| methods.next().filter(|_| methods.next().is_none()));
                    if let Some(definition) = found {
                        uses.push(Use { line: number, start: span.start, length: span.length, definition });
                        last_owner = None;
                        continue;
                    }
                }
                // trace: D263. A value's parts, one after another, as `goblin'spot'x`: each a field of the one before.
                let mut owner = self.type_of_word(&word, number);
                let mut part = index;
                while let (Some(mark), Some(next)) = (spans.get(part), spans.get(part + 1))
                    && mark.piece == Piece::Symbol
                    && text::piece_text(line, *mark) == "'"
                    && next.piece == Piece::Word
                    && mark.start + 1 == next.start
                    && let Some(member) =
                        owner.take().and_then(|owner| self.member_of(&owner, &text::piece_text(line, *next)))
                {
                    uses.push(Use { line: number, start: next.start, length: next.length, definition: member });
                    owner = self.definitions.get(member).and_then(|found| found.type_text.clone());
                    part += 2;
                }
                last_owner.clone_from(&owner);
                // The longest dotted path that names a procedure or door, as `show_msg.same_line` (D13).
                let mut path = word.clone();
                let mut end = index;
                let mut best: Option<(usize, String, usize)> = None;
                if let Some(found) = self.resolve_word(&path, number) {
                    best = Some((found, path.clone(), end));
                }
                while let (Some(dot), Some(next)) = (spans.get(end), spans.get(end + 1)) {
                    if dot.piece != Piece::Symbol
                        || text::piece_text(line, *dot) != "."
                        || next.piece != Piece::Word
                        || dot.start + 1 != next.start
                    {
                        break;
                    }
                    let next_word = text::piece_text(line, *next);
                    // A `one_of`'s case, as `Event.hurt`.
                    if path == word
                        && self
                            .definitions
                            .iter()
                            .any(|definition| definition.kind == Kind::OneOf && definition.name == word)
                        && let Some(member) = self.member_of(&word, &next_word)
                    {
                        uses.push(Use { line: number, start: next.start, length: next.length, definition: member });
                    }
                    path = format!("{path}.{next_word}");
                    end += 2;
                    if let Some(found) = self
                        .definitions
                        .iter()
                        .position(|definition| definition.kind.is_procedure() && definition.name == path)
                    {
                        best = Some((found, path.clone(), end));
                    }
                }
                if let Some((found, written, after)) = best {
                    uses.push(Use {
                        line: number,
                        start: span.start,
                        length: u32::try_from(written.chars().count()).unwrap_or(0),
                        definition: found,
                    });
                    if written.contains('.') {
                        index = after;
                    }
                }
            }
        }
        // A definition's own place is a use of it too, for finding every use and renaming (D201).
        for (definition, found) in self.definitions.iter().enumerate() {
            if let Some(spot) = found.spot
                && spot.is_own()
                && !uses.iter().any(|known: &Use| known.line == spot.line && known.start == spot.start)
            {
                uses.push(Use { line: spot.line, start: spot.start, length: spot.length, definition });
            }
        }
        uses.sort_by_key(|found| (found.line, found.start));
        self.uses = uses;
    }

    /// The use at a place, counting lines and characters from 0.
    #[must_use]
    pub fn use_at(&self, line: u32, character: u32) -> Option<&Use> {
        self.uses
            .iter()
            .find(|found| found.line == line && found.start <= character && character <= found.start + found.length)
    }

    /// Whether a message is marked now, with the cursor on `cursor` (D196, D206, D207): spacing isn't marked on the
    /// line being typed, and a name not used yet isn't while the cursor is in its block, or on its line at the top
    /// level.
    #[must_use]
    pub fn is_marked(&self, message: &Message, cursor: Option<u32>) -> bool {
        let Some(cursor) = cursor else { return true };
        let line = message.place.line.saturating_sub(1);
        match message.concern {
            Concern::General | Concern::Comma => true,
            Concern::Spacing => line != cursor,
            Concern::NotUsedYet => {
                let lines = text::lines(&self.text);
                let block = if text::indentation(lines.get(line as usize).copied().unwrap_or("")) == 0 {
                    // A parameter's block is its procedure; a top-level name's, its own line (D207).
                    text::block_opened_by(&lines, line)
                        .filter(|_| {
                            self.definitions.iter().any(|definition| {
                                matches!(
                                    definition.kind,
                                    Kind::Parameter | Kind::Counter | Kind::Item | Kind::Position | Kind::CaseValue
                                ) && definition.spot.is_some_and(|spot| spot.line == line)
                            })
                        })
                        .unwrap_or((line, line))
                } else {
                    let named_here = self.definitions.iter().any(|definition| {
                        definition.kind == Kind::Variable || definition.kind == Kind::MutVariable
                    } && definition.spot.is_some_and(|spot| spot.line == line && spot.start + 1 == message.place.column));
                    if named_here {
                        text::block_around(&lines, line).unwrap_or((line, line))
                    } else {
                        text::block_opened_by(&lines, line)
                            .or_else(|| text::block_around(&lines, line))
                            .unwrap_or((line, line))
                    }
                };
                !(block.0 <= cursor && cursor <= block.1)
            }
        }
    }

    /// The lines where the script can pause, counting from 0: each calls a door or procedure that can (D52).
    #[must_use]
    pub fn pause_lines(&self) -> Vec<u32> {
        let mut lines: Vec<u32> = self
            .uses
            .iter()
            .filter(|found| {
                self.definitions.get(found.definition).is_some_and(|definition| {
                    definition.can_pause
                        && definition
                            .spot
                            .is_none_or(|spot| !spot.is_own() || spot.line != found.line || spot.start != found.start)
                })
            })
            .map(|found| found.line)
            .collect();
        lines.dedup();
        lines
    }

    /// The note a line that makes a name can carry, its type, as `Int` for `\\ Int`, when it carries none yet
    /// (D208, D262). With `only_where_not_obvious`, none where the value already shows its type, as `hp = 10` does.
    #[must_use]
    pub fn type_note(&self, line: u32, only_where_not_obvious: bool) -> Option<String> {
        let (_, definition) = self.makings.iter().find(|(making, _)| *making == line)?;
        let lines = text::lines(&self.text);
        let written = lines.get(line as usize)?;
        if text::scan(written).iter().any(|span| span.piece == Piece::Note) {
            return None;
        }
        let type_text = self.definitions.get(*definition)?.type_text.clone()?;
        // A list nothing is ever put in has no type to note.
        if type_text.contains('?') || type_text.contains("nothing") {
            return None;
        }
        if only_where_not_obvious {
            let value = written.split_once(" = ").or_else(|| written.split_once(" <- "))?.1.trim();
            // An empty `{}` shows only that it's a list; what it holds comes from its first use (D239).
            let shows = !matches!(value, "{}" | "{:}")
                && value.starts_with(|first: char| first.is_ascii_digit() || matches!(first, '"' | '{' | '-' | '~'))
                || value.starts_with("exactly ")
                || value == "true"
                || value == "false"
                || value.starts_with(|first: char| first.is_ascii_uppercase());
            if shows {
                return None;
            }
        }
        Some(type_text)
    }

    /// The note an `end` can carry, `if` for `\\ if`, when it carries none yet (D102, D208).
    #[must_use]
    pub fn block_note(&self, line: u32) -> Option<String> {
        let (_, note) = self.end_notes.iter().find(|(end, _)| *end == line)?;
        let written = text::lines(&self.text).get(line as usize).copied()?;
        if written.trim() != "end" {
            return None;
        }
        Some(note.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{Analysis, Doorset};

    // trace: D194. A half-typed line still leaves the rest of the script's names known.
    #[test]
    fn d194_a_half_typed_line_leaves_the_other_names_known() {
        let text = "hp = 10\nname = \"Mia\"\nmut total <- 0\ntotal <- \nshow_msg.\nx = rand(\n";
        let analysis = Analysis::new(text, &Doorset::command());
        let names: Vec<&str> = analysis
            .definitions
            .iter()
            .filter(|definition| definition.kind.is_name())
            .map(|definition| definition.name.as_str())
            .collect();
        assert!(names.contains(&"hp") && names.contains(&"total"), "{names:?} {:?}", analysis.messages);
    }
}
