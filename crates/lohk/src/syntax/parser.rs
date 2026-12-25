//! Reading lines of tokens into a syntax tree.
//!
//! Blocks have no `:` on their opening line (D9), a body indented one level deeper, and a bare `end` at the opening
//! line's depth, which may carry a checked note naming its block (D20, D102).

use super::lexer::{Gap, Keyword, Line, Symbol, Token, TokenKind, lex};
use super::spare::SpareLists;
use super::tree::{
    Assign, BinaryOperator, Block, CaseDeclaration, Conversion, DefaultDeclaration, DescribedDoor, DescriptionTree,
    Entry, Expression, ExpressionKind, Fallback, FieldDeclaration, Handler, HandlerGroup, HandlerUse, Handles, Item,
    Kinds, LabelDeclaration, Marker, MatchCase, OneOfDeclaration, OtherwiseCase, Parameter, PositionKind, PrefixGroup,
    Procedure, RecordDeclaration, RequirementDeclaration, Script, Settings, SlideStep, Statement, StatementKind, Taken,
    TypeExpression, TypeParameter, UnaryOperator, UnitGroup, UnitMember, UnitName, UnitSize, UnitWritten, UsedFile,
    Word,
};
use crate::message::{Message, Place};

/// One level of indentation. Lohk's own size isn't decided (the standard, chapter 2); every test and example uses
/// Unio's four spaces (Unio D10), so that's what's read, and anything else stops as not designed yet.
const LEVEL: u32 = 4;

/// How deep blocks and expressions may nest. Deeper ones would need more of the host's stack than Lohk may safely
/// take (Building rule 1), so they stop as not built yet.
const MAX_BLOCK_DEPTH: u32 = 48;
const MAX_EXPRESSION_DEPTH: u32 = 160;

struct Parser<'a> {
    lines: Vec<Line>,
    /// Every token of the script, which the lines are runs of (D140).
    tokens: Vec<Token<'a>>,
    /// The script as written, for fixes that show a whole line put right.
    source: &'a str,
    /// How many lines the script's files before this one have (D277).
    lines_before: u32,
    line_index: usize,
    /// Where the current line's tokens start and end in `tokens`, kept as the line changes.
    line_start: usize,
    line_end: usize,
    /// The index of the next token in the current line.
    position: usize,
    next_id: u32,
    block_depth: u32,
    expression_depth: u32,
    /// A value already read, with an operator after it, for the next operand to give (D140).
    pending: Option<Expression<'a>>,
    /// Lists kept from scripts read before on this thread, for this one's tree (D140).
    spare: SpareLists,
    /// How many whole expressions are being read, one inside another.
    nesting: u32,
    /// The nesting at which a bare `to` ends a value rather than measuring it: a `for` line's own (D172).
    to_ends_at: Option<u32>,
    /// Each `end` read, by its line, with the note that names its block, for an editor that writes it (D102, D208).
    end_notes: Vec<(u32, &'static str, std::borrow::Cow<'a, str>)>,
    /// Each block's first line and its `end`'s, for an editor's outline and folding.
    block_lines: Vec<(u32, u32)>,
    /// trace: D194. Reading for an editor's cursor: the words that can stand on the cursor's line, when it's on a
    /// line of its own where only a block's closers can, as `end` or `elif`.
    cursor_closers: Option<Vec<&'static str>>,
    /// The depths of the `if`s whose `else` is being read, which no `elif` or `else` can follow.
    in_else: Vec<u32>,
    /// Reading for an editor's cursor, where a block whose `end` isn't written yet counts as closed where its body
    /// ends (D194).
    cursor: bool,
}

/// Where a type is written, and how (D262, D265).
const TYPE_PLACES: &str = "a type stands after ` : ` for what a name holds, and after `->` for what comes out, as `proc heal(hp : Int, by : Int) -> Int`.";
/// Why the `{` of a case's or a record's parts touches its name (D228, D231).
const TOUCHING: &str =
    "the `{` of a record's or a case's parts touches its name, as `hurt{amount}`; a list's stands apart.";
/// The `\\` note after a line that makes a name, giving its type, and where it is (D208).
type TypeNote = Option<Box<(String, Place)>>;

/// What a block's body ran into: the line that isn't part of it.
struct Opener<'a> {
    word: &'static str,
    place: Place,
    indentation: u32,
    /// What the note after its `end` says, when one is written: what the block is, with its name (D102).
    note: Note<'a>,
}

/// An `end`'s note, as what it starts with and the block's name after it, put together only when it's shown (D102).
struct Note<'a> {
    start: &'static str,
    name: std::borrow::Cow<'a, str>,
}

impl<'a> Note<'a> {
    fn new(start: &'static str, name: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        Note { start, name: name.into() }
    }

    /// Whether a written note is this one.
    fn is(&self, written: &str) -> bool {
        written.strip_prefix(self.start) == Some(&*self.name)
    }
}

impl std::fmt::Display for Note<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}{}", self.start, self.name)
    }
}

/// A line indented by anything but 4 spaces a level is refused, with the line indented right as the fix (D63, Unio
/// D10).
#[cold]
fn wrong_indentation(line: &Line, wanted: u32) -> Message {
    Message::refused(
        Place::new(line.place.line, 1, line.indentation.max(1)),
        format!("this line is indented {} spaces, where its block's body is indented {wanted}", line.indentation),
    )
    .with_indentation_fix(wanted)
    .with_why("one level of indentation is 4 spaces.")
}

/// Reads a script's text into its syntax tree.
///
/// # Errors
///
/// Returns the first thing that can't be read, as a message.
pub fn parse(source: &str) -> Result<Script<'_>, Message> {
    parse_lexed(source, lex(source)?, false, (0, 0))
}

/// trace: D277. Reads one file of a script in several, its places counted on from the `lines_before` in the files before it,
/// and its expressions from `first_id`, so nothing in one file is taken for something in another.
///
/// # Errors
///
/// As [`parse`].
pub fn parse_after(source: &str, lines_before: u32, first_id: u32) -> Result<Script<'_>, Message> {
    parse_lexed(source, super::lexer::lex_after(source, lines_before)?, false, (lines_before, first_id))
}

/// trace: D194. Reads a script holding [`super::lexer::CURSOR`] where an editor's cursor is, so the checker can say
/// what can stand there: as [`parse`], with the cursor read as a name, or as a type where one goes, and a line holding
/// only the cursor where only a block's closers can stand noted in [`Script::cursor_closers`] and passed over. `first_id` is
/// how many expressions the files it uses have (D277).
///
/// # Errors
///
/// As [`parse`].
pub fn parse_for_cursor(source: &str, first_id: u32) -> Result<Script<'_>, Message> {
    parse_lexed(source, super::lexer::lex_for_cursor(source)?, true, (0, first_id))
}

fn parse_lexed<'a>(
    source: &'a str,
    lexed: super::lexer::Lexed<'a>,
    cursor: bool,
    (lines_before, first_id): (u32, u32),
) -> Result<Script<'a>, Message> {
    let mut parser = Parser {
        lines: lexed.lines,
        tokens: lexed.tokens,
        source,
        lines_before: 0,
        line_index: 0,
        line_start: 0,
        line_end: 0,
        position: 0,
        next_id: 0,
        block_depth: 0,
        expression_depth: 0,
        pending: None,
        spare: SpareLists::take(),
        nesting: 0,
        to_ends_at: None,
        end_notes: Vec::new(),
        block_lines: Vec::new(),
        cursor_closers: None,
        in_else: Vec::new(),
        cursor: false,
    };
    parser.cursor = cursor;
    parser.lines_before = lines_before;
    parser.next_id = first_id;
    parser.enter_line();
    let uses = parser.uses()?;
    let mut items = parser.spare.items();
    let mut private = Vec::new();
    while parser.line_index < parser.lines.len() {
        let indentation = parser.indentation();
        if indentation != 0 {
            return Err(Message::refused(parser.line_place(), "this line is indented, but it isn't inside a block")
                .with_why("only a block's body is indented."));
        }
        if parser.first_keyword() == Some(Keyword::Priv) {
            parser.private_mark()?;
            private.push(items.len());
        }
        items.push(parser.item()?);
    }
    let expression_count = parser.next_id;
    super::lexer::keep(parser.tokens, parser.lines);
    parser.spare.give_back();
    let end_notes = parser.end_notes.drain(..).map(|(line, start, name)| (line, format!("{start}{name}"))).collect();
    let cursor_closers = parser.cursor_closers.take();
    let block_lines = std::mem::take(&mut parser.block_lines);
    Ok(Script { items, uses, private, lines_before, expression_count, source, end_notes, cursor_closers, block_lines })
}

/// Reads a host's description of its doors, a `.d.lohk` file (D189 to D192): its `scripts { … }` line first, then
/// its doors, each a procedure's first line with no body (D190), its narrowings in `kinds.proc` blocks, whose procedures have none
/// either, and its records, `one_of`s and unit groups, as a script writes them.
///
/// # Errors
///
/// Returns the first thing that can't be read, or that has no place in a description, as a message.
pub fn parse_description(source: &str) -> Result<DescriptionTree<'_>, Message> {
    let lexed = super::lexer::lex_description(source)?;
    let mut parser = Parser {
        lines: lexed.lines,
        tokens: lexed.tokens,
        source,
        lines_before: 0,
        line_index: 0,
        line_start: 0,
        line_end: 0,
        position: 0,
        next_id: 0,
        block_depth: 0,
        expression_depth: 0,
        pending: None,
        spare: SpareLists::take(),
        nesting: 0,
        to_ends_at: None,
        end_notes: Vec::new(),
        block_lines: Vec::new(),
        cursor_closers: None,
        in_else: Vec::new(),
        cursor: false,
    };
    parser.enter_line();
    let scripts = parser.description_scripts()?;
    let mut doors = Vec::new();
    let mut items = Vec::new();
    while parser.line_index < parser.lines.len() {
        if parser.indentation() != 0 {
            return Err(Message::refused(parser.line_place(), "this line is indented, but it isn't inside a block")
                .with_why("only a block's body is indented."));
        }
        match parser.first_keyword() {
            Some(Keyword::Proc) => {
                let mut opener = parser.opener("proc");
                let procedure = parser.procedure_written(false, true)?;
                let (labels, pauses) = parser.door_extras(0)?;
                // trace: D213. A door closes with `end`, as a procedure with an empty body.
                let name: String = procedure.path.iter().map(|word| word.text).collect::<Vec<_>>().join(".");
                opener.note = Note::new("proc ", name);
                parser.end_of(&opener)?;
                doors.push(DescribedDoor { procedure: Procedure { labels, ..procedure }, pauses });
            }
            Some(Keyword::Kinds) => doors.extend(parser.described_kinds()?),
            Some(Keyword::Record | Keyword::OneOf) => items.push(parser.item()?),
            _ if parser.at_unit_group() => items.push(parser.item()?),
            _ => {
                return Err(Message::refused(
                    parser.line_place(),
                    "a description of doors holds only doors, types and unit groups",
                )
                .with_why("a `.d.lohk` file describes what a host opens to its scripts: each door as a procedure's first line, and its records, `one_of`s and unit groups; it's never run."));
            }
        }
    }
    super::lexer::keep(parser.tokens, parser.lines);
    parser.spare.give_back();
    Ok(DescriptionTree { scripts, doors, items })
}

impl<'a> Parser<'a> {
    /// trace: D192. A description's first line: `scripts { … }`, the paths of the scripts whose doors it describes.
    fn description_scripts(&mut self) -> Result<Vec<(String, Place)>, Message> {
        let starts_right = matches!(self.peek_kind(), Some(TokenKind::Name("scripts")));
        if !starts_right {
            return Err(Message::refused(self.line_place(), "a description of doors starts with its `scripts { … }` line")
                .with_why("a `.d.lohk` file's first line lists the scripts whose doors it describes, as `scripts {\"enemies/*.lohk\"}`, counted from its own folder, with `*` for any name."));
        }
        self.advance();
        self.open_list("a description's scripts")?;
        let mut scripts = Vec::new();
        loop {
            match self.peek() {
                Some(Token { kind: TokenKind::Text(text), place, .. }) => {
                    scripts.push((super::lexer::cook_text(text), *place));
                    self.advance();
                }
                _ => return Err(self.unexpected("a script's path in quotes")),
            }
            if !self.another(Symbol::CloseCurly)? {
                break;
            }
        }
        self.expect_symbol(Symbol::CloseCurly)?;
        self.end_line()?;
        Ok(scripts)
    }

    /// Whether the line opens a `group.unit` (D123).
    fn at_unit_group(&self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Name("group")))
            && matches!(self.peek_at(2).map(|token| &token.kind), Some(TokenKind::Name("unit")))
    }

    /// trace: D190, D41, D52, D210, D213. The rest of a door's description: its `labels` line, and `pauses` when it
    /// can pause, each one level deeper than `indentation`, the first line's own.
    fn door_extras(&mut self, indentation: u32) -> Result<(Vec<LabelDeclaration<'a>>, bool), Message> {
        let mut labels = Vec::new();
        let mut pauses = false;
        while self.line().is_some_and(|line| line.indentation == indentation + LEVEL) {
            if self.first_keyword() == Some(Keyword::Labels) && labels.is_empty() {
                self.advance();
                self.open_list("`labels`")?;
                loop {
                    let parameter = self.expect_name("a parameter's name")?;
                    self.expect_keyword(Keyword::As)?;
                    let label = self.expect_name("a label")?;
                    labels.push(LabelDeclaration { parameter, label });
                    if !self.another(Symbol::CloseCurly)? {
                        break;
                    }
                }
                self.expect_symbol(Symbol::CloseCurly)?;
                self.end_line()?;
            } else if matches!(self.peek_kind(), Some(TokenKind::Name("pauses"))) && !pauses {
                self.advance();
                self.end_line()?;
                pauses = true;
            } else if self.first_keyword() == Some(Keyword::Defaults) {
                // D210 lets a door's description have one; a host has no way yet to give a door a default.
                return Err(Message::not_built_yet(self.line_place(), "a door's `defaults` line (D210) isn't"));
            } else {
                return Err(Message::refused(self.line_place(), "a door has only its description: its `labels` line and `pauses`, then `end`")
                    .with_why("a door's code is the host's own, so its `.d.lohk` description has its first line, the labels its calls write, whether it can pause, and an `end` with nothing before it (D210, D213)."));
            }
        }
        Ok((labels, pauses))
    }

    /// trace: D43, D190, D252. `kinds.proc word` in a description: its procedures' first lines, each with no body.
    fn described_kinds(&mut self) -> Result<Vec<DescribedDoor<'a>>, Message> {
        let mut opener = self.opener("kinds");
        self.expect_keyword(Keyword::Kinds)?;
        self.expect_symbol(Symbol::Dot)?;
        self.expect_keyword(Keyword::Proc)?;
        let word = self.expect_name("the word these are kinds of")?;
        opener.note = Note::new("kinds.proc ", word.text);
        self.end_line()?;
        let mut doors = Vec::new();
        while self.in_body(&opener)? {
            if !matches!(self.peek_kind(), Some(TokenKind::Name(_))) {
                return Err(Message::refused(self.line_place(), "a `kinds.proc` block holds only procedures")
                    .with_why(
                        "`kinds.proc` holds a word and its kinds, each a procedure, as `spawn` and `spawn.boss`.",
                    ));
            }
            self.block_depth += 1;
            let mut member = self.opener("proc");
            let procedure = self.procedure_written(true, true)?;
            let (labels, pauses) = self.door_extras(opener.indentation + LEVEL)?;
            // trace: D213. Each member closes with its own `end`; its note is its own name (D102).
            let name: String = procedure.path.iter().map(|word| word.text).collect::<Vec<_>>().join(".");
            member.note = Note::new("", name);
            self.end_of(&member)?;
            self.block_depth -= 1;
            doors.push(DescribedDoor { procedure: Procedure { labels, ..procedure }, pauses });
        }
        self.end_of(&opener)?;
        Ok(doors)
    }

    // ---- tokens ----

    fn line(&self) -> Option<&Line> {
        self.lines.get(self.line_index)
    }

    fn indentation(&self) -> u32 {
        self.line().map_or(0, |line| line.indentation)
    }

    fn line_place(&self) -> Place {
        self.line().map_or(Place::default(), |line| line.place)
    }

    /// Notes where the current line's tokens are, once it's the current line.
    fn enter_line(&mut self) {
        (self.line_start, self.line_end) = self.line().map_or((0, 0), |line| (line.start as usize, line.end as usize));
        self.position = 0;
    }

    fn peek(&self) -> Option<&Token<'a>> {
        self.peek_at(0)
    }

    fn peek_at(&self, offset: usize) -> Option<&Token<'a>> {
        let index = self.line_start + self.position + offset;
        if index < self.line_end { self.tokens.get(index) } else { None }
    }

    fn peek_kind(&self) -> Option<&TokenKind<'a>> {
        self.peek().map(|token| &token.kind)
    }

    fn at_symbol(&self, symbol: Symbol) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Symbol(found)) if *found == symbol)
    }

    fn at_keyword(&self, keyword: Keyword) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Keyword(found)) if *found == keyword)
    }

    fn first_keyword(&self) -> Option<Keyword> {
        let first = if self.line_start < self.line_end { self.tokens.get(self.line_start) } else { None };
        match first.map(|token| &token.kind) {
            Some(TokenKind::Keyword(keyword)) => Some(*keyword),
            _ => None,
        }
    }

    fn advance(&mut self) {
        if self.peek().is_some() {
            self.position += 1;
        }
    }

    /// Steps past the next token, giving its place.
    #[cold]
    fn advance_place(&mut self) -> Place {
        let place = self.peek().map_or(Place::default(), |token| token.place);
        self.advance();
        place
    }

    /// Steps past the next token, taking what it holds instead of copying it: a name's or a value's text is read
    /// once. The token keeps its place, which is all that's looked back at.
    fn take(&mut self) -> Option<Token<'a>> {
        let index = self.line_start + self.position;
        if index >= self.line_end {
            return None;
        }
        let token = self.tokens.get_mut(index)?;
        let kind = std::mem::replace(&mut token.kind, TokenKind::Symbol(Symbol::Comma));
        let whole = Token { kind, place: token.place, gap: token.gap };
        self.position += 1;
        Some(whole)
    }

    /// Puts a token just taken back, for reading it another way.
    #[cold]
    fn put_back(&mut self, token: Token<'a>) {
        self.position = self.position.saturating_sub(1);
        if let Some(slot) = self.tokens.get_mut(self.line_start + self.position) {
            *slot = token;
        }
    }

    /// The text of a name or type name about to be read, taken out of its token.
    fn take_text(&mut self) -> &'a str {
        match self.take().map(|token| token.kind) {
            Some(TokenKind::Name(text) | TokenKind::TypeName(text)) => text,
            _ => "",
        }
    }

    /// The place right after the line's last token, for "something is missing here".
    fn end_place(&self) -> Place {
        self.line()
            .and_then(|line| line.tokens(&self.tokens).last())
            .map_or(self.line_place(), |token| Place::new(token.place.line, token.place.column + token.place.width, 1))
    }

    #[cold]
    fn here(&self) -> Place {
        self.peek().map_or_else(|| self.end_place(), |token| token.place)
    }

    #[cold]
    fn unexpected(&self, wanted: &str) -> Message {
        match self.peek() {
            Some(token) => {
                Message::refused(token.place, format!("{wanted} goes here, but {} was found", token.kind.describe()))
            }
            None => Message::refused(self.end_place(), format!("{wanted} goes here, but the line ends")),
        }
    }

    fn expect_symbol(&mut self, symbol: Symbol) -> Result<Place, Message> {
        if self.at_symbol(symbol) {
            Ok(self.advance_place())
        } else {
            Err(self.unexpected(&format!("`{}`", symbol.text())))
        }
    }

    fn expect_keyword(&mut self, keyword: Keyword) -> Result<Place, Message> {
        if self.at_keyword(keyword) {
            Ok(self.advance_place())
        } else {
            Err(self.unexpected(&format!("`{}`", keyword.word())))
        }
    }

    fn expect_name(&mut self, what: &str) -> Result<Word<'a>, Message> {
        match self.peek() {
            Some(Token { kind: TokenKind::Name(_), place, .. }) => {
                let place = *place;
                Ok(Word { text: self.take_text(), place })
            }
            Some(Token { kind: TokenKind::Keyword(keyword), place, .. }) => {
                // trace: D7
                Err(Message::refused(*place, format!("`{}` is a keyword, so it can't be a name", keyword.word()))
                    .with_why("a name can't be one of Lohk's own words."))
            }
            _ => Err(self.unexpected(what)),
        }
    }

    fn expect_type_name(&mut self) -> Result<Word<'a>, Message> {
        match self.peek() {
            Some(Token { kind: TokenKind::TypeName(_), place, .. }) => {
                let place = *place;
                Ok(Word { text: self.take_text(), place })
            }
            // trace: D194. The editor's cursor where a type goes.
            Some(Token { kind: TokenKind::Name(name), place, .. }) if *name == super::lexer::CURSOR => {
                let place = *place;
                Ok(Word { text: self.take_text(), place })
            }
            Some(Token { kind: TokenKind::Name(name), place, .. }) => {
                // trace: D24
                Err(Message::refused(*place, format!("a type's name starts with a capital, but `{name}` doesn't"))
                    .with_why("a capital always means a type."))
            }
            _ => Err(self.unexpected("a type's name")),
        }
    }

    /// trace: D228. A `:` giving a value, with no space before it, as `by: 10` and `name: "Gob"`.
    fn value_colon(&mut self) -> Result<(), Message> {
        if !self.at_symbol(Symbol::Colon) {
            return Err(self.unexpected("`:`"));
        }
        self.spaced(0, "a `:` gives a value, as `by: 10`, with no space before it and one after it.")?;
        self.advance();
        Ok(())
    }

    /// Checks that the next token has `wanted` spaces before it, where only the parser can tell how many it should
    /// have (D63, D228, D262). An editor's cursor is left alone.
    fn spaced(&self, wanted: u32, why: &str) -> Result<(), Message> {
        let Some(Token { place, gap: Gap::Spaces(actual), .. }) = self.peek() else { return Ok(()) };
        if *actual == wanted || self.cursor {
            return Ok(());
        }
        let mut fixed: Vec<char> = self.physical_line(place.line).chars().collect();
        let end = (place.column.saturating_sub(1) as usize).min(fixed.len());
        let start = end.saturating_sub(*actual as usize);
        fixed.splice(start..end, std::iter::repeat_n(' ', wanted as usize));
        let at = Place::new(place.line, place.column.saturating_sub(*actual).max(1), (*actual).max(1));
        Err(Message::refused(at, "this line's spacing isn't the fixed spacing")
            .concerning(crate::message::Concern::Spacing)
            .with_fix(fixed.into_iter().collect::<String>())
            .with_why(why))
    }

    /// trace: D228. The line with the bracket about to be read and the one that closes it written as `open` and
    /// `close`, when both are on one line: the fix that shows an old bracket's new form.
    #[cold]
    fn swapped(&self, open: char, close: char) -> Option<String> {
        let start = self.line_start + self.position;
        let first = self.tokens.get(start)?.place;
        let mut depth = 0u32;
        let mut last = None;
        for token in self.tokens.get(start..self.line_end)? {
            match token.kind {
                TokenKind::Symbol(Symbol::OpenRound | Symbol::OpenSquare | Symbol::OpenCurly) => depth += 1,
                TokenKind::Symbol(Symbol::CloseRound | Symbol::CloseSquare | Symbol::CloseCurly) => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        last = Some(token.place);
                        break;
                    }
                }
                _ => {}
            }
        }
        let last = last?;
        if last.line != first.line {
            return None;
        }
        let mut line: Vec<char> = self.physical_line(first.line).chars().collect();
        *line.get_mut(first.column.saturating_sub(1) as usize)? = open;
        *line.get_mut(last.column.saturating_sub(1) as usize)? = close;
        Some(line.into_iter().collect())
    }

    /// trace: D228, D232. A list after a word written in `[ ]`, as before D228, refused with it in `{ }` as the fix.
    #[cold]
    fn old_list(&self, what: &str) -> Message {
        let mut message = Message::refused(self.here(), format!("{what} is listed in `{{ }}`"))
            .with_why("`{ }` lists the parts of something; `[ ]` only says which one, as `xs[pos: 1]`.");
        if let Some(fixed) = self.swapped('{', '}') {
            message = message.with_fix(fixed);
        }
        message
    }

    /// The `{` of a list after a word, or the old `[` refused with its new form (D228, D232).
    #[cold]
    fn open_list(&mut self, what: &str) -> Result<(), Message> {
        if self.at_symbol(Symbol::OpenSquare) {
            return Err(self.old_list(what));
        }
        self.expect_symbol(Symbol::OpenCurly)?;
        Ok(())
    }

    /// trace: D271. After one of the things a bracket lists: whether another one is coming, which a comma says. One
    /// before the closer is refused, and so is one left out between two of them.
    fn another(&mut self, closer: Symbol) -> Result<bool, Message> {
        let why = "a comma means another one is coming, and no comma means that's the last.";
        if self.at_symbol(Symbol::Comma) {
            let comma = self.advance_place();
            if self.at_symbol(closer) && !self.cursor {
                let message = Message::refused(comma, "this comma comes after the last one").with_why(why);
                return Err(match self.line_with(comma, comma, "") {
                    Some(fixed) => message.with_fix(fixed),
                    None => message,
                });
            }
            return Ok(true);
        }
        let starts_one = matches!(
            self.peek_kind(),
            Some(
                TokenKind::Name(_)
                    | TokenKind::TypeName(_)
                    | TokenKind::Int(_)
                    | TokenKind::BinRat { .. }
                    | TokenKind::Text(_)
                    | TokenKind::Underscore
                    | TokenKind::Keyword(
                        Keyword::True
                            | Keyword::False
                            | Keyword::Exactly
                            | Keyword::Not
                            | Keyword::Mut
                            | Keyword::Unused
                    )
                    | TokenKind::Symbol(Symbol::OpenCurly | Symbol::OpenRound)
            )
        );
        if self.cursor || !starts_one {
            return Ok(false);
        }
        let before = self.previous_place();
        let after = Place::new(before.line, before.column + before.width, 0);
        let message =
            Message::refused(Place { width: 1, ..after }, "a comma is missing here, between two of what's listed")
                .with_why(why);
        let message =
            if self.here().line == before.line { message } else { message.concerning(crate::message::Concern::Comma) };
        Err(match self.line_with(after, after, ",") {
            Some(fixed) => message.with_fix(fixed),
            None => message,
        })
    }

    /// Ends the current line: nothing may follow a statement on its line (D8, Unio D146).
    fn end_line(&mut self) -> Result<(), Message> {
        if let Some(Token { kind: TokenKind::Note(_), place, .. }) = self.peek() {
            // trace: D102, D208
            return Err(Message::refused(
                *place,
                "`\\\\` outside text starts a note after `end`, or after a line that makes a name",
            )
            .with_why("an `end` can carry a note naming its block, as `end \\\\ proc on_hit`, and a line that makes a name a note giving its type, as `potions = 3 \\\\ Int`"));
        }
        if let Some(token) = self.peek() {
            return Err(Message::refused(
                token.place,
                format!("{} comes after the end of this line's statement", token.kind.describe()),
            )
            .with_why("each statement goes on a line of its own."));
        }
        self.line_index += 1;
        self.enter_line();
        Ok(())
    }

    fn expression(&mut self, kind: ExpressionKind<'a>, place: Place) -> Expression<'a> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        Expression { id, kind, place }
    }

    // ---- blocks ----

    /// Reads a body: the lines one level deeper than `opener`, up to the line at the opener's own depth.
    fn body(&mut self, opener: &Opener<'a>) -> Result<Block<'a>, Message> {
        self.block_depth += 1;
        if self.block_depth > MAX_BLOCK_DEPTH {
            return Err(Message::not_built_yet(
                opener.place,
                format!("blocks nested more than {MAX_BLOCK_DEPTH} deep (D20) aren't"),
            ));
        }
        let mut block = self.spare.statements();
        while self.in_body(opener)? {
            block.push(self.statement()?);
        }
        self.block_depth -= 1;
        Ok(block)
    }

    /// Whether the current line belongs to `opener`'s body. A line at a depth that's neither the body's nor the
    /// opener's is an error.
    fn in_body(&mut self, opener: &Opener<'a>) -> Result<bool, Message> {
        if let Some(closers) = self.closers_here(opener) {
            // trace: D194. The cursor's line, where only these can stand: noted, and passed over.
            self.cursor_closers = Some(closers);
            self.line_index += 1;
            self.enter_line();
            return self.in_body(opener);
        }
        let Some(line) = self.line() else {
            if self.cursor {
                return Ok(false);
            }
            return Err(self.no_end(opener));
        };
        let body = opener.indentation + LEVEL;
        let wrong_end = || {
            // trace: D20
            Message::refused(line.place, "this `end` is at the wrong depth")
                .with_because(format!("line {} opens the block it would close", opener.place.line), opener.place)
                .with_why("an `end` lines up with the line that opened its block.")
        };
        if line.indentation == body {
            if self.first_keyword() == Some(Keyword::End) {
                return Err(wrong_end());
            }
            return Ok(true);
        }
        if line.indentation == opener.indentation {
            return Ok(false);
        }
        if line.indentation < opener.indentation {
            if self.cursor {
                return Ok(false);
            }
            return Err(self.no_end(opener));
        }
        if self.first_keyword() == Some(Keyword::End) {
            return Err(wrong_end());
        }
        Err(wrong_indentation(line, body))
    }

    /// trace: D194. When the current line holds only the editor's cursor at a depth where only `opener`'s closers or
    /// its block's own words can stand, those words: `end`, `elif` and `else` at an `if`'s depth, `end` at any other
    /// block's; `case` in a `match`'s body, `case` and `include` in an `otherwise`'s, `proc` in a record's, a
    /// `one_of`'s or a requirement's.
    fn closers_here(&self, opener: &Opener<'a>) -> Option<Vec<&'static str>> {
        let line = self.line()?;
        let only_cursor = line.end == line.start + 1
            && matches!(self.tokens.get(line.start as usize), Some(Token { kind: TokenKind::Name(name), .. }) if *name == super::lexer::CURSOR);
        if !only_cursor {
            return None;
        }
        if line.indentation == opener.indentation {
            return Some(match opener.word {
                "if" if !self.in_else.contains(&opener.indentation) => vec!["elif", "else", "end"],
                _ => vec!["end"],
            });
        }
        if line.indentation == opener.indentation + LEVEL {
            return match opener.word {
                "match" => Some(vec!["case"]),
                "otherwise" => Some(vec!["case", "include"]),
                "record" | "one_of" | "requirement" => Some(vec!["proc"]),
                _ => None,
            };
        }
        None
    }

    /// trace: D20
    #[cold]
    fn no_end(&self, opener: &Opener<'a>) -> Message {
        let place = self.line().map_or(opener.place, |line| line.place);
        Message::refused(place, format!("the `{}` on line {} has no `end`", opener.word, opener.place.line))
            .with_because(format!("line {} opens it", opener.place.line), opener.place)
            .with_why("every block closes with `end`, at the depth of the line that opened it.")
    }

    /// Reads the `end` that closes `opener`'s block, with its note when one is written (D102).
    fn end_of(&mut self, opener: &Opener<'a>) -> Result<Place, Message> {
        let at_depth = self.line().is_some_and(|line| line.indentation == opener.indentation);
        // trace: D194. Read for an editor's cursor, a block with no `end` yet ends where its body does.
        if self.cursor && (!at_depth || self.first_keyword() != Some(Keyword::End)) {
            return Ok(opener.place);
        }
        if !at_depth || self.first_keyword() != Some(Keyword::End) {
            return Err(self.no_end(opener));
        }
        let place = self.expect_keyword(Keyword::End)?;
        self.end_notes.push((place.line, opener.note.start, opener.note.name.clone()));
        self.block_lines.push((opener.place.line, place.line));
        if let Some(Token { kind: TokenKind::Note(note), place: note_place, .. }) = self.peek() {
            if !opener.note.is(note) {
                // trace: D102. The note is checked, so it can't go stale.
                return Err(Message::refused(
                    *note_place,
                    format!(
                        "this `end` closes `{}` on line {}, so its note is `\\\\ {}`",
                        opener.note, opener.place.line, opener.note
                    ),
                )
                .with_fix(format!("{}end \\\\ {}", " ".repeat(opener.indentation as usize), opener.note))
                .with_because(format!("line {} opens the block", opener.place.line), opener.place)
                .with_why("an `end`'s note names the block it closes, so it can't go stale."));
            }
            self.advance();
        }
        self.end_line()?;
        Ok(place)
    }

    fn opener(&self, word: &'static str) -> Opener<'a> {
        Opener { word, place: self.line_place(), indentation: self.indentation(), note: Note::new(word, "") }
    }

    /// The script's line as written, by its number.
    #[cold]
    fn physical_line(&self, number: u32) -> String {
        let line = self.source.split('\n').nth(number.saturating_sub(1 + self.lines_before) as usize).unwrap_or("");
        line.strip_suffix('\r').unwrap_or(line).to_owned()
    }

    /// trace: D63, D91. A `///` comment goes only before a declaration.
    #[cold]
    fn refuse_doc(&self, place: Place) -> Message {
        let _ = self;
        Message::refused(place, "this `///` has no declaration after it")
            .with_why("a `///` comment describes the declaration on the line after it.")
    }

    // ---- the top level ----

    /// trace: D276, D281. A script's first line, `uses { … }`: the files it uses, each with what's taken out of it in its
    /// `{ }`, and folders, each holding files in its own.
    fn uses(&mut self) -> Result<Vec<UsedFile<'a>>, Message> {
        let mut used = Vec::new();
        if self.at_uses() {
            self.advance();
            self.open_list("`uses`")?;
            self.used_files(&mut Vec::new(), &mut used)?;
            self.end_line()?;
        }
        Ok(used)
    }

    /// Whether a `uses` line starts here.
    fn at_uses(&self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Name("uses")))
            && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::OpenCurly)))
    }

    /// The files and folders in one `{ }` of a `uses` line, whose `{` is read, `folders` being the ones it's inside. What's
    /// in a `{ }` of its own says which each one is: a file holds only names, and a folder names with a `{ }` (D281).
    #[cold]
    fn used_files(&mut self, folders: &mut Vec<Word<'a>>, used: &mut Vec<UsedFile<'a>>) -> Result<(), Message> {
        const HOLDS: &str = "a file on a `uses` line has what's taken out of it in `{ }`, as `items{make_sword}`, and a folder its files, as `mobs{goblin{Goblin}}`.";
        self.deeper()?;
        loop {
            let name = self.expect_name("a file's or a folder's name")?;
            if !self.at_symbol(Symbol::OpenCurly) {
                if self.cursor {
                    return Ok(());
                }
                return Err(Message::refused(name.place, format!("nothing says what's taken out of `{}`", name.text))
                    .with_why(HOLDS));
            }
            self.spaced(0, HOLDS)?;
            self.advance();
            let holds_files = matches!(self.peek_kind(), Some(TokenKind::Name(_)))
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::OpenCurly)));
            folders.push(name);
            if holds_files {
                self.used_files(folders, used)?;
            } else {
                let mut taken = Vec::new();
                loop {
                    let name = self.taken_name()?;
                    let alias = if self.at_keyword(Keyword::As) {
                        self.advance();
                        Some(self.alias_of(&name)?)
                    } else {
                        None
                    };
                    taken.push(Taken { name, alias });
                    if !self.another(Symbol::CloseCurly)? {
                        break;
                    }
                }
                if self.at_symbol(Symbol::OpenCurly) {
                    return Err(Message::refused(
                        self.here(),
                        "a file's names and a folder's files aren't in one `{ }`",
                    )
                    .with_why(HOLDS));
                }
                self.expect_symbol(Symbol::CloseCurly)?;
                used.push(UsedFile { path: folders.clone(), taken });
            }
            folders.pop();
            if !self.another(Symbol::CloseCurly)? {
                break;
            }
        }
        self.expect_symbol(Symbol::CloseCurly)?;
        self.expression_depth -= 1;
        Ok(())
    }

    /// Something taken out of a file: a name, or a type's.
    #[cold]
    fn taken_name(&mut self) -> Result<Word<'a>, Message> {
        match self.peek_kind() {
            Some(TokenKind::TypeName(_)) => self.expect_type_name(),
            _ => self.expect_name("the name of something the file makes"),
        }
    }

    /// The name something taken out goes by here, after `as`: a type's stays a type's (D24).
    #[cold]
    fn alias_of(&mut self, name: &Word<'a>) -> Result<Word<'a>, Message> {
        let alias = self.taken_name()?;
        let is_type = |word: &Word<'a>| word.text.starts_with(|first: char| first.is_ascii_uppercase());
        if is_type(name) == is_type(&alias) || self.cursor {
            return Ok(alias);
        }
        let what = if is_type(name) {
            format!("`{}` is a type, so its name here starts with a capital too", name.text)
        } else {
            format!("`{}` isn't a type, so its name here has no capital either", name.text)
        };
        Err(Message::refused(alias.place, what).with_why("a capital always means a type."))
    }

    /// trace: D278. `priv` in front of something the top level makes, read past, so the line reads as if it weren't there.
    #[cold]
    fn private_mark(&mut self) -> Result<(), Message> {
        let mark = self.advance_place();
        self.line_start += 1;
        self.position = 0;
        let makes = match self.first_keyword() {
            Some(keyword) => matches!(
                keyword,
                Keyword::Proc | Keyword::Kinds | Keyword::Record | Keyword::OneOf | Keyword::Mut | Keyword::Unused
            ),
            None => match (self.peek_kind(), self.peek_at(1).map(|token| &token.kind)) {
                (Some(TokenKind::Name("group")), Some(TokenKind::Symbol(Symbol::Dot)))
                | (Some(TokenKind::Name("requirement")), Some(TokenKind::TypeName(_)))
                | (Some(TokenKind::Name(_)), Some(TokenKind::Symbol(Symbol::Equals))) => true,
                _ => self.at_limited_name(),
            },
        };
        if makes || self.cursor {
            return Ok(());
        }
        Err(Message::refused(mark, "`priv` goes in front of something made here, and this line makes nothing")
            .with_why("`priv` keeps a name, a procedure, a type or a group in its own file, as `priv mut made <- 0`."))
    }

    fn item(&mut self) -> Result<Item<'a>, Message> {
        if self.at_uses() {
            return Err(Message::refused(self.line_place(), "`uses` goes on a script's first line")
                .with_why("the files a script uses run before it, so they're listed before anything else, all in one `uses { … }`."));
        }
        match self.first_keyword() {
            Some(Keyword::Proc) => Ok(Item::Procedure(self.procedure(false)?)),
            Some(Keyword::Kinds) => Ok(Item::Kinds(self.kinds()?)),
            Some(Keyword::Record) => Ok(Item::Record(self.record()?)),
            Some(Keyword::OneOf) => Ok(Item::OneOf(self.one_of()?)),
            // trace: D252
            _ if matches!(self.peek_kind(), Some(TokenKind::Name("fam")))
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Dot)))
                && matches!(self.peek_at(2).map(|token| &token.kind), Some(TokenKind::Keyword(Keyword::Proc))) =>
            {
                let place = self.here();
                Err(Message::refused(place, "a word and its kinds are declared with `kinds`, not `fam`")
                    .with_fix(self.physical_line(place.line).replacen("fam.", "kinds.", 1))
                    .with_why("`kinds` holds a word and its kinds, reached with `.`; `group` holds a named set, reached with `::`."))
            }
            // trace: D168. `requirement Name`, listing the methods a type meeting it has; read as such only here.
            _ if matches!(self.peek_kind(), Some(TokenKind::Name("requirement")))
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::TypeName(_))) =>
            {
                Ok(Item::Requirement(self.requirement()?))
            }
            // trace: D110. `group.handler name` declares a handler group; `group` is read as such only here.
            _ if matches!(self.peek_kind(), Some(TokenKind::Name(word)) if *word == "group")
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Dot)))
                && matches!(self.peek_at(2).map(|token| &token.kind), Some(TokenKind::Name(word)) if *word == "handler") =>
            {
                Ok(Item::HandlerGroup(self.handler_group()?))
            }
            // trace: D273. `group.prefix name` declares a script's own prefixes.
            _ if matches!(self.peek_kind(), Some(TokenKind::Name("group")))
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Dot)))
                && matches!(self.peek_at(2).map(|token| &token.kind), Some(TokenKind::Name("prefix"))) =>
            {
                Ok(Item::PrefixGroup(self.prefix_group()?))
            }
            // trace: D123. `group.unit name` declares a script's own units.
            _ if matches!(self.peek_kind(), Some(TokenKind::Name(word)) if *word == "group")
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Dot)))
                && matches!(self.peek_at(2).map(|token| &token.kind), Some(TokenKind::Name(word)) if *word == "unit") =>
            {
                Ok(Item::UnitGroup(self.unit_group()?))
            }
            _ => {
                let documented = self.line().and_then(|line| line.documented);
                let statement = self.statement()?;
                // trace: D91. A top-level name is a declaration, and can carry a `///` comment.
                if let Some(doc) = documented
                    && !matches!(statement.kind, StatementKind::Name { .. })
                {
                    return Err(self.refuse_doc(doc));
                }
                Ok(Item::Statement(statement))
            }
        }
    }

    fn path(&mut self) -> Result<Vec<Word<'a>>, Message> {
        let mut path = self.spare.words();
        path.push(self.expect_name("a procedure's name")?);
        while self.at_symbol(Symbol::Dot) {
            self.advance();
            path.push(self.expect_name("a narrowing's name")?);
        }
        Ok(path)
    }

    /// A procedure: `proc name(parameters) -> Type ! {failures}` and its body, or one in `kinds.proc`, written the same
    /// way without `proc` (D21, D41, D42, D45, D81, D84, D97, D228, D229, D232).
    #[allow(clippy::too_many_lines)] // the first line, then the `labels` and `defaults` lines, read in order
    fn procedure(&mut self, member: bool) -> Result<Procedure<'a>, Message> {
        self.procedure_written(member, false)
    }

    /// trace: D168. `requirement Name`, and the headers of the methods a type meeting it has, each with no body.
    #[cold]
    fn requirement(&mut self) -> Result<RequirementDeclaration<'a>, Message> {
        let mut opener = self.opener("requirement");
        self.advance();
        let name = self.expect_type_name()?;
        opener.note = Note::new("requirement ", name.text);
        self.end_line()?;
        let mut methods = Vec::new();
        while self.in_body(&opener)? {
            if self.first_keyword() != Some(Keyword::Proc) {
                return Err(Message::refused(self.here(), "a requirement holds only methods' first lines")
                    .with_why("a requirement lists the methods a type meeting it has, each with no body, as `proc score(item : ?Self) -> Int`"));
            }
            methods.push(self.procedure_written(false, true)?);
        }
        self.end_of(&opener)?;
        Ok(RequirementDeclaration { name, methods })
    }

    /// trace: D161, D219, D222. A generic's type parameters, in `< >` right after its name, each saying what it takes;
    /// none when no `<` follows.
    fn type_parameters(&mut self) -> Result<Vec<TypeParameter<'a>>, Message> {
        let mut type_parameters = Vec::new();
        if self.at_symbol(Symbol::TypeOpen) {
            self.advance();
            loop {
                let parameter = self.expect_type_name()?;
                if !parameter.text.starts_with('?') {
                    return Err(Message::refused(
                        parameter.place,
                        format!("a type parameter is written with `?` in front, as `?{}`", parameter.text),
                    )
                    .with_why("`?` marks a type that each call fills in, so it can't be mistaken for a real type."));
                }
                // trace: D166, D219. What it takes, after `:`: `any.type`, `any.unit`, a requirement, as `Number`, or a
                // unit group, as `time`.
                if !self.at_symbol(Symbol::Colon) {
                    return Err(self.bare_type_parameter(&parameter));
                }
                self.value_colon()?;
                let requirement = match self.peek_kind() {
                    Some(TokenKind::Name("any")) => {
                        let start = self.advance_place();
                        self.expect_symbol(Symbol::Dot)?;
                        let what = match self.peek_kind() {
                            Some(TokenKind::Name("type")) => "any.type",
                            Some(TokenKind::Name("unit")) => "any.unit",
                            _ => return Err(self.unexpected("`type` or `unit`, as `any.type`")),
                        };
                        let end = self.advance_place();
                        Word { text: what, place: start.to(end) }
                    }
                    Some(TokenKind::Name(_)) => self.expect_name("a unit group's name")?,
                    _ => self.expect_type_name()?,
                };
                type_parameters.push(TypeParameter { name: parameter, requirement: Some(requirement) });
                if !self.another(Symbol::TypeClose)? {
                    break;
                }
            }
            if !self.at_symbol(Symbol::TypeClose) {
                return Err(self.unexpected("`>`"));
            }
            self.advance();
        }
        Ok(type_parameters)
    }

    /// A procedure, or with `header_only`, only its first line, as a requirement lists it (D168).
    fn procedure_written(&mut self, member: bool, header_only: bool) -> Result<Procedure<'a>, Message> {
        let mut opener = self.opener("proc");
        if !member {
            self.expect_keyword(Keyword::Proc)?;
        }
        let path = self.path()?;
        let name: std::borrow::Cow<'a, str> = match path.as_slice() {
            [word] => word.text.into(),
            path => path.iter().map(|word| word.text).collect::<Vec<_>>().join(".").into(),
        };
        // trace: D102. A procedure's note is `proc` and its name; a member's is its own name.
        opener.note = Note::new(if member { "" } else { "proc " }, name.clone());
        // trace: D161. A generic procedure's type parameters, in `< >` right after its name.
        let type_parameters = self.type_parameters()?;
        if self.at_symbol(Symbol::OpenSquare) {
            // trace: D228
            let mut message = Message::refused(self.here(), "a procedure's parameters go in `( )`")
                .with_why("`( )` holds a procedure's parameters, and its arguments at a call; `[ ]` only says which one, as `xs[pos: 1]`.");
            if let Some(fixed) = self.swapped('(', ')') {
                message = message.with_fix(fixed);
            }
            return Err(message);
        }
        let parameters = self.parameters(if member { &name } else { "" }, &name)?;
        // trace: D262. What comes out is written after `->`.
        let result = if self.at_symbol(Symbol::Arrow) {
            self.advance();
            Some(self.type_expression()?)
        } else if self.at_type() {
            return Err(self.unmarked_type(" ->", "a procedure's result is written after `->`"));
        } else {
            None
        };
        let failures = if self.at_symbol(Symbol::Bang) {
            self.advance();
            self.open_list("a procedure's failures")?;
            let mut names = Vec::new();
            loop {
                names.push(self.expect_name("a failure's name")?);
                if !self.another(Symbol::CloseCurly)? {
                    break;
                }
            }
            self.expect_symbol(Symbol::CloseCurly)?;
            Some(names)
        } else {
            None
        };
        self.end_line()?;
        if header_only {
            return Ok(Procedure {
                path,
                type_parameters,
                parameters,
                result,
                failures,
                labels: Vec::new(),
                labels_any_order: false,
                defaults: Vec::new(),
                body: Vec::new(),
                place: opener.place,
                end_place: opener.place,
            });
        }
        let (labels, labels_any_order, defaults) = self.labels_and_defaults(&opener)?;
        let body = self.body(&opener)?;
        let end_place = self.end_of(&opener)?;
        Ok(Procedure {
            path,
            type_parameters,
            parameters,
            result,
            failures,
            labels,
            labels_any_order,
            defaults,
            body,
            place: opener.place,
            end_place,
        })
    }

    /// A procedure's or a handler's parameters in `( )`, each with its own type after it (D21, D60, D81, D228, D229,
    /// D262). `written` is how it's written with no parameters, for the message when `( )` is empty.
    fn parameters(&mut self, written: &str, name: &str) -> Result<Vec<Parameter<'a>>, Message> {
        let mut parameters = self.spare.parameters();
        // trace: D60. A procedure that takes nothing has no brackets.
        if self.at_symbol(Symbol::OpenRound) {
            self.advance();
            if self.at_symbol(Symbol::CloseRound) {
                let written = if written.is_empty() { format!("proc {name}") } else { written.to_owned() };
                return Err(Message::refused(
                    self.here(),
                    format!("a procedure that takes nothing has no `( )`: it's written `{written}`"),
                )
                .with_why(
                    "`( )` holds the values a procedure takes, and this one takes none; a call still writes `( )`.",
                ));
            }
            // The names written with no type of their own, as a group was before D229.
            let mut waiting: Vec<Parameter<'a>> = Vec::new();
            loop {
                // trace: D165, D225. A parameter may be `mut`, standing for what the caller lends it.
                let mutable = self.at_keyword(Keyword::Mut);
                if mutable {
                    self.advance();
                }
                // trace: D61
                let unused = self.at_keyword(Keyword::Unused);
                if unused {
                    self.advance();
                }
                let parameter_name = self.expect_name("a parameter's name")?;
                if self.at_symbol(Symbol::Colon) || self.at_type() {
                    let written_type = self.type_after_name()?;
                    if let Some(first) = waiting.first() {
                        // trace: D229. Each parameter gives its own type; the fix writes it after each.
                        let mut message = Message::refused(first.name.place, format!("the parameter `{}` has no type", first.name.text))
                            .with_why("each parameter gives its own type, and parameters aren't grouped, as `proc heal(hp : Int, amount : Int)`.");
                        if let Some(fixed) = self.ungrouped(&waiting, &written_type) {
                            message = message.with_fix(fixed);
                        }
                        return Err(message);
                    }
                    parameters.push(Parameter {
                        name: parameter_name,
                        written_type: Some(written_type),
                        unused,
                        mutable,
                    });
                } else {
                    waiting.push(Parameter { name: parameter_name, written_type: None, unused, mutable });
                }
                if !self.another(Symbol::CloseRound)? {
                    break;
                }
            }
            if let Some(untyped) = waiting.first() {
                // trace: D81. Every parameter writes its type.
                return Err(Message::refused(
                    untyped.name.place,
                    format!("the parameter `{}` has no type", untyped.name.text),
                )
                .with_why("a procedure's header writes each parameter's type, as `proc heal(amount : Int)`."));
            }
            self.expect_symbol(Symbol::CloseRound)?;
        }
        Ok(parameters)
    }

    /// trace: D229. The line with the type just read written after each of `waiting`, the names grouped before it, when
    /// they're all on one line.
    #[cold]
    fn ungrouped(&self, waiting: &[Parameter<'a>], written_type: &TypeExpression<'a>) -> Option<String> {
        let written = self.written_at(written_type.place)?;
        let mut line: Vec<char> = self.physical_line(written_type.place.line).chars().collect();
        for parameter in waiting.iter().rev() {
            if parameter.name.place.line != written_type.place.line {
                return None;
            }
            let after = (parameter.name.place.column + parameter.name.place.width).saturating_sub(1) as usize;
            line.splice(after..after, format!(" : {written}").chars());
        }
        Some(line.into_iter().collect())
    }

    /// trace: D219. A type parameter that doesn't say what it takes, refused with `any.type` as the fix, or
    /// `any.unit` where it stands in a unit's slot on the same line.
    fn bare_type_parameter(&self, parameter: &Word<'a>) -> Message {
        let tokens = self.tokens.get(self.line_start + self.position..self.line_end).unwrap_or(&[]);
        let named = |kind: &TokenKind<'_>| matches!(kind, TokenKind::TypeName(text) if *text == parameter.text);
        let unit = tokens.windows(2).any(|window| {
            matches!(window, [first, second]
                if matches!(first.kind, TokenKind::Name("per" | "times")) && named(&second.kind))
        }) || tokens.windows(3).any(|window| {
            matches!(window, [label, colon, unit]
                if matches!(label.kind, TokenKind::Name("unit"))
                    && matches!(colon.kind, TokenKind::Symbol(Symbol::Colon))
                    && named(&unit.kind))
        });
        let takes = if unit { "any.unit" } else { "any.type" };
        let mut line: Vec<char> = self.physical_line(parameter.place.line).chars().collect();
        let after = ((parameter.place.column + parameter.place.width).saturating_sub(1) as usize).min(line.len());
        line.splice(after..after, format!(": {takes}").chars());
        Message::refused(parameter.place, format!("`{}` doesn't say what it takes", parameter.text))
            .with_fix(line.into_iter().collect::<String>())
            .with_why("a type or unit to be filled in says what it takes after `:`: `any.type`, `any.unit`, a requirement, as `Number`, or a unit group, as `time`.")
    }

    /// The `labels` and `defaults` lines at the top of a procedure's or a handler's body (D41, D42, D87, D104).
    #[allow(clippy::type_complexity)] // the three things the two lines say, in the order they're written
    fn labels_and_defaults(
        &mut self,
        opener: &Opener<'a>,
    ) -> Result<(Vec<LabelDeclaration<'a>>, bool, Vec<DefaultDeclaration<'a>>), Message> {
        let mut labels = Vec::new();
        let mut defaults = Vec::new();
        let mut labels_any_order = false;
        if self.in_body(opener)? && self.first_keyword() == Some(Keyword::Labels) {
            self.advance();
            // trace: D87. `labels.any_order` lets the labelled arguments go in any order.
            if self.at_symbol(Symbol::Dot) {
                self.advance();
                match self.peek_kind() {
                    Some(TokenKind::Name(narrowing)) if *narrowing == "any_order" => {
                        self.advance();
                        labels_any_order = true;
                    }
                    _ => {
                        let found = self.here();
                        return Err(Message::refused(found, "`labels` has one narrowing, `labels.any_order`")
                            .with_why(
                                "`labels.any_order { … }` lets a call write the labelled arguments in any order.",
                            ));
                    }
                }
            }
            self.open_list("`labels`")?;
            loop {
                let parameter = self.expect_name("a parameter's name")?;
                self.expect_keyword(Keyword::As)?;
                let label = self.expect_name("a label")?;
                labels.push(LabelDeclaration { parameter, label });
                if !self.another(Symbol::CloseCurly)? {
                    break;
                }
            }
            self.expect_symbol(Symbol::CloseCurly)?;
            self.end_line()?;
            if self.in_body(opener)? && self.first_keyword() == Some(Keyword::Defaults) {
                defaults = self.defaults("a label")?;
            }
        }
        Ok((labels, labels_any_order, defaults))
    }

    /// trace: D42, D282. A `defaults { … }` line: a value for each label or field that can be left out.
    #[cold]
    fn defaults(&mut self, what: &str) -> Result<Vec<DefaultDeclaration<'a>>, Message> {
        self.expect_keyword(Keyword::Defaults)?;
        self.open_list("`defaults`")?;
        let mut defaults = Vec::new();
        loop {
            let label = self.expect_name(what)?;
            self.value_colon()?;
            let value = self.full_expression()?;
            defaults.push(DefaultDeclaration { label, value });
            if !self.another(Symbol::CloseCurly)? {
                break;
            }
        }
        self.expect_symbol(Symbol::CloseCurly)?;
        self.end_line()?;
        Ok(defaults)
    }

    /// `group.handler name`: an optional `handles { … }` line, then its members, each `::name` with its parameters
    /// and its cases (D97, D110, Unio D42, D44).
    #[cold]
    fn handler_group(&mut self) -> Result<HandlerGroup<'a>, Message> {
        let mut opener = self.opener("group.handler");
        self.advance();
        self.expect_symbol(Symbol::Dot)?;
        match self.peek_kind() {
            Some(TokenKind::Name(kind)) if *kind == "handler" => {
                self.advance();
            }
            _ => {
                return Err(Message::refused(self.here(), "a group is `group.handler`, a named set of handlers")
                    .with_why("`group.handler name` declares a handler group; a script's other groups are `group.unit` and `group.prefix`."));
            }
        }
        let name = self.expect_name("the group's name")?;
        opener.note = Note::new("group.handler ", name.text);
        self.end_line()?;
        let mut handles = Vec::new();
        if self.in_body(&opener)? && matches!(self.peek_kind(), Some(TokenKind::Name(word)) if *word == "handles") {
            self.advance();
            self.open_list("`handles`")?;
            loop {
                // trace: D129, D259. A conversion is listed as it's used, as `as Int`.
                handles.push(if self.at_keyword(Keyword::As) {
                    let at = self.advance_place();
                    let way = if self.at_symbol(Symbol::Dot) {
                        self.advance();
                        Some(self.conversion_way(at)?)
                    } else {
                        None
                    };
                    Handles::Conversion { way, target: self.type_expression()? }
                } else {
                    Handles::Call(self.path()?)
                });
                if !self.another(Symbol::CloseCurly)? {
                    break;
                }
            }
            self.expect_symbol(Symbol::CloseCurly)?;
            self.end_line()?;
        }
        let mut members = Vec::new();
        while self.in_body(&opener)? {
            if self.at_symbol(Symbol::Path) {
                return Err(self.bare_path());
            }
            if !self.at_assumed_path() {
                return Err(Message::refused(self.line_place(), "a handler group holds only handlers, each `_::name`")
                    .with_why(
                        "a handler group's members are written with the `_::` that reaches them from inside it, as `_::start_over`.",
                    ));
            }
            self.block_depth += 1;
            members.push(self.handler()?);
            self.block_depth -= 1;
        }
        self.end_of(&opener)?;
        Ok(HandlerGroup { name, handles, members, place: opener.place })
    }

    /// One handler: `_::name(parameters)`, its `labels` and `defaults`, and its cases (D110, D179, Unio D42, D44).
    #[cold]
    fn handler(&mut self) -> Result<Handler<'a>, Message> {
        let mut opener = self.opener("_::");
        self.advance();
        self.expect_symbol(Symbol::Path)?;
        let name = self.expect_name("the handler's name")?;
        opener.note = Note::new("_::", name.text);
        let parameters = self.parameters(&format!("_::{}", name.text), name.text)?;
        self.end_line()?;
        let (labels, labels_any_order, defaults) = self.labels_and_defaults(&opener)?;
        let mut cases = Vec::new();
        while self.in_body(&opener)? {
            let case_opener = self.opener("case");
            self.expect_keyword(Keyword::Case)?;
            let failure = self.expect_name("a failure's name")?;
            self.end_line()?;
            let body = self.case_body(&case_opener, &opener)?;
            cases.push(OtherwiseCase { failure, body });
        }
        self.end_of(&opener)?;
        Ok(Handler { name, parameters, labels, labels_any_order, defaults, cases, place: opener.place })
    }

    /// A handler where it's used, after `??` or `include`: `_::name` for the groups handling the call, `group::name`,
    /// `*` before a name that can jump, and the arguments in `( )` (D98, D110, D179, Unio D42, D44).
    #[cold]
    fn handler_use(&mut self) -> Result<HandlerUse<'a>, Message> {
        let place = self.here();
        let group = match self.peek_kind() {
            Some(TokenKind::Name(_)) => Some(self.expect_name("a handler group's name")?),
            Some(TokenKind::Underscore) => {
                self.advance();
                None
            }
            Some(TokenKind::Symbol(Symbol::Path)) => return Err(self.bare_path()),
            _ => None,
        };
        self.expect_symbol(Symbol::Path)?;
        if self.at_symbol(Symbol::Star) {
            // trace: D182. The jump mark was `*` until D182 made it `^`, so `*` only multiplies.
            let at = self.here();
            let line = self.physical_line(at.line);
            let start = at.column.saturating_sub(1) as usize;
            let fixed: String =
                line.chars().take(start).chain("^".chars()).chain(line.chars().skip(start + 1)).collect();
            return Err(Message::refused(at, "a handler that can jump is marked `^`, not `*`")
                .with_fix(fixed)
                .with_why("`*` only multiplies; `^` after `::` says a handler can `return`, `break` or `fail`."));
        }
        let jumps = self.at_symbol(Symbol::Caret);
        if jumps {
            self.advance();
        }
        let name = self.expect_name("a handler's name")?;
        let arguments = if self.at_symbol(Symbol::OpenRound)
            && matches!(self.peek().map(|token| token.gap), Some(Gap::Spaces(0)))
        {
            self.advance();
            self.entries(Symbol::CloseRound)?
        } else {
            Vec::new()
        };
        Ok(HandlerUse { group, name, jumps, arguments, place: place.to(self.previous_place()) })
    }

    /// trace: D123, D179. `group.unit name`, then each member: `_::name base`, or `_::name = amount unit`.
    #[cold]
    fn unit_group(&mut self) -> Result<UnitGroup<'a>, Message> {
        let mut opener = self.opener("group.unit");
        self.advance();
        self.expect_symbol(Symbol::Dot)?;
        self.advance();
        let name = self.expect_name("the unit group's name")?;
        opener.note = Note::new("group.unit ", name.text);
        self.end_line()?;
        let mut members = Vec::new();
        while self.in_body(&opener)? {
            if self.at_symbol(Symbol::Path) {
                return Err(self.bare_path());
            }
            if !self.at_assumed_path() {
                return Err(Message::refused(self.line_place(), "a unit group holds only units, each `_::name`")
                    .with_why(
                        "a unit group's members are written with the `_::` that reaches them from inside it, as `_::cents base`.",
                    ));
            }
            self.advance();
            self.advance();
            let member = self.expect_name("a unit's name")?;
            let size = if self.peek().is_none() {
                // trace: D274. Its name says how many of an earlier unit it is.
                UnitSize::Named
            } else if matches!(self.peek_kind(), Some(TokenKind::Name(word)) if *word == "base") {
                self.advance();
                UnitSize::Base
            } else {
                self.expect_symbol(Symbol::Equals)?;
                // `100 cents` reads as a number with its unit, which is what it is.
                let amount = self.unary()?;
                match amount.kind {
                    ExpressionKind::Measured { number, unit }
                        if unit.under.is_empty() && !unit.point && unit.over.len() == 1 =>
                    {
                        match unit.over.into_iter().next() {
                            Some(only) => UnitSize::Amount(*number, only),
                            None => return Err(self.unexpected("a unit")),
                        }
                    }
                    _ => {
                        let unit = self.unit_name()?;
                        UnitSize::Amount(amount, unit)
                    }
                }
            };
            self.end_line()?;
            members.push(UnitMember { name: member, size });
        }
        self.end_of(&opener)?;
        Ok(UnitGroup { name, members, place: opener.place })
    }

    /// A unit's name, with its group before `::` when it's written (D112), or a unit to be filled in, as `?U`
    /// (D218).
    #[cold]
    fn unit_name(&mut self) -> Result<UnitName<'a>, Message> {
        if let Some(Token { kind: TokenKind::TypeName(text), place, .. }) = self.peek()
            && text.starts_with('?')
        {
            let place = *place;
            return Ok(UnitName { group: None, name: Word { text: self.take_text(), place } });
        }
        let first = self.expect_name("a unit")?;
        if self.at_symbol(Symbol::Path) {
            self.advance();
            let name = self.expect_name("a unit")?;
            return Ok(UnitName { group: Some(first), name });
        }
        Ok(UnitName { group: None, name: first })
    }

    /// trace: D273, D274. `group.prefix name`, then each member: `_::name = number`.
    #[cold]
    fn prefix_group(&mut self) -> Result<PrefixGroup<'a>, Message> {
        let mut opener = self.opener("group.prefix");
        self.advance();
        self.expect_symbol(Symbol::Dot)?;
        self.advance();
        let name = self.expect_name("the prefix group's name")?;
        opener.note = Note::new("group.prefix ", name.text);
        self.end_line()?;
        let mut members = Vec::new();
        while self.in_body(&opener)? {
            if self.at_symbol(Symbol::Path) {
                return Err(self.bare_path());
            }
            if !self.at_assumed_path() {
                return Err(Message::refused(self.line_place(), "a prefix group holds only prefixes, each `_::name`")
                    .with_why(
                        "a prefix is a number with a name, as `_::dozen = 12`, which makes units such as `dozenitems`.",
                    ));
            }
            self.advance();
            self.advance();
            let member = self.expect_name("a prefix's name")?;
            self.expect_symbol(Symbol::Equals)?;
            let amount = self.unary()?;
            self.end_line()?;
            members.push((member, amount));
        }
        self.end_of(&opener)?;
        Ok(PrefixGroup { name, members, place: opener.place })
    }

    /// Whether a unit's `per` or `times` is next (D275).
    fn at_unit_word(&self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Name("per" | "times")))
    }

    /// A unit as written: its name, `.point` when it's a point, and each more after `times`, multiplying, or `per`,
    /// dividing, read left to right; one with nothing over the line starts with `per` (D112, D121, D267, D275).
    #[cold]
    fn unit_written(&mut self) -> Result<UnitWritten<'a>, Message> {
        let start = self.here();
        let (mut over, mut under) = (Vec::new(), Vec::new());
        let mut point = false;
        if !matches!(self.peek_kind(), Some(TokenKind::Name("per"))) {
            over.push(self.unit_name()?);
            if self.at_symbol(Symbol::Dot)
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Name("point")))
            {
                self.advance();
                self.advance();
                point = true;
            }
        }
        while self.at_unit_word() {
            let dividing = matches!(self.peek_kind(), Some(TokenKind::Name("per")));
            self.advance();
            let next = self.unit_name()?;
            if dividing { under.push(next) } else { over.push(next) }
        }
        Ok(UnitWritten { over, under, point, place: start.to(self.previous_place()) })
    }

    /// trace: D275. A `**` right after a unit, which could raise the unit or the whole number: refused, with both ways
    /// to write it. `number` is the number's place, or nothing for a type's unit, which has only one.
    #[cold]
    fn power_of_unit(&self, number: Option<Place>, unit: &UnitWritten<'a>) -> Message {
        let at = self.here();
        let last = unit.under.last().or(unit.over.last());
        let power = match self.peek_at(1) {
            Some(Token { kind: TokenKind::Int(digits), .. }) => {
                digits.parse::<usize>().ok().filter(|&n| (2..=8).contains(&n))
            }
            _ => None,
        };
        let written = self.written_at(unit.place).unwrap_or_default();
        let repeated = last.zip(power).map(|(last, power)| {
            let (word, name) = (if unit.under.is_empty() { "times" } else { "per" }, last.name.text);
            let name = last.group.as_ref().map_or(name.to_owned(), |group| format!("{}::{name}", group.text));
            written.clone() + &format!(" {word} {name}").repeat(power - 1)
        });
        let why = "symbols are maths on values, and a unit is written with words, `times` and `per`.";
        let Some(number) = number else {
            let message = Message::refused(at, "a unit has no `**`").with_why(why);
            let end = self.peek_at(1).map_or(at, |token| token.place);
            return match repeated.and_then(|unit_text| self.line_with(unit.place, end, &unit_text)) {
                Some(fixed) => message.with_fix(fixed),
                None => message,
            };
        };
        let whole = number.to(unit.place);
        let measured = self.written_at(whole).unwrap_or_default();
        let digits = self.written_at(number).unwrap_or_default();
        let exponent = self.peek_at(1).and_then(|token| self.written_at(token.place)).unwrap_or_default();
        let message =
            Message::refused(at, format!("`{measured} ** {exponent}` could raise the unit or the whole number"));
        match repeated {
            Some(repeated) => message.with_why(format!(
                "symbols are maths on values, and a unit is written with words. It's one of\n{digits} {repeated}\n({measured}) ** {exponent}"
            )),
            None => message.with_why(format!("a value with a unit goes in brackets to be raised, as `({measured}) ** {exponent}`.")),
        }
    }

    /// Whether `_::` starts here: a member of the group around it, or one the call before it is handled by (D179).
    #[cold]
    fn at_assumed_path(&self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Underscore))
            && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Path)))
    }

    /// trace: D179. A `::` with nothing on its left, refused with the line as it's written now, `_` before it.
    #[cold]
    fn bare_path(&self) -> Message {
        let at = self.here();
        let line = self.physical_line(at.line);
        let start = at.column.saturating_sub(1) as usize;
        let fixed: String = line.chars().take(start).chain("_".chars()).chain(line.chars().skip(start)).collect();
        Message::refused(at, "a `::` has a group's name or `_` on its left")
            .with_fix(fixed)
            .with_why("`::` reaches into a group, so something always stands on its left: the group's name, or `_` for the one assumed from where it stands.")
    }

    /// Whether a handler is written here: `_::name`, or a group's name and `::`, or a bare `::` to refuse.
    fn at_handler(&self) -> bool {
        self.at_symbol(Symbol::Path)
            || (matches!(self.peek_kind(), Some(TokenKind::Name(_) | TokenKind::Underscore))
                && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Path))))
    }

    /// trace: D43, D97, D252
    fn kinds(&mut self) -> Result<Kinds<'a>, Message> {
        let mut opener = self.opener("kinds");
        self.expect_keyword(Keyword::Kinds)?;
        self.expect_symbol(Symbol::Dot)?;
        if !self.at_keyword(Keyword::Proc) {
            if matches!(self.peek_kind(), Some(TokenKind::Name(name)) if *name == "handler") {
                // trace: D110. Handlers live in a `group.handler`, since they aren't kinds of a word.
                return Err(Message::refused(self.here(), "handlers live in a `group.handler`, not in `kinds`")
                    .with_why("`kinds` holds a word and its kinds, reached with `.`; `group` holds a named set, reached with `::`."));
            }
            return Err(self.unexpected("`proc`"));
        }
        self.advance();
        let word = self.expect_name("the word these are kinds of")?;
        opener.note = Note::new("kinds.proc ", word.text);
        self.end_line()?;
        let mut members = Vec::new();
        while self.in_body(&opener)? {
            if self.first_keyword() == Some(Keyword::Proc) {
                // trace: D97. The first line already says they're procedures.
                let place = self.line_place();
                let line = self.physical_line(place.line);
                let fixed = line.replacen("proc ", "", 1);
                return Err(Message::refused(place, "in `kinds.proc`, a procedure is written without `proc`")
                    .with_fix(fixed)
                    .with_why("the first line, `kinds.proc`, already says they're procedures."));
            }
            if !matches!(self.peek_kind(), Some(TokenKind::Name(_))) {
                return Err(Message::refused(self.line_place(), "a `kinds.proc` block holds only procedures")
                    .with_why(
                        "`kinds.proc` holds a word and its kinds, each a procedure, as `spawn` and `spawn.boss`.",
                    ));
            }
            self.block_depth += 1;
            members.push(self.procedure(true)?);
            self.block_depth -= 1;
        }
        self.end_of(&opener)?;
        Ok(Kinds { word, members, place: opener.place })
    }

    fn field(&mut self) -> Result<FieldDeclaration<'a>, Message> {
        let name = self.expect_name("a field's name")?;
        let written_type = self.type_after_name()?;
        Ok(FieldDeclaration { name, written_type })
    }

    /// trace: D27
    fn record(&mut self) -> Result<RecordDeclaration<'a>, Message> {
        let mut opener = self.opener("record");
        self.expect_keyword(Keyword::Record)?;
        let name = self.expect_type_name()?;
        opener.note = Note::new("record ", name.text);
        // trace: D222. A generic record's type parameters, as a procedure's.
        let type_parameters = self.type_parameters()?;
        self.end_line()?;
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        let meets = self.meets(&opener)?;
        // trace: D282. After `meets`, the values of the fields that can be left out.
        let defaults = if self.in_body(&opener)? && self.first_keyword() == Some(Keyword::Defaults) {
            self.defaults("a field's name")?
        } else {
            Vec::new()
        };
        while self.in_body(&opener)? {
            let first = self.first_keyword() == Some(Keyword::Defaults)
                || matches!(self.peek_kind(), Some(TokenKind::Name("meets")))
                    && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::OpenCurly)));
            if first {
                return Err(Message::refused(
                    self.line_place(),
                    "a record starts with its `meets` and `defaults` lines",
                )
                .with_why(
                    "`meets { … }` comes first where a record has both, then `defaults { … }`, then its fields.",
                ));
            }
            // trace: D164. A method is a `proc` inside its record, after the fields.
            if self.first_keyword() == Some(Keyword::Proc) {
                methods.push(self.procedure(false)?);
                continue;
            }
            if !methods.is_empty() {
                return Err(self.after_methods("a field", "a record's fields"));
            }
            fields.push(self.field()?);
            self.end_line()?;
        }
        self.end_of(&opener)?;
        Ok(RecordDeclaration { name, type_parameters, defaults, fields, methods, meets })
    }

    /// trace: D35, D36
    fn one_of(&mut self) -> Result<OneOfDeclaration<'a>, Message> {
        let mut opener = self.opener("one_of");
        self.expect_keyword(Keyword::OneOf)?;
        let name = self.expect_type_name()?;
        opener.note = Note::new("one_of ", name.text);
        // trace: D222. A generic `one_of`'s type parameters, as a procedure's.
        let type_parameters = self.type_parameters()?;
        self.end_line()?;
        let mut cases = Vec::new();
        let mut methods = Vec::new();
        let meets = self.meets(&opener)?;
        while self.in_body(&opener)? {
            // trace: D164. A method is a `proc` inside its `one_of`, after the cases.
            if self.first_keyword() == Some(Keyword::Proc) {
                methods.push(self.procedure(false)?);
                continue;
            }
            if !methods.is_empty() {
                return Err(self.after_methods("a case", "a `one_of`'s cases"));
            }
            if self.first_keyword() == Some(Keyword::Defaults) {
                return Err(Message::not_designed_yet(self.line_place(), "a `defaults` line for what a case carries"));
            }
            let case_name = self.expect_name("a case's name")?;
            let mut fields = Vec::new();
            // trace: D231. A case's values are declared in `{ }`, as `hurt{amount : Int}`.
            if self.at_symbol(Symbol::OpenSquare) {
                return Err(self.old_list("a case's values"));
            }
            if self.at_symbol(Symbol::OpenCurly) {
                self.spaced(0, TOUCHING)?;
                self.advance();
                loop {
                    fields.push(self.field()?);
                    if !self.another(Symbol::CloseCurly)? {
                        break;
                    }
                }
                self.expect_symbol(Symbol::CloseCurly)?;
            }
            self.end_line()?;
            cases.push(CaseDeclaration { name: case_name, fields });
        }
        self.end_of(&opener)?;
        Ok(OneOfDeclaration { name, type_parameters, cases, methods, meets })
    }

    /// trace: D167, D232. A record's or `one_of`'s first line, `meets { … }`, naming the requirements it meets.
    fn meets(&mut self, opener: &Opener<'a>) -> Result<Vec<Word<'a>>, Message> {
        let starts = self.in_body(opener)?
            && matches!(self.peek_kind(), Some(TokenKind::Name("meets")))
            && matches!(
                self.peek_at(1).map(|token| &token.kind),
                Some(TokenKind::Symbol(Symbol::OpenSquare | Symbol::OpenCurly))
            );
        if !starts {
            return Ok(Vec::new());
        }
        self.advance();
        self.open_list("`meets`")?;
        let mut names = Vec::new();
        loop {
            names.push(self.expect_type_name()?);
            if !self.another(Symbol::CloseCurly)? {
                break;
            }
        }
        self.expect_symbol(Symbol::CloseCurly)?;
        self.end_line()?;
        Ok(names)
    }

    /// trace: D164. A field or case written after a method.
    #[cold]
    fn after_methods(&self, what: &str, belong: &str) -> Message {
        Message::refused(self.here(), format!("{what} comes after a method"))
            .with_why(format!("{belong} come first, then its methods, so a type's data reads before what it does."))
    }

    // ---- types ----

    /// Whether a type starts here (D262).
    #[cold]
    fn at_type(&self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::TypeName(_)))
            || (self.cursor && matches!(self.peek_kind(), Some(TokenKind::Name(super::lexer::CURSOR))))
    }

    /// The line `place` is on, with what stands from it up to `end` replaced by `text`.
    #[cold]
    fn line_with(&self, place: Place, end: Place, text: &str) -> Option<String> {
        if end.line != place.line {
            return None;
        }
        let mut line: Vec<char> = self.physical_line(place.line).chars().collect();
        let (from, to) = (place.column.checked_sub(1)? as usize, (end.column + end.width).checked_sub(1)? as usize);
        if from > to || to > line.len() {
            return None;
        }
        line.splice(from..to, text.chars());
        Some(line.into_iter().collect())
    }

    /// trace: D262. A type with nothing in front of it, refused with the mark that goes there as the fix.
    #[cold]
    fn unmarked_type(&self, mark: &str, what: &str) -> Message {
        let before = self.previous_place();
        let after = Place::new(before.line, before.column + before.width, 0);
        let message = Message::refused(self.here(), what).with_why(TYPE_PLACES);
        match self.line_with(after, after, mark) {
            Some(fixed) if self.here().line == before.line => message.with_fix(fixed),
            _ => message,
        }
    }

    /// trace: D261, D262. The type after a parameter's or a field's name, what it holds, after a spaced ` : `.
    fn type_after_name(&mut self) -> Result<TypeExpression<'a>, Message> {
        if !self.at_symbol(Symbol::Colon) {
            if self.at_type() {
                return Err(self.unmarked_type(" :", "a type has a ` : ` in front of it"));
            }
            return Err(self.unexpected("` : ` and a type"));
        }
        self.spaced(1, "a `:` before a type has a space on each side, as `hp : Int`; one giving a value has none before it, as `hp: 30`.")?;
        self.advance();
        self.type_expression()
    }

    /// trace: D31, D262, D265. A type by its name, with what it holds in `< >` and its unit and limits in `[ ]`.
    fn type_expression(&mut self) -> Result<TypeExpression<'a>, Message> {
        self.expression_depth += 1;
        if self.expression_depth > MAX_EXPRESSION_DEPTH {
            return Err(self.too_deep());
        }
        if matches!(self.peek_kind(), Some(TokenKind::Underscore)) {
            return Err(Message::refused(self.here(), "`_` isn't a type")
                .with_why("a name never has its type written, and everywhere else a type is written out."));
        }
        let name = self.expect_type_name()?;
        let place = name.place;
        let mut blanks = Vec::new();
        if self.at_symbol(Symbol::TypeOpen) {
            self.advance();
            loop {
                let label = match (self.peek_kind(), self.peek_at(1).map(|token| &token.kind)) {
                    (Some(TokenKind::Name(_)), Some(TokenKind::Symbol(Symbol::Colon))) => {
                        let label = self.expect_name("a label")?;
                        self.value_colon()?;
                        Some(label)
                    }
                    _ => None,
                };
                blanks.push((label, self.type_expression()?));
                if !self.another(Symbol::TypeClose)? {
                    break;
                }
            }
            if !self.at_symbol(Symbol::TypeClose) {
                return Err(self.unexpected("`>`"));
            }
            self.advance();
        }
        let settings = if self.at_settings() { self.settings()? } else { Vec::new() };
        self.expression_depth -= 1;
        Ok(TypeExpression { name, blanks, settings, place: place.to(self.previous_place()) })
    }

    /// Whether a `[` touches what's before it.
    fn at_settings(&self) -> bool {
        self.at_symbol(Symbol::OpenSquare)
            && matches!(self.peek().map(|token| token.gap), Some(Gap::Spaces(0) | Gap::LineBreak))
    }

    /// `[limit: value, …]`, after a type or a new name (D107, D239).
    #[cold]
    fn settings(&mut self) -> Result<Settings<'a>, Message> {
        self.expect_symbol(Symbol::OpenSquare)?;
        let mut settings = Vec::new();
        loop {
            let mut path = vec![self.expect_name("a limit's name, as `min` or `len.max`,")?];
            while self.at_symbol(Symbol::Dot) {
                self.advance();
                path.push(self.expect_name("a limit's name")?);
            }
            self.value_colon()?;
            if let [word] = path.as_slice()
                && word.text == "unit"
            {
                // trace: D265. A number's unit is a label in its type's `[ ]`, before any limit.
                let label = word.place;
                let unit = self.unit_written()?;
                if self.at_symbol(Symbol::Power) {
                    return Err(self.power_of_unit(None, &unit));
                }
                let place = unit.place;
                if !settings.is_empty() {
                    return Err(self.unit_after_limits(&settings, label.to(place)));
                }
                let value = self.expression(ExpressionKind::Unit(Box::new(unit)), place);
                settings.push((path, value));
            } else {
                // A ranged number's edge can be below zero (D107).
                settings.push((path, self.unary()?));
            }
            if !self.another(Symbol::CloseSquare)? {
                break;
            }
        }
        self.expect_symbol(Symbol::CloseSquare)?;
        Ok(settings)
    }

    /// trace: D265. A type's unit written after a limit, refused with it in front as the fix.
    #[cold]
    fn unit_after_limits(&self, before: &Settings<'a>, unit: Place) -> Message {
        let message = Message::refused(unit, "a type's unit goes before its limits")
            .with_why("the unit comes first in a number type's `[ ]`, as `BinRat[unit: secs, min: 0]`.");
        let first = before.first().and_then(|(path, _)| path.first()).map(|word| word.place);
        let last = before.last().map(|(_, value)| value.place);
        let (Some(first), Some(last)) = (first, last) else { return message };
        let (Some(limits), Some(written)) = (self.written_at(first.to(last)), self.written_at(unit)) else {
            return message;
        };
        match self.line_with(first, unit, &format!("{written}, {limits}")) {
            Some(fixed) if first.line == last.line => message.with_fix(fixed),
            _ => message,
        }
    }

    /// Limits in their `[ ]`, each value as the script writes it, or nothing when there are none.
    fn limits_text<'t>(&self, limits: impl Iterator<Item = &'t (Vec<Word<'a>>, Expression<'a>)>) -> Option<String>
    where
        'a: 't,
    {
        let mut written = Vec::new();
        for (path, value) in limits {
            let path: Vec<&str> = path.iter().map(|word| word.text).collect();
            written.push(format!("{}: {}", path.join("."), self.written_at(value.place)?));
        }
        Some(if written.is_empty() { String::new() } else { format!("[{}]", written.join(", ")) })
    }

    /// The script as written at `place`, when it's on one line.
    #[cold]
    fn written_at(&self, place: Place) -> Option<String> {
        let line: Vec<char> = self.physical_line(place.line).chars().collect();
        let from = place.column.checked_sub(1)? as usize;
        line.get(from..from + place.width as usize).map(|part| part.iter().collect())
    }

    /// trace: D239. A name being made with its type written, as before D239: refused, with the type gone, or only its
    /// limits kept, and the `=` or `<-` its making takes, as the fix.
    #[cold]
    fn typed_name(&mut self, name: Place, makes_mutable: bool) -> Message {
        let mut message = Message::refused(self.here(), "a name never has its type written")
            .with_why("Lohk works a name's type out from its value before the script runs, and checks it just as strictly; only a limit is written, right after the name, as `mut hp[min: 0] <- 30`.");
        if let Some(fixed) = self.untyped_line(name, makes_mutable) {
            message = message.with_fix(fixed);
        }
        message
    }

    /// The line making `name` with the type about to be read, after its `:`, left out but for its limits.
    fn untyped_line(&mut self, name: Place, makes_mutable: bool) -> Option<String> {
        self.advance();
        let mut limits = String::new();
        let mut exact = false;
        if matches!(self.peek_kind(), Some(TokenKind::Underscore)) {
            self.advance();
        } else {
            let written = self.type_expression().ok()?;
            exact = written.name.text == "Decimal";
            limits = self.limits_text(limits_of(&written))?;
        }
        let assign = self.here();
        if !self.at_symbol(Symbol::Equals) && !self.at_symbol(Symbol::Change) {
            return None;
        }
        self.advance();
        // trace: D240. A number that was a `Decimal` by its written type says so itself.
        let number = matches!(self.peek_kind(), Some(TokenKind::Int(_) | TokenKind::BinRat { approximate: false, .. }));
        let exactly = if exact && number { "exactly " } else { "" };
        if assign.line != name.line {
            return None;
        }
        let line: Vec<char> = self.physical_line(name.line).chars().collect();
        let before: String = line.get(..(name.column + name.width).saturating_sub(1) as usize)?.iter().collect();
        let after: String = line.get((assign.column + assign.width).saturating_sub(1) as usize..)?.iter().collect();
        let symbol = if makes_mutable { "<-" } else { "=" };
        Some(format!("{before}{limits} {symbol} {exactly}{}", after.trim_start()))
    }

    /// The `=` or `<-` of a statement (D237).
    fn assign(&mut self, wanted: &str) -> Result<Assign, Message> {
        let assign = match self.peek_kind() {
            Some(TokenKind::Symbol(Symbol::Equals)) => Assign::Equals,
            Some(TokenKind::Symbol(Symbol::Change)) => Assign::Arrow,
            _ => return Err(self.unexpected(wanted)),
        };
        self.advance();
        Ok(assign)
    }

    /// A new name's limits, in `[ ]` right after it (D239).
    #[cold]
    fn name_limits(&mut self) -> Result<Settings<'a>, Message> {
        let limits = self.settings()?;
        match limits.iter().find(|(_, value)| matches!(value.kind, ExpressionKind::Unit(_))) {
            Some((_, unit)) => Err(Message::refused(unit.place, "a unit isn't a limit").with_why(
                "a name's unit comes from its value, as `left = 2.0 secs`, and only its limits go in `[ ]` after it.",
            )),
            None => Ok(limits),
        }
    }

    // ---- statements ----

    #[allow(clippy::too_many_lines)] // one case per kind of statement
    fn statement(&mut self) -> Result<Statement<'a>, Message> {
        let place = self.line_place();
        if self.block_depth > 0
            && let Some(doc) = self.line().and_then(|line| line.documented)
        {
            // trace: D91. Inside a block, only a name could be a declaration, and none of D91's are made there.
            let makes_a_name = matches!(self.first_keyword(), Some(Keyword::Mut | Keyword::Unused))
                || matches!(
                    (self.peek_kind(), self.peek_at(1).map(|token| &token.kind)),
                    (Some(TokenKind::Name(_)), Some(TokenKind::Symbol(Symbol::Equals)))
                );
            if makes_a_name {
                return Err(Message::not_designed_yet(doc, "a `///` before a variable made inside a block"));
            }
            return Err(self.refuse_doc(doc));
        }
        let kind = match self.first_keyword() {
            Some(keyword @ (Keyword::Mut | Keyword::Unused)) => {
                self.advance();
                let marker = if keyword == Keyword::Mut { Marker::Mut } else { Marker::Unused };
                let name = self.expect_name("a name")?;
                // trace: D239. A new name's limits go right after it.
                let limits = if self.at_settings() { Some(Box::new(self.name_limits()?)) } else { None };
                if self.at_symbol(Symbol::Colon) {
                    return Err(self.typed_name(name.place, marker == Marker::Mut));
                }
                // trace: D237. `mut` makes a name with `<-`, and `unused` with `=`; the checker refuses the other.
                let assign = self.assign(if marker == Marker::Mut { "`<-`" } else { "`=`" })?;
                let (value, type_note) = self.value_with_note()?;
                StatementKind::Name { marker, name, limits, assign, value, type_note }
            }
            Some(Keyword::If) => return self.if_statement(),
            Some(Keyword::While) => {
                let opener = self.opener("while");
                self.advance();
                let condition = self.full_expression()?;
                self.end_line()?;
                let body = self.body(&opener)?;
                self.end_of(&opener)?;
                return Ok(Statement { kind: StatementKind::While { condition, body }, place });
            }
            Some(Keyword::ForEach) => return self.for_each(),
            Some(Keyword::For) => return self.for_counting(),
            Some(Keyword::Match) => return self.match_statement(),
            Some(Keyword::Break) => {
                self.advance();
                // trace: D283. `break name` leaves the loop that makes that name.
                let name = if self.peek().is_some() { Some(self.expect_name("a loop's name")?) } else { None };
                self.end_line()?;
                return Ok(Statement { kind: StatementKind::Break(name), place });
            }
            Some(Keyword::Return) => {
                self.advance();
                if self.peek().is_none() {
                    self.end_line()?;
                    return Ok(Statement { kind: StatementKind::Return(None), place });
                }
                let value = self.value_with_otherwise()?;
                return Ok(Statement { kind: StatementKind::Return(Some(value)), place });
            }
            Some(Keyword::Fail) => {
                self.advance();
                let name = self.expect_name("a failure's name")?;
                self.end_line()?;
                return Ok(Statement { kind: StatementKind::Fail(name), place });
            }
            Some(Keyword::Instead) => {
                self.advance();
                let value = self.full_expression()?;
                self.end_line()?;
                return Ok(Statement { kind: StatementKind::Use(value), place });
            }
            Some(keyword @ (Keyword::Proc | Keyword::Kinds | Keyword::Record | Keyword::OneOf)) => {
                // trace: D93
                return Err(Message::refused(
                    place,
                    format!("a `{}` is declared at the top level, not inside a block", keyword.word()),
                )
                .with_why("procedures, `kinds`, records and `one_of`s are declared at a script's top level only."));
            }
            Some(Keyword::Priv) => {
                // trace: D278
                return Err(Message::refused(place, "`priv` goes only in front of what's made at the top level")
                    .with_why("nothing made inside a block can be taken out of its file anyway."));
            }
            Some(keyword @ (Keyword::Labels | Keyword::Defaults)) => {
                // trace: D41, D42
                return Err(Message::refused(
                    place,
                    format!("a `{}` line goes at the top of a procedure's body", keyword.word()),
                )
                .with_why("`labels` is the first line of a procedure's body, and `defaults` comes right after it."));
            }
            Some(keyword @ (Keyword::Elif | Keyword::Else | Keyword::Case | Keyword::End)) => {
                return Err(Message::refused(place, format!("this `{}` has no block to belong to", keyword.word())));
            }
            _ => {
                // trace: D239. `board[len: 64] = {all: 0}`: a new name's limits, whose words never reach an item.
                if self.at_limited_name() {
                    let name = self.expect_name("a name")?;
                    let limits = Some(Box::new(self.name_limits()?));
                    if self.at_symbol(Symbol::Colon) {
                        return Err(self.typed_name(name.place, false));
                    }
                    let assign = self.assign("`=`")?;
                    let (value, type_note) = self.value_with_note()?;
                    let kind = StatementKind::Name { marker: Marker::None, name, limits, assign, value, type_note };
                    return Ok(Statement { kind, place });
                }
                let target = self.full_expression()?;
                if self.at_symbol(Symbol::Colon) && matches!(target.kind, ExpressionKind::Name(_)) {
                    return Err(self.typed_name(target.place, false));
                }
                if self.at_symbol(Symbol::Equals) || self.at_symbol(Symbol::Change) {
                    let assign = self.assign("`=` or `<-`")?;
                    let (value, type_note) = if assign == Assign::Arrow {
                        (self.value_with_otherwise()?, None)
                    } else {
                        self.value_with_note()?
                    };
                    match target.kind {
                        ExpressionKind::Name(text) => StatementKind::Name {
                            marker: Marker::None,
                            name: Word { text, place: target.place },
                            limits: None,
                            assign,
                            value,
                            type_note,
                        },
                        ExpressionKind::Member { .. } | ExpressionKind::Bracketed { .. } => {
                            StatementKind::Change { place: target, assign, value }
                        }
                        _ => {
                            return Err(Message::refused(target.place, "this can't be given a value").with_why(
                                "`=` gives a name its value, and `<-` puts one into a variable, a field or an item.",
                            ));
                        }
                    }
                } else if self.at_keyword(Keyword::Otherwise) {
                    let call = self.otherwise(target)?;
                    return Ok(Statement { kind: StatementKind::Expression(call), place });
                } else {
                    self.end_line()?;
                    return Ok(Statement { kind: StatementKind::Expression(target), place });
                }
            }
        };
        Ok(Statement { kind, place })
    }

    /// Whether a new name with its limits starts here, as `board[len: 64]`: a limit's word, never `pos:`, `offset:` or
    /// `key:`, stands in its `[ ]` (D239).
    fn at_limited_name(&self) -> bool {
        matches!(self.peek_kind(), Some(TokenKind::Name(_)))
            && matches!(
                self.peek_at(1),
                Some(Token { kind: TokenKind::Symbol(Symbol::OpenSquare), gap: Gap::Spaces(0), .. })
            )
            && matches!(self.peek_at(2).map(|token| &token.kind), Some(TokenKind::Name("min" | "max" | "len")))
            && matches!(self.peek_at(3).map(|token| &token.kind), Some(TokenKind::Symbol(Symbol::Colon | Symbol::Dot)))
    }

    /// The value of a line that makes a name, with the `\\` note after it when one is written (D208).
    fn value_with_note(&mut self) -> Result<(Expression<'a>, TypeNote), Message> {
        let value = self.full_expression()?;
        if self.at_keyword(Keyword::Otherwise) {
            return Ok((self.otherwise(value)?, None));
        }
        let note = match self.peek() {
            Some(Token { kind: TokenKind::Note(note), place, .. }) => Some(Box::new((note.clone(), *place))),
            _ => None,
        };
        if note.is_some() {
            self.advance();
        }
        self.end_line()?;
        Ok((value, note))
    }

    /// A statement's value, which may carry an `otherwise` block (Unio D40). Ends the line either way.
    fn value_with_otherwise(&mut self) -> Result<Expression<'a>, Message> {
        let value = self.full_expression()?;
        if self.at_keyword(Keyword::Otherwise) {
            self.otherwise(value)
        } else {
            self.end_line()?;
            Ok(value)
        }
    }

    /// trace: D37, Unio D40
    #[cold]
    fn otherwise(&mut self, call: Expression<'a>) -> Result<Expression<'a>, Message> {
        let opener = self.opener("otherwise");
        let place = call.place;
        let at = self.expect_keyword(Keyword::Otherwise)?;
        if self.peek().is_some() {
            // trace: D98. `otherwise` is only ever a block; on one line a handler follows `??`.
            let line = self.physical_line(at.line);
            let start = at.column.saturating_sub(1) as usize;
            let fixed: String =
                line.chars().take(start).chain("??".chars()).chain(line.chars().skip(start + 9)).collect();
            return Err(Message::refused(at, "`otherwise` opens a block of cases; on one line, a handler follows `??`")
                .with_fix(fixed)
                .with_why("`??` deals with a failure on one line, with a value, `ignore`, `crash` or a handler; `otherwise` is only ever a block."));
        }
        self.end_line()?;
        let mut cases = Vec::new();
        let mut includes = Vec::new();
        while self.in_body(&opener)? {
            // trace: Unio D43. `include` brings a handler's cases in beside the block's own.
            if matches!(self.peek_kind(), Some(TokenKind::Name(word)) if *word == "include")
                && matches!(
                    self.peek_at(1).map(|token| &token.kind),
                    Some(TokenKind::Symbol(Symbol::Path) | TokenKind::Name(_) | TokenKind::Underscore)
                )
            {
                self.advance();
                includes.push(self.handler_use()?);
                self.end_line()?;
                continue;
            }
            let case_opener = self.opener("case");
            self.expect_keyword(Keyword::Case)?;
            let failure = self.expect_name("a failure's name")?;
            self.end_line()?;
            let body = self.case_body(&case_opener, &opener)?;
            cases.push(OtherwiseCase { failure, body });
        }
        self.end_of(&opener)?;
        Ok(self.expression(ExpressionKind::Otherwise { call: Box::new(call), cases, includes }, place))
    }

    /// A case's body: it runs until the next `case` or the block's `end` (D37).
    fn case_body(&mut self, case: &Opener<'a>, block: &Opener<'a>) -> Result<Block<'a>, Message> {
        self.block_depth += 1;
        if self.block_depth > MAX_BLOCK_DEPTH {
            return Err(Message::not_built_yet(
                case.place,
                format!("blocks nested more than {MAX_BLOCK_DEPTH} deep (D20) aren't"),
            ));
        }
        let mut body = Vec::new();
        loop {
            let Some(line) = self.line() else {
                if self.cursor {
                    break;
                }
                return Err(self.no_end(block));
            };
            if line.indentation <= case.indentation {
                break;
            }
            if line.indentation != case.indentation + LEVEL {
                return Err(wrong_indentation(line, case.indentation + LEVEL));
            }
            body.push(self.statement()?);
        }
        self.block_depth -= 1;
        Ok(body)
    }

    /// trace: D9, D10, D20
    fn if_statement(&mut self) -> Result<Statement<'a>, Message> {
        let opener = self.opener("if");
        self.expect_keyword(Keyword::If)?;
        let mut branches = Vec::new();
        let condition = self.full_expression()?;
        self.end_line()?;
        branches.push((condition, self.body(&opener)?));
        let mut otherwise = None;
        loop {
            if self.line().is_none() {
                if self.cursor {
                    break;
                }
                return Err(self.no_end(&opener));
            }
            match self.first_keyword() {
                Some(Keyword::Elif) => {
                    self.advance();
                    let condition = self.full_expression()?;
                    self.end_line()?;
                    branches.push((condition, self.body(&opener)?));
                }
                Some(Keyword::Else) => {
                    self.advance();
                    if self.at_keyword(Keyword::If) {
                        // trace: D10, D40
                        return Err(Message::refused(self.here(), "Lohk writes `elif`, not `else if`")
                            .with_why("`elif` is short for \"else if\"."));
                    }
                    self.end_line()?;
                    self.in_else.push(opener.indentation);
                    let body = self.body(&opener);
                    self.in_else.pop();
                    otherwise = Some(body?);
                    break;
                }
                _ => break,
            }
        }
        self.end_of(&opener)?;
        Ok(Statement { kind: StatementKind::If { branches, otherwise }, place: opener.place })
    }

    /// trace: D172. `for i from 1 to 3`, `for i from 0 before size` and `step_by`: counting, with `range`'s words
    /// and no brackets or colons. On this line a bare `to` ends the first number rather than measuring it, so
    /// measuring there is written in brackets.
    fn for_counting(&mut self) -> Result<Statement<'a>, Message> {
        let opener = self.opener("for");
        self.expect_keyword(Keyword::For)?;
        let counter_unused = self.at_keyword(Keyword::Unused);
        if counter_unused {
            self.advance();
        }
        let counter = self.expect_name("the counter's name")?;
        // `for … in`, as Python writes it, goes through items: that's `for_each`.
        if self.at_keyword(Keyword::In) {
            let line = self.physical_line(opener.place.line);
            let fixed = line.replacen("for ", "for_each ", 1);
            return Err(Message::refused(self.here(), "`for` counts, and going through items is `for_each`")
                .with_fix(fixed)
                .with_why("`for` counts from one number to another; `for_each` goes through a list's items."));
        }
        let wanted = "`from`, as in `for i from 1 to 3`";
        if !matches!(self.peek_kind(), Some(TokenKind::Name("from"))) {
            return Err(self.unexpected(wanted));
        }
        self.advance();
        let outer = self.to_ends_at.replace(self.nesting + 1);
        let from = self.full_expression();
        self.to_ends_at = outer;
        let from = from?;
        let inclusive = match self.peek_kind() {
            Some(TokenKind::Name("to")) => true,
            Some(TokenKind::Name("before")) => false,
            _ => return Err(self.unexpected("`to` or `before`")),
        };
        self.advance();
        let outer = self.to_ends_at.replace(self.nesting + 1);
        let end = self.full_expression();
        self.to_ends_at = outer;
        let end = end?;
        let step = if matches!(self.peek_kind(), Some(TokenKind::Name("step_by"))) {
            self.advance();
            Some(self.full_expression()?)
        } else {
            None
        };
        self.end_line()?;
        let body = self.body(&opener)?;
        self.end_of(&opener)?;
        Ok(Statement {
            kind: StatementKind::For { counter, counter_unused, from, end, inclusive, step, body },
            place: opener.place,
        })
    }

    /// trace: D22, D33, Unio D171, D174
    fn for_each(&mut self) -> Result<Statement<'a>, Message> {
        let opener = self.opener("for_each");
        self.expect_keyword(Keyword::ForEach)?;
        // trace: D61
        let item_unused = self.at_keyword(Keyword::Unused);
        if item_unused {
            self.advance();
        }
        let item = self.expect_name("the item's name")?;
        let mut position_unused = false;
        let position = if self.at_keyword(Keyword::At) {
            self.advance();
            let kind = match self.peek_kind() {
                Some(TokenKind::Name(name)) if *name == "pos" => PositionKind::Pos,
                Some(TokenKind::Name(name)) if *name == "offset" => PositionKind::Offset,
                Some(TokenKind::Name(name)) if *name == "key" => PositionKind::Key,
                _ => return Err(self.unexpected("`pos`, `offset` or `key`")),
            };
            self.advance();
            // trace: D86. An `at` name that's never read is marked `unused`.
            if self.at_keyword(Keyword::Unused) {
                self.advance();
                position_unused = true;
            }
            Some((kind, self.expect_name("a name")?))
        } else {
            None
        };
        self.expect_keyword(Keyword::In)?;
        let source = self.full_expression()?;
        self.end_line()?;
        let body = self.body(&opener)?;
        self.end_of(&opener)?;
        Ok(Statement {
            kind: StatementKind::ForEach { item, item_unused, position, position_unused, source, body },
            place: opener.place,
        })
    }

    /// trace: D37
    fn match_statement(&mut self) -> Result<Statement<'a>, Message> {
        let opener = self.opener("match");
        self.expect_keyword(Keyword::Match)?;
        let subject = self.full_expression()?;
        self.end_line()?;
        let mut cases = Vec::new();
        while self.in_body(&opener)? {
            let case_opener = self.opener("case");
            self.expect_keyword(Keyword::Case)?;
            let name = self.expect_name("a case's name")?;
            let mut values = Vec::new();
            // trace: D231. A case's values are taken out in `{ }`, as `case hurt{amount}`.
            if self.at_symbol(Symbol::OpenSquare) {
                return Err(self.old_list("the values a case takes out"));
            }
            if self.at_symbol(Symbol::OpenCurly) {
                self.spaced(0, TOUCHING)?;
                self.advance();
                loop {
                    values.push(self.expect_name("a name for one of the case's values")?);
                    if !self.another(Symbol::CloseCurly)? {
                        break;
                    }
                }
                self.expect_symbol(Symbol::CloseCurly)?;
            }
            self.end_line()?;
            let body = self.case_body(&case_opener, &opener)?;
            cases.push(MatchCase { name, values, body });
        }
        self.end_of(&opener)?;
        Ok(Statement { kind: StatementKind::Match { subject, cases }, place: opener.place })
    }

    // ---- expressions ----

    #[cold]
    fn too_deep(&self) -> Message {
        Message::not_built_yet(
            self.here(),
            format!("values nested more than {MAX_EXPRESSION_DEPTH} deep in one statement aren't"),
        )
    }

    fn deeper(&mut self) -> Result<(), Message> {
        self.expression_depth += 1;
        if self.expression_depth > MAX_EXPRESSION_DEPTH { Err(self.too_deep()) } else { Ok(()) }
    }

    /// A whole expression: slides come last, taking everything on their left (Unio D73).
    fn full_expression(&mut self) -> Result<Expression<'a>, Message> {
        self.nesting += 1;
        let read = self.full_expression_here();
        self.nesting -= 1;
        read
    }

    fn full_expression_here(&mut self) -> Result<Expression<'a>, Message> {
        let saved = self.expression_depth;
        // Most values are one operand with no operator after it, so the operand is read first, and the operators'
        // levels, from `or` down, are gone through only when an operator follows: each level gives back what it reads
        // unchanged when its operator isn't next, so this reads the same (D140).
        let start = if self.at_keyword(Keyword::Not) || self.at_symbol(Symbol::Negate) {
            self.or_expression()?
        } else {
            let operand = self.operand()?;
            if self.at_operator() {
                self.pending = Some(operand);
                self.or_expression()?
            } else {
                operand
            }
        };
        let result = if self.at_symbol(Symbol::Slide) { self.slide(start) } else { Ok(start) };
        self.expression_depth = saved;
        result
    }

    /// trace: Unio D5, D73, D81
    fn slide(&mut self, start: Expression<'a>) -> Result<Expression<'a>, Message> {
        let place = start.place;
        let mut steps = Vec::new();
        while self.at_symbol(Symbol::Slide) {
            self.advance();
            let step_place = self.here();
            let mut target = match self.peek_kind() {
                Some(TokenKind::Name(name)) => {
                    let name = *name;
                    self.advance();
                    self.expression(ExpressionKind::Name(name), step_place)
                }
                Some(TokenKind::Keyword(Keyword::Be)) => {
                    self.advance();
                    self.expression(ExpressionKind::Name("be"), step_place)
                }
                _ => return Err(self.unexpected("a procedure's name")),
            };
            while self.at_symbol(Symbol::Dot) {
                self.advance();
                let name = self.member_name()?;
                let member_place = target.place.to(name.place);
                target = self
                    .expression(ExpressionKind::Member { receiver: Box::new(target), part: false, name }, member_place);
            }
            let arguments = if self.at_symbol(Symbol::OpenRound) {
                self.advance();
                Some(self.entries(Symbol::CloseRound)?)
            } else {
                None
            };
            steps.push(SlideStep { target, arguments, place: step_place });
        }
        let mut slide = self.expression(ExpressionKind::Slide { start: Box::new(start), steps }, place);
        // trace: D233. A failure after the last step is dealt with for the whole statement, as
        // `stock |> remove(key: "sword") ?? ignore`.
        while self.at_symbol(Symbol::Question) || self.at_symbol(Symbol::QuestionQuestion) {
            slide = self.failure_after(slide)?;
        }
        if let Some(token) = self.peek()
            && !matches!(token.kind, TokenKind::Keyword(Keyword::Otherwise))
            && !matches!(
                token.kind,
                TokenKind::Symbol(Symbol::CloseRound | Symbol::CloseSquare | Symbol::CloseCurly | Symbol::Comma)
            )
        {
            // trace: Unio D81
            return Err(Message::refused(
                token.place,
                format!("{} comes after a slide's last step", token.kind.describe()),
            )
            .with_why("a slide's step is a procedure, so anything after the slide needs the slide in `( )`."));
        }
        Ok(slide)
    }

    /// `?` or `??` and what follows it, after `value`, which it deals with the failures of (D44, D98, Unio D23).
    fn failure_after(&mut self, value: Expression<'a>) -> Result<Expression<'a>, Message> {
        if self.at_symbol(Symbol::Question) {
            let place = value.place.to(self.here());
            self.advance();
            return Ok(self.expression(ExpressionKind::Try(Box::new(value)), place));
        }
        self.expect_symbol(Symbol::QuestionQuestion)?;
        let fallback = if self.at_keyword(Keyword::Ignore) {
            self.advance();
            Fallback::Ignore
        } else if self.at_keyword(Keyword::Crash) {
            self.advance();
            Fallback::Crash
        } else if self.at_handler() {
            // trace: D98. On one line, a handler follows `??`.
            Fallback::Handler(Box::new(self.handler_use()?))
        } else {
            Fallback::Value(Box::new(self.unary()?))
        };
        let place = value.place.to(self.previous_place());
        Ok(self.expression(ExpressionKind::Handled { call: Box::new(value), fallback }, place))
    }

    /// Whether an operator that one of the operators' levels reads is next, after an operand.
    fn at_operator(&self) -> bool {
        matches!(
            self.peek_kind(),
            Some(
                TokenKind::Keyword(
                    Keyword::Or
                        | Keyword::And
                        | Keyword::Eq
                        | Keyword::NotEq
                        | Keyword::AtLeast
                        | Keyword::AtMost
                        | Keyword::Div
                        | Keyword::Rem
                        | Keyword::As
                ) | TokenKind::Symbol(
                    Symbol::Less
                        | Symbol::Greater
                        | Symbol::Ampersand
                        | Symbol::Plus
                        | Symbol::Minus
                        | Symbol::Star
                        | Symbol::Slash
                        | Symbol::Power
                ) | TokenKind::Name("to")
            )
        )
    }

    fn binary(
        &mut self,
        operator: BinaryOperator,
        left: Expression<'a>,
        right: Expression<'a>,
        at: Place,
    ) -> Expression<'a> {
        let place = left.place.to(right.place);
        self.expression(
            ExpressionKind::Binary { operator, left: Box::new(left), right: Box::new(right), operator_place: at },
            place,
        )
    }

    fn or_expression(&mut self) -> Result<Expression<'a>, Message> {
        let mut left = self.and_expression()?;
        while self.at_keyword(Keyword::Or) {
            self.deeper()?;
            let at = self.here();
            self.advance();
            let right = self.and_expression()?;
            left = self.binary(BinaryOperator::Or, left, right, at);
        }
        Ok(left)
    }

    fn and_expression(&mut self) -> Result<Expression<'a>, Message> {
        let mut left = self.not_expression()?;
        while self.at_keyword(Keyword::And) {
            self.deeper()?;
            let at = self.here();
            self.advance();
            let right = self.not_expression()?;
            left = self.binary(BinaryOperator::And, left, right, at);
        }
        Ok(left)
    }

    /// trace: Unio D34: `not` comes after comparisons and before `and`.
    fn not_expression(&mut self) -> Result<Expression<'a>, Message> {
        if self.pending.is_none() && self.at_keyword(Keyword::Not) {
            self.deeper()?;
            let place = self.here();
            self.advance();
            let operand = self.not_expression()?;
            let whole = place.to(operand.place);
            return Ok(self.expression(
                ExpressionKind::Unary { operator: UnaryOperator::Not, operand: Box::new(operand) },
                whole,
            ));
        }
        self.comparison()
    }

    fn comparison_operator(&self) -> Option<BinaryOperator> {
        match self.peek_kind()? {
            // trace: D158
            TokenKind::Keyword(Keyword::Eq) => Some(BinaryOperator::Equal),
            TokenKind::Keyword(Keyword::NotEq) => Some(BinaryOperator::NotEqual),
            TokenKind::Symbol(Symbol::Less) => Some(BinaryOperator::Less),
            TokenKind::Symbol(Symbol::Greater) => Some(BinaryOperator::Greater),
            TokenKind::Keyword(Keyword::AtLeast) => Some(BinaryOperator::AtLeast),
            TokenKind::Keyword(Keyword::AtMost) => Some(BinaryOperator::AtMost),
            _ => None,
        }
    }

    fn comparison(&mut self) -> Result<Expression<'a>, Message> {
        let left = self.measure_to()?;
        let Some(operator) = self.comparison_operator() else {
            return Ok(left);
        };
        self.deeper()?;
        let at = self.here();
        self.advance();
        let right = self.measure_to()?;
        if self.comparison_operator().is_some() {
            // trace: Unio D81
            return Err(Message::refused(self.here(), "two comparisons in a row")
                .with_why("each comparison stands alone; join two with `and`, as in `1 < x and x < 10`."));
        }
        Ok(self.binary(operator, left, right, at))
    }

    /// trace: D122, D148. `value to unit` measures a value in a unit of its group: a bare `to` between a value and a
    /// unit's name, where the label `to:` never stands. Next to maths written without brackets, which part it
    /// measures isn't decided, so it stops.
    fn measure_to(&mut self) -> Result<Expression<'a>, Message> {
        let value = self.join()?;
        let value = if self.at_keyword(Keyword::As) { self.converting(value)? } else { value };
        // trace: D172. On a `for` line, `to` ends the first number.
        if self.to_ends_at == Some(self.nesting) {
            return Ok(value);
        }
        // trace: D221. A unit to be filled in, `?U`, measures too.
        if !(matches!(self.peek_kind(), Some(TokenKind::Name("to")))
            && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Name(_)))
            || matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::TypeName(text)) if text.starts_with('?')))
        {
            return Ok(value);
        }
        // trace: D149, D249. Neither `to` nor `as` has a place in any order, so one inside the other is bracketed.
        if converts(&value) {
            return Err(self.bracketed_message(
                value.place,
                "`to` measures a value turned into another type with `as`, without brackets",
                "neither `as` nor `to` has a place in maths' order, so one next to the other goes in brackets.",
            ));
        }
        // trace: D149, Unio D72. `to` has no place in maths' order, so maths it measures is bracketed.
        if matches!(&value.kind, ExpressionKind::Binary { operator, .. } if operator.is_maths()) {
            return Err(self.bracketed_message(
                value.place,
                "this is maths measured with `to`, without brackets",
                "`to` has no place in maths' order, so the maths it measures is in brackets, as `(a + b) to ms`.",
            ));
        }
        self.advance();
        let unit = self.unit_written()?;
        let place = value.place.to(unit.place);
        let measured =
            self.expression(ExpressionKind::MeasureTo { value: Box::new(value), unit: Box::new(unit) }, place);
        if self.at_keyword(Keyword::As) {
            return Err(self.bracketed_message(
                place,
                "`as` turns a measured value into another type, without brackets",
                "neither `as` nor `to` has a place in maths' order, so one next to the other goes in brackets.",
            ));
        }
        Ok(measured)
    }

    /// A refusal whose one fix brackets what's at `place`, when it's all on one line.
    #[cold]
    fn bracketed_message(&self, place: Place, what: &str, why: &str) -> Message {
        let message = Message::refused(place, what).with_why(why);
        let line: Vec<char> = self.physical_line(place.line).chars().collect();
        let from = place.column.saturating_sub(1) as usize;
        let to = (place.column + place.width).saturating_sub(1) as usize;
        if from >= to || to > line.len() {
            return message;
        }
        let part = |from: usize, to: usize| -> String { line.get(from..to).unwrap_or(&[]).iter().collect() };
        message.with_fix(format!("{}({}){}", part(0, from), part(from, to), part(to, line.len())))
    }

    /// trace: D248 to D250, D262. `value as Int`, with a way after a dot, as `value as.floor Int`, and a `?` or `??` right
    /// after it, which deals with the conversion's failure (Unio D81). `as` has no place in maths' order, so maths
    /// right next to it is refused (D249).
    fn converting(&mut self, value: Expression<'a>) -> Result<Expression<'a>, Message> {
        self.deeper()?;
        let start = value.place;
        let at = self.here();
        let maths_before = matches!(&value.kind, ExpressionKind::Binary { operator, .. } if operator.is_maths());
        // The last value of the maths before it, which `as` could belong to instead.
        let mut last = &value;
        while let ExpressionKind::Binary { right, .. } = &last.kind {
            last = right;
        }
        let last = last.place;
        self.advance();
        let way = if self.at_symbol(Symbol::Dot) {
            self.advance();
            Some(self.conversion_way(at)?)
        } else {
            None
        };
        let target = self.type_expression()?;
        if maths_before {
            let mut why =
                "`as` has no place in maths' order, so nothing says which goes first, and brackets do.".to_owned();
            let end = self.previous_place();
            if let (Some(first), Some(held), Some(conversion)) = (
                self.written_at(Place::new(start.line, start.column, last.column.saturating_sub(start.column))),
                self.written_at(last),
                self.written_at(at.to(end)),
            ) && start.line == end.line
                && last.line == start.line
            {
                // Both ways, with no fix, since there are two (D235, D249).
                why = format!(
                    "`as` has no place in maths' order, so nothing says which goes first. It's one of\n{first}({held} {conversion})\n({first}{held}) {conversion}"
                );
            }
            return Err(Message::refused(at, "maths next to `as` needs brackets").with_why(why));
        }
        let place = start.to(self.previous_place());
        let kind = ExpressionKind::As(Box::new(Conversion { value, way, target }));
        let mut converted = self.expression(kind, place);
        while self.at_symbol(Symbol::Question) || self.at_symbol(Symbol::QuestionQuestion) {
            converted = self.failure_after(converted)?;
        }
        let maths_after = matches!(
            self.peek_kind(),
            Some(
                TokenKind::Symbol(Symbol::Plus | Symbol::Minus | Symbol::Star | Symbol::Slash | Symbol::Power)
                    | TokenKind::Keyword(Keyword::Div | Keyword::Rem)
            )
        );
        if maths_after {
            return Err(self.bracketed_message(
                converted.place,
                "maths next to `as` needs brackets",
                "`as` has no place in maths' order, so a value it gives goes in brackets next to maths.",
            ));
        }
        if self.at_keyword(Keyword::As) {
            return Err(self.bracketed_message(
                converted.place,
                "two `as` in a row need brackets",
                "each `as` turns one value into another type, so the first goes in brackets.",
            ));
        }
        Ok(converted)
    }

    /// The way after `as.`, which says how a number is turned into one that can't hold all of it (D248, D250).
    fn conversion_way(&mut self, at: Place) -> Result<Word<'a>, Message> {
        let place = self.here();
        let Some(TokenKind::Name(name)) = self.peek_kind() else {
            return Err(self.unexpected("a way, as `floor` in `as.floor`,"));
        };
        let text = match *name {
            "floor" => "floor",
            "ceil" => "ceil",
            "trunc" => "trunc",
            "nearest" => "nearest",
            "shown" => "shown",
            other => {
                return Err(Message::refused(at.to(place), format!("there's no `as.{other}`")).with_why(
                    "the ways are `as.floor`, `as.ceil`, `as.trunc`, `as.nearest` and `as.nearest.even` into a whole number, and `as.shown` and `as.nearest` into an exact one.",
                ));
            }
        };
        self.advance();
        if text == "nearest"
            && self.at_symbol(Symbol::Dot)
            && matches!(self.peek_at(1).map(|token| &token.kind), Some(TokenKind::Name("even")))
        {
            self.advance();
            let end = self.advance_place();
            return Ok(Word { text: "nearest.even", place: place.to(end) });
        }
        Ok(Word { text, place })
    }

    /// trace: D77. Text is joined only by filling it in with braces, so `&` is refused, with the braces form as the
    /// fix when the pieces are texts and names.
    fn join(&mut self) -> Result<Expression<'a>, Message> {
        let first = self.additive()?;
        if !self.at_symbol(Symbol::Ampersand) {
            return Ok(first);
        }
        let at = self.here();
        let mut pieces = vec![first];
        while self.at_symbol(Symbol::Ampersand) {
            self.deeper()?;
            self.advance();
            pieces.push(self.additive()?);
        }
        let mut message = Message::refused(at, "`&` doesn't join text; text is joined by filling it in with braces")
            .with_why("text is joined only with braces, as in `\"Score: {score}\"`, which looks like what it shows.");
        let mut filled = String::new();
        let mut fits = true;
        for piece in &pieces {
            match &piece.kind {
                ExpressionKind::Text(text) => filled.push_str(text),
                _ => match braced(piece) {
                    Some(name) => {
                        filled.push('{');
                        filled.push_str(&name);
                        filled.push('}');
                    }
                    None => fits = false,
                },
            }
        }
        let (start, end) = (pieces.first().map(|piece| piece.place), pieces.last().map(|piece| piece.place));
        if fits
            && let (Some(start), Some(end)) = (start, end)
            && start.line == end.line
        {
            let line: Vec<char> = self.physical_line(start.line).chars().collect();
            let from = start.column.saturating_sub(1) as usize;
            let to = (end.column + end.width).saturating_sub(1) as usize;
            if from <= to && to <= line.len() {
                let fixed: String = line.get(..from).unwrap_or(&[]).iter().collect::<String>()
                    + "\""
                    + &filled
                    + "\""
                    + &line.get(to..).unwrap_or(&[]).iter().collect::<String>();
                message = message.with_fix(fixed);
            }
        }
        Err(message)
    }

    fn additive(&mut self) -> Result<Expression<'a>, Message> {
        let mut left = self.multiplicative()?;
        loop {
            let operator = match self.peek_kind() {
                Some(TokenKind::Symbol(Symbol::Plus)) => BinaryOperator::Add,
                Some(TokenKind::Symbol(Symbol::Minus)) => BinaryOperator::Subtract,
                _ => break,
            };
            self.deeper()?;
            let at = self.here();
            self.advance();
            let right = self.multiplicative()?;
            left = self.binary(operator, left, right, at);
        }
        Ok(left)
    }

    fn multiplicative(&mut self) -> Result<Expression<'a>, Message> {
        let mut left = self.unary()?;
        loop {
            let at = self.here();
            let operator = match self.peek_kind() {
                Some(TokenKind::Symbol(Symbol::Star)) => {
                    self.advance();
                    BinaryOperator::Multiply
                }
                Some(TokenKind::Symbol(Symbol::Slash)) => {
                    self.advance();
                    BinaryOperator::Divide
                }
                Some(TokenKind::Keyword(keyword @ (Keyword::Div | Keyword::Rem))) => {
                    let keyword = *keyword;
                    self.advance();
                    self.rounding(keyword, at)?
                }
                _ => break,
            };
            self.deeper()?;
            let right = self.unary()?;
            left = self.binary(operator, left, right, at);
        }
        Ok(left)
    }

    /// trace: D108, D132. `a ** b` binds tighter than a negating `-`, and that than `*` and `/`.
    fn power(&mut self) -> Result<Expression<'a>, Message> {
        let base = self.operand()?;
        if !self.at_symbol(Symbol::Power) {
            return Ok(base);
        }
        if let ExpressionKind::Measured { number, unit } = &base.kind {
            return Err(self.power_of_unit(Some(number.place), unit));
        }
        let at = self.here();
        self.advance();
        self.deeper()?;
        // trace: D132. A chain groups from the right, so the exponent takes in the rest of it, and a `-` after `**`
        // negates what follows it.
        let exponent = self.unary()?;
        Ok(self.binary(BinaryOperator::Power, base, exponent, at))
    }

    /// `div` and `rem` say how they round, with `.floor` or `.trunc` (Unio D70, D71).
    fn rounding(&mut self, keyword: Keyword, at: Place) -> Result<BinaryOperator, Message> {
        let bare = || {
            Message::refused(at, format!("`{0}` needs `.floor` or `.trunc`, as in `{0}.floor`", keyword.word()))
                .with_why("how the fraction goes is always said.")
        };
        if !self.at_symbol(Symbol::Dot) {
            return Err(bare());
        }
        self.advance();
        let floor = match self.peek_kind() {
            Some(TokenKind::Name(name)) if *name == "floor" => true,
            Some(TokenKind::Name(name)) if *name == "trunc" => false,
            _ => return Err(bare()),
        };
        self.advance();
        Ok(match (keyword, floor) {
            (Keyword::Div, true) => BinaryOperator::DivFloor,
            (Keyword::Div, false) => BinaryOperator::DivTrunc,
            (_, true) => BinaryOperator::RemFloor,
            (_, false) => BinaryOperator::RemTrunc,
        })
    }

    fn unary(&mut self) -> Result<Expression<'a>, Message> {
        if self.pending.is_none() && self.at_symbol(Symbol::Negate) {
            self.deeper()?;
            let place = self.here();
            self.advance();
            // trace: D132. `**` comes before a negating `-`, so `-2 ** 2` is `-(2 ** 2)`, as maths reads -x².
            let operand = self.unary()?;
            let whole = place.to(operand.place);
            return Ok(self.expression(
                ExpressionKind::Unary { operator: UnaryOperator::Negate, operand: Box::new(operand) },
                whole,
            ));
        }
        self.power()
    }

    fn member_name(&mut self) -> Result<Word<'a>, Message> {
        match self.peek() {
            Some(Token { kind: TokenKind::Name(_) | TokenKind::TypeName(_), place, .. }) => {
                let place = *place;
                Ok(Word { text: self.take_text(), place })
            }
            _ => Err(self.unexpected("a name")),
        }
    }

    /// A single value with everything that sticks to it: `'name`, `.name`, `( )`, `[ ]`, `?` and `??` (Unio D81).
    fn operand(&mut self) -> Result<Expression<'a>, Message> {
        if let Some(value) = self.pending.take() {
            return Ok(value);
        }
        self.deeper()?;
        let mut value = self.primary()?;
        while let Some(token) = self.peek() {
            let touching = token.gap == Gap::Spaces(0);
            match token.kind {
                TokenKind::Symbol(mark @ (Symbol::Dot | Symbol::Part)) => {
                    // trace: D263. `'` reads a part of a value, and `.` makes something more exact.
                    self.advance();
                    let name = self.member_name()?;
                    let place = value.place.to(name.place);
                    let part = mark == Symbol::Part;
                    value = self.expression(ExpressionKind::Member { receiver: Box::new(value), part, name }, place);
                }
                TokenKind::Symbol(Symbol::OpenRound) if touching => {
                    self.advance();
                    let start = value.place;
                    let parts = self.entries_after(Some(Entry { label: None, value }), Symbol::CloseRound)?;
                    let place = start.to(self.previous_place());
                    value = self.expression(ExpressionKind::Call { parts }, place);
                }
                TokenKind::Symbol(Symbol::OpenSquare) if touching => {
                    if let Some(path) = type_rooted(&value) {
                        // trace: D228. A record or a case is built with `{ }`.
                        let mut message = Message::refused(self.here(), format!("`{path}` is built with `{{ }}`"))
                            .with_why("`{ }` holds a record's or a case's values, each named, as `Enemy{name: \"Gob\", hp: 30}`; `[ ]` only says which one, as `xs[pos: 1]`.");
                        if let Some(fixed) = self.swapped('{', '}') {
                            message = message.with_fix(fixed);
                        }
                        return Err(message);
                    }
                    self.advance();
                    let entries = self.entries(Symbol::CloseSquare)?;
                    let place = value.place.to(self.previous_place());
                    value = self.expression(ExpressionKind::Bracketed { receiver: Box::new(value), entries }, place);
                }
                TokenKind::Symbol(Symbol::OpenCurly) if touching || type_rooted(&value).is_some() => {
                    self.spaced(0, TOUCHING)?;
                    if type_rooted(&value).is_none() {
                        // trace: D228. `[ ]` says which item; `{ }` only lists parts.
                        let mut message = Message::refused(self.here(), "an item is reached with `[ ]`")
                            .with_why("`[ ]` says which item, as `xs[pos: 1]`; `{ }` lists the parts of something.");
                        if let Some(fixed) = self.swapped('[', ']') {
                            message = message.with_fix(fixed);
                        }
                        return Err(message);
                    }
                    // trace: D228, D231. Building a record or a case: `Enemy{…}`, `Event.hurt{…}`.
                    self.advance();
                    let entries = self.entries(Symbol::CloseCurly)?;
                    let place = value.place.to(self.previous_place());
                    value = self.expression(ExpressionKind::Bracketed { receiver: Box::new(value), entries }, place);
                }
                TokenKind::Symbol(Symbol::Question | Symbol::QuestionQuestion) => {
                    value = self.failure_after(value)?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn previous_place(&self) -> Place {
        let before = (self.line_start + self.position).checked_sub(1);
        before.and_then(|before| self.tokens.get(before)).map_or(Place::default(), |token| token.place)
    }

    /// The entries up to `closer`, which is read too: values, each with a label when it has one.
    fn entries(&mut self, closer: Symbol) -> Result<Vec<Entry<'a>>, Message> {
        self.entries_after(None, closer)
    }

    /// The entries up to `closer`, after `first` when there is one, all in one list.
    fn entries_after(&mut self, first: Option<Entry<'a>>, closer: Symbol) -> Result<Vec<Entry<'a>>, Message> {
        let mut entries = self.spare.entries();
        entries.extend(first);
        if self.at_symbol(closer) {
            self.advance();
            return Ok(entries);
        }
        loop {
            let label = match (self.peek_kind(), self.peek_at(1).map(|token| &token.kind)) {
                (Some(TokenKind::Name(_)), Some(TokenKind::Symbol(Symbol::Colon))) => {
                    let label = self.expect_name("a label")?;
                    self.value_colon()?;
                    Some(label)
                }
                _ => None,
            };
            let value = self.full_expression()?;
            entries.push(Entry { label, value });
            if !self.another(closer)? {
                break;
            }
        }
        self.expect_symbol(closer)?;
        Ok(entries)
    }

    fn primary(&mut self) -> Result<Expression<'a>, Message> {
        let Some(token) = self.take() else {
            // trace: D8
            return Err(Message::refused(self.end_place(), "this line ends where a value is still wanted")
                .with_why("a line carries on only inside an open `(`, `[` or `{`, so wrap the value in `( )`."));
        };
        let place = token.place;
        // trace: D240. `exactly` goes in front of a number written out, which is then exact.
        if matches!(token.kind, TokenKind::Keyword(Keyword::Exactly)) {
            return self.exact_number(place);
        }
        let kind = match token.kind {
            TokenKind::Int(_) | TokenKind::BinRat { .. } if self.at_unit() => {
                // trace: D112. A unit stands right after its number, as `2 secs`.
                let number = match token.kind {
                    TokenKind::Int(digits) => ExpressionKind::Int(digits),
                    TokenKind::BinRat { text, approximate } => ExpressionKind::BinRat { text, approximate },
                    _ => ExpressionKind::Int(""),
                };
                let number = self.expression(number, place);
                let unit = self.unit_written()?;
                let whole = place.to(unit.place);
                return Ok(
                    self.expression(ExpressionKind::Measured { number: Box::new(number), unit: Box::new(unit) }, whole)
                );
            }
            TokenKind::Int(digits) => ExpressionKind::Int(digits),
            TokenKind::BinRat { text, approximate } => ExpressionKind::BinRat { text, approximate },
            TokenKind::Text(text) => ExpressionKind::Text(text),
            TokenKind::Keyword(Keyword::True) => ExpressionKind::Bool(true),
            TokenKind::Keyword(Keyword::False) => ExpressionKind::Bool(false),
            TokenKind::Keyword(Keyword::Be) => ExpressionKind::Name("be"),
            TokenKind::Name(name) => ExpressionKind::Name(name),
            TokenKind::Underscore => ExpressionKind::Current,
            TokenKind::TypeName(text) => ExpressionKind::TypeName(Word { text, place }),
            TokenKind::Symbol(Symbol::OpenRound) => {
                let inner = self.full_expression()?;
                let close = self.expect_symbol(Symbol::CloseRound)?;
                return Ok(self.expression(ExpressionKind::Group(Box::new(inner)), place.to(close)));
            }
            TokenKind::Symbol(Symbol::OpenCurly) => return self.curly_literal(place),
            TokenKind::Symbol(Symbol::OpenSquare) => {
                // trace: D228. A list's items are listed in `{ }`.
                self.put_back(Token { kind: TokenKind::Symbol(Symbol::OpenSquare), place, gap: token.gap });
                let mut message = Message::refused(place, "a list is written in `{ }`")
                    .with_why("`{ }` lists the parts of something, as a list's items, `{1, 2, 3}`; `[ ]` only says which one, as `xs[pos: 1]`.");
                if let Some(fixed) = self.swapped('{', '}') {
                    message = message.with_fix(fixed);
                }
                return Err(message);
            }
            other => {
                self.put_back(Token { kind: other, place, gap: token.gap });
                return Err(self.unexpected("a value"));
            }
        };
        Ok(self.expression(kind, place))
    }

    /// trace: D240, D244. `exactly 4.99`, once `exactly` is read, with its unit when one follows.
    fn exact_number(&mut self, exactly: Place) -> Result<Expression<'a>, Message> {
        let why = "`exactly` says that the number written after it must be exact, as `exactly 4.99`; a value already in a name is turned into an exact number with `as`.";
        let number = match self.peek() {
            Some(Token {
                kind: TokenKind::Int(text) | TokenKind::BinRat { text, approximate: false }, place, ..
            }) => (*text, *place),
            Some(Token { kind: TokenKind::BinRat { .. }, place, .. }) => {
                return Err(Message::refused(
                    exactly.to(*place),
                    "a number is written with `exactly` or `~`, never both",
                )
                .with_why(
                    "`exactly` marks a number that must be exact, and `~` one that's only close to what's written.",
                ));
            }
            Some(Token { kind: TokenKind::Symbol(Symbol::Negate), place, .. }) => {
                let mut message =
                    Message::refused(exactly.to(*place), "a `-` goes in front of `exactly`").with_why(why);
                let line: Vec<char> = self.physical_line(place.line).chars().collect();
                let (from, to) = (exactly.column.saturating_sub(1) as usize, place.column.saturating_sub(1) as usize);
                if exactly.line == place.line
                    && let (Some(before), Some(after)) = (line.get(..from), line.get(to + 1..))
                {
                    let (before, after): (String, String) = (before.iter().collect(), after.iter().collect());
                    message = message.with_fix(format!("{before}-exactly {after}"));
                }
                return Err(message);
            }
            _ => {
                return Err(
                    Message::refused(exactly, "`exactly` goes only in front of a number written out").with_why(why)
                );
            }
        };
        self.advance();
        let whole = exactly.to(number.1);
        let exact = self.expression(ExpressionKind::Exact(number.0), whole);
        if !self.at_unit() {
            return Ok(exact);
        }
        let unit = self.unit_written()?;
        let whole = exactly.to(unit.place);
        Ok(self.expression(ExpressionKind::Measured { number: Box::new(exact), unit: Box::new(unit) }, whole))
    }

    /// Whether a unit stands here, right after a number (D112); on a `for` line, a number's `to`, `before` or
    /// `step_by` is the loop's word (D172).
    fn at_unit(&self) -> bool {
        matches!(self.peek(), Some(Token { kind: TokenKind::Name(_), gap: Gap::Spaces(_), .. }))
            && !(self.to_ends_at.is_some()
                && matches!(self.peek_kind(), Some(TokenKind::Name("to" | "before" | "step_by"))))
    }

    /// `{a, b}`, `{key: value}`, `{all: value}`, `{}` and `{:}` (D32, D228, Unio D75, D76, D169).
    fn curly_literal(&mut self, open: Place) -> Result<Expression<'a>, Message> {
        if self.at_symbol(Symbol::CloseCurly) {
            let close = self.here();
            self.advance();
            return Ok(self.expression(ExpressionKind::List(Vec::new()), open.to(close)));
        }
        if self.at_symbol(Symbol::Colon) {
            self.value_colon()?;
            let close = self.expect_symbol(Symbol::CloseCurly)?;
            return Ok(self.expression(ExpressionKind::EmptyDict, open.to(close)));
        }
        let first = self.full_expression()?;
        if self.at_symbol(Symbol::Colon) {
            self.value_colon()?;
            let mut pairs = vec![(first, self.full_expression()?)];
            while self.another(Symbol::CloseCurly)? {
                let key = self.full_expression()?;
                self.value_colon()?;
                pairs.push((key, self.full_expression()?));
            }
            let close = self.expect_symbol(Symbol::CloseCurly)?;
            return Ok(self.expression(ExpressionKind::Pairs(pairs), open.to(close)));
        }
        let mut items = vec![first];
        while self.another(Symbol::CloseCurly)? {
            items.push(self.full_expression()?);
        }
        let close = self.expect_symbol(Symbol::CloseCurly)?;
        Ok(self.expression(ExpressionKind::List(items), open.to(close)))
    }
}

/// A type's limits: its settings but for its unit.
fn limits_of<'t, 'a>(written: &'t TypeExpression<'a>) -> impl Iterator<Item = &'t (Vec<Word<'a>>, Expression<'a>)> {
    written.settings.iter().filter(|(_, value)| !matches!(value.kind, ExpressionKind::Unit(_)))
}

/// Whether a value is one `as` gives, any failure of it dealt with (D249).
fn converts(expression: &Expression<'_>) -> bool {
    match &expression.kind {
        ExpressionKind::As(_) => true,
        ExpressionKind::Try(inner) => converts(inner),
        ExpressionKind::Handled { call, .. } => converts(call),
        _ => false,
    }
}

/// A type's name and what's narrowed from it, as `Enemy` or `Event.hurt`, written out: what `{ }` builds (D228).
fn type_rooted(expression: &Expression<'_>) -> Option<String> {
    match &expression.kind {
        ExpressionKind::TypeName(word) => Some(word.text.to_owned()),
        ExpressionKind::Member { receiver, name, .. } => Some(format!("{}.{}", type_rooted(receiver)?, name.text)),
        _ => None,
    }
}

/// A name with its fields and facts, as braces can hold it (D28, D75).
#[cold]
fn braced(expression: &Expression<'_>) -> Option<String> {
    match &expression.kind {
        ExpressionKind::Name(name) => Some((*name).to_owned()),
        ExpressionKind::Member { receiver, part, name } => {
            Some(format!("{}{}{}", braced(receiver)?, if *part { "'" } else { "." }, name.text))
        }
        ExpressionKind::Group(inner) => braced(inner),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::MessageKind;

    fn refusal(source: &str) -> String {
        parse(source).err().and_then(|message| message.what.clone()).unwrap_or_default()
    }

    // trace: D20
    #[test]
    fn d20_a_missing_end_names_its_block() {
        assert_eq!(
            refusal("mut tries <- 0\nwhile tries < 3\n    tries <- tries + 1\n"),
            "the `while` on line 2 has no `end`"
        );
        assert!(refusal("if true\n    x <- 1\n    end\n").contains("wrong depth"));
    }

    // trace: D8
    #[test]
    fn d08_a_line_ending_where_a_value_is_wanted_is_refused() {
        assert_eq!(refusal("total <- 1 +\n"), "this line ends where a value is still wanted");
    }

    // trace: D10
    #[test]
    fn d10_else_if_is_written_elif() {
        assert!(refusal("if true\n    x <- 1\nelse if false\n    y <- 2\nend\n").contains("elif"));
    }

    #[test]
    fn d37_match_and_d40_otherwise_parse() {
        let source = "match last\n    case hurt{amount}\n        hp = hp - amount\n    case idle\nend\nc = f(1) otherwise\n    case too_high\n        instead 99\nend\n";
        let script = parse(source);
        assert!(script.is_ok(), "{:?}", script.err());
    }

    #[test]
    fn d60_a_procedure_that_takes_nothing_has_no_brackets() {
        let script = parse("proc tick\nend\nproc count -> Int\n    return 1\nend\ntick()\n");
        assert!(script.is_ok(), "{:?}", script.err());
        let kind = parse("proc tick()\nend\n").err().map(|message| message.kind);
        assert_eq!(kind, Some(MessageKind::Refused));
    }
}
