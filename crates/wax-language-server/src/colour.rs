//! The kinds of code, for colouring (D7, D78): the language server only says what kind each piece is, and the
//! editor's theme colours it. Variables, procedures, narrowings, methods and doors each have their own kind.

use crate::analysis::{Analysis, Kind};
use crate::server::{TOKEN_MODIFIERS, TOKEN_TYPES};
use crate::text::{self, Piece};

/// One coloured piece: its line and first character, counting from 0, its length in characters, and its kind and
/// modifiers as LSP numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub line: u32,
    pub start: u32,
    pub length: u32,
    pub kind: u32,
    pub modifiers: u32,
}

fn type_number(name: &str) -> u32 {
    u32::try_from(TOKEN_TYPES.iter().position(|known| *known == name).unwrap_or(0)).unwrap_or(0)
}

fn modifier_bit(name: &str) -> u32 {
    TOKEN_MODIFIERS.iter().position(|known| *known == name).map_or(0, |at| 1 << at)
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Variable | Kind::MutVariable | Kind::Counter | Kind::Item | Kind::Position | Kind::CaseValue => {
            "variable"
        }
        Kind::Parameter => "parameter",
        Kind::Procedure | Kind::BuiltIn => "function",
        Kind::Method => "method",
        Kind::Narrowing => "narrowing",
        Kind::Door => "door",
        Kind::Record | Kind::OneOf => "type",
        Kind::Case => "enumMember",
        Kind::Field => "property",
    }
}

/// Every coloured piece of the script, in order.
#[must_use]
#[allow(clippy::too_many_lines)] // one pass over a line's pieces, a case per kind
pub fn tokens(analysis: &Analysis) -> Vec<Token> {
    let lines = text::lines(&analysis.text);
    let mut tokens = Vec::new();
    for (number, line) in lines.iter().enumerate() {
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        let mut covered_to = 0u32;
        let spans = text::scan(line);
        // How many `(` are open before each piece: a word right before a `:` inside a call is a label (D41).
        let mut open = 0i32;
        // trace: D247. Where a type in backticks started: it's coloured as one piece, a type.
        let mut type_from: Option<u32> = None;
        for (index, span) in spans.iter().copied().enumerate() {
            if span.piece == Piece::Symbol {
                match text::piece_text(line, span).as_str() {
                    "`" => {
                        if let Some(start) = type_from.take() {
                            let length = span.start + 1 - start;
                            covered_to = span.start + 1;
                            tokens.push(Token { line: number, start, length, kind: type_number("type"), modifiers: 0 });
                        } else {
                            type_from = Some(span.start);
                        }
                    }
                    "(" => open += 1,
                    ")" => open -= 1,
                    _ => {}
                }
            }
            if type_from.is_some() {
                continue;
            }
            let labelled = open > 0
                && span.piece == Piece::Word
                && spans.get(index + 1).is_some_and(|next| {
                    next.piece == Piece::Symbol
                        && next.start == span.start + span.length
                        && text::piece_text(line, *next) == ":"
                });
            if labelled && span.start >= covered_to {
                covered_to = span.start + span.length;
                tokens.push(Token {
                    line: number,
                    start: span.start,
                    length: span.length,
                    kind: type_number("label"),
                    modifiers: 0,
                });
                continue;
            }
            if span.start < covered_to {
                continue;
            }
            let (kind, modifiers, length) = match span.piece {
                Piece::Comment | Piece::Note => ("comment", 0, span.length),
                Piece::Text => ("string", 0, span.length),
                Piece::Number => ("number", 0, span.length),
                Piece::Symbol => continue,
                Piece::Word => {
                    let word = text::piece_text(line, span);
                    if let Some(found) =
                        analysis.uses.iter().find(|found| found.line == number && found.start == span.start)
                    {
                        let Some(definition) = analysis.definitions.get(found.definition) else { continue };
                        let mut modifiers = 0;
                        if definition.kind == Kind::MutVariable {
                            modifiers |= modifier_bit("mutable");
                        }
                        if definition
                            .spot
                            .is_some_and(|spot| !spot.in_description && spot.line == number && spot.start == span.start)
                        {
                            modifiers |= modifier_bit("declaration");
                        }
                        // trace: D7, D13. In `show_msg.same_line`, the word is its procedure's or door's, and each
                        // narrowing after it a narrowing's.
                        if definition.name.contains('.') && definition.kind != Kind::Method {
                            let mut start = span.start;
                            for (index, part) in definition.name.split('.').enumerate() {
                                let length = u32::try_from(part.chars().count()).unwrap_or(0);
                                let kind = if index == 0 {
                                    if definition.kind == Kind::Door { "door" } else { "function" }
                                } else {
                                    "narrowing"
                                };
                                tokens.push(Token {
                                    line: number,
                                    start,
                                    length,
                                    kind: type_number(kind),
                                    modifiers: 0,
                                });
                                start += length + 1;
                            }
                            covered_to = span.start + found.length;
                            continue;
                        }
                        (kind_name(definition.kind), modifiers, found.length)
                    } else if wax::syntax::lexer::Keyword::is_keyword(&word)
                        || matches!(word.as_str(), "true" | "false")
                        // trace: D172. A `for` line's own words.
                        || (line.trim_start().starts_with("for ")
                            && matches!(word.as_str(), "from" | "to" | "before" | "step_by"))
                    {
                        ("keyword", 0, span.length)
                    } else if word.starts_with(|first: char| first.is_ascii_uppercase()) {
                        ("type", 0, span.length)
                    } else if word == "_" {
                        // trace: D147, D179. The value being changed, as in `hp <- _ - 1`.
                        ("variable", 0, span.length)
                    } else {
                        continue;
                    }
                }
            };
            covered_to = span.start + length;
            tokens.push(Token { line: number, start: span.start, length, kind: type_number(kind), modifiers });
        }
    }
    tokens
}
