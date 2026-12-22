//! A host's description of its doors, a `.d.wax` file (D189 to D192): written by the host from its doors and types
//! each time it builds, and read by the language server, so an editor knows a game's doors with the game closed.
//!
//! ```
//! # fn main() -> Result<(), wax::Message> {
//! let mut doors = wax::Doors::new();
//! doors.add("show_msg", |text: String| println!("{text}"))?.note("Shows a line of text.")?;
//! let written = doors.description(&["*.wax"]);
//! let read = wax::Description::read(&written)?;
//! assert_eq!(read.doors, doors.signatures());
//! # Ok(())
//! # }
//! ```
//!
//! The file reads as Wax (D190, D210): each door is a procedure's description, its first line with its `labels` line
//! when its values have labels and a `pauses` line when it can pause (D213), closed by `end` with nothing between,
//! as a procedure with an empty body. A door with narrowings is a family whose members are written the same way, and
//! the host's records, `one_of`s and unit groups are written as a script writes its own. Its first line lists the
//! scripts it's for (D192).

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use super::doors::Doors;
use crate::message::{Message, Place};
use crate::signature::{DoorParameter, DoorSignature, HostType, HostUnitGroup};
use crate::syntax::parser::parse_description;
use crate::syntax::tree::{Item, TypeExpression};

/// One level of indentation, as a script writes it (D63).
const LEVEL: &str = "    ";

/// A description read back from a `.d.wax` file: what the language server checks a script against, as the host
/// itself would (D189, D199).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Description {
    /// The paths of the scripts it describes the doors of, counted from the file's own folder, with `*` standing
    /// for any name (D192).
    pub scripts: Vec<String>,
    pub doors: Vec<DoorSignature>,
    /// The host's records and `one_of`s.
    pub types: Vec<HostType>,
    pub unit_groups: Vec<HostUnitGroup>,
    /// Where each door, record, `one_of` and unit group is written, by name: its line, counting from 1 (D201).
    pub lines: Vec<(String, u32)>,
}

impl Doors {
    /// The description of every door, type and unit group these doors open, as a `.d.wax` file holds it, for the
    /// scripts `scripts` names (D189 to D192): paths counted from the file's folder, `*` standing for any name, as
    /// `{"enemies/*.wax"}`. It's what [`Description::read`] reads back.
    #[must_use]
    pub fn description(&self, scripts: &[&str]) -> String {
        let mut out = String::from(
            "// Written by the host from its doors each time it builds (D189), so changes made here by hand are lost.\n",
        );
        let quoted: Vec<String> = scripts.iter().map(|script| format!("\"{}\"", escape_text(script))).collect();
        let _ = writeln!(out, "scripts {{{}}}", quoted.join(", "));
        let notes: HashMap<&str, &str> =
            self.type_notes().iter().map(|(name, note)| (name.as_str(), note.as_str())).collect();
        let mut types = self.types();
        types.sort_by(|left, right| type_label(left).cmp(type_label(right)));
        for host_type in &types {
            out.push('\n');
            write_type(&mut out, host_type, notes.get(type_label(host_type)).copied());
        }
        for group in self.unit_groups() {
            let _ = write!(out, "\ngroup.unit {}\n", group.name);
            for (unit, size) in &group.members {
                if size == "base" {
                    let _ = writeln!(out, "{LEVEL}_::{unit} base");
                } else {
                    let _ = writeln!(out, "{LEVEL}_::{unit} = {size}");
                }
            }
            out.push_str("end\n");
        }
        // trace: D43. A door with narrowings is written as a family: its word's doors, together.
        let doors: Vec<_> = self.described_doors().collect();
        let mut written_words: Vec<&str> = Vec::new();
        for (signature, _, _) in &doors {
            let word = signature.name.split('.').next().unwrap_or(&signature.name);
            if written_words.contains(&word) {
                continue;
            }
            written_words.push(word);
            let members: Vec<_> =
                doors.iter().filter(|(door, _, _)| door.name.split('.').next().unwrap_or(&door.name) == word).collect();
            out.push('\n');
            if members.len() == 1 && !signature.name.contains('.') {
                let (door, note, names) = members[0];
                write_door(&mut out, "proc ", "", door, *note, names);
            } else {
                let _ = writeln!(out, "fam.proc {word}");
                for (door, note, names) in members {
                    write_door(&mut out, "", LEVEL, door, *note, names);
                }
                out.push_str("end\n");
            }
        }
        out
    }

    /// Writes [`Doors::description`] to the file at `path`, which ends in `.d.wax` (D191).
    ///
    /// # Errors
    ///
    /// When the path doesn't end in `.d.wax`, or the file can't be written.
    pub fn write_description(&self, path: impl AsRef<Path>, scripts: &[&str]) -> std::io::Result<()> {
        let path = path.as_ref();
        if !path.to_string_lossy().ends_with(".d.wax") {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "a description of doors is written to a file ending in `.d.wax`, as `game.d.wax` (D191)",
            ));
        }
        std::fs::write(path, self.description(scripts))
    }
}

/// A record's or `one_of`'s name, for sorting and notes.
fn type_label(host_type: &HostType) -> &str {
    match host_type {
        HostType::Record { name, .. } | HostType::OneOf { name, .. } | HostType::Named(name) => name,
        _ => "",
    }
}

/// Text as a script writes it in quotes (D63, D92).
fn escape_text(text: &str) -> String {
    let mut out = String::new();
    for character in text.chars() {
        if matches!(character, '"' | '\\' | '{') {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// A note's `///` lines, at `indent` (D91, D195).
fn write_note(out: &mut String, indent: &str, note: Option<&str>) {
    for line in note.into_iter().flat_map(str::lines) {
        let _ = writeln!(out, "{indent}/// {line}");
    }
}

/// A type as a script writes it: the plainest value of its kind in backticks, or its names alone (D245, D247).
#[must_use]
pub fn type_text(host_type: &HostType) -> String {
    let inside = inside_text(host_type);
    if holds_a_value(host_type) { format!("`{inside}`") } else { inside }
}

/// Whether a type has a plainest value anywhere in it, so it goes in backticks (D247).
fn holds_a_value(host_type: &HostType) -> bool {
    match host_type {
        HostType::Int | HostType::Float | HostType::Bool | HostType::Text | HostType::Decimal => true,
        HostType::Measured { base, .. } => holds_a_value(base),
        HostType::List(inner) | HostType::Maybe(inner) => holds_a_value(inner),
        HostType::Dict(key, value) => holds_a_value(key) || holds_a_value(value),
        HostType::Nothing
        | HostType::HugeInt
        | HostType::HugeDecimal
        | HostType::Record { .. }
        | HostType::OneOf { .. }
        | HostType::Named(_) => false,
    }
}

/// The type without its backticks. How a `HugeInt` or a `HugeDecimal` is written isn't decided (D243, D245), so each is
/// its name, which reading the description back stops at.
fn inside_text(host_type: &HostType) -> String {
    match host_type {
        HostType::Nothing => "nothing".to_owned(),
        HostType::Int => "0".to_owned(),
        HostType::Float => "0.0".to_owned(),
        HostType::Bool => "false".to_owned(),
        HostType::Text => "\"\"".to_owned(),
        HostType::HugeInt => "HugeInt".to_owned(),
        HostType::Decimal => "exactly 0.0".to_owned(),
        HostType::HugeDecimal => "HugeDecimal".to_owned(),
        HostType::List(item) => format!("{{{}}}", inside_text(item)),
        HostType::Dict(key, value) => format!("{{{}: {}}}", inside_text(key), inside_text(value)),
        HostType::Maybe(inner) => format!("Maybe<{}>", inside_text(inner)),
        HostType::Record { name, .. } | HostType::OneOf { name, .. } | HostType::Named(name) => name.clone(),
        HostType::Measured { base, unit } => format!("{} {unit}", inside_text(base)),
    }
}

fn fields_text(fields: &[(String, HostType)]) -> String {
    fields.iter().map(|(name, field)| format!("{name} {}", type_text(field))).collect::<Vec<_>>().join(", ")
}

fn write_type(out: &mut String, host_type: &HostType, note: Option<&str>) {
    write_note(out, "", note);
    match host_type {
        HostType::Record { name, fields } => {
            let _ = writeln!(out, "record {name}");
            for (field, field_type) in fields {
                let _ = writeln!(out, "{LEVEL}{field} {}", type_text(field_type));
            }
            out.push_str("end\n");
        }
        HostType::OneOf { name, cases } => {
            let _ = writeln!(out, "one_of {name}");
            for (case, fields) in cases {
                if fields.is_empty() {
                    let _ = writeln!(out, "{LEVEL}{case}");
                } else {
                    let _ = writeln!(out, "{LEVEL}{case}{{{}}}", fields_text(fields));
                }
            }
            out.push_str("end\n");
        }
        _ => {}
    }
}

/// The names a door's values have in its first line: the host's, or each one's label, or `value`, `value_2` and so
/// on (D190).
fn value_names(signature: &DoorSignature, names: &[String]) -> Vec<String> {
    if names.len() == signature.parameters.len() {
        return names.to_vec();
    }
    let mut chosen: Vec<String> = Vec::new();
    for parameter in &signature.parameters {
        let wanted = parameter.label.clone().unwrap_or_else(|| "value".to_owned());
        let mut name = wanted.clone();
        let mut count = 2;
        while chosen.contains(&name)
            || signature
                .parameters
                .iter()
                .any(|other| other.label.as_deref() == Some(&name) && other.label != parameter.label)
        {
            name = format!("{wanted}_{count}");
            count += 1;
        }
        chosen.push(name);
    }
    chosen
}

/// A door's first line, as `` proc move(who Character, by `0.0 px`) ! {blocked} ``, with its `labels` line
/// and `pauses` under it (D190, D41, D52).
fn write_door(
    out: &mut String,
    keyword: &str,
    indent: &str,
    door: &DoorSignature,
    note: Option<&str>,
    names: &[String],
) {
    write_note(out, indent, note);
    let names = value_names(door, names);
    let _ = write!(out, "{indent}{keyword}{}", door.name);
    if !door.parameters.is_empty() {
        let parameters: Vec<String> = names
            .iter()
            .zip(&door.parameters)
            .map(|(name, parameter)| format!("{name} {}", type_text(&parameter.host_type)))
            .collect();
        let _ = write!(out, "({})", parameters.join(", "));
    }
    if door.result != HostType::Nothing {
        let _ = write!(out, " {}", type_text(&door.result));
    }
    if !door.failures.is_empty() {
        let _ = write!(out, " ! {{{}}}", door.failures.join(", "));
    }
    out.push('\n');
    let labels: Vec<String> = names
        .iter()
        .zip(&door.parameters)
        .filter_map(|(name, parameter)| parameter.label.as_ref().map(|label| format!("{name} as {label}")))
        .collect();
    if !labels.is_empty() {
        let _ = writeln!(out, "{indent}{LEVEL}labels {{{}}}", labels.join(", "));
    }
    if door.can_pause {
        let _ = writeln!(out, "{indent}{LEVEL}pauses");
    }
    // trace: D213. Every door closes with `end`, as a procedure with an empty body.
    let _ = writeln!(out, "{indent}end");
}

/// A record or `one_of` the description declares, by name, with its fields or cases as written.
enum Declared<'tree, 'a> {
    Record(&'tree [crate::syntax::tree::FieldDeclaration<'a>]),
    OneOf(&'tree [crate::syntax::tree::CaseDeclaration<'a>]),
}

/// Turns the types a description writes into the types its doors take and give.
struct Reader<'tree, 'a> {
    source: &'a str,
    declared: HashMap<&'a str, Declared<'tree, 'a>>,
    /// The records and `one_of`s being worked out, to write one met again inside itself by its name (D72).
    open: Vec<&'a str>,
}

impl<'a> Reader<'_, 'a> {
    /// The text a type's unit is written with, as `px per secs`.
    fn written(&self, place: Place) -> String {
        let line = self.source.split('\n').nth(place.line.saturating_sub(1) as usize).unwrap_or("");
        line.chars().skip(place.column.saturating_sub(1) as usize).take(place.width as usize).collect()
    }

    fn host_type(&mut self, written: &TypeExpression<'a>) -> Result<HostType, Message> {
        let name = written.name.text;
        let blank = |reader: &mut Self, index: usize| -> Result<HostType, Message> {
            match written.blanks.get(index) {
                Some((_, inner)) => reader.host_type(inner),
                None => Err(Message::refused(written.place, format!("`{name}` is written without what it holds"))),
            }
        };
        let plain = match name {
            "Int" => HostType::Int,
            "Float" => HostType::Float,
            "Bool" => HostType::Bool,
            "Text" => HostType::Text,
            "Decimal" => HostType::Decimal,
            "List" => HostType::List(Box::new(blank(self, 0)?)),
            "Maybe" => HostType::Maybe(Box::new(blank(self, 0)?)),
            "Dict" => HostType::Dict(Box::new(blank(self, 0)?), Box::new(blank(self, 1)?)),
            _ => return self.declared_type(written),
        };
        match written.settings.as_slice() {
            [] => Ok(plain),
            [(path, value)] if matches!(path.as_slice(), [word] if word.text == "unit") => {
                Ok(HostType::Measured { base: Box::new(plain), unit: self.written(value.place) })
            }
            _ => Err(Message::refused(written.place, "a door's type has no limits")
                .with_why("a host's door takes Wax's own types, and a number may have a unit, with no limits (D111).")),
        }
    }

    fn declared_type(&mut self, written: &TypeExpression<'a>) -> Result<HostType, Message> {
        let name = written.name.text;
        if self.open.contains(&name) {
            return Ok(HostType::Named(name.to_owned()));
        }
        let Some(declared) = self.declared.get(name) else {
            return Err(Message::refused(written.place, format!("this description doesn't declare `{name}`"))
                .with_why("a description declares every record and `one_of` its doors take or give."));
        };
        let fields: Vec<(&'a str, TypeExpression<'a>)>;
        let mut cases: Vec<(&'a str, Vec<(&'a str, TypeExpression<'a>)>)> = Vec::new();
        let is_record = match declared {
            Declared::Record(declared_fields) => {
                fields = declared_fields.iter().map(|field| (field.name.text, field.written_type.clone())).collect();
                true
            }
            Declared::OneOf(declared_cases) => {
                fields = Vec::new();
                cases = declared_cases
                    .iter()
                    .map(|case| {
                        let fields =
                            case.fields.iter().map(|field| (field.name.text, field.written_type.clone())).collect();
                        (case.name.text, fields)
                    })
                    .collect();
                false
            }
        };
        self.open.push(name);
        let result = if is_record {
            let mut host_fields = Vec::new();
            for (field, field_type) in &fields {
                host_fields.push(((*field).to_owned(), self.host_type(field_type)?));
            }
            HostType::Record { name: name.to_owned(), fields: host_fields }
        } else {
            let mut host_cases = Vec::new();
            for (case, case_fields) in &cases {
                let mut host_fields = Vec::new();
                for (field, field_type) in case_fields {
                    host_fields.push(((*field).to_owned(), self.host_type(field_type)?));
                }
                host_cases.push(((*case).to_owned(), host_fields));
            }
            HostType::OneOf { name: name.to_owned(), cases: host_cases }
        };
        self.open.pop();
        Ok(result)
    }
}

impl Description {
    /// Reads a `.d.wax` file's text (D189 to D192).
    ///
    /// # Errors
    ///
    /// The first thing in it that can't be read, or that has no place in a description, as a message.
    pub fn read(source: &str) -> Result<Description, Message> {
        let tree = parse_description(source)?;
        let mut description = Description {
            scripts: tree.scripts.iter().map(|(script, _)| script.clone()).collect(),
            ..Description::default()
        };
        let mut declared = HashMap::new();
        for item in &tree.items {
            match item {
                Item::Record(record) => {
                    declared.insert(record.name.text, Declared::Record(&record.fields));
                    description.lines.push((record.name.text.to_owned(), record.name.place.line));
                }
                Item::OneOf(one_of) => {
                    declared.insert(one_of.name.text, Declared::OneOf(&one_of.cases));
                    description.lines.push((one_of.name.text.to_owned(), one_of.name.place.line));
                }
                Item::UnitGroup(group) => {
                    let members = group
                        .members
                        .iter()
                        .map(|member| {
                            let size = match &member.size {
                                None => "base".to_owned(),
                                Some((amount, unit)) => {
                                    let amount_text = Reader { source, declared: HashMap::new(), open: Vec::new() }
                                        .written(amount.place);
                                    format!("{amount_text} {}", unit.name.text)
                                }
                            };
                            (member.name.text.to_owned(), size)
                        })
                        .collect();
                    description.unit_groups.push(HostUnitGroup { name: group.name.text.to_owned(), members });
                    description.lines.push((group.name.text.to_owned(), group.name.place.line));
                }
                _ => {}
            }
        }
        let mut reader = Reader { source, declared, open: Vec::new() };
        for item in &tree.items {
            if let Item::Record(crate::syntax::tree::RecordDeclaration { name, .. })
            | Item::OneOf(crate::syntax::tree::OneOfDeclaration { name, .. }) = item
            {
                let written =
                    TypeExpression { name: name.clone(), blanks: Vec::new(), settings: Vec::new(), place: name.place };
                description.types.push(reader.host_type(&written)?);
            }
        }
        for door in &tree.doors {
            let procedure = &door.procedure;
            let name = procedure.path.iter().map(|word| word.text).collect::<Vec<_>>().join(".");
            let mut parameters = Vec::new();
            for parameter in &procedure.parameters {
                let Some(written) = &parameter.written_type else { continue };
                let label = procedure
                    .labels
                    .iter()
                    .find(|label| label.parameter.text == parameter.name.text)
                    .map(|label| label.label.text.to_owned());
                parameters.push(DoorParameter { label, host_type: reader.host_type(written)? });
            }
            let result = match &procedure.result {
                Some(written) => reader.host_type(written)?,
                None => HostType::Nothing,
            };
            let failures =
                procedure.failures.iter().flatten().map(|failure| failure.text.to_owned()).collect::<Vec<_>>();
            description.lines.push((name.clone(), procedure.place.line));
            description.doors.push(DoorSignature { name, parameters, result, failures, can_pause: door.pauses });
        }
        Ok(description)
    }

    /// Whether this description is for the script at `path`, counted from the description's own folder with `/`
    /// between folders, as `enemies/goblin.wax`: one of its `scripts` paths matches it, `*` standing for any name
    /// (D192).
    #[must_use]
    pub fn covers(&self, path: &str) -> bool {
        self.scripts.iter().any(|pattern| matches_pattern(pattern.as_bytes(), path.as_bytes()))
    }
}

/// Whether `path` matches `pattern`, where `*` stands for any run of characters inside one name, never a `/`.
fn matches_pattern(pattern: &[u8], path: &[u8]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((b'*', rest)) => {
            let mut taken = 0;
            loop {
                if matches_pattern(rest, path.get(taken..).unwrap_or(&[])) {
                    return true;
                }
                match path.get(taken) {
                    Some(b'/') | None => return false,
                    Some(_) => taken += 1,
                }
            }
        }
        Some((first, rest)) => {
            path.split_first().is_some_and(|(next, after)| next == first && matches_pattern(rest, after))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::matches_pattern;

    // trace: D192
    #[test]
    fn d192_a_star_stands_for_any_name_in_one_folder() {
        assert!(matches_pattern(b"*.wax", b"goblin.wax"));
        assert!(matches_pattern(b"enemies/*.wax", b"enemies/goblin.wax"));
        assert!(!matches_pattern(b"*.wax", b"enemies/goblin.wax"));
        assert!(!matches_pattern(b"enemies/*.wax", b"bosses/dragon.wax"));
        assert!(matches_pattern(b"*/*.wax", b"bosses/dragon.wax"));
        assert!(matches_pattern(b"boss.wax", b"boss.wax"));
    }
}
