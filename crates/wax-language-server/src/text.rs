//! A script's text as an editor sees it: lines, LSP's positions (UTF-16 code units), the words on each line read even
//! where the line can't be read as Wax yet, and the blocks names are made in (D206, D207).

/// The script's lines, without their line breaks.
#[must_use]
pub fn lines(text: &str) -> Vec<&str> {
    text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect()
}

/// A character's place on a line, counting characters from 0, as a UTF-16 offset, as LSP counts.
#[must_use]
pub fn utf16_of(line: &str, character: u32) -> u32 {
    let units: usize = line.chars().take(character as usize).map(char::len_utf16).sum();
    u32::try_from(units).unwrap_or(u32::MAX)
}

/// A UTF-16 offset on a line, as LSP gives it, as a character count from 0.
#[must_use]
pub fn character_of(line: &str, utf16: u32) -> u32 {
    let mut units = 0u32;
    let mut count = 0u32;
    for character in line.chars() {
        if units >= utf16 {
            break;
        }
        units += u32::try_from(character.len_utf16()).unwrap_or(1);
        count += 1;
    }
    count
}

/// How many spaces a line starts with.
#[must_use]
pub fn indentation(line: &str) -> u32 {
    u32::try_from(line.chars().take_while(|&character| character == ' ').count()).unwrap_or(0)
}

/// Whether a line holds nothing but spaces, or a comment (D63).
#[must_use]
pub fn is_blank(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.is_empty() || trimmed.starts_with("//")
}

/// The lines, counting from 0, of the block that the line `line` opens: from it to the line that closes it, its
/// `end` (or the last line before one at its depth). `None` when the line opens no block.
#[must_use]
pub fn block_opened_by(lines: &[&str], line: u32) -> Option<(u32, u32)> {
    let here = lines.get(line as usize)?;
    let depth = indentation(here);
    let next = (line as usize + 1..lines.len()).find(|&index| lines.get(index).is_some_and(|text| !is_blank(text)))?;
    if lines.get(next).is_none_or(|text| indentation(text) <= depth) {
        return None;
    }
    let close = (next..lines.len())
        .find(|&index| lines.get(index).is_some_and(|text| !is_blank(text) && indentation(text) <= depth))
        .unwrap_or(lines.len().saturating_sub(1));
    Some((line, u32::try_from(close).unwrap_or(u32::MAX)))
}

/// The lines, counting from 0, of the block a line inside a body is in: from the line that opened it to the line
/// that closes it. `None` for a line at the top level.
#[must_use]
pub fn block_around(lines: &[&str], line: u32) -> Option<(u32, u32)> {
    let depth = indentation(lines.get(line as usize)?);
    if depth == 0 {
        return None;
    }
    let opener = (0..line as usize)
        .rev()
        .find(|&index| lines.get(index).is_some_and(|text| !is_blank(text) && indentation(text) < depth))?;
    let close = (line as usize + 1..lines.len())
        .find(|&index| lines.get(index).is_some_and(|text| !is_blank(text) && indentation(text) < depth))
        .unwrap_or(lines.len().saturating_sub(1));
    Some((u32::try_from(opener).unwrap_or(0), u32::try_from(close).unwrap_or(u32::MAX)))
}

/// What a piece of a line is, as the scanner reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// A name, a keyword or a type's name: letters, digits and `_`.
    Word,
    Number,
    /// Text in quotes, outside any `{ }` in it.
    Text,
    /// `//` and what follows.
    Comment,
    /// `\\` and what follows: a note on an `end` or on a line that makes a name (D102, D208).
    Note,
    /// Anything else: an operator or a bracket.
    Symbol,
}

/// A piece of a line: what it is, where it starts and how long it is, in characters from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub piece: Piece,
    pub start: u32,
    pub length: u32,
}

/// Reads a line into pieces, as far as it goes, whether or not it reads as Wax. Inside text, what's in `{ }` is read
/// as code, since it names values (D12).
#[must_use]
pub fn scan(line: &str) -> Vec<Span> {
    let characters: Vec<char> = line.chars().collect();
    let mut spans = Vec::new();
    let mut index = 0usize;
    let mut in_text = false;
    let mut brace_depth = 0u32;
    // Where the text being read started: its opening quote, or the `}` it carries on after.
    let mut text_start: Option<usize> = None;
    let span = |piece, start: usize, end: usize| Span {
        piece,
        start: u32::try_from(start).unwrap_or(u32::MAX),
        length: u32::try_from(end - start).unwrap_or(0),
    };
    while index < characters.len() {
        let character = characters.get(index).copied().unwrap_or(' ');
        if in_text && brace_depth == 0 {
            let start = text_start.take().unwrap_or(index);
            while index < characters.len() {
                let here = characters.get(index).copied().unwrap_or('"');
                if here == '\\' {
                    index += 2;
                    continue;
                }
                if here == '"' {
                    index += 1;
                    in_text = false;
                    break;
                }
                if here == '{' {
                    brace_depth = 1;
                    index += 1;
                    break;
                }
                index += 1;
            }
            spans.push(span(Piece::Text, start, index.min(characters.len())));
            continue;
        }
        match character {
            ' ' => index += 1,
            '"' => {
                in_text = true;
                text_start = Some(index);
                index += 1;
            }
            '}' if in_text => {
                brace_depth -= 1;
                if brace_depth == 0 {
                    text_start = Some(index);
                }
                index += 1;
            }
            '{' if in_text => {
                brace_depth += 1;
                index += 1;
            }
            '/' if characters.get(index + 1) == Some(&'/') => {
                spans.push(span(Piece::Comment, index, characters.len()));
                break;
            }
            '\\' if characters.get(index + 1) == Some(&'\\') => {
                let end = (index + 2..characters.len().saturating_sub(2))
                    .find(|&at| {
                        characters.get(at) == Some(&' ')
                            && characters.get(at + 1) == Some(&'/')
                            && characters.get(at + 2) == Some(&'/')
                    })
                    .unwrap_or(characters.len());
                spans.push(span(Piece::Note, index, end));
                index = end;
            }
            letter if letter.is_alphabetic() || letter == '_' => {
                let start = index;
                while characters.get(index).is_some_and(|&next| next.is_alphanumeric() || next == '_') {
                    index += 1;
                }
                spans.push(span(Piece::Word, start, index));
            }
            digit if digit.is_ascii_digit() => {
                let start = index;
                while characters
                    .get(index)
                    .is_some_and(|&next| next.is_ascii_alphanumeric() || next == '_' || next == '.')
                    && (characters.get(index) != Some(&'.')
                        || characters.get(index + 1).is_some_and(char::is_ascii_digit))
                {
                    index += 1;
                }
                spans.push(span(Piece::Number, start, index));
            }
            _ => {
                spans.push(span(Piece::Symbol, index, index + 1));
                index += 1;
            }
        }
    }
    spans
}

/// The text of a span on a line.
#[must_use]
pub fn piece_text(line: &str, span: Span) -> String {
    line.chars().skip(span.start as usize).take(span.length as usize).collect()
}

#[cfg(test)]
mod tests {
    use super::{Piece, block_around, block_opened_by, character_of, scan, utf16_of};

    #[test]
    fn scanning_reads_words_text_notes_and_comments() {
        let pieces: Vec<Piece> = scan("hp : _ = \"{hp} hp\" \\\\ Int // left").iter().map(|span| span.piece).collect();
        assert_eq!(
            pieces,
            [
                Piece::Word,
                Piece::Symbol,
                Piece::Word,
                Piece::Symbol,
                Piece::Text,
                Piece::Word,
                Piece::Text,
                Piece::Note,
                Piece::Comment
            ]
        );
        assert_eq!(scan("x = 1.5 + a.b")[2].length, 3);
    }

    #[test]
    fn blocks_are_found_by_depth() {
        let lines = [
            "proc heal(amount : Int)",
            "    bonus : _ = 5",
            "    if bonus > 1",
            "        x : _ = 1",
            "    end",
            "end",
            "y : _ = 2",
        ];
        assert_eq!(block_opened_by(&lines, 0), Some((0, 5)));
        assert_eq!(block_around(&lines, 1), Some((0, 5)));
        assert_eq!(block_around(&lines, 3), Some((2, 4)));
        assert_eq!(block_around(&lines, 6), None);
        assert_eq!(block_opened_by(&lines, 6), None);
    }

    #[test]
    fn positions_count_utf16_units() {
        assert_eq!(utf16_of("a😀b", 2), 3);
        assert_eq!(character_of("a😀b", 3), 2);
    }
}
