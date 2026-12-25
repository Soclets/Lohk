//! The editor's ways round a script beyond suggestions and hover: its outline, folding, every use of a name, the
//! whole file's spacing put right (D196), the box that shows a call's parameters as it's typed, and finding a name in
//! every script of the workspace. Each comes from Lohk's own reading and checking of the script (D7, D199).

use crate::analysis::{Analysis, Definition, Doorset, Kind};
use crate::json::{Json, object};
use crate::text;

fn position(line: u32, character: u32) -> Json {
    object([("line", line.into()), ("character", character.into())])
}

/// A range on one line, from a character to a character, counting both in characters and giving them in UTF-16.
fn range_on(lines: &[&str], line: u32, start: u32, end: u32) -> Json {
    let written = lines.get(line as usize).copied().unwrap_or("");
    object([
        ("start", position(line, text::utf16_of(written, start))),
        ("end", position(line, text::utf16_of(written, end))),
    ])
}

/// A range over whole lines, from the first's start to the last's end.
fn lines_range(lines: &[&str], first: u32, last: u32) -> Json {
    let end = lines.get(last as usize).map_or(0, |written| u32::try_from(written.chars().count()).unwrap_or(0));
    object([
        ("start", position(first, 0)),
        ("end", position(last, text::utf16_of(lines.get(last as usize).copied().unwrap_or(""), end))),
    ])
}

/// LSP's symbol kinds for Lohk's kinds of declaration.
fn symbol_kind(kind: Kind) -> u32 {
    match kind {
        Kind::Procedure | Kind::Narrowing | Kind::Door | Kind::BuiltIn => 12,
        Kind::Method => 6,
        Kind::Record => 23,
        Kind::OneOf => 10,
        Kind::Case => 22,
        Kind::Field => 8,
        _ => 13,
    }
}

/// The line a block opened on a definition's line ends on, when the parser read one there.
fn block_end(analysis: &Analysis, line: u32) -> u32 {
    analysis.blocks.iter().find(|(start, _)| *start == line).map_or(line, |(_, end)| *end)
}

fn own_spot(definition: &Definition) -> Option<crate::analysis::Spot> {
    definition.spot.filter(crate::analysis::Spot::is_own)
}

/// trace: D7. The outline: the script's procedures, records and `one_of`s, with each one's fields, methods and cases
/// inside it, and the names its top level makes, each running from its first line to its `end`.
#[must_use]
pub fn outline(analysis: &Analysis) -> Json {
    let lines = text::lines(&analysis.text);
    let symbol = |definition: &Definition, children: Vec<Json>| -> Option<Json> {
        let spot = own_spot(definition)?;
        let end = block_end(analysis, spot.line);
        let mut members = vec![
            ("name".to_owned(), Json::from(definition.name.clone())),
            ("kind".to_owned(), symbol_kind(definition.kind).into()),
            ("range".to_owned(), lines_range(&lines, spot.line, end)),
            ("selectionRange".to_owned(), range_on(&lines, spot.line, spot.start, spot.start + spot.length)),
        ];
        let detail = if definition.kind.is_procedure() {
            definition.first_line.clone().or_else(|| definition.type_text.clone())
        } else {
            definition.type_text.clone().or_else(|| definition.first_line.clone())
        };
        if let Some(detail) = detail {
            members.push(("detail".to_owned(), detail.into()));
        }
        if !children.is_empty() {
            members.push(("children".to_owned(), Json::List(children)));
        }
        Some(Json::Object(members))
    };
    // In the order they're written.
    let mut ordered: Vec<&Definition> =
        analysis.definitions.iter().filter(|definition| own_spot(definition).is_some()).collect();
    ordered.sort_by_key(|definition| definition.spot.map(|spot| (spot.line, spot.start)));
    let mut symbols = Vec::new();
    for definition in ordered.iter().copied() {
        let top = match definition.kind {
            Kind::Procedure | Kind::Narrowing | Kind::Record | Kind::OneOf => definition.owner.is_none(),
            // A name the top level makes, at its outermost depth.
            Kind::Variable | Kind::MutVariable => own_spot(definition).is_some_and(|spot| {
                lines.get(spot.line as usize).is_some_and(|written| text::indentation(written) == 0)
            }),
            _ => false,
        };
        if !top {
            continue;
        }
        let children: Vec<Json> = ordered
            .iter()
            .copied()
            .filter(|member| {
                member.owner.as_deref() == Some(definition.name.as_str())
                    && matches!(member.kind, Kind::Field | Kind::Method | Kind::Case)
            })
            .filter_map(|member| symbol(member, Vec::new()))
            .collect();
        symbols.extend(symbol(definition, children));
    }
    Json::List(symbols)
}

/// trace: D20. Folding: every block, from the line that opens it to the line before its `end`, and every run of
/// comment lines.
#[must_use]
pub fn folding(analysis: &Analysis) -> Json {
    let mut ranges: Vec<Json> = analysis
        .blocks
        .iter()
        .filter(|(start, end)| end.saturating_sub(1) > *start)
        .map(|&(start, end)| object([("startLine", start.into()), ("endLine", (end - 1).into())]))
        .collect();
    let lines = text::lines(&analysis.text);
    let mut run: Option<u32> = None;
    for (number, written) in lines.iter().enumerate().chain(std::iter::once((lines.len(), &""))) {
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        if written.trim_start().starts_with("//") {
            run.get_or_insert(number);
            continue;
        }
        if let Some(start) = run.take()
            && number > start + 1
        {
            ranges.push(object([
                ("startLine", start.into()),
                ("endLine", (number - 1).into()),
                ("kind", "comment".into()),
            ]));
        }
    }
    Json::List(ranges)
}

/// trace: D201. Every use of the name under the cursor, and where it's made, which D71 makes exact.
#[must_use]
pub fn highlights(analysis: &Analysis, line: u32, character: u32) -> Json {
    let lines = text::lines(&analysis.text);
    let Some(found) = analysis.use_at(line, character) else { return Json::Null };
    let index = found.definition;
    let mut marks: Vec<Json> = analysis
        .uses
        .iter()
        .filter(|found| found.definition == index)
        .map(|found| {
            object([
                ("range", range_on(&lines, found.line, found.start, found.start + found.length)),
                ("kind", 2u32.into()),
            ])
        })
        .collect();
    if let Some(spot) = analysis.definitions.get(index).and_then(own_spot) {
        let made = range_on(&lines, spot.line, spot.start, spot.start + spot.length);
        marks.retain(|mark| mark.get("range") != &made);
        marks.push(object([("range", made), ("kind", 3u32.into())]));
    }
    Json::List(marks)
}

/// trace: D196. The whole file's spacing put right: each line Lohk would put right, replaced by the line put right.
#[must_use]
pub fn format(analysis: &Analysis) -> Json {
    let lines = text::lines(&analysis.text);
    Json::List(
        analysis
            .spacing
            .iter()
            .map(|(line, fixed)| {
                let length =
                    lines.get(*line as usize).map_or(0, |written| u32::try_from(written.chars().count()).unwrap_or(0));
                object([("range", range_on(&lines, *line, 0, length)), ("newText", fixed.clone().into())])
            })
            .collect(),
    )
}

/// The parameters in a first line's `( )` (D228), each as its start and end in the line, counting UTF-16 units.
fn parameters_in(first: &str) -> Vec<(u32, u32)> {
    let Some(open) = first.find('(') else { return Vec::new() };
    let mut found = Vec::new();
    let mut depth = 0i32;
    let mut start = open + 1;
    for (at, letter) in first.char_indices().skip_while(|(at, _)| *at <= open) {
        match letter {
            '[' | '<' | '(' | '{' => depth += 1,
            ']' | '>' | '}' | ')' if depth > 0 => depth -= 1,
            ',' | ')' if depth == 0 => {
                let piece = first.get(start..at).unwrap_or("");
                let leading = piece.len() - piece.trim_start().len();
                let utf16 =
                    |byte: usize| u32::try_from(first.get(..byte).unwrap_or("").encode_utf16().count()).unwrap_or(0);
                found.push((utf16(start + leading), utf16(at)));
                start = at + 1;
                if letter == ')' {
                    break;
                }
            }
            _ => {}
        }
    }
    found
}

/// trace: D41, D195. The box that shows a call's parameters as it's typed: the called procedure's or door's first
/// line, with the parameter the cursor is at picked out, its labels and its `///` note.
#[must_use]
pub fn signature(text_now: &str, analysis: &Analysis, doorset: &Doorset, line: u32, character: u32) -> Json {
    let lines = text::lines(text_now);
    let written = lines.get(line as usize).copied().unwrap_or("");
    let column = text::character_of(written, character);
    let description = &doorset.description;
    let Some(place) = lohk::check::cursor::at(
        text_now,
        line,
        column,
        &description.doors,
        &description.types,
        &description.unit_groups,
        analysis.whole.as_ref(),
    ) else {
        return Json::Null;
    };
    let Some((called, parameter)) = place.call else { return Json::Null };
    let Some(definition) = analysis.definitions.iter().find(|definition| {
        definition.kind.is_procedure()
            && (definition.name == called || definition.name.ends_with(&format!(".{called}")))
    }) else {
        return Json::Null;
    };
    let Some(first) = definition.first_line.clone() else { return Json::Null };
    // A method's first parameter is the value before its dot (D164).
    let active = if definition.kind == Kind::Method { parameter + 1 } else { parameter };
    let parameters: Vec<Json> = parameters_in(&first)
        .into_iter()
        .map(|(start, end)| object([("label", Json::List(vec![start.into(), end.into()]))]))
        .collect();
    let labels: Vec<String> = definition.labels.iter().flatten().map(|label| format!("`{label}:`")).collect();
    let mut documentation = definition.note.clone().unwrap_or_default();
    if !labels.is_empty() {
        if !documentation.is_empty() {
            documentation.push_str("\n\n");
        }
        documentation.push_str("A call writes the labels ");
        documentation.push_str(&labels.join(", "));
        documentation.push_str(" (D41).");
    }
    let mut information = vec![
        ("label".to_owned(), Json::from(first)),
        ("parameters".to_owned(), Json::List(parameters)),
        ("activeParameter".to_owned(), active.into()),
    ];
    if !documentation.is_empty() {
        information
            .push(("documentation".to_owned(), object([("kind", "markdown".into()), ("value", documentation.into())])));
    }
    object([
        ("signatures", Json::List(vec![Json::Object(information)])),
        ("activeSignature", 0u32.into()),
        ("activeParameter", active.into()),
    ])
}

/// Whether a name answers a search: every letter of the search, in order, ignoring capitals, as editors match.
fn answers(name: &str, query: &str) -> bool {
    let mut letters = name.chars().flat_map(char::to_lowercase);
    query.chars().flat_map(char::to_lowercase).all(|wanted| letters.any(|letter| letter == wanted))
}

/// trace: D201. A script's declarations and top-level names answering a search, each with where it is.
#[must_use]
pub fn symbols_matching(uri: &str, analysis: &Analysis, query: &str) -> Vec<Json> {
    let lines = text::lines(&analysis.text);
    let mut found = Vec::new();
    for definition in &analysis.definitions {
        let wanted = match definition.kind {
            Kind::Procedure
            | Kind::Narrowing
            | Kind::Record
            | Kind::OneOf
            | Kind::Field
            | Kind::Method
            | Kind::Case => true,
            Kind::Variable | Kind::MutVariable => own_spot(definition).is_some_and(|spot| {
                lines.get(spot.line as usize).is_some_and(|written| text::indentation(written) == 0)
            }),
            _ => false,
        };
        let Some(spot) = own_spot(definition) else { continue };
        if !wanted || !answers(&definition.name, query) {
            continue;
        }
        let mut members = vec![
            ("name".to_owned(), Json::from(definition.name.clone())),
            ("kind".to_owned(), symbol_kind(definition.kind).into()),
            (
                "location".to_owned(),
                object([
                    ("uri", uri.into()),
                    ("range", range_on(&lines, spot.line, spot.start, spot.start + spot.length)),
                ]),
            ),
        ];
        if let Some(owner) = &definition.owner {
            members.push(("containerName".to_owned(), owner.clone().into()));
        }
        found.push(Json::Object(members));
    }
    found
}

/// trace: D276, D278. What another file can take out of a script: each thing its top level makes that isn't `priv`, with its
/// kind, where it's a name, a procedure or a type, and its type or first line.
#[must_use]
pub fn made_by(analysis: &Analysis) -> Vec<(String, Option<Kind>, String)> {
    let lines = text::lines(&analysis.text);
    let mut made = Vec::new();
    for definition in &analysis.definitions {
        let Some(spot) = own_spot(definition) else { continue };
        let written = lines.get(spot.line as usize).copied().unwrap_or("");
        let wanted = match definition.kind {
            Kind::Procedure | Kind::Record | Kind::OneOf => true,
            Kind::Variable | Kind::MutVariable => text::indentation(written) == 0,
            _ => false,
        };
        if wanted && !written.starts_with("priv ") {
            let detail = definition.first_line.clone().or_else(|| definition.type_text.clone()).unwrap_or_default();
            made.push((definition.name.clone(), Some(definition.kind), detail));
        }
    }
    for line in lines {
        for start in ["group.unit ", "group.handler ", "group.prefix ", "requirement "] {
            if let Some(name) = line.strip_prefix(start) {
                made.push((name.trim().to_owned(), None, line.to_owned()));
            }
        }
    }
    made
}

/// Every Lohk script under a folder, a `.d.lohk` description aside, leaving out hidden folders and build output.
#[must_use]
pub fn scripts_under(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut waiting = vec![root.to_path_buf()];
    while let Some(folder) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || matches!(name.as_str(), "target" | "node_modules") {
                continue;
            }
            if path.is_dir() {
                waiting.push(path);
            } else if path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lohk"))
                && !name.to_ascii_lowercase().ends_with(".d.lohk")
            {
                found.push(path);
            }
            if found.len() >= 2000 {
                return found;
            }
        }
    }
    found.sort();
    found
}
