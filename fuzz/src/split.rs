//! Scripts in several files (D276 to D278, D280): a script split into files that take things out of each other must do exactly
//! what it did in one. The files travel through the fuzzer as one text, each after a line naming it, so changing, shrinking
//! and saving one works as for any script.

use std::collections::{BTreeSet, HashMap};

use crate::generate::Random;

/// What starts the line that names each file after the first.
const FILE: &str = "//// file ";

/// A text's files: the first one, and the rest by their paths.
#[must_use]
pub fn files_in(text: &str) -> (String, HashMap<String, String>) {
    let mut first = String::new();
    let mut rest: HashMap<String, String> = HashMap::new();
    let mut into: Option<String> = None;
    for line in text.split_inclusive('\n') {
        if let Some(name) = line.strip_prefix(FILE) {
            into = Some(name.trim().to_owned());
            continue;
        }
        match &into {
            None => first.push_str(line),
            Some(name) => rest.entry(name.clone()).or_default().push_str(line),
        }
    }
    (first, rest)
}

/// One thing at a script's top level: a declaration or a statement.
struct Chunk {
    text: String,
    declares: bool,
    /// The name it makes, when it makes one others can take out, and whether it's `mut`.
    name: Option<(String, bool)>,
    /// Every name that using it needs it for: its own, and a unit group's units.
    gives: Vec<String>,
    words: BTreeSet<String>,
}

fn words_of(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn chunk(text: String) -> Chunk {
    let line = text.lines().find(|line| !line.starts_with("//")).unwrap_or("").to_owned();
    let first_word = |rest: &str| -> String {
        rest.chars().take_while(|character| character.is_ascii_alphanumeric() || *character == '_').collect()
    };
    let starts = [
        "kinds.proc ",
        "proc ",
        "record ",
        "one_of ",
        "requirement ",
        "group.unit ",
        "group.prefix ",
        "group.handler ",
    ];
    let declared = starts.iter().find_map(|start| line.strip_prefix(start)).map(first_word);
    let mut gives: Vec<String> = declared.iter().cloned().collect();
    if line.starts_with("group.") {
        gives.extend(text.lines().filter_map(|line| line.trim_start().strip_prefix("_::")).map(first_word));
    }
    let name = declared.clone().map(|name| (name, false)).or_else(|| {
        if let Some(rest) = line.strip_prefix("mut ") {
            return Some((first_word(rest), true));
        }
        let name = first_word(&line);
        let after = line.get(name.len()..).unwrap_or("");
        (!name.is_empty() && (after.starts_with(" = ") || after.starts_with('['))).then_some((name, false))
    });
    if declared.is_none() {
        gives.extend(name.iter().map(|(name, _)| name.clone()));
        gives.extend(line.strip_prefix("unused ").map(first_word));
    }
    Chunk { words: words_of(&text), declares: declared.is_some(), name, gives, text }
}

fn chunks_of(script: &str) -> Vec<Chunk> {
    let mut texts: Vec<String> = Vec::new();
    for line in script.lines() {
        let carries_on = line.is_empty()
            || line.starts_with([' ', '}', ')', ']'])
            || matches!(line.split([' ', '.']).next(), Some("end" | "elif" | "else" | "case" | "otherwise"));
        match texts.last_mut() {
            // A note goes with what it's above (D91).
            Some(last) if carries_on || last.lines().last().is_some_and(|above| above.starts_with("//")) => {
                last.push_str(line);
                last.push('\n');
            }
            _ => texts.push(format!("{line}\n")),
        }
    }
    texts.into_iter().map(chunk).collect()
}

/// Some of `from`, with everything those need, that can be a file of their own the rest takes things out of.
fn apart(chunks: &[Chunk], from: &BTreeSet<usize>, random: &mut Random) -> Option<BTreeSet<usize>> {
    let mut chosen: BTreeSet<usize> = from
        .iter()
        .copied()
        .filter(|&index| chunks.get(index).is_some_and(|chunk| chunk.declares) && random.chance(1, 3))
        .collect();
    let statements: Vec<usize> =
        from.iter().copied().filter(|&index| chunks.get(index).is_some_and(|chunk| !chunk.declares)).collect();
    chosen.extend(statements.iter().take(random.below(4)));
    let handlers: Vec<usize> = from
        .iter()
        .copied()
        .filter(|&index| chunks.get(index).is_some_and(|chunk| chunk.text.starts_with("group.handler ")))
        .collect();
    loop {
        let before = chosen.len();
        let mut needed = Vec::new();
        for &index in &chosen {
            let Some(chunk) = chunks.get(index) else { continue };
            for &other in from {
                let gives =
                    chunks.get(other).is_some_and(|other| other.gives.iter().any(|name| chunk.words.contains(name)));
                if gives {
                    needed.push(other);
                }
            }
            // `_::` leaves a group's name out (D179), so any of them may be meant.
            if chunk.text.contains("_::") && !chunk.text.starts_with("group.") {
                needed.extend(&handlers);
            }
        }
        // A file runs all at once, so what runs in it is what ran first.
        let last = chosen.iter().chain(&needed).copied().filter(|index| statements.contains(index)).max();
        needed.extend(statements.iter().copied().filter(|&index| last.is_some_and(|last| index <= last)));
        chosen.extend(needed);
        if chosen.len() == before {
            break;
        }
    }
    // Only a file itself changes what it made (D277).
    let changed_outside = chosen.iter().filter_map(|&index| chunks.get(index)?.name.as_ref()).any(|(name, mutable)| {
        *mutable
            && from.iter().any(|other| {
                !chosen.contains(other) && chunks.get(*other).is_some_and(|other| other.words.contains(name))
            })
    });
    // Only what's used runs, and a file is used by taking something out of it.
    (gives(chunks, &chosen) && chosen.len() < from.len() && !changed_outside).then_some(chosen)
}

/// Whether these make something that can be taken out.
fn gives(chunks: &[Chunk], these: &BTreeSet<usize>) -> bool {
    these.iter().any(|&index| matches!(chunks.get(index), Some(Chunk { name: Some((_, false)), .. })))
}

/// A file's text: what it takes out of the ones before it, then its own.
fn written(chunks: &[Chunk], own: &BTreeSet<usize>, before: &[(&str, &BTreeSet<usize>)]) -> String {
    let mut uses = Vec::new();
    for (file, theirs) in before {
        let names: BTreeSet<&str> = theirs
            .iter()
            .filter_map(|&index| chunks.get(index)?.name.as_ref())
            .filter(|(_, mutable)| !mutable)
            .map(|(name, _)| name.as_str())
            .collect();
        if !names.is_empty() {
            let names: Vec<&str> = names.into_iter().collect();
            uses.push(match file.split_once('/') {
                Some((folder, file)) => format!("{folder}{{{file}{{{}}}}}", names.join(", ")),
                None => format!("{file}{{{}}}", names.join(", ")),
            });
        }
    }
    let mut out = if uses.is_empty() { String::new() } else { format!("uses {{{}}}\n\n", uses.join(", ")) };
    for &index in own {
        out.push_str(chunks.get(index).map_or("", |chunk| chunk.text.as_str()));
    }
    format!("{}\n", out.trim_end())
}

/// The same script in two or three files, or nothing when this one doesn't come apart.
#[must_use]
pub fn split(script: &str, random: &mut Random) -> Option<String> {
    let chunks = chunks_of(script);
    let every: BTreeSet<usize> = (0..chunks.len()).collect();
    let first = apart(&chunks, &every, random)?;
    let main: BTreeSet<usize> = every.difference(&first).copied().collect();
    let deeper = apart(&chunks, &first, random).map(|deeper| {
        let middle: BTreeSet<usize> = first.difference(&deeper).copied().collect();
        (deeper, middle)
    });
    if let Some((deeper, middle)) = deeper.filter(|(_, middle)| gives(&chunks, middle)) {
        let from: [(&str, &BTreeSet<usize>); 2] = [("deep/base", &deeper), ("near", &middle)];
        return Some(format!(
            "{}{FILE}near\n{}{FILE}deep/base\n{}",
            written(&chunks, &main, &from),
            written(&chunks, &middle, from.get(..1).unwrap_or(&[])),
            written(&chunks, &deeper, &[]),
        ));
    }
    Some(format!("{}{FILE}near\n{}", written(&chunks, &main, &[("near", &first)]), written(&chunks, &first, &[])))
}
