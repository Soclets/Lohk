//! Reading a script's text into lines of tokens.
//!
//! A statement ends at the end of its line, and carries on only inside an open `(` or `[` (D8), so the lexer hands
//! the parser logical lines: each one statement's tokens, with its indentation.

use crate::message::{Message, Place};

/// A word that's part of Lohk itself. A name can't be one of these (D7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyword {
    Mut,
    Unused,
    If,
    Elif,
    Else,
    End,
    While,
    Break,
    /// `for_each`, one keyword of two words joined (D146).
    ForEach,
    /// `for`, the loop that counts (D172).
    For,
    In,
    At,
    Proc,
    /// `priv`, in front of something made at the top level that only its own file can use (D278).
    Priv,
    Return,
    Fail,
    Record,
    OneOf,
    Match,
    Case,
    Otherwise,
    Instead,
    Ignore,
    Crash,
    Labels,
    Defaults,
    As,
    Kinds,
    /// `exactly`, in front of a number that must be exact (D240).
    Exactly,
    True,
    False,
    And,
    Or,
    Not,
    /// `eq` and `not_eq`, comparing (D158).
    Eq,
    NotEq,
    AtLeast,
    AtMost,
    Be,
    Div,
    Rem,
    /// `comment name` opens a block comment, so a name can't be `comment` (D91).
    Comment,
}

impl Keyword {
    fn from_word(word: &str) -> Option<Keyword> {
        Some(match word {
            "mut" => Keyword::Mut,
            "unused" => Keyword::Unused,
            "if" => Keyword::If,
            "elif" => Keyword::Elif,
            "else" => Keyword::Else,
            "end" => Keyword::End,
            "while" => Keyword::While,
            "break" => Keyword::Break,
            "for_each" => Keyword::ForEach,
            "for" => Keyword::For,
            "in" => Keyword::In,
            "at" => Keyword::At,
            "proc" => Keyword::Proc,
            "priv" => Keyword::Priv,
            "return" => Keyword::Return,
            "fail" => Keyword::Fail,
            "record" => Keyword::Record,
            "one_of" => Keyword::OneOf,
            "match" => Keyword::Match,
            "case" => Keyword::Case,
            "otherwise" => Keyword::Otherwise,
            "instead" => Keyword::Instead,
            "ignore" => Keyword::Ignore,
            "crash" => Keyword::Crash,
            "labels" => Keyword::Labels,
            "defaults" => Keyword::Defaults,
            "as" => Keyword::As,
            "kinds" => Keyword::Kinds,
            "exactly" => Keyword::Exactly,
            "true" => Keyword::True,
            "false" => Keyword::False,
            "and" => Keyword::And,
            "or" => Keyword::Or,
            "not" => Keyword::Not,
            "eq" => Keyword::Eq,
            "not_eq" => Keyword::NotEq,
            "at_least" => Keyword::AtLeast,
            "at_most" => Keyword::AtMost,
            "be" => Keyword::Be,
            "div" => Keyword::Div,
            "rem" => Keyword::Rem,
            "comment" => Keyword::Comment,
            _ => return None,
        })
    }

    /// Whether a word is one of Lohk's keywords.
    #[must_use]
    pub fn is_keyword(word: &str) -> bool {
        Keyword::from_word(word).is_some()
    }

    /// The keyword as it's written.
    #[must_use]
    #[cold]
    pub fn word(self) -> &'static str {
        match self {
            Keyword::Mut => "mut",
            Keyword::Unused => "unused",
            Keyword::If => "if",
            Keyword::Elif => "elif",
            Keyword::Else => "else",
            Keyword::End => "end",
            Keyword::While => "while",
            Keyword::Break => "break",
            Keyword::ForEach => "for_each",
            Keyword::For => "for",
            Keyword::In => "in",
            Keyword::At => "at",
            Keyword::Proc => "proc",
            Keyword::Priv => "priv",
            Keyword::Return => "return",
            Keyword::Fail => "fail",
            Keyword::Record => "record",
            Keyword::OneOf => "one_of",
            Keyword::Match => "match",
            Keyword::Case => "case",
            Keyword::Otherwise => "otherwise",
            Keyword::Instead => "instead",
            Keyword::Ignore => "ignore",
            Keyword::Crash => "crash",
            Keyword::Labels => "labels",
            Keyword::Defaults => "defaults",
            Keyword::As => "as",
            Keyword::Kinds => "kinds",
            Keyword::Exactly => "exactly",
            Keyword::True => "true",
            Keyword::False => "false",
            Keyword::And => "and",
            Keyword::Or => "or",
            Keyword::Not => "not",
            Keyword::Eq => "eq",
            Keyword::NotEq => "not_eq",
            Keyword::AtLeast => "at_least",
            Keyword::AtMost => "at_most",
            Keyword::Be => "be",
            Keyword::Div => "div",
            Keyword::Rem => "rem",
            Keyword::Comment => "comment",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    Equals,
    /// `<-`, putting a value into a name that can change (D237).
    Change,
    Less,
    Greater,
    /// The `<` that opens a type's blanks, as in `List<Text>`.
    TypeOpen,
    /// The `>` that closes them.
    TypeClose,
    Plus,
    /// A `-` between two values.
    Minus,
    /// A `-` right before a value (Unio D27).
    Negate,
    Star,
    /// `^`, marking a handler that can jump, after `::` (D182).
    Caret,
    /// `**`, raising to a power (D108).
    Power,
    Slash,
    Ampersand,
    Slide,
    Question,
    QuestionQuestion,
    Arrow,
    Bang,
    OpenRound,
    CloseRound,
    OpenSquare,
    CloseSquare,
    /// `{`, holding the parts of something, listed (D228, D231, D232).
    OpenCurly,
    CloseCurly,
    Comma,
    Colon,
    /// `.`, making something more exact, as `spawn.boss` (D263).
    Dot,
    /// `'`, a part of a value, as `goblin'hp` (D263).
    Part,
    /// `::`, reaching into a named set, as a handler group (D110).
    Path,
}

impl Symbol {
    #[must_use]
    #[cold]
    pub fn text(self) -> &'static str {
        match self {
            Symbol::Equals => "=",
            Symbol::Change => "<-",
            Symbol::Less | Symbol::TypeOpen => "<",
            Symbol::Greater | Symbol::TypeClose => ">",
            Symbol::Plus => "+",
            Symbol::Minus | Symbol::Negate => "-",
            Symbol::Star => "*",
            Symbol::Caret => "^",
            Symbol::Power => "**",
            Symbol::Slash => "/",
            Symbol::Ampersand => "&",
            Symbol::Slide => "|>",
            Symbol::Question => "?",
            Symbol::QuestionQuestion => "??",
            Symbol::Arrow => "->",
            Symbol::Bang => "!",
            Symbol::OpenRound => "(",
            Symbol::CloseRound => ")",
            Symbol::OpenSquare => "[",
            Symbol::CloseSquare => "]",
            Symbol::OpenCurly => "{",
            Symbol::CloseCurly => "}",
            Symbol::Comma => ",",
            Symbol::Colon => ":",
            Symbol::Dot => ".",
            Symbol::Part => "'",
            Symbol::Path => "::",
        }
    }
}

/// A token's words, digits and text are the script's own, borrowed, never copied (D140).
#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind<'a> {
    /// A lowercase word that isn't a keyword (D24).
    Name(&'a str),
    Keyword(Keyword),
    /// A capitalised word: a capital always means a type (D24).
    TypeName(&'a str),
    /// A number with no point: its digits (Unio D180).
    Int(&'a str),
    /// A number with a point: its text without the `~`, and whether `~` was written (Unio D155, D180).
    BinRat {
        text: &'a str,
        approximate: bool,
    },
    /// Text in double quotes, without the quotes, as written (D16, Unio D21).
    Text(&'a str),
    Symbol(Symbol),
    /// `_`: the current value of what a `<-` changes (D147, D237). It reads as a value, and is never a name.
    Underscore,
    /// The note after `end \\`, naming the block the `end` closes, with single spaces between its words (D102).
    Note(String),
}

impl TokenKind<'_> {
    /// How the token reads in a message.
    #[must_use]
    #[cold]
    pub fn describe(&self) -> String {
        match self {
            TokenKind::Name(name) | TokenKind::TypeName(name) => format!("`{name}`"),
            TokenKind::Keyword(keyword) => format!("`{}`", keyword.word()),
            TokenKind::Int(digits) => format!("`{digits}`"),
            TokenKind::BinRat { text, approximate } => {
                if *approximate {
                    format!("`~{text}`")
                } else {
                    format!("`{text}`")
                }
            }
            TokenKind::Text(_) => "text".to_owned(),
            TokenKind::Symbol(symbol) => format!("`{}`", symbol.text()),
            TokenKind::Underscore => "`_`".to_owned(),
            TokenKind::Note(note) => format!("`\\\\ {note}`"),
        }
    }
}

/// What's between a token and the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    /// The first token of its statement.
    LineStart,
    /// This many spaces, on the same line.
    Spaces(u32),
    /// A line break inside an open bracket (D8).
    LineBreak,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token<'a> {
    pub kind: TokenKind<'a>,
    pub place: Place,
    pub gap: Gap,
}

/// One statement's worth of tokens (D8).
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// The number of spaces before the first token.
    pub indentation: u32,
    /// Where its tokens are in the script's one list of them (D140).
    pub start: u32,
    pub end: u32,
    /// The place of the whole first physical line, for messages about the line itself.
    pub place: Place,
    /// Where the `///` comment right before the line starts, when it has one (D63, D91).
    pub documented: Option<Place>,
}

/// A script's tokens, all in one list, and its lines, each a run of them (D140).
#[derive(Clone, Debug, Default)]
pub struct Lexed<'a> {
    pub tokens: Vec<Token<'a>>,
    pub lines: Vec<Line>,
}

impl Line {
    /// The line's tokens, out of the script's list.
    #[must_use]
    pub fn tokens<'t, 'a>(&self, all: &'t [Token<'a>]) -> &'t [Token<'a>] {
        all.get(self.start as usize..self.end as usize).unwrap_or(&[])
    }
}

/// The most room a list may have and still be kept for the next script.
const SPARE_LIMIT: usize = 4096;

/// An open `(`, `[` or `{`.
#[derive(Clone, Copy, Debug)]
struct OpenBracket {
    symbol: Symbol,
    place: Place,
    /// How far its line is indented: what's inside goes one level deeper, and a closer on its own line lines up with
    /// it (D269, D270).
    indentation: u32,
}

/// The lexer's lists, emptied and kept between scripts read on one thread, so reading one doesn't make and free them
/// all again (D140). The tokens come back from the parser once it's done with them.
#[derive(Default)]
struct SpareRoom {
    tokens: Vec<Token<'static>>,
    lines: Vec<Line>,
    characters: Vec<char>,
    offsets: Vec<usize>,
    pending_comments: Vec<(u32, usize)>,
    open_brackets: Vec<OpenBracket>,
}

thread_local! {
    static SPARE_ROOM: std::cell::RefCell<SpareRoom> = std::cell::RefCell::default();
}

/// A list emptied for keeping, or a new one in its place when it grew too big to keep.
fn emptied<T>(mut list: Vec<T>) -> Vec<T> {
    if list.capacity() > SPARE_LIMIT {
        return Vec::new();
    }
    list.clear();
    list
}

/// Keeps a script's token and line lists, once read, for the next script on this thread (D140).
pub(crate) fn keep(tokens: Vec<Token<'_>>, lines: Vec<Line>) {
    // Emptied, the list holds no borrowed text, so it's made a list for any script's tokens, in the same room: Rust
    // collects an emptied list's `filter_map` into the room it already has, and `filter` couldn't change its type.
    #[allow(clippy::unnecessary_filter_map)]
    let tokens: Vec<Token<'static>> = emptied(tokens).into_iter().filter_map(|_| None).collect();
    let lines = emptied(lines);
    SPARE_ROOM.with(|spare| {
        if let Ok(mut spare) = spare.try_borrow_mut() {
            spare.tokens = tokens;
            spare.lines = lines;
        }
    });
}

struct Lexer<'a> {
    lines: Vec<Line>,
    tokens: Vec<Token<'a>>,
    /// Where the statement being read starts in `tokens`.
    line_start: usize,
    current_indentation: u32,
    current_place: Place,
    /// How far the line being read is indented, which a statement's later lines have their own of (D270).
    line_indentation: u32,
    /// The open brackets, innermost last, each with where it is and how its line is indented (D270).
    open_brackets: Vec<OpenBracket>,
    /// How many type `<` are open.
    type_depth: u32,
    /// Spacing mistakes found while reading the statement's lines, beyond the gaps between its tokens.
    mistakes: Vec<SpacingMistake>,
    /// The `///` comment waiting for the line it describes.
    documented: Option<Place>,
    /// Whether the statement being read ended its slide with `;` (D180).
    slide_ended: bool,
    /// What's being read: a script, a host's description of its doors, or a script for an editor's suggestions.
    reading: Reading,
    /// How many lines the script's files before this one have (D277).
    lines_before: u32,
    /// Whether the statement carries a slide on to its next line, which starts with `|>` (D180).
    carrying: bool,
}

/// What the lexer reads.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Script,
    /// A host's description of its doors, whose `scripts { … }` line is spaced as `labels { … }` is (D192).
    Description,
    /// A script for an editor's suggestions: [`CURSOR`] is a name, and spacing isn't checked (D194).
    Cursor,
}

/// Splits a script's text into logical lines of tokens.
///
/// # Errors
///
/// Returns the first thing that can't be read, as a message.
pub fn lex(source: &str) -> Result<Lexed<'_>, Message> {
    lex_as(source, Reading::Script, 0)
}

/// trace: D277. Reads one file of a script as [`lex`] does, its lines counted on from the `lines_before` in the files before
/// it, so each line of a script in several files has a number of its own.
///
/// # Errors
///
/// As [`lex`].
pub fn lex_after(source: &str, lines_before: u32) -> Result<Lexed<'_>, Message> {
    lex_as(source, Reading::Script, lines_before)
}

/// Where an editor's cursor is, in a script read for suggestions (D194): a character no script can hold, read as a
/// name in its place, so the parser and checker can say what can stand there.
pub const CURSOR: &str = "\u{E000}";

/// Reads a script as [`lex`] does, with [`CURSOR`] read as a name and spacing left unchecked, for an editor that
/// wants to know what can stand where its cursor is (D194).
///
/// # Errors
///
/// As [`lex`].
pub fn lex_for_cursor(source: &str) -> Result<Lexed<'_>, Message> {
    lex_as(source, Reading::Cursor, 0)
}

/// Reads a host's description of its doors, a `.d.lohk` file, as [`lex`] reads a script (D190, D192).
///
/// # Errors
///
/// As [`lex`].
pub fn lex_description(source: &str) -> Result<Lexed<'_>, Message> {
    lex_as(source, Reading::Description, 0)
}

#[allow(clippy::too_many_lines)] // one pass over a script's lines: each kind of line is dealt with where it's met
fn lex_as(source: &str, reading: Reading, lines_before: u32) -> Result<Lexed<'_>, Message> {
    let SpareRoom { tokens, lines, mut characters, mut offsets, mut pending_comments, open_brackets } = SPARE_ROOM
        .with(|spare| spare.try_borrow_mut().map(|mut spare| std::mem::take(&mut *spare)).unwrap_or_default());
    let mut lexer = Lexer {
        lines,
        tokens,
        line_start: 0,
        current_indentation: 0,
        current_place: Place::default(),
        line_indentation: 0,
        open_brackets,
        type_depth: 0,
        mistakes: Vec::new(),
        documented: None,
        slide_ended: false,
        carrying: false,
        reading,
        lines_before,
    };
    lexer.tokens.reserve(source.len() / 3);
    lexer.lines.reserve(source.len() / 24);
    let mut blank_run = 0u32;
    // The open block comment: its depth, its name and where it starts (D63, D102).
    let mut comment_block: Option<(usize, String, Place)> = None;
    // The first `///` line still waiting for its declaration (D63, Unio D74).
    let mut pending_doc: Option<Place> = None;
    // Comment lines waiting for the line after them, which says how they're indented (D91, Unio D145).
    let doc_without_declaration = |place: Place| {
        Message::refused(place, "this `///` has no declaration after it")
            .with_why("a `///` comment describes the declaration on the line after it.")
    };
    // A `\r` anywhere but before a line break is refused; most scripts have none at all, so each line is looked at
    // for one only when the script has one.
    let has_carriage_return = source.as_bytes().contains(&b'\r');
    // One line's characters, and where each starts in the line's text, in room that every line reuses.
    let mut physical = physical_lines(source).enumerate().peekable();
    while let Some((index, text)) = physical.next() {
        let number = lines_before.saturating_add(u32::try_from(index).unwrap_or(u32::MAX)).saturating_add(1);
        characters.clear();
        offsets.clear();
        // A line of plain ASCII, the usual kind, has a character for each byte, each where its byte is, so it needs
        // no list of where characters start (D140).
        if text.is_ascii() {
            characters.extend(text.bytes().map(char::from));
        } else {
            characters.extend(text.chars());
            offsets.extend(text.char_indices().map(|(offset, _)| offset));
            offsets.push(text.len());
        }
        let leading = characters.iter().take_while(|&&character| character == ' ').count();
        if let Some((depth, name, _)) = &comment_block {
            // Everything inside a block comment is ignored; an `end` at its own depth closes it, and the note after
            // it, when written, names the comment (D102).
            if leading == *depth
                && let Some(rest) = characters.get(leading..)
                && rest.starts_with(&['e', 'n', 'd'])
                && (rest.len() == 3 || rest.get(3) == Some(&' '))
            {
                let after: String = rest.get(3..).unwrap_or(&[]).iter().collect();
                if !after.is_empty() {
                    let wanted = format!("comment {name}");
                    let written = after.trim_start().strip_prefix("\\\\").map(str::trim);
                    if written != Some(wanted.as_str()) {
                        let column = column_of(leading + 4);
                        return Err(Message::refused(
                            Place::new(
                                number,
                                column,
                                u32::try_from(after.len()).unwrap_or(1).saturating_sub(1).max(1),
                            ),
                            format!("this `end` closes `comment {name}`, so its note is `\\\\ {wanted}`"),
                        )
                        .with_fix(format!("{}end \\\\ {wanted}", " ".repeat(leading)))
                        .with_why("an `end`'s note names the block it closes, so it can't go stale."));
                    }
                }
                comment_block = None;
            }
            continue;
        }
        let width = u32::try_from(characters.len()).unwrap_or(u32::MAX);
        if has_carriage_return && let Some(position) = characters.iter().position(|&character| character == '\r') {
            return Err(Message::not_designed_yet(
                Place::new(number, column_of(position), 1),
                "a `\\r` that isn't right before a line break",
            ));
        }
        if characters.is_empty() {
            if let Some(place) = pending_doc {
                return Err(doc_without_declaration(place));
            }
            blank_run += 1;
            if !lexer.open_brackets.is_empty() {
                // trace: D93. A statement spread over lines stays in one piece.
                return Err(Message::refused(Place::new(number, 1, 1), "this blank line is inside an open bracket")
                    .with_why(
                        "a statement carries on over lines only inside its brackets, with no blank line between them.",
                    ));
            }
            if blank_run > 1 {
                // trace: D63, Unio D97, D101
                let extra = physical_lines(source).skip(index).take_while(|line| line.is_empty()).count();
                let lines = if extra == 1 { "line" } else { "lines" };
                return Err(Message::refused(
                    Place::new(number, 1, 1),
                    format!("{extra} extra blank {lines}, after the one on line {}", number - 1),
                )
                .with_why("one blank line is enough to separate the parts of a script."));
            }
            continue;
        }
        blank_run = 0;
        // trace: D63, Unio D10. A tab in the indentation is refused, with the line indented by spaces as the fix.
        let indentation = characters.iter().take_while(|&&character| character == ' ' || character == '\t').count();
        if indentation > leading {
            let tabs = characters.iter().take(indentation).filter(|&&character| character == '\t').count();
            let rest: String = characters.get(indentation..).unwrap_or(&[]).iter().collect();
            return Err(Message::refused(
                Place::new(number, 1, u32::try_from(indentation).unwrap_or(1)),
                "this line is indented with a tab",
            )
            .with_fix(format!("{}{}", " ".repeat(indentation - tabs + tabs * 4), rest.trim_end()))
            .with_why("one level of indentation is 4 spaces."));
        }
        if leading == characters.len() {
            // trace: D63, Unio D98
            return Err(Message::refused(Place::new(number, 1, width), "this blank line has spaces on it")
                .with_why("a blank line is empty."));
        }
        if characters.last() == Some(&' ') {
            let trailing = characters.iter().rev().take_while(|&&character| character == ' ').count();
            characters.truncate(characters.len() - trailing);
            lexer.mistakes.push(SpacingMistake {
                line: number,
                column: column_of(characters.len()),
                actual: u32::try_from(trailing).unwrap_or(1),
                wanted: 0,
            });
        }
        let continued = !lexer.open_brackets.is_empty() || lexer.carrying;
        let rest = characters.get(leading..).unwrap_or(&[]);
        // trace: D63, D91, Unio D74. A line that's only a comment, inside an open bracket too.
        if rest.starts_with(&['/', '/']) {
            let place = Place::new(number, column_of(leading), width.saturating_sub(column_of(leading) - 1));
            if rest.starts_with(&['/', '/', '/']) && rest.get(3) != Some(&'/') {
                if continued {
                    return Err(Message::refused(place, "this `///` is inside an open bracket")
                        .with_why("a `///` comment describes the declaration on the line after it."));
                }
                pending_doc.get_or_insert(place);
            } else if let Some(doc) = pending_doc {
                return Err(doc_without_declaration(doc));
            }
            if continued {
                // A comment line inside a statement keeps the statement's own spacing mistakes waiting.
            } else {
                let mistakes = std::mem::take(&mut lexer.mistakes);
                if lexer.reading != Reading::Cursor {
                    check_spacing(&[], &mistakes, (source, lines_before), lexer.reading == Reading::Description)?;
                }
            }
            pending_comments.push((number, leading));
            continue;
        }
        // trace: D20, D63, D102. `comment name` on its own line opens a block comment.
        if !continued && let Some(name) = comment_opener(rest) {
            if let Some(doc) = pending_doc {
                return Err(doc_without_declaration(doc));
            }
            check_comment_indentation(&mut pending_comments, leading, rest)?;
            let mistakes = std::mem::take(&mut lexer.mistakes);
            if lexer.reading != Reading::Cursor {
                check_spacing(&[], &mistakes, (source, lines_before), lexer.reading == Reading::Description)?;
            }
            comment_block = Some((leading, name, Place::new(number, column_of(leading), 7)));
            continue;
        }
        check_comment_indentation(&mut pending_comments, leading, rest)?;
        lexer.documented = pending_doc.take().or(lexer.documented);
        let width = u32::try_from(characters.len()).unwrap_or(u32::MAX);
        if continued {
            lexer.check_carried(number, leading, rest)?;
        } else {
            lexer.current_indentation = u32::try_from(leading).unwrap_or(u32::MAX);
            lexer.current_place = Place::new(number, column_of(leading), width.saturating_sub(column_of(leading) - 1));
        }
        lexer.line_indentation = u32::try_from(leading).unwrap_or(u32::MAX);
        lexer.line(number, (&characters, text, &offsets), leading, continued)?;
        lexer.carrying = false;
        if lexer.open_brackets.is_empty() {
            // trace: D180. A statement holding a slide carries on to a line starting with `|>`, and otherwise ends
            // with `;`.
            // The next line, looked at for a split slide: only one that's blank or a comment needs looking past.
            let looked = physical.peek().map(|(_, next)| after_indentation(next));
            let slide_next = looked.is_some_and(|next| next.starts_with(b"|>"));
            let past = looked.is_some_and(|next| next.is_empty() || next.starts_with(b"//"));
            if !lexer.slide_ended && slide_next {
                lexer.carrying = true;
                continue;
            }
            if !lexer.slide_ended && past {
                // trace: D181. Comment lines may stand between a split slide's steps; a blank line may not.
                let mut ahead = physical.clone();
                let mut blank = None;
                let next_code = loop {
                    match ahead.next() {
                        Some((at, next)) if after_indentation(next).is_empty() => {
                            blank.get_or_insert(at);
                        }
                        Some((_, next)) if after_indentation(next).starts_with(b"//") => {}
                        other => break other,
                    }
                };
                if next_code.is_some_and(|(_, next)| after_indentation(next).starts_with(b"|>")) {
                    if let Some(at) = blank {
                        let line = lines_before.saturating_add(u32::try_from(at).unwrap_or(u32::MAX)).saturating_add(1);
                        return Err(Message::refused(Place::new(line, 1, 1), "this blank line is inside a split slide")
                            .with_why("a slide carries on to the line starting with `|>` and reads as one block, with comment lines between its steps but no blank line."));
                    }
                    lexer.carrying = true;
                    continue;
                }
            }
            if !lexer.slide_ended && lexer.holds_slide() {
                return Err(lexer.missing_semicolon(text));
            }
            lexer.finish_line(source)?;
        }
    }
    if let Some((_, _, place)) = comment_block {
        return Err(Message::refused(place, "this `comment` is never closed with `end`")
            .with_why("a block comment closes with `end`, at the depth of its `comment` line."));
    }
    if let Some(place) = pending_doc {
        return Err(doc_without_declaration(place));
    }
    if let Some(open) = lexer.open_brackets.last() {
        return Err(Message::refused(open.place, format!("this `{}` is never closed", open.symbol.text())));
    }
    SPARE_ROOM.with(|spare| {
        if let Ok(mut spare) = spare.try_borrow_mut() {
            spare.characters = emptied(characters);
            spare.offsets = emptied(offsets);
            spare.pending_comments = emptied(pending_comments);
            spare.open_brackets = emptied(lexer.open_brackets);
        }
    });
    Ok(Lexed { tokens: lexer.tokens, lines: lexer.lines })
}

/// A script's lines, as written: its last line break ends its last line rather than starting an empty one, and a `\r`
/// right before a line break is part of the line break (D63, Unio D144).
fn physical_lines(source: &str) -> impl Iterator<Item = &str> + Clone {
    let body = source.strip_suffix('\n').unwrap_or(source);
    let mut rest = (!source.is_empty()).then_some(body);
    // A plain look for each line's end: a script's lines are short, where a general search costs more to start
    // than it saves (D140).
    std::iter::from_fn(move || {
        let text = rest?;
        let line = if let Some(end) = text.bytes().position(|byte| byte == b'\n') {
            rest = text.get(end + 1..);
            text.get(..end).unwrap_or_default()
        } else {
            rest = None;
            text
        };
        Some(line.strip_suffix('\r').unwrap_or(line))
    })
}

/// Checks the comment lines waiting for this one: each is indented like it, or one level in when it's an `end`, an
/// `elif`, an `else` or a closing bracket, which close what the comment is about (D91, D269, Unio D145).
fn check_comment_indentation(pending: &mut Vec<(u32, usize)>, leading: usize, rest: &[char]) -> Result<(), Message> {
    if pending.is_empty() {
        return Ok(());
    }
    let length = rest.iter().take_while(|character| character.is_ascii_alphanumeric() || **character == '_').count();
    let word = rest.get(..length).unwrap_or(&[]);
    let closes = [&['e', 'n', 'd'][..], &['e', 'l', 'i', 'f'], &['e', 'l', 's', 'e']].contains(&word)
        || matches!(rest.first(), Some(')' | ']' | '}'));
    let wanted = if closes { leading + 4 } else { leading };
    for (line, indentation) in pending.drain(..) {
        if indentation != wanted {
            return Err(Message::refused(
                Place::new(line, 1, u32::try_from(indentation).unwrap_or(1).max(1)),
                format!("this comment is indented {indentation} spaces, where the line after it puts it at {wanted}"),
            )
            .with_indentation_fix(u32::try_from(wanted).unwrap_or(0))
            .with_why(
                "a comment on its own line is indented like the line after it, or one level in before `end`, `elif`, `else` or a closing bracket.",
            ));
        }
    }
    Ok(())
}

/// One gap that isn't the fixed spacing: where it starts, how many spaces it has, and how many it should have.
#[derive(Clone, Copy, Debug)]
struct SpacingMistake {
    line: u32,
    column: u32,
    actual: u32,
    wanted: u32,
}

/// The comment's name, when a line, past its indentation, is `comment name` and nothing else (D63).
/// A line's bytes after its leading spaces.
fn after_indentation(line: &str) -> &[u8] {
    let bytes = line.as_bytes();
    let leading = bytes.iter().take_while(|&&byte| byte == b' ').count();
    bytes.get(leading..).unwrap_or_default()
}

fn comment_opener(rest: &[char]) -> Option<String> {
    let name = rest.strip_prefix(&['c', 'o', 'm', 'm', 'e', 'n', 't', ' '])?;
    let well_formed = name.first().is_some_and(|first| first.is_ascii_lowercase() || *first == '_')
        && name
            .iter()
            .all(|&character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_');
    well_formed.then(|| name.iter().collect())
}

fn column_of(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(u32::MAX - 1).saturating_add(1)
}

impl<'a> Lexer<'a> {
    fn finish_line(&mut self, source: &str) -> Result<(), Message> {
        let mistakes = std::mem::take(&mut self.mistakes);
        if self.reading != Reading::Cursor {
            check_spacing(
                self.current(),
                &mistakes,
                (source, self.lines_before),
                self.reading == Reading::Description,
            )?;
        }
        self.type_depth = 0;
        let documented = self.documented.take();
        let (start, end) =
            (u32::try_from(self.line_start).unwrap_or(u32::MAX), u32::try_from(self.tokens.len()).unwrap_or(u32::MAX));
        self.lines.push(Line {
            indentation: self.current_indentation,
            start,
            end,
            place: self.current_place,
            documented,
        });
        self.line_start = self.tokens.len();
        self.slide_ended = false;
        Ok(())
    }

    /// trace: D180, D233. Whether the statement being read has two or more `|>`, a slide or a chain of methods,
    /// which ends with `;`.
    #[cold]
    fn holds_slide(&self) -> bool {
        self.current().iter().filter(|token| matches!(token.kind, TokenKind::Symbol(Symbol::Slide))).nth(1).is_some()
    }

    /// trace: D180, D233. A statement with two or more `|>` that ends without `;`, refused at its last step.
    #[cold]
    fn missing_semicolon(&self, line: &str) -> Message {
        let tokens = self.current();
        let last_slide = tokens.iter().rposition(|token| matches!(token.kind, TokenKind::Symbol(Symbol::Slide)));
        let step = last_slide.and_then(|at| tokens.get(at + 1)).map_or(self.current_place, |token| token.place);
        let place = tokens.last().map_or(step, |last| step.to(last.place));
        Message::refused(place, "a statement with two or more `|>` ends with `;`")
            .with_fix(format!("{};", line.trim_end()))
            .with_why("`|>` points on to the next step, so a `;` says where the statement ends.")
    }

    /// The tokens of the statement being read.
    fn current(&self) -> &[Token<'a>] {
        self.tokens.get(self.line_start..).unwrap_or(&[])
    }

    fn push(&mut self, kind: TokenKind<'a>, place: Place, gap: Gap) {
        self.tokens.push(Token { kind, place, gap });
    }

    /// Whether a value just ended, so that a `-` here is between two values.
    fn after_value(&self) -> bool {
        // The `floor` of `div.floor` is part of an operator, not a value.
        if ends_with_rounding(self.current()) {
            return false;
        }
        // trace: D172. On a `for` line, `from`, `to`, `before` and `step_by` are the loop's words, each before a
        // number, as in `for n from 10 to 0 step_by -5`.
        if matches!(self.current().first().map(|token| &token.kind), Some(TokenKind::Keyword(Keyword::For)))
            && self.current().len() > 2
            && matches!(
                self.current().last().map(|token| &token.kind),
                Some(TokenKind::Name("from" | "to" | "before" | "step_by"))
            )
        {
            return false;
        }
        matches!(
            self.current().last().map(|token| &token.kind),
            Some(
                TokenKind::Name(_)
                    | TokenKind::Underscore
                    | TokenKind::TypeName(_)
                    | TokenKind::Int(_)
                    | TokenKind::BinRat { .. }
                    | TokenKind::Text(_)
                    | TokenKind::Keyword(Keyword::True | Keyword::False)
                    | TokenKind::Symbol(
                        Symbol::CloseRound
                            | Symbol::CloseSquare
                            | Symbol::CloseCurly
                            | Symbol::Question
                            | Symbol::TypeClose
                    )
            )
        )
    }

    #[allow(clippy::too_many_lines)] // one pass over a line's characters, a case per kind of token
    fn line(
        &mut self,
        number: u32,
        (characters, text, offsets): (&[char], &'a str, &[usize]),
        start: usize,
        continued: bool,
    ) -> Result<(), Message> {
        // The text from one character to another, borrowed from the script (D140). With no list of where characters
        // start, the line is plain ASCII, and each character is where its byte is.
        let slice = |from: usize, to: usize| -> &'a str {
            if offsets.is_empty() {
                return text.get(from..to).unwrap_or("");
            }
            match (offsets.get(from), offsets.get(to)) {
                (Some(&from), Some(&to)) => text.get(from..to).unwrap_or(""),
                _ => "",
            }
        };
        let mut index = start;
        let mut first = true;
        loop {
            let mut spaces = 0u32;
            while characters.get(index) == Some(&' ') {
                spaces += 1;
                index += 1;
            }
            let Some(&character_here) = characters.get(index) else {
                break;
            };
            let gap = if self.current().is_empty() {
                Gap::LineStart
            } else if first && continued {
                Gap::LineBreak
            } else {
                Gap::Spaces(spaces)
            };
            first = false;
            let column = column_of(index);
            let place_of = |length: usize| Place::new(number, column, u32::try_from(length).unwrap_or(u32::MAX));
            match character_here {
                '\t' => {
                    // trace: D63. A tab can't be told from spaces.
                    return Err(Message::refused(place_of(1), "this line has a tab in it")
                        .with_why("spacing is written with spaces, since a tab can't be told from them."));
                }
                '\\' if characters.get(index + 1) == Some(&'\\') => {
                    // trace: D102, D208. `\\` starts a note: after `end`, naming the block it closes, and after a line
                    // that makes a name, giving its type. The parser refuses one anywhere else.
                    let mut rest: String = characters.get(index + 2..).unwrap_or(&[]).iter().collect();
                    // A comment after the note runs to the end of the line, as after any code.
                    if let Some(comment) = rest.find(" //") {
                        rest.truncate(comment);
                    }
                    let spaces_before = rest.chars().take_while(|&character| character == ' ').count();
                    let words: Vec<&str> = rest.split(' ').filter(|word| !word.is_empty()).collect();
                    let note = words.join(" ");
                    if spaces_before != 1 || rest.trim_start().len() != note.len() {
                        let note_column = column + 2;
                        self.mistakes.push(SpacingMistake {
                            line: number,
                            column: note_column,
                            actual: u32::try_from(spaces_before).unwrap_or(0),
                            wanted: 1,
                        });
                    }
                    let length = 2 + rest.len();
                    self.push(TokenKind::Note(note), place_of(length), gap);
                    index += length;
                }
                // trace: D161. `?` and a capitalised name is a generic procedure's type parameter, as `?Item`: a
                // type's name, `?` and all.
                '?' if characters.get(index + 1).is_some_and(char::is_ascii_uppercase) => {
                    let mut end = index + 1;
                    while characters.get(end).is_some_and(|&next| next.is_ascii_alphanumeric() || next == '_') {
                        end += 1;
                    }
                    let place = place_of(end - index);
                    word_token(slice(index + 1, end), place)?;
                    self.push(TokenKind::TypeName(slice(index, end)), place, gap);
                    index = end;
                }
                // trace: D194. The editor's cursor, read as a name, only when reading for suggestions.
                '\u{E000}' if self.reading == Reading::Cursor => {
                    self.push(TokenKind::Name(slice(index, index + 1)), place_of(1), gap);
                    index += 1;
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let mut end = index;
                    while characters.get(end).is_some_and(|&next| next.is_ascii_alphanumeric() || next == '_') {
                        end += 1;
                    }
                    let place = place_of(end - index);
                    let kind = word_token(slice(index, end), place)?;
                    self.push(kind, place, gap);
                    index = end;
                }
                '0'..='9' | '~' => {
                    let (kind, length) = number_token(number, (characters, &slice), index)?;
                    self.push(kind, place_of(length), gap);
                    index += length;
                }
                '"' => {
                    let mut end = index + 1;
                    loop {
                        match characters.get(end) {
                            None => {
                                return Err(Message::refused(
                                    place_of(end - index),
                                    "this text is never closed with `\"`",
                                ));
                            }
                            Some('"') => break,
                            // trace: D63, Unio D30. `\` makes the next character literal; the text is kept as
                            // written, and read with `cook_text`, so that `fmt` can tell `\{` from `{`.
                            Some('\\') => match characters.get(end + 1) {
                                Some('"' | '\\' | '{') => end += 1,
                                next => {
                                    // trace: D92. A habit from another language mustn't turn into a stray letter.
                                    let shown = next.map_or_else(String::new, ToString::to_string);
                                    return Err(Message::refused(
                                        Place::new(number, column_of(end), 2),
                                        format!("`\\{shown}` isn't something text can hold"),
                                    )
                                    .with_why(
                                        "in text, `\\` goes only before `\"`, `\\` or `{`; a line break is `{newln}` and a tab `{tab}`, so `\\n` isn't a new line in Lohk.",
                                    ));
                                }
                            },
                            Some('\t') => {
                                // trace: D92
                                return Err(Message::refused(
                                    Place::new(number, column_of(end), 1),
                                    "this text has a tab character in it",
                                )
                                .with_why("a tab can't be told from spaces, so a tab in text is written `{tab}`."));
                            }
                            Some(_) => {}
                        }
                        end += 1;
                    }
                    // The text is kept as written, `\` and all, so it's the script's own between the quotes.
                    self.push(TokenKind::Text(slice(index + 1, end)), place_of(end + 1 - index), gap);
                    index = end + 1;
                }
                _ => {
                    let next = characters.get(index + 1).copied();
                    let (symbol, length) = match (character_here, next) {
                        // trace: D63, Unio D74. A comment after a statement runs to the end of the line.
                        ('/', Some('/')) => {
                            // trace: D268. A comment can follow code inside an open bracket too.
                            match gap {
                                // trace: D91. One space before a `//` after code.
                                Gap::Spaces(actual) if actual != 1 => self.mistakes.push(SpacingMistake {
                                    line: number,
                                    column: column - actual,
                                    actual,
                                    wanted: 1,
                                }),
                                _ => {}
                            }
                            break;
                        }
                        ('|', Some('>')) => (Symbol::Slide, 2),
                        ('?', Some('?')) => (Symbol::QuestionQuestion, 2),
                        ('-', Some('>')) => (Symbol::Arrow, 2),
                        (':', Some(':')) => (Symbol::Path, 2),
                        ('=', _) => (Symbol::Equals, 1),
                        // trace: D237. `<-` puts a value into a name that can change; `a < -5` compares.
                        ('<', Some('-')) if characters.get(index + 2) != Some(&'>') => {
                            if let Some(message) = self.change_in_a_value(place_of(2), (characters, index)) {
                                return Err(message);
                            }
                            (Symbol::Change, 2)
                        }
                        // trace: D262. A type written as its plainest value in backticks, as it was until then.
                        ('`', _) => return Err(type_in_backticks(number, (characters, index))),
                        ('<', _) => {
                            // A `<` touching a type's name opens its blanks; any other `<` compares (Unio D17). One
                            // touching a procedure's name with `?` after it opens its type parameters (D161).
                            let touching_type = gap == Gap::Spaces(0)
                                && match self.current().last().map(|token| &token.kind) {
                                    Some(TokenKind::TypeName(_)) => true,
                                    Some(TokenKind::Name(_)) => characters.get(index + 1) == Some(&'?'),
                                    _ => false,
                                };
                            if touching_type {
                                self.type_depth += 1;
                                (Symbol::TypeOpen, 1)
                            } else {
                                (Symbol::Less, 1)
                            }
                        }
                        ('>', _) => {
                            if self.type_depth > 0 {
                                self.type_depth -= 1;
                                (Symbol::TypeClose, 1)
                            } else {
                                (Symbol::Greater, 1)
                            }
                        }
                        ('+', _) => (Symbol::Plus, 1),
                        ('-', _) => {
                            if self.after_value() {
                                (Symbol::Minus, 1)
                            } else {
                                (Symbol::Negate, 1)
                            }
                        }
                        ('*', Some('*')) => (Symbol::Power, 2),
                        ('*', _) => (Symbol::Star, 1),
                        ('^', _) => {
                            // trace: D108, D182. `^` has one job, after `::`; a power is `**`.
                            if !matches!(
                                self.current().last().map(|token| &token.kind),
                                Some(TokenKind::Symbol(Symbol::Path))
                            ) {
                                return Err(Message::refused(place_of(1), "`^` marks a handler that can jump, right after `::`")
                                    .with_why("`^` says a handler can `return`, `break` or `fail`, as `?? _::^give_up`; a power is written `**`, as `2 ** 3`."));
                            }
                            (Symbol::Caret, 1)
                        }
                        ('/', _) => (Symbol::Slash, 1),
                        ('&', _) => (Symbol::Ampersand, 1),
                        ('?', _) => (Symbol::Question, 1),
                        ('!', _) => (Symbol::Bang, 1),
                        ('(', _) => (Symbol::OpenRound, 1),
                        (')', _) => (Symbol::CloseRound, 1),
                        ('[', _) => (Symbol::OpenSquare, 1),
                        (']', _) => (Symbol::CloseSquare, 1),
                        ('{', _) => (Symbol::OpenCurly, 1),
                        ('}', _) => (Symbol::CloseCurly, 1),
                        (',', _) => (Symbol::Comma, 1),
                        (':', _) => (Symbol::Colon, 1),
                        ('.', _) => (Symbol::Dot, 1),
                        ('\'', _) => {
                            if !self.after_value() || gap == Gap::LineStart {
                                return Err(Message::refused(place_of(1), "this `'` has no value before it")
                                    .with_why("`'` reads a part of a value, as `goblin'hp`; text goes in double quotes, as `\"hi\"`."));
                            }
                            (Symbol::Part, 1)
                        }
                        (';', _) => {
                            // trace: D8, D180. A `;` ends a statement holding a slide, and does nothing else.
                            let after: String = characters.get(index + 1..).unwrap_or(&[]).iter().collect();
                            let ends_line = after.trim_start().is_empty() || after.trim_start().starts_with("//");
                            if !self.open_brackets.is_empty() || !ends_line {
                                return Err(Message::refused(place_of(1), "a `;` comes only at the end of a statement with two or more `|>`")
                                    .with_why("the end of a line ends a statement, and a `;` marks where one with two or more `|>` ends; two statements never share a line."));
                            }
                            if !self.holds_slide() {
                                let before: String =
                                    characters.get(..index - spaces as usize).unwrap_or(&[]).iter().collect();
                                return Err(Message::refused(place_of(1), "only a statement with two or more `|>` ends with `;`")
                                    .with_fix(format!("{before}{after}").trim_end().to_owned())
                                    .with_why("the end of a line ends a statement; a `;` marks where one with two or more `|>` ends, since `|>` points on."));
                            }
                            if spaces > 0 {
                                self.mistakes.push(SpacingMistake {
                                    line: number,
                                    column: column - spaces,
                                    actual: spaces,
                                    wanted: 0,
                                });
                            }
                            self.slide_ended = true;
                            index += 1;
                            continue;
                        }
                        ('$', _) => {
                            // trace: D7
                            return Err(Message::refused(place_of(1), "a name has no `$`")
                                .with_why("Lohk's names are plain words."));
                        }
                        (other, _) if !other.is_ascii() => {
                            // trace: D93, D284. Letters beyond plain English go only in text.
                            return Err(Message::refused(
                                place_of(1),
                                format!("`{other}` is beyond the plain English letters a script is written in"),
                            )
                            .with_why(
                                "outside text, a script is written in plain English letters, digits and symbols.",
                            ));
                        }
                        (other, _) => {
                            return Err(Message::refused(place_of(1), format!("`{other}` can't be read here"))
                                .with_why(format!(
                                    "`{other}` isn't one of Lohk's symbols, so it goes only inside a text."
                                )));
                        }
                    };
                    let place = place_of(length);
                    match symbol {
                        Symbol::OpenRound | Symbol::OpenSquare | Symbol::OpenCurly => {
                            let indentation = self.line_indentation;
                            self.open_brackets.push(OpenBracket { symbol, place, indentation });
                        }
                        Symbol::CloseRound | Symbol::CloseSquare | Symbol::CloseCurly => {
                            let wanted = match symbol {
                                Symbol::CloseRound => Symbol::OpenRound,
                                Symbol::CloseSquare => Symbol::OpenSquare,
                                _ => Symbol::OpenCurly,
                            };
                            match self.open_brackets.pop() {
                                Some(open) if open.symbol == wanted => {}
                                Some(OpenBracket { symbol: open, place: open_place, .. }) => {
                                    let closer = match open {
                                        Symbol::OpenRound => ")",
                                        Symbol::OpenSquare => "]",
                                        _ => "}",
                                    };
                                    return Err(Message::refused(
                                        place,
                                        format!(
                                            "`{}` closes nothing open here; the `{}` still open closes with `{closer}`",
                                            symbol.text(),
                                            open.text()
                                        ),
                                    )
                                    .with_because(format!("line {} opens it", open_place.line), open_place));
                                }
                                None => {
                                    return Err(Message::refused(
                                        place,
                                        format!("this `{}` closes nothing", symbol.text()),
                                    ));
                                }
                            }
                        }
                        _ => {}
                    }
                    self.push(TokenKind::Symbol(symbol), place, gap);
                    index += length;
                }
            }
        }
        Ok(())
    }

    /// trace: D106, D269, D270. How a statement's later line is indented: one level deeper than the line that opened the
    /// bracket it's inside, or like that line when it starts by closing it; a split slide's steps, one level deeper than
    /// the statement.
    fn check_carried(&self, number: u32, leading: usize, rest: &[char]) -> Result<(), Message> {
        let closes = matches!(rest.first(), Some(')' | ']' | '}'));
        let (wanted, what, why) = match self.open_brackets.last() {
            Some(open) if closes => (
                open.indentation,
                format!(
                    "this `{}` closes line {}'s `{}`, so it lines up with that line",
                    rest.first().unwrap_or(&'}'),
                    open.place.line,
                    open.symbol.text()
                ),
                "a closing bracket on its own line lines up with the line that opened it, as `end` does.",
            ),
            Some(open) => (
                open.indentation + 4,
                format!(
                    "this line is inside line {}'s `{}`, so it's indented {} spaces",
                    open.place.line,
                    open.symbol.text(),
                    open.indentation + 4
                ),
                "lines inside a bracket go one level, 4 spaces, deeper than the line that opened it.",
            ),
            None => (
                self.current_indentation + 4,
                format!(
                    "this line carries on a statement, so it's indented {} spaces, one level deeper than the statement's first line",
                    self.current_indentation + 4
                ),
                "a statement's later lines are indented one level, 4 spaces, deeper than its first.",
            ),
        };
        if u32::try_from(leading).ok() == Some(wanted) {
            return Ok(());
        }
        Err(Message::refused(Place::new(number, 1, u32::try_from(leading).unwrap_or(1).max(1)), what)
            .with_indentation_fix(wanted)
            .with_why(why))
    }

    /// trace: D237. A `<-` where a value is being worked out, with nothing between it and a number, as `if hp <-5`:
    /// it's two symbols run together there, so the fix puts them apart. Anywhere else `<-` changes a name.
    fn change_in_a_value(&self, place: Place, (characters, index): (&[char], usize)) -> Option<Message> {
        let changes = !matches!(
            self.current().first().map(|token| &token.kind),
            Some(TokenKind::Keyword(Keyword::If | Keyword::Elif | Keyword::While | Keyword::Return | Keyword::Instead))
        ) && self.open_brackets.is_empty();
        if changes || characters.get(index + 2).is_none_or(|&next| next == ' ') {
            return None;
        }
        let before: String = characters.get(..index).unwrap_or(&[]).iter().collect();
        let after: String = characters.get(index + 2..).unwrap_or(&[]).iter().collect();
        Some(
            Message::refused(place, "`<-` puts a value into a name, and nothing is changed here")
                .with_fix(format!("{} < -{after}", before.trim_end()))
                .with_why("`<` compares, with a space on each side; `<-`, written together, puts a value into a name."),
        )
    }
}

/// trace: D262. A type written as its plainest value in backticks, refused with every such type on the line written
/// by its name as the fix.
#[cold]
fn type_in_backticks(number: u32, (characters, index): (&[char], usize)) -> Message {
    let width = characters.iter().skip(index + 1).position(|&next| next == '`').map_or(1, |length| length + 2);
    let place = Place::new(number, column_of(index), u32::try_from(width).unwrap_or(1));
    let message = Message::refused(place, "a type is written by its name, not in backticks")
        .with_why("a type goes by its name, after ` : ` for what a name holds and `->` for what comes out, as `proc find(name : Text) -> Int`.");
    match super::backticks::by_name(&characters.iter().collect::<String>()) {
        Some(fixed) => message.with_fix(fixed),
        None => message,
    }
}

/// A word: a keyword, a name, or a type's name (D7, D24).
fn word_token(word: &str, place: Place) -> Result<TokenKind<'_>, Message> {
    // trace: D147
    if word == "_" {
        return Ok(TokenKind::Underscore);
    }
    let first = word.chars().next().unwrap_or('_');
    if first.is_ascii_uppercase() {
        if word.contains('_') {
            // trace: D93
            let fixed: String = word
                .split('_')
                .map(|part| {
                    let mut letters = part.chars();
                    letters
                        .next()
                        .map_or_else(String::new, |first| first.to_ascii_uppercase().to_string() + letters.as_str())
                })
                .collect();
            return Err(Message::refused(place, format!("a type's name has no `_`, so `{word}` is written `{fixed}`"))
                .with_why("a type's name joins its words with capitals, as `HighScore`."));
        }
        return Ok(TokenKind::TypeName(word));
    }
    if let Some(keyword) = Keyword::from_word(word) {
        return Ok(TokenKind::Keyword(keyword));
    }
    check_name_spelling(word, place)?;
    Ok(TokenKind::Name(word))
}

/// D24's spelling: lowercase English letters, digits, and `_` between words, starting with a letter.
///
/// # Errors
///
/// Returns a refusal saying which part of the spelling is wrong.
pub fn check_name_spelling(word: &str, place: Place) -> Result<(), Message> {
    // trace: D24
    // The usual name passes in one look at each letter; only a wrong one is looked at again, to say what's wrong.
    let bytes = word.as_bytes();
    let mut fine = bytes.first().is_some_and(u8::is_ascii_lowercase) && bytes.last() != Some(&b'_');
    let mut after_underscore = false;
    for &byte in bytes {
        let underscore = byte == b'_';
        fine &= byte.is_ascii_lowercase() || byte.is_ascii_digit() || (underscore && !after_underscore);
        after_underscore = underscore;
    }
    if fine {
        return Ok(());
    }
    let why = "a name is lowercase letters, digits, and `_` between words, starting with a letter.";
    let problem = if word.is_empty() {
        Some("is empty")
    } else if word.starts_with('_') {
        Some("starts with `_`")
    } else if word.starts_with(|character: char| character.is_ascii_digit()) {
        Some("starts with a digit")
    } else if word.ends_with('_') {
        Some("ends with `_`")
    } else if word.contains("__") {
        Some("has two `_` in a row")
    } else if word.chars().any(|character| character.is_ascii_uppercase()) {
        Some("has a capital letter")
    } else if word
        .chars()
        .any(|character| !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'))
    {
        Some("has a character that isn't a lowercase letter, a digit or `_`")
    } else {
        None
    };
    match problem {
        Some(problem) => Err(Message::refused(place, format!("the name `{word}` {problem}")).with_why(why)),
        None => Ok(()),
    }
}

/// trace: D255. A number's text without the `_` between its groups of three digits, which are only spelling.
#[must_use]
pub fn plain_digits(written: &str) -> std::borrow::Cow<'_, str> {
    if written.contains('_') { written.replace('_', "").into() } else { written.into() }
}

/// trace: D255. Whole digits with `_` between groups of three, counted from their end.
fn in_threes(digits: &str) -> String {
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('_');
        }
        grouped.push(digit);
    }
    grouped
}

/// A number: digits, `_` between groups of three (D255), a point for a `BinRat` (Unio D180) and `~` in front of an
/// inexact one (Unio D155).
fn number_token<'a>(
    number: u32,
    (characters, slice): (&[char], &dyn Fn(usize, usize) -> &'a str),
    start: usize,
) -> Result<(TokenKind<'a>, usize), Message> {
    let approximate = characters.get(start) == Some(&'~');
    let digits_start = if approximate { start + 1 } else { start };
    let mut end = digits_start;
    while characters.get(end).is_some_and(|next| next.is_ascii_digit() || (*next == '_' && end > digits_start)) {
        end += 1;
    }
    let whole_end = end;
    let mut is_bin_rat = false;
    if characters.get(end) == Some(&'.') && characters.get(end + 1).is_some_and(char::is_ascii_digit) {
        is_bin_rat = true;
        end += 1;
        while characters.get(end).is_some_and(char::is_ascii_digit) {
            end += 1;
        }
        if characters.get(end) == Some(&'_') && characters.get(end + 1).is_some_and(char::is_ascii_digit) {
            return Err(Message::not_designed_yet(
                Place::new(number, column_of(end), 1),
                "a `_` behind a number's point",
            ));
        }
    }
    let whole = slice(digits_start, whole_end);
    if whole.contains('_') && !characters.get(whole_end).is_some_and(char::is_ascii_alphabetic) {
        let digits = plain_digits(whole);
        let grouped = in_threes(&digits);
        if grouped != whole {
            let line: String = characters.iter().collect();
            let before: String = characters.iter().take(digits_start).collect();
            let after = line.get(before.len() + whole.len()..).unwrap_or("");
            let place = Place::new(number, column_of(digits_start), u32::try_from(whole.len()).unwrap_or(1));
            return Err(Message::refused(place, "`_` splits a number into groups of three digits")
                .with_fix(format!("{before}{grouped}{after}"))
                .with_why("the groups are counted leftwards from the number's end or its point, as `1_000_000`, so every number is split one way."));
        }
    }
    let length = end - start;
    let place = Place::new(number, column_of(start), u32::try_from(length).unwrap_or(u32::MAX));
    let text = slice(digits_start, end);
    if characters.get(end).is_some_and(|&next| next.is_ascii_alphabetic() || next == '_') {
        // The fix puts a space before the letters, since a unit after its number is what it almost always is (D112).
        let before: String = characters.iter().take(end).collect();
        let after: String = characters.iter().skip(end).take_while(|&&character| character != '\n').collect();
        return Err(Message::refused(place, "a letter comes right after this number")
            .with_fix(format!("{before} {}", after.trim_end_matches('\r')))
            .with_why("a unit is written after its number with a space, as `2 secs`."));
    }
    if end == digits_start {
        return Err(Message::refused(place, "`~` goes in front of a number with a point, as in `~0.1`"));
    }
    let whole_part: &str = text.split('.').next().unwrap_or("");
    if whole_part.len() > 1 && whole_part.starts_with('0') {
        // trace: D93
        let trimmed = whole_part.trim_start_matches('0');
        let shown = if trimmed.is_empty() { "0" } else { trimmed };
        return Err(Message::refused(place, format!("a number has no leading zero, so this is written `{shown}`"))
            .with_why("a number is written without zeros in front, as `7`, not `007`."));
    }
    if is_bin_rat {
        Ok((TokenKind::BinRat { text, approximate }, length))
    } else if approximate {
        Err(Message::refused(place, "`~` goes in front of a number with a point, as in `~0.1`")
            .with_why("only a number written with a point (`BinRat`, IEEE 754 binary64) can be inexact."))
    } else {
        Ok((TokenKind::Int(text), length))
    }
}

/// What a text holds, from how it's written: `\` makes the next character literal (D63, Unio D30).
#[must_use]
pub fn cook_text(written: &str) -> String {
    let mut text = String::with_capacity(written.len());
    let mut characters = written.chars();
    while let Some(character) = characters.next() {
        if character == '\\' {
            text.extend(characters.next());
        } else {
            text.push(character);
        }
    }
    text
}

/// Checks the spaces between a statement's tokens, with the mistakes already found on its lines.
///
/// Spacing is fixed, as Unio's table has it (D63, Unio D98). Every mistake on a line makes one message, with a `^`
/// under each gap and the whole corrected line as the fix (Unio D100).
fn check_spacing(
    tokens: &[Token],
    found: &[SpacingMistake],
    (source, lines_before): (&str, u32),
    description: bool,
) -> Result<(), Message> {
    let mut mistakes = if found.is_empty() { Vec::new() } else { found.to_vec() };
    for (index, pair) in tokens.windows(2).enumerate() {
        let [before, after] = pair else { continue };
        let Gap::Spaces(actual) = after.gap else {
            continue;
        };
        // trace: D228, D262. The space before a `:` is the parser's to check, which knows what the `:` is for.
        if matches!(after.kind, TokenKind::Symbol(Symbol::Colon)) {
            continue;
        }
        // Only a name, a `^` or a `*` before the gap can make it one of the special ones below (D140).
        if !matches!(before.kind, TokenKind::Name(_) | TokenKind::Symbol(Symbol::Caret | Symbol::Star))
            && !matches!(after.kind, TokenKind::Symbol(Symbol::OpenCurly))
            && actual == wanted_spaces(&before.kind, &after.kind)
        {
            continue;
        }
        // `div.floor` and its like are operators, with a space on each side like any other (Unio D70, D98).
        let after_operator = ends_with_rounding(tokens.get(..=index).unwrap_or(&[]));
        // trace: D87, D228. `labels.any_order { … }` keeps the space `labels { … }` has.
        let after_labels = index == 2
            && matches!(after.kind, TokenKind::Symbol(Symbol::OpenCurly))
            && matches!(tokens.first().map(|token| &token.kind), Some(TokenKind::Keyword(Keyword::Labels)));
        // trace: D110, D167, D232, D276. `handles { … }`, a handler group's first line, `meets { … }`, a record's or a
        // `one_of`'s, and `uses { … }`, a script's, are spaced as `labels { … }` is.
        let after_handles = index == 0
            && matches!(after.kind, TokenKind::Symbol(Symbol::OpenCurly))
            && matches!(&before.kind, TokenKind::Name(word) if matches!(*word, "handles" | "meets" | "uses")
                || (description && *word == "scripts"));
        // trace: D231, D276. A `{` after a name lists a case's parts, touching it, or what's taken out of a script; the
        // parser knows which it reads, and checks the space there.
        if matches!(after.kind, TokenKind::Symbol(Symbol::OpenCurly))
            && matches!(before.kind, TokenKind::Name(_))
            && !after_labels
            && !after_handles
        {
            continue;
        }
        // trace: D172. On a `for` line, `from`, `to`, `before` and `step_by` stand apart from what follows them.
        let after_counting_word =
            matches!(tokens.first().map(|token| &token.kind), Some(TokenKind::Keyword(Keyword::For)))
                && index >= 2
                && matches!(before.kind, TokenKind::Name("from" | "to" | "before" | "step_by"));
        // trace: D110, D182. `_::^give_up` marks a handler that can jump, with the `^` against its name; a `*` there
        // is refused as it's read, so its spacing is the same.
        let jump_mark = index >= 1
            && matches!(before.kind, TokenKind::Symbol(Symbol::Caret | Symbol::Star))
            && matches!(tokens.get(index - 1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Path)));
        let wanted = if jump_mark {
            0
        } else if after_operator || after_labels || after_handles || after_counting_word {
            1
        } else {
            wanted_spaces(&before.kind, &after.kind)
        };
        if actual != wanted {
            mistakes.push(SpacingMistake {
                line: before.place.line,
                column: before.place.column + before.place.width,
                actual,
                wanted,
            });
        }
    }
    let Some(line) = mistakes.iter().map(|mistake| mistake.line).min() else { return Ok(()) };
    mistakes.retain(|mistake| mistake.line == line);
    mistakes.sort_by_key(|mistake| mistake.column);
    let written = physical_lines(source).nth(line.saturating_sub(1 + lines_before) as usize).unwrap_or("");
    let mut corrected: Vec<char> = written.chars().collect();
    // The gaps are put right from the line's end backwards, so the places of the earlier ones stay true.
    for mistake in mistakes.iter().rev() {
        let start = (mistake.column.saturating_sub(1) as usize).min(corrected.len());
        let end = (start + mistake.actual as usize).min(corrected.len());
        corrected.splice(start..end, std::iter::repeat_n(' ', mistake.wanted as usize));
    }
    let mut places = mistakes.iter().map(|mistake| Place::new(mistake.line, mistake.column, mistake.actual.max(1)));
    let first = places.next().unwrap_or_default();
    Err(Message::refused(first, "this line's spacing isn't the fixed spacing")
        .concerning(crate::message::Concern::Spacing)
        .with_more_places(places.collect())
        .with_fix(corrected.into_iter().collect::<String>())
        .with_why(
            "spacing is fixed, so every script reads alike: one space around operators and after `,` and `:`, and \
             none inside brackets or at a line's end.",
        ))
}

/// Whether the tokens end with `div.floor`, `div.trunc`, `rem.floor` or `rem.trunc` (Unio D70, D71).
fn ends_with_rounding(tokens: &[Token]) -> bool {
    let [.., word, dot, rounding] = tokens else { return false };
    matches!(word.kind, TokenKind::Keyword(Keyword::Div | Keyword::Rem))
        && matches!(dot.kind, TokenKind::Symbol(Symbol::Dot))
        && matches!(&rounding.kind, TokenKind::Name(name) if *name == "floor" || *name == "trunc")
}

fn wanted_spaces(before: &TokenKind, after: &TokenKind) -> u32 {
    use Symbol::{
        CloseCurly, CloseRound, CloseSquare, Colon, Comma, Dot, Negate, OpenCurly, OpenRound, OpenSquare, Part,
        Question, TypeClose, TypeOpen,
    };
    if let TokenKind::Symbol(
        Comma | Colon | CloseRound | CloseSquare | CloseCurly | Dot | Part | Question | TypeOpen | TypeClose,
    ) = after
    {
        return 0;
    }
    if let TokenKind::Symbol(OpenRound | OpenSquare | OpenCurly | Dot | Part | TypeOpen | Negate | Symbol::Path) =
        before
    {
        return 0;
    }
    // trace: D110, D179, Unio D43. A group's name or `_` touches its `::`.
    if matches!(after, TokenKind::Symbol(Symbol::Path)) {
        return u32::from(
            !matches!(before, TokenKind::Underscore) && !matches!(before, TokenKind::Name(name) if *name != "include"),
        );
    }
    let touches_brackets = matches!(
        before,
        TokenKind::Name(_)
            | TokenKind::Underscore
            | TokenKind::TypeName(_)
            | TokenKind::Text(_)
            | TokenKind::Symbol(TypeClose | CloseSquare | CloseRound | CloseCurly)
    );
    match after {
        // A call's `(` touches the procedure's name; a grouping `(` stands apart.
        TokenKind::Symbol(OpenRound)
            if matches!(before, TokenKind::Name(_) | TokenKind::TypeName(_) | TokenKind::Symbol(TypeClose)) =>
        {
            0
        }
        // The `[` of items reached and settings touches what it follows (D228).
        TokenKind::Symbol(OpenSquare) if touches_brackets => 0,
        // So does the `{` of building a record or a case, and of a case's parts, as `Enemy{…}` and `case hurt{…}`
        // (D228, D231). A list's `{` after a word stands apart, as `labels {…}` and `= {1, 2}`.
        TokenKind::Symbol(OpenCurly) if matches!(before, TokenKind::Name(_) | TokenKind::TypeName(_)) => 0,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::MessageKind;

    fn kinds(source: &str) -> Vec<TokenKind<'_>> {
        lex(source).map(|lexed| lexed.tokens.into_iter().map(|token| token.kind).collect()).unwrap_or_default()
    }

    // trace: D8
    #[test]
    fn d08_a_line_carries_on_inside_an_open_bracket() {
        let lines = lex("total = (first +\n    second)\nmut x <- 1\n").unwrap_or_default();
        assert_eq!(lines.lines.len(), 2);
    }

    // trace: D24
    #[test]
    fn d24_names_and_types() {
        assert_eq!(
            kinds("mut target <- Enemy"),
            vec![
                TokenKind::Keyword(Keyword::Mut),
                TokenKind::Name("target"),
                TokenKind::Symbol(Symbol::Change),
                TokenKind::TypeName("Enemy"),
            ]
        );
        assert!(lex("getService <- 3").is_err());
        assert!(lex("hp__max <- 3").is_err());
    }

    #[test]
    fn d16_negating_and_subtracting() {
        assert_eq!(
            kinds("a - -1"),
            vec![
                TokenKind::Name("a"),
                TokenKind::Symbol(Symbol::Minus),
                TokenKind::Symbol(Symbol::Negate),
                TokenKind::Int("1"),
            ]
        );
    }

    // trace: D63
    #[test]
    fn d63_spacing_mistakes_are_refused_with_the_line_put_right() {
        let message = lex("a=1+2 ").err();
        assert_eq!(message.as_ref().map(|message| message.kind), Some(MessageKind::Refused));
        assert_eq!(message.and_then(|message| message.fix.clone()).as_deref(), Some("a = 1 + 2"));
        let message = lex("show_msg( \"three\" )").err();
        assert_eq!(message.and_then(|message| message.fix.clone()).as_deref(), Some("show_msg(\"three\")"));
    }

    // trace: D63
    #[test]
    fn d63_comments_blank_lines_and_line_endings() {
        assert_eq!(kinds("// hi\na = 1 // one\r\n"), kinds("a = 1"));
        assert_eq!(kinds("comment old\n    broken ((( stuff\n\n\n\tend\nend\na = 1"), kinds("a = 1"));
        assert_eq!(kinds("/// Doubles.\nproc double(n)"), kinds("proc double(n)"));
        let kind = |source: &str| lex(source).err().map(|message| message.kind);
        assert_eq!(kind("a <- 1\n\n\nb <- 2"), Some(MessageKind::Refused));
        assert_eq!(kind("a = 1\n\nb = 2"), None);
        assert_eq!(kind("/// Nothing after."), Some(MessageKind::Refused));
        assert_eq!(kind("comment never\na <- 1"), Some(MessageKind::Refused));
        assert_eq!(kind("\ta = 1"), Some(MessageKind::Refused));
        assert_eq!(kind("a = 1 \r b"), Some(MessageKind::NotDesignedYet));
        // trace: D91, D106, Unio D145
        assert_eq!(kind("x <- 1// hi"), Some(MessageKind::Refused));
        assert_eq!(kind("total = (1 +\n    // the second\n    2)"), None);
        assert_eq!(kind("total <- (1 +\n        2)"), Some(MessageKind::Refused));
        assert_eq!(kind("    // misplaced\nx <- 1"), Some(MessageKind::Refused));
        assert_eq!(kind("if x\n    y = 1\n    // the end of the way\nend"), None);
    }

    // trace: D102
    #[test]
    fn d102_an_end_may_carry_a_note() {
        assert_eq!(kinds("end \\\\ if"), vec![TokenKind::Keyword(Keyword::End), TokenKind::Note("if".into())]);
        assert_eq!(
            kinds("end \\\\ proc on_hit // done"),
            vec![TokenKind::Keyword(Keyword::End), TokenKind::Note("proc on_hit".into())]
        );
        assert_eq!(
            kinds("x = 1 \\\\ Int"),
            vec![
                TokenKind::Name("x"),
                TokenKind::Symbol(Symbol::Equals),
                TokenKind::Int("1"),
                TokenKind::Note("Int".into())
            ]
        );
        assert_eq!(kinds("comment old\n    stuff\nend \\\\ comment old\na = 1"), kinds("a = 1"));
        assert!(lex("comment old\n    stuff\nend \\\\ comment other\n").is_err());
    }

    // trace: D237. `<-` changes a name, spaced on each side; `a < -5` compares, and a comparison's `<-5` is told so.
    #[test]
    fn d237_an_arrow_changes_and_a_less_than_compares() {
        assert_eq!(kinds("hp <- 5").get(1), Some(&TokenKind::Symbol(Symbol::Change)));
        assert_eq!(kinds("hp < -5").get(1), Some(&TokenKind::Symbol(Symbol::Less)));
        let fix = |source: &str| lex(source).err().and_then(|message| message.fix.clone()).unwrap_or_default();
        assert_eq!(fix("hp <-5"), "hp <- 5");
        assert_eq!(fix("hp<-5"), "hp <- 5");
        assert_eq!(fix("if hp <-5"), "if hp < -5");
    }

    // trace: D63
    #[test]
    fn d63_a_backslash_makes_the_next_character_literal() {
        assert_eq!(cook_text(r#"She said \"hi\" and \\ left \{"#), "She said \"hi\" and \\ left {");
        // trace: D92
        let kind = lex(r#"a <- "new\nline""#).err().map(|message| message.kind);
        assert_eq!(kind, Some(MessageKind::Refused));
    }
}
