//! Suggestions as a script is typed (D194): exactly what Lohk would accept where the cursor is, worked out by the same
//! reading and checking as a run (`lohk::check::cursor::at`), never from the line's text. Each is marked with its
//! kind, what fits the wanted type goes first, and nothing a run would accept there is left out. Only the dropdown
//! suggests: nothing is written into the line for Tab (D198).

use lohk::check::cursor::{CursorKind, CursorPlace, Member, MemberKind};

use crate::analysis::{Analysis, Doorset, Kind};
use crate::json::Json;

/// LSP's completion kinds, chosen so each of Lohk's kinds gets its own mark and colour (D7, D194).
mod lsp {
    pub const METHOD: u32 = 2;
    pub const FUNCTION: u32 = 3;
    pub const FIELD: u32 = 5;
    pub const VARIABLE: u32 = 6;
    pub const PROPERTY: u32 = 10;
    pub const VALUE: u32 = 12;
    pub const ENUM: u32 = 13;
    pub const KEYWORD: u32 = 14;
    /// A file or a folder on a `uses` line.
    pub const FILE: u32 = 17;
    pub const FOLDER: u32 = 19;
    pub const ENUM_MEMBER: u32 = 20;
    pub const STRUCT: u32 = 22;
    pub const TYPE_PARAMETER: u32 = 25;
    /// A narrowing, as a door's own kind of procedure: shown as a module would be, so it looks unlike a method.
    pub const NARROWING: u32 = 9;
}

struct Suggestion {
    label: String,
    kind: u32,
    detail: String,
    documentation: Option<String>,
    fits: bool,
    insert: Option<String>,
}

impl Suggestion {
    fn new(label: impl Into<String>, kind: u32, detail: impl Into<String>) -> Suggestion {
        Suggestion { label: label.into(), kind, detail: detail.into(), documentation: None, fits: false, insert: None }
    }
}

fn item(suggestion: Suggestion) -> Json {
    let mut members = vec![
        ("label".to_owned(), Json::from(suggestion.label.clone())),
        ("kind".to_owned(), suggestion.kind.into()),
        ("detail".to_owned(), suggestion.detail.into()),
        // trace: D194. What fits goes first; the rest follows in the same list, by name.
        ("sortText".to_owned(), format!("{}{}", u8::from(!suggestion.fits), suggestion.label).into()),
    ];
    if suggestion.fits {
        members.push(("preselect".to_owned(), true.into()));
    }
    if let Some(documentation) = suggestion.documentation {
        members.push((
            "documentation".to_owned(),
            crate::json::object([("kind", "markdown".into()), ("value", documentation.into())]),
        ));
    }
    if let Some(insert) = suggestion.insert {
        // A snippet, so a call's cursor lands inside its brackets.
        let snippet = insert.contains("$0");
        members.push(("insertText".to_owned(), insert.into()));
        if snippet {
            members.push(("insertTextFormat".to_owned(), 2u32.into()));
        }
    }
    Json::Object(members)
}

/// A call's text, with the cursor inside its brackets when it takes values, and after them when it takes none (D60).
fn call(name: &str, takes_values: bool) -> String {
    if takes_values { format!("{name}($0)") } else { format!("{name}()$0") }
}

/// How a callable is written: a call with `( )`, and `pi`, a value, as it is.
fn callable_insert(name: &str, takes_values: bool) -> Option<String> {
    match name {
        "pi" => None,
        _ => Some(call(name, takes_values)),
    }
}

/// trace: D233. A method after `|>`: with `( )` for the values it takes beyond the one on the left, and bare when it
/// takes none, as `goblin |> is_alive`.
fn piped_insert(name: &str, takes_values: bool) -> String {
    if takes_values { format!("{name}($0)") } else { name.to_owned() }
}

/// What can be on a `uses` line where the cursor is in it (D276, D281).
#[derive(Clone, Debug)]
pub enum OnUses {
    /// Files and folders, by name.
    Files { files: Vec<String>, folders: Vec<String> },
    /// What this file makes, each with its kind and its first line or type.
    Made(Vec<(String, Option<Kind>, String)>),
}

/// The suggestions on a `uses` line, without what's `written` in the same `{ }` already.
#[must_use]
pub fn on_uses(on: &OnUses, written: &[String]) -> Json {
    let mut suggestions = Vec::new();
    match on {
        OnUses::Files { files, folders } => {
            for (names, kind, what) in [(files, lsp::FILE, "a file"), (folders, lsp::FOLDER, "a folder")] {
                for name in names {
                    let mut suggestion = Suggestion::new(name, kind, what);
                    suggestion.insert = Some(format!("{name}{{$0}}"));
                    suggestions.push(suggestion);
                }
            }
        }
        OnUses::Made(made) => {
            for (name, kind, detail) in made {
                let kind = match kind {
                    Some(Kind::Record) => lsp::STRUCT,
                    Some(Kind::OneOf) => lsp::ENUM,
                    Some(Kind::Procedure) => lsp::FUNCTION,
                    Some(_) => lsp::VARIABLE,
                    None => lsp::NARROWING,
                };
                suggestions.push(Suggestion::new(name, kind, detail));
            }
        }
    }
    suggestions.retain(|suggestion| !written.contains(&suggestion.label));
    Json::List(suggestions.into_iter().map(item).collect())
}

/// The suggestions for a place, counting lines and characters from 0.
#[must_use]
pub fn completions(text: &str, analysis: &Analysis, doorset: &Doorset, line: u32, character: u32) -> Json {
    let lines = crate::text::lines(text);
    let written = lines.get(line as usize).copied().unwrap_or("");
    let column = crate::text::character_of(written, character);
    let description = &doorset.description;
    let Some(place) = lohk::check::cursor::at(
        text,
        line,
        column,
        &description.doors,
        &description.types,
        &description.unit_groups,
        analysis.whole.as_ref(),
    ) else {
        return Json::List(Vec::new());
    };
    // A word already followed by `(`, as when one is changed in place, keeps its brackets.
    let bracketed =
        written.chars().skip(column as usize).find(|letter| !(letter.is_alphanumeric() || *letter == '_')) == Some('(');
    let mut suggestions = suggest(&place, analysis, doorset);
    // trace: D276. The one line that comes before everything.
    if line == 0 && matches!(place.kind, CursorKind::LineStart { .. }) {
        keywords(&["uses"], &mut suggestions);
    }
    if bracketed {
        for suggestion in &mut suggestions {
            if suggestion.insert.as_deref().is_some_and(|insert| insert.contains('(')) {
                suggestion.insert = None;
            }
        }
    }
    Json::List(suggestions.into_iter().map(item).collect())
}

fn suggest(place: &CursorPlace, analysis: &Analysis, doorset: &Doorset) -> Vec<Suggestion> {
    let wanted = place.wanted.as_deref();
    let mut suggestions = Vec::new();
    match &place.kind {
        CursorKind::Value { labels } => {
            for label in labels {
                let mut suggestion = Suggestion::new(format!("{label}:"), lsp::PROPERTY, "a label of this call");
                suggestion.insert = Some(format!("{label}: "));
                suggestion.fits = true;
                suggestions.push(suggestion);
            }
            names(place, wanted, |_| true, &mut suggestions);
            callables(analysis, doorset, wanted, false, &mut suggestions);
            written_values(analysis, wanted, &mut suggestions);
        }
        CursorKind::LineStart { words } => {
            keywords(words, &mut suggestions);
            // trace: D2, D70. A line can change a `mut` name, or call something that gives nothing.
            names(place, None, |name| name.mutable, &mut suggestions);
            callables(analysis, doorset, None, true, &mut suggestions);
        }
        CursorKind::Words(words) => keywords(words, &mut suggestions),
        CursorKind::Loops(names) => {
            for name in names {
                let mut suggestion = Suggestion::new(name, lsp::VARIABLE, "leaves the loop that makes it");
                suggestion.fits = true;
                suggestions.push(suggestion);
            }
        }
        CursorKind::Members(members) | CursorKind::BracesMembers(members) => {
            for member in members {
                suggestions.push(member_suggestion(member, analysis));
            }
        }
        CursorKind::Piped(methods) => piped(methods, analysis, doorset, &mut suggestions),
        CursorKind::Narrowings { word } => {
            let prefix = format!("{word}.");
            for definition in &analysis.definitions {
                let Some(rest) = definition.name.strip_prefix(&prefix) else { continue };
                if !definition.kind.is_procedure() || rest.contains('.') {
                    continue;
                }
                let mut suggestion = Suggestion::new(rest, lsp::NARROWING, first_line(definition));
                suggestion.documentation.clone_from(&definition.note);
                suggestion.insert = callable_insert(rest, takes_values(analysis, doorset, &definition.name));
                suggestions.push(suggestion);
            }
        }
        CursorKind::Cases { of, cases, building } => {
            for (case, values) in cases {
                let mut suggestion = Suggestion::new(case, lsp::ENUM_MEMBER, format!("a case of `{of}`"));
                if values.is_empty() {
                    suggestion.detail = format!("a case of `{of}`");
                } else {
                    suggestion.detail = format!("a case of `{of}`, carrying {}", values.join(", "));
                    // trace: D35, D37. Built, a case names every value; read in a `match`, only those it reads.
                    if *building {
                        suggestion.insert = Some(format!("{case}{{$0}}"));
                    }
                }
                suggestion.fits = true;
                suggestions.push(suggestion);
            }
        }
        CursorKind::Fields { of, fields } => {
            for (field, type_text) in fields {
                let mut suggestion = Suggestion::new(format!("{field}:"), lsp::FIELD, format!("{field} : {type_text}"));
                suggestion.documentation = Some(format!("a field of `{of}`"));
                suggestion.insert = Some(format!("{field}: "));
                suggestion.fits = true;
                suggestions.push(suggestion);
            }
        }
        CursorKind::Type { types } => {
            for type_name in types {
                let kind = match analysis.definitions.iter().find(|definition| definition.name == *type_name) {
                    Some(definition) if definition.kind == Kind::Record => lsp::STRUCT,
                    Some(definition) if definition.kind == Kind::OneOf => lsp::ENUM,
                    _ => lsp::TYPE_PARAMETER,
                };
                let mut suggestion = Suggestion::new(type_name, kind, type_detail(type_name));
                // trace: D31. A type that holds others opens its `< >`, a `Dict`'s two labelled.
                suggestion.insert = match type_name.as_str() {
                    "List" | "Array" | "Maybe" => Some(format!("{type_name}<$0>")),
                    "Dict" => Some("Dict<key: $0, value: >".to_owned()),
                    _ => None,
                };
                suggestion.fits = true;
                suggestions.push(suggestion);
            }
        }
        CursorKind::Braces => {
            names(place, None, |_| true, &mut suggestions);
            // trace: D118. A line break and a tab, built-in names only braces hold.
            suggestions.push(Suggestion::new("newln", lsp::VALUE, "a line break"));
            suggestions.push(Suggestion::new("tab", lsp::VALUE, "a tab"));
        }
    }
    suggestions
}

/// trace: D233. After `|>`: the value's methods first, then what takes it as a plain procedure's first argument.
fn piped(methods: &[Member], analysis: &Analysis, doorset: &Doorset, suggestions: &mut Vec<Suggestion>) {
    for method in methods {
        let mut suggestion = member_suggestion(method, analysis);
        suggestion.fits = true;
        suggestions.push(suggestion);
    }
    let start = suggestions.len();
    callables(analysis, doorset, None, false, suggestions);
    callables(analysis, doorset, None, true, suggestions);
    for suggestion in suggestions.iter_mut().skip(start) {
        // The value on the left is the procedure's first argument.
        if let Some(insert) = &suggestion.insert {
            let bare = insert.strip_suffix("()$0").map(str::to_owned);
            suggestion.insert = bare.or_else(|| Some(insert.clone()));
        }
    }
}

fn keywords(words: &[&str], suggestions: &mut Vec<Suggestion>) {
    for word in words {
        let mut suggestion = Suggestion::new(*word, lsp::KEYWORD, "keyword");
        suggestion.fits = true;
        suggestions.push(suggestion);
    }
}

/// The names in reach that `keep` keeps, those of the wanted type first.
fn names(
    place: &CursorPlace,
    wanted: Option<&str>,
    keep: impl Fn(&lohk::check::cursor::NameInReach) -> bool,
    suggestions: &mut Vec<Suggestion>,
) {
    for name in place.names.iter().filter(|name| keep(name)) {
        let mut suggestion = Suggestion::new(&name.name, lsp::VARIABLE, format!("{} : {}", name.name, name.type_text));
        suggestion.fits = wanted.is_some_and(|wanted| wanted == name.type_text);
        suggestions.push(suggestion);
    }
}

/// The procedures, doors and built-ins: at a line's start, those that give nothing, since a value standing alone is
/// refused (D70); where a value goes, those that give one.
fn callables(
    analysis: &Analysis,
    doorset: &Doorset,
    wanted: Option<&str>,
    gives_nothing: bool,
    suggestions: &mut Vec<Suggestion>,
) {
    for definition in &analysis.definitions {
        if !matches!(definition.kind, Kind::Procedure | Kind::Door | Kind::BuiltIn) {
            continue;
        }
        // A narrowed one is reached through its word's `.`.
        if definition.name.contains('.') {
            continue;
        }
        let result = result_of(definition, doorset);
        let nothing = result.as_deref() == Some("nothing");
        if nothing != gives_nothing {
            continue;
        }
        let mut suggestion = Suggestion::new(&definition.name, lsp::FUNCTION, first_line(definition));
        suggestion.documentation.clone_from(&definition.note);
        suggestion.fits = wanted.is_some_and(|wanted| result.as_deref() == Some(wanted));
        suggestion.insert = callable_insert(&definition.name, takes_values(analysis, doorset, &definition.name));
        suggestions.push(suggestion);
    }
}

/// What a procedure or door gives, as Lohk writes it; `None` for a built-in, which depends on what it's given.
fn result_of(definition: &crate::analysis::Definition, doorset: &Doorset) -> Option<String> {
    match definition.kind {
        Kind::Door => doorset
            .description
            .doors
            .iter()
            .find(|door| door.name == definition.name)
            .map(|door| lohk::host::description::type_text(&door.result)),
        Kind::BuiltIn => None,
        _ => definition.type_text.clone(),
    }
}

/// Whether calling it takes values: a door's or procedure's parameters, a built-in's always.
fn takes_values(analysis: &Analysis, doorset: &Doorset, name: &str) -> bool {
    if let Some(door) = doorset.description.doors.iter().find(|door| door.name == name) {
        return !door.parameters.is_empty();
    }
    let Some(definition) = analysis.definitions.iter().find(|definition| definition.name == name) else { return true };
    match definition.kind {
        Kind::BuiltIn => true,
        _ => definition.first_line.as_deref().is_some_and(|first| first.contains('(')),
    }
}

fn first_line(definition: &crate::analysis::Definition) -> String {
    definition.first_line.clone().unwrap_or_else(|| definition.kind.word().to_owned())
}

/// Values written out that fit the wanted type: `true` and `false`, a `one_of`'s cases, `Maybe`'s, a record built.
/// Every record and `one_of` follows, to be built or have a case picked.
fn written_values(analysis: &Analysis, wanted: Option<&str>, suggestions: &mut Vec<Suggestion>) {
    let wanted_base = wanted.map(|wanted| wanted.split(['<', '[']).next().unwrap_or(wanted));
    // True or false written out, or `not` before one, only where one can stand: a run refuses one where a number goes.
    let truth = Some("Bool");
    if wanted.is_none() || wanted == truth {
        for (word, detail) in [
            ("true", "true or false (`Bool`)"),
            ("false", "true or false (`Bool`)"),
            ("not", "turns true into false, and false into true"),
        ] {
            let mut suggestion = Suggestion::new(word, lsp::KEYWORD, detail);
            suggestion.fits = wanted == truth;
            suggestions.push(suggestion);
        }
    }
    if wanted_base == Some("Maybe") {
        let mut none = Suggestion::new("Maybe.none", lsp::ENUM_MEMBER, "nothing there (D38)");
        none.fits = true;
        let mut some = Suggestion::new("Maybe.some", lsp::ENUM_MEMBER, "a value there (D38)");
        some.insert = Some("Maybe.some{value: $0}".to_owned());
        some.fits = true;
        suggestions.extend([none, some]);
    }
    for definition in &analysis.definitions {
        let fits = wanted_base == Some(definition.name.as_str());
        match definition.kind {
            Kind::Record => {
                let mut suggestion = Suggestion::new(&definition.name, lsp::STRUCT, first_line(definition));
                suggestion.documentation.clone_from(&definition.note);
                suggestion.insert = Some(format!("{}{{$0}}", definition.name));
                suggestion.fits = fits;
                suggestions.push(suggestion);
            }
            Kind::OneOf => {
                let mut suggestion = Suggestion::new(&definition.name, lsp::ENUM, first_line(definition));
                suggestion.documentation.clone_from(&definition.note);
                suggestions.push(suggestion);
                if fits {
                    for case in analysis.definitions.iter().filter(|case| {
                        case.kind == Kind::Case && case.owner.as_deref() == Some(definition.name.as_str())
                    }) {
                        let label = format!("{}.{}", definition.name, case.name);
                        let mut suggestion = Suggestion::new(&label, lsp::ENUM_MEMBER, first_line(case));
                        if case.first_line.as_deref().is_some_and(|first| first.contains('{')) {
                            suggestion.insert = Some(format!("{label}{{$0}}"));
                        }
                        suggestion.fits = true;
                        suggestions.push(suggestion);
                    }
                }
            }
            _ => {}
        }
    }
}

fn member_suggestion(member: &Member, analysis: &Analysis) -> Suggestion {
    let (kind, insert) = match member.kind {
        MemberKind::Field => (lsp::FIELD, None),
        MemberKind::Fact => (lsp::PROPERTY, None),
        MemberKind::Method { takes_values } => (lsp::METHOD, Some(piped_insert(&member.name, takes_values))),
    };
    let mut suggestion = Suggestion::new(&member.name, kind, &member.detail);
    suggestion.insert = insert;
    suggestion.documentation = analysis
        .definitions
        .iter()
        .find(|definition| definition.name == member.name && matches!(definition.kind, Kind::Field | Kind::Method))
        .and_then(|definition| definition.note.clone());
    suggestion
}

fn type_detail(name: &str) -> String {
    // trace: D262. Each of Lohk's own types, by what it holds.
    match name {
        "Int" => "a whole number".to_owned(),
        "BinRat" => "a number written with a point".to_owned(),
        "Bool" => "true or false".to_owned(),
        "Text" => "text in quotes".to_owned(),
        "Decimal" => "an exact number, as for money".to_owned(),
        "List" => "a list, with what its items are in `< >`".to_owned(),
        "Array" => "exactly so many items, as `Array<Int>[len: 9]`".to_owned(),
        "Dict" => "pairs, as `Dict<key: Text, value: Int>`".to_owned(),
        "Maybe" => "a value that may be missing, with what it holds in `< >`".to_owned(),
        other => format!("the type `{other}`"),
    }
}
