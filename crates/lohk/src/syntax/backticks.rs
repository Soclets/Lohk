//! trace: D262. Types as they were written from D247 until D262, as the plainest value of their kind in backticks, read
//! only to show each by its name in a refusal's fix.

/// A line with each type in backticks written by its name, after ` : ` where a name holds it and `->` where it comes
/// out of a procedure, or `None` when one of them can't be read.
pub(super) fn by_name(line: &str) -> Option<String> {
    let characters: Vec<char> = line.chars().collect();
    let header = line.trim_start().split(' ').next() == Some("proc");
    let mut fixed = String::with_capacity(line.len() + 16);
    let mut depth = 0u32;
    let mut index = 0;
    while let Some(&character) = characters.get(index) {
        match character {
            '"' => {
                let end = end_of_text(&characters, index)?;
                fixed.extend(characters.get(index..end)?);
                index = end;
                continue;
            }
            '/' if characters.get(index + 1) == Some(&'/') => {
                fixed.extend(characters.get(index..)?);
                break;
            }
            '`' => {
                let mut reader = Reader { characters: &characters, index: index + 1 };
                let mut written = reader.part()?;
                reader.expect('`')?;
                reader.limits(&mut written)?;
                index = reader.index;
                put_type(&mut fixed, &written.text(), header && depth == 0);
                continue;
            }
            // A type made only of names had no backticks, so one stands bare right after a name or a `)`.
            _ if starts_bare_type(&characters, index, &fixed) => {
                let mark = if header && depth == 0 { "->" } else { ":" };
                fixed.push_str(mark);
                fixed.push(' ');
            }
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        fixed.push(character);
        index += 1;
    }
    Some(fixed)
}

/// Where a text ends, right after its closing quote.
fn end_of_text(characters: &[char], start: usize) -> Option<usize> {
    let mut index = start + 1;
    loop {
        match characters.get(index)? {
            '\\' => index += 2,
            '"' => return Some(index + 1),
            _ => index += 1,
        }
    }
}

/// The last word of what's written so far.
#[cold]
fn last_word(written: &str) -> &str {
    let written = written.trim_end();
    let start =
        written.rfind(|character: char| !(character.is_ascii_alphanumeric() || character == '_' || character == '.'));
    written.get(start.map_or(0, |start| start + 1)..).unwrap_or("")
}

fn starts_bare_type(characters: &[char], index: usize, written: &str) -> bool {
    let capital = match characters.get(index) {
        Some('?') => characters.get(index + 1).is_some_and(char::is_ascii_uppercase),
        Some(first) => first.is_ascii_uppercase(),
        None => false,
    };
    if !capital || !written.ends_with(' ') {
        return false;
    }
    let word = last_word(written);
    let names = word.starts_with(|first: char| first.is_ascii_lowercase())
        && !(word == "as"
            || word.starts_with("as.")
            || super::lexer::Keyword::is_keyword(word)
            || word == "to"
            || word == "per");
    names || written.trim_end().ends_with(')')
}

/// Puts a type after what's written so far, with the mark that stands in front of it there.
#[cold]
fn put_type(fixed: &mut String, name: &str, comes_out: bool) {
    let before = fixed.trim_end().to_owned();
    let word = last_word(&before);
    let bare = before.ends_with(['<', ',', ':', '>', '\\']) || word == "as" || word.starts_with("as.");
    if bare {
        fixed.push_str(name);
    } else {
        fixed.truncate(before.len());
        fixed.push_str(if comes_out { " -> " } else { " : " });
        fixed.push_str(name);
    }
}

/// One type: its name with what it holds, and what goes in its `[ ]`.
struct Written {
    name: String,
    settings: Vec<String>,
}

impl Written {
    #[cold]
    fn named(name: impl Into<String>) -> Self {
        Written { name: name.into(), settings: Vec::new() }
    }

    #[cold]
    fn text(&self) -> String {
        if self.settings.is_empty() {
            self.name.clone()
        } else {
            format!("{}[{}]", self.name, self.settings.join(", "))
        }
    }
}

struct Reader<'a> {
    characters: &'a [char],
    index: usize,
}

impl Reader<'_> {
    fn at(&self, text: &str) -> bool {
        text.chars().enumerate().all(|(offset, character)| self.characters.get(self.index + offset) == Some(&character))
    }

    #[cold]
    fn take(&mut self, text: &str) -> bool {
        let there = self.at(text);
        if there {
            self.index += text.chars().count();
        }
        there
    }

    fn expect(&mut self, character: char) -> Option<()> {
        (self.characters.get(self.index) == Some(&character)).then(|| self.index += 1)
    }

    /// The characters up to one that `ends` says ends them.
    fn until(&mut self, ends: impl Fn(char) -> bool) -> String {
        let start = self.index;
        while self.characters.get(self.index).is_some_and(|&character| !ends(character)) {
            self.index += 1;
        }
        self.characters.get(start..self.index).unwrap_or(&[]).iter().collect()
    }

    #[cold]
    fn part(&mut self) -> Option<Written> {
        let mut written = if self.take("\"\"") {
            Written::named("Text")
        } else if self.take("false") {
            Written::named("Bool")
        } else if self.take("exactly 0.0") {
            self.number("Decimal")
        } else if self.take("0.0") {
            self.number("BinRat")
        } else if self.take("0") {
            self.number("Int")
        } else if self.take("{") {
            let held = self.part()?.text();
            let name = if self.take(": ") {
                format!("Dict<key: {held}, value: {}>", self.part()?.text())
            } else {
                format!("List<{held}>")
            };
            self.expect('}')?;
            Written::named(name)
        } else {
            let mut name = self.until(|character| !(character.is_ascii_alphanumeric() || character == '?'));
            if name.is_empty() {
                return None;
            }
            if self.take("<") {
                name.push('<');
                loop {
                    name.push_str(&self.part()?.text());
                    if !self.take(", ") {
                        break;
                    }
                    name.push_str(", ");
                }
                self.expect('>')?;
                name.push('>');
            }
            Written::named(name)
        };
        self.limits(&mut written)?;
        Some(written)
    }

    /// A number's type, with the unit after it when there's one.
    #[cold]
    fn number(&mut self, name: &str) -> Written {
        let mut written = Written::named(name);
        if self.take(" ") {
            let unit = self.until(|character| matches!(character, '`' | '}' | ',' | '>' | '['));
            written.settings.push(format!("unit: {unit}"));
        }
        written
    }

    /// The limits in a type's `[ ]`; a list with a `len:` is an array.
    #[cold]
    fn limits(&mut self, written: &mut Written) -> Option<()> {
        if self.take("[") {
            let limits = self.until(|character| character == ']');
            self.expect(']')?;
            if limits.starts_with("len:") {
                written.name = written.name.replacen("List<", "Array<", 1);
            }
            written.settings.push(limits);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::by_name;

    // trace: D262
    #[test]
    fn d262_a_type_in_backticks_is_shown_by_its_name() {
        for (old, new) in [
            ("proc heal(hp `0`, by `0`) `0`", "proc heal(hp : Int, by : Int) -> Int"),
            ("proc roll `0` ! {lost}", "proc roll -> Int ! {lost}"),
            ("    loot `{\"\"}`[len.max: 3]", "    loot : List<Text>[len.max: 3]"),
            ("    speed `0.0 px per secs`[min: 0.0]", "    speed : BinRat[unit: px per secs, min: 0.0]"),
            (
                "proc find(name `\"\"`, enemy Enemy) Maybe<Enemy>",
                "proc find(name : Text, enemy : Enemy) -> Maybe<Enemy>",
            ),
            ("ages = text as `{\"\": 0}`", "ages = text as Dict<key: Text, value: Int>"),
            ("board `{0[min: 0]}`[len: 9]", "board : Array<Int[min: 0]>[len: 9]"),
            ("guess = \"`5`\" as.floor `0` ?? 0", "guess = \"`5`\" as.floor Int ?? 0"),
        ] {
            assert_eq!(by_name(old).as_deref(), Some(new));
        }
    }
}
