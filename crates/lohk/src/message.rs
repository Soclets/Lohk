//! Messages: what Lohk tells the host about a script that was refused or stopped.
//!
//! Every message goes to the host two ways (D26): as its parts, the fields of [`Message`], and as ready-made text in
//! Unio's layout (Unio D54, D86), from [`Message::text`].

use std::fmt::{self, Write};

/// Where issues with Lohk itself are reported (Building rule 3).
pub const REPORT_ADDRESS: &str = "https://github.com/Soclets/Lohk/issues";

/// The first word of a message: what kind of thing happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    /// The script was rejected at load time (D17, D26).
    Refused,
    /// A check failed while the script was running (D17, D18, D26).
    CheckFailed,
    /// `?? crash` stopped the script on a failure (Unio D152). A draft: the kind's wording isn't decided for Lohk.
    Failed,
    /// The step budget or the memory cap was reached (D14). A draft: this kind isn't decided yet.
    LimitReached,
    /// Something decided but not built yet (Building rule 11).
    NotBuiltYet,
    /// Something no decision covers (Building rule 11).
    NotDesignedYet,
    /// Lohk itself went wrong (Building rule 3).
    Internal,
}

impl MessageKind {
    /// The kind as it's written at the start of a message.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            MessageKind::Refused => "refused",
            MessageKind::CheckFailed => "check failed",
            MessageKind::Failed => "failed",
            MessageKind::LimitReached => "limit reached",
            MessageKind::NotBuiltYet => "NotBuiltYet",
            MessageKind::NotDesignedYet => "NotDesignedYet",
            MessageKind::Internal => "internal error",
        }
    }
}

/// A place in a script: a line, a column, and how many characters wide the part in question is.
/// Lines and columns count from 1, and columns count characters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub line: u32,
    pub column: u32,
    pub width: u32,
}

impl Place {
    #[must_use]
    pub fn new(line: u32, column: u32, width: u32) -> Self {
        Place { line, column, width }
    }

    /// The place from the start of `self` to the end of `other`, when both are on one line; otherwise `self`.
    #[must_use]
    pub fn to(self, other: Place) -> Place {
        if self.line == other.line && other.column >= self.column {
            Place {
                line: self.line,
                column: self.column,
                width: other.column.saturating_add(other.width).saturating_sub(self.column),
            }
        } else {
            self
        }
    }
}

/// trace: D277. One file's part of a script in several: its name, the lines of the whole script's text before it, and where
/// its own text is in that.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilePart {
    /// The file's name, as the host gave it for the one it loads, and beside that one for the rest.
    pub name: String,
    /// The folders it's in and its own name, counted from the top folder, as a `uses` line writes them (D281).
    pub path: Vec<String>,
    pub lines_before: u32,
    pub start: usize,
    pub end: usize,
}

impl FilePart {
    /// The file's own text, out of the whole script's.
    #[must_use]
    pub fn text<'t>(&self, whole: &'t str) -> &'t str {
        whole.get(self.start..self.end).unwrap_or("")
    }

    /// The file a line of the whole script is in.
    #[must_use]
    pub fn holding(parts: &[FilePart], line: u32) -> Option<&FilePart> {
        parts.iter().filter(|part| part.lines_before < line).max_by_key(|part| part.lines_before)
    }
}

/// The earlier place a message comes from, shown after `because:` (Unio D54).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Because {
    pub sentence: String,
    pub place: Place,
    pub source_line: String,
}

/// One message (D26). Its parts are the fields of [`MessageParts`], read straight from the message, as in
/// `message.kind`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    // Boxed so that passing a message around as an error stays cheap on the path where nothing goes wrong.
    parts: Box<MessageParts>,
}

/// A message's parts (D26).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageParts {
    pub kind: MessageKind,
    pub file: String,
    pub place: Place,
    /// The script's line the message is about, as written. Empty when the message has no line.
    pub source_line: String,
    /// More places on the same line that get a `^`, as each gap of a line with several spacing mistakes does
    /// (Unio D100).
    pub more_places: Vec<Place>,
    /// The whole corrected line, when there's exactly one fix (Unio D84, D101).
    pub fix: Option<String>,
    /// How many spaces the line should start with, when the fix is the line indented right (D63, Unio D10). The
    /// corrected line itself is made when the message is given its source.
    pub fix_indentation: Option<u32>,
    pub what: Option<String>,
    pub when: Option<String>,
    pub because: Option<Because>,
    pub why: Option<String>,
    /// What the message is about, for an editor, which shows some kinds only once the cursor has moved on (D196,
    /// D206). It changes nothing about the message.
    pub concern: Concern,
}

/// What a message is about, for an editor (D196, D206, D207).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Concern {
    #[default]
    General,
    /// A line's spacing or indentation: an editor puts it right once the cursor leaves the line (D196).
    Spacing,
    /// A comma left out at a line's end, before the next line's item: an editor adds it as that line is typed (D271).
    Comma,
    /// A name never used, or a `mut` never changed: an editor marks it once the cursor leaves the name's block, or
    /// its line at the top level (D206, D207).
    NotUsedYet,
}

impl std::ops::Deref for Message {
    type Target = MessageParts;

    fn deref(&self) -> &MessageParts {
        &self.parts
    }
}

impl std::ops::DerefMut for Message {
    fn deref_mut(&mut self) -> &mut MessageParts {
        &mut self.parts
    }
}

impl Message {
    #[must_use]
    pub fn new(kind: MessageKind, place: Place, what: impl Into<String>) -> Self {
        Message {
            parts: Box::new(MessageParts {
                kind,
                file: String::new(),
                place,
                source_line: String::new(),
                more_places: Vec::new(),
                fix: None,
                fix_indentation: None,
                what: Some(what.into()),
                when: None,
                because: None,
                why: None,
                concern: Concern::General,
            }),
        }
    }

    #[must_use]
    pub fn refused(place: Place, what: impl Into<String>) -> Self {
        Message::new(MessageKind::Refused, place, what)
    }

    /// A stop for something no decision covers: `what` names it, and the message says it isn't decided yet
    /// (Unio D103's pattern).
    #[must_use]
    pub fn not_designed_yet(place: Place, what: impl AsRef<str>) -> Self {
        Message::new(MessageKind::NotDesignedYet, place, format!("{} isn't decided yet", what.as_ref()))
    }

    /// A stop for something decided but not built: `what` names it with its decisions (Unio D103's pattern).
    #[must_use]
    pub fn not_built_yet(place: Place, what: impl AsRef<str>) -> Self {
        Message::new(MessageKind::NotBuiltYet, place, format!("{} built yet", what.as_ref()))
    }

    /// Lohk itself went wrong: says so, and how to report it (Building rule 3).
    #[must_use]
    pub fn internal(detail: impl AsRef<str>) -> Self {
        let mut message = Message::new(
            MessageKind::Internal,
            Place::default(),
            format!("Lohk itself went wrong: {}", detail.as_ref()),
        );
        message.why = Some(format!(
            "this is a bug in Lohk. Please report it at {REPORT_ADDRESS}, with the script that caused it."
        ));
        message
    }

    #[must_use]
    pub fn with_fix(mut self, fix: impl Into<String>) -> Self {
        self.fix = Some(fix.into());
        self
    }

    /// The fix is the same line, starting with this many spaces (D63, Unio D10).
    #[must_use]
    pub fn with_indentation_fix(mut self, spaces: u32) -> Self {
        self.fix_indentation = Some(spaces);
        self.concern = Concern::Spacing;
        self
    }

    /// Says what the message is about, for an editor (D196, D206).
    #[must_use]
    pub fn concerning(mut self, concern: Concern) -> Self {
        self.concern = concern;
        self
    }

    #[must_use]
    pub fn with_more_places(mut self, places: Vec<Place>) -> Self {
        self.more_places = places;
        self
    }

    #[must_use]
    pub fn with_when(mut self, when: impl Into<String>) -> Self {
        self.when = Some(when.into());
        self
    }

    #[must_use]
    pub fn with_why(mut self, why: impl Into<String>) -> Self {
        self.why = Some(why.into());
        self
    }

    #[must_use]
    pub fn with_because(mut self, sentence: impl Into<String>, place: Place) -> Self {
        self.because = Some(Because { sentence: sentence.into(), place, source_line: String::new() });
        self
    }

    /// Fills in the file's name and the source lines the message shows.
    #[cold]
    pub fn locate(&mut self, file: &str, source: &str) {
        file.clone_into(&mut self.file);
        self.source_line = source_line(source, self.place.line);
        if let Some(spaces) = self.fix_indentation {
            let written = self.source_line.trim_start_matches([' ', '\t']);
            self.fix = Some(format!("{}{written}", " ".repeat(spaces as usize)));
        }
        if let Some(because) = &mut self.because {
            because.source_line = source_line(source, because.place.line);
        }
    }

    /// trace: D277. Fills in the file's name and the source lines as [`Message::locate`] does, for a script in several files,
    /// whose whole text `source` is: each line becomes its own file's, and one in another file says which. With no `parts`,
    /// the script is in one file, `name`.
    #[cold]
    pub fn locate_in(&mut self, parts: &[FilePart], name: &str, source: &str) {
        let Some(part) = FilePart::holding(parts, self.place.line) else {
            self.locate(name, source);
            return;
        };
        self.locate(&part.name, source);
        let line = self.place.line;
        self.place.line -= part.lines_before;
        for place in &mut self.more_places {
            place.line = place.line.saturating_sub(part.lines_before);
        }
        let Some(because) = &mut self.because else { return };
        let Some(other) = FilePart::holding(parts, because.place.line) else { return };
        let written = format!("line {}", because.place.line);
        because.place.line -= other.lines_before;
        let mut own = format!("line {}", because.place.line);
        if FilePart::holding(parts, line).is_some_and(|part| part.lines_before != other.lines_before) {
            own = format!("{own} of `{}`", other.name);
        }
        because.sentence = because.sentence.replacen(&written, &own, 1);
    }

    /// The message as ready-made text, in Unio's layout (D26, Unio D54, D86).
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        // Writing to a `String` can't fail.
        let _ = self.write_text(&mut text);
        text
    }

    fn write_text(&self, out: &mut String) -> fmt::Result {
        if self.place.line == 0 {
            writeln!(out, "{}: {}", self.kind.word(), self.file)?;
        } else {
            writeln!(
                out,
                "{}: {}:{}:{}, line {} column {}",
                self.kind.word(),
                self.file,
                self.place.line,
                self.place.column,
                self.place.line,
                self.place.column
            )?;
            write_source_line(out, self.place, &self.more_places, &self.source_line)?;
        }
        // Unio D101: `fix:` stands in place of `what:` when there's exactly one fix that can be shown as a line.
        if let Some(fix) = &self.fix {
            // Code with backticks in it, in a text, isn't put in more of them: it's on a line of its own already.
            if fix.contains('`') {
                writeln!(out, " {:<8} {}", "fix:", fix)?;
            } else {
                writeln!(out, " {:<8} `{}`", "fix:", fix)?;
            }
        } else if let Some(what) = &self.what {
            writeln!(out, " {:<8} {}", "what:", code_on_its_own_lines(what))?;
        }
        if let Some(when) = &self.when {
            writeln!(out, " {:<8} {}", "when:", when)?;
        }
        if let Some(because) = &self.because {
            writeln!(out, " {:<8} {}", "because:", because.sentence)?;
            write_source_line(out, because.place, &[], &because.source_line)?;
        }
        if let Some(why) = &self.why {
            writeln!(out, " {:<8} {}", "why:", code_on_its_own_lines(why))?;
        }
        Ok(())
    }
}

impl std::error::Error for Message {}

impl std::error::Error for Messages {}

impl fmt::Display for Message {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text())
    }
}

/// trace: D249. A sentence showing more than one way to write a line puts each on a line of its own, set in from it.
fn code_on_its_own_lines(sentence: &str) -> std::borrow::Cow<'_, str> {
    if sentence.contains('\n') { sentence.replace('\n', "\n              ").into() } else { sentence.into() }
}

fn write_source_line(out: &mut String, place: Place, more: &[Place], line: &str) -> fmt::Result {
    let number = place.line.to_string();
    writeln!(out, " {number} | {line}")?;
    let gutter = " ".repeat(number.len());
    // A `^` under the place, and under every other place given on the same line (Unio D100).
    let mut places: Vec<Place> = std::iter::once(place).chain(more.iter().copied()).collect();
    places.sort_by_key(|place| place.column);
    let mut marks = String::new();
    for place in places {
        let start = place.column.saturating_sub(1) as usize;
        let end = start + place.width.max(1) as usize;
        while marks.len() < start {
            marks.push(' ');
        }
        while marks.len() < end {
            marks.push('^');
        }
    }
    writeln!(out, " {gutter} | {marks}")
}

/// Line `number` of `source`, counting from 1, or nothing if there's no such line.
fn source_line(source: &str, number: u32) -> String {
    if number == 0 {
        return String::new();
    }
    // A `\r` before the line break is part of the line break (D63, Unio D144).
    let line = source.split('\n').nth((number - 1) as usize).unwrap_or("");
    line.strip_suffix('\r').unwrap_or(line).to_owned()
}

/// Every message from one load, most often refusals (D17, D26).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Messages {
    pub list: Vec<Message>,
}

impl Messages {
    #[must_use]
    pub fn one(message: Message) -> Self {
        Messages { list: vec![message] }
    }

    /// All the messages as text, one after another.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        for message in &self.list {
            text.push_str(&message.text());
        }
        text
    }
}

impl fmt::Display for Messages {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.text())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // trace: D26
    #[test]
    fn d26_message_layout() {
        let source = "mut tries <- 0\nmut won <- false\n\n    tires = tries + 1\n";
        let mut message = Message::refused(Place::new(4, 5, 5), "`tires` is never used");
        message.locate("goblin.lohk", source);
        assert_eq!(
            message.text(),
            "refused: goblin.lohk:4:5, line 4 column 5\n 4 |     tires = tries + 1\n   |     ^^^^^\n what:    `tires` is never used\n"
        );
    }
}
