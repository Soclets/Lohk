//! A script in several files, as an editor has it (D276, D277, D281): what's on a `uses` line, read even while it's half
//! typed, and a script's other files, each as the editor holds it or as it's saved.

use lohk::FileProblem;

use crate::text::{self, Piece};

/// One of a script's other files.
#[derive(Clone, Debug)]
pub struct OtherFile {
    pub uri: String,
    /// The folders it's in and its own name, counted from the top folder.
    pub path: Vec<String>,
    pub text: String,
}

/// What a file on a `uses` line is: where it is, and its text; or why there's none.
pub type Found = Result<(String, String), FileProblem>;

/// Where a script is among others.
pub struct Around<'a> {
    /// The folders it's in and its own name, counted from the top folder (D281).
    pub path: Vec<String>,
    /// Finds a file by its path from the top folder.
    pub find: &'a dyn Fn(&[&str]) -> Found,
    /// Whether another script takes something out of this one, asked only when that matters: finding out reads them all.
    pub is_used: &'a dyn Fn() -> bool,
}

/// What stands on a `uses` line at a place in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InUses {
    /// The names whose `{ }` it's in, outermost first: folders, then a file.
    pub path: Vec<String>,
    /// What's already written in the same `{ }`.
    pub written: Vec<String>,
    /// Whether an `as` comes right before it, where a new name goes.
    pub after_as: bool,
}

/// Reads a script's `uses` line as far as it goes: each file on it by its path, and what's at `cursor`, a line and character
/// counting from 0, when that's inside it.
fn read_uses(script: &str, cursor: Option<(u32, u32)>) -> (Vec<Vec<String>>, Option<InUses>) {
    let mut files = Vec::new();
    // Each open `{`: the name before it, whether anything in it opened another, and what's written in it.
    let mut open: Vec<(String, bool, Vec<String>)> = Vec::new();
    let mut started = false;
    let mut last = String::new();
    let mut after_as = false;
    let mut at = None;
    for (number, line) in (0u32..).zip(text::lines(script)) {
        for span in text::scan(line) {
            if matches!(span.piece, Piece::Comment | Piece::Note) {
                continue;
            }
            let piece = text::piece_text(line, span);
            // The word being typed at the cursor isn't written yet.
            let reached = cursor.is_some_and(|(at_line, at)| {
                let from = if span.piece == Piece::Word { span.start + span.length } else { span.start };
                number > at_line || (number == at_line && from >= at)
            });
            if started && reached && at.is_none() && !open.is_empty() {
                at = Some(InUses {
                    path: open.iter().skip(1).map(|(name, ..)| name.clone()).collect(),
                    written: open.last().map(|(_, _, written)| written.clone()).unwrap_or_default(),
                    after_as,
                });
            }
            if !started {
                if last == "uses" && piece == "{" {
                    started = true;
                    open.push((String::new(), true, Vec::new()));
                } else if !last.is_empty() || piece != "uses" {
                    // Something else is first, so there's no `uses` line (D276).
                    return (files, None);
                }
                last = piece;
                continue;
            }
            match (span.piece, piece.as_str()) {
                (Piece::Word, "as") => after_as = true,
                (Piece::Word, _) => {
                    if !after_as && let Some((_, _, written)) = open.last_mut() {
                        written.push(piece.clone());
                    }
                    after_as = false;
                }
                (_, "{") => {
                    if let Some((_, holds_files, _)) = open.last_mut() {
                        *holds_files = true;
                    }
                    open.push((last.clone(), false, Vec::new()));
                }
                (_, "}") => {
                    let path: Vec<String> = open.iter().skip(1).map(|(name, ..)| name.clone()).collect();
                    if open.pop().is_some_and(|(_, holds_files, _)| !holds_files) && !path.is_empty() {
                        files.push(path);
                    }
                    if open.is_empty() {
                        return (files, at);
                    }
                }
                _ => after_as = false,
            }
            last = piece;
        }
    }
    // The line isn't closed yet: what it has so far, and a cursor after everything in it.
    let path: Vec<String> = open.iter().skip(1).map(|(name, ..)| name.clone()).collect();
    if started && at.is_none() && cursor.is_some() {
        let written = open.last().map(|(_, _, written)| written.clone()).unwrap_or_default();
        at = Some(InUses { path: path.clone(), written, after_as });
    }
    if open.last().is_some_and(|(_, holds_files, _)| !holds_files) && !path.is_empty() {
        files.push(path);
    }
    (files, at)
}

/// Each file on a script's `uses` line, by its path from the top folder.
#[must_use]
pub fn used_files(script: &str) -> Vec<Vec<String>> {
    read_uses(script, None).0
}

/// What the cursor is in on the `uses` line, or nothing when it isn't inside its `{ }`.
#[must_use]
pub fn in_uses(script: &str, line: u32, character: u32) -> Option<InUses> {
    read_uses(script, Some((line, character))).1
}

#[cfg(test)]
mod tests {
    use super::{InUses, in_uses, used_files};

    fn path(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    // trace: D276, D281
    #[test]
    fn d281_a_uses_line_is_read_even_half_typed() {
        let script = "// a game\nuses {\n    mobs{\n        goblin{Goblin, hurt as hit},\n        orc{shout}\n    },\n    items{max}\n}\n\nx = {1}\n";
        assert_eq!(used_files(script), [path(&["mobs", "goblin"]), path(&["mobs", "orc"]), path(&["items"])]);
        assert_eq!(used_files("uses {mobs{goblin{a}, orc{"), [path(&["mobs", "goblin"]), path(&["mobs", "orc"])]);
        assert!(used_files("x = 1\nuses {a{b}}\n").is_empty());
        let at = in_uses(script, 3, 24);
        assert_eq!(at, Some(InUses { path: path(&["mobs", "goblin"]), written: path(&["Goblin"]), after_as: false }));
        assert!(in_uses(script, 3, 34).is_some_and(|at| at.after_as));
        assert_eq!(in_uses(script, 9, 5), None);
        assert_eq!(in_uses("uses {", 0, 6), Some(InUses { path: path(&[]), written: path(&[]), after_as: false }));
        assert_eq!(
            in_uses("uses {mobs{}}\n", 0, 11),
            Some(InUses { path: path(&["mobs"]), written: path(&[]), after_as: false })
        );
    }
}
