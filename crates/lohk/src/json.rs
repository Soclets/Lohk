//! JSON, as LSP and DAP carry it: read from text and written back, in plain safe Rust, so the language server and
//! the debugger need no crate with `unsafe` in it (Building rule 2).

use std::fmt::Write as _;

/// A JSON value. An object keeps its members in the order they're written.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Json {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    /// The member `key` of an object, or `Null`.
    #[must_use]
    pub fn get(&self, key: &str) -> &Json {
        const NULL: Json = Json::Null;
        match self {
            Json::Object(members) => members.iter().find(|(name, _)| name == key).map_or(&NULL, |(_, value)| value),
            _ => &NULL,
        }
    }

    /// Follows `keys` through objects, as `["params", "textDocument", "uri"]`.
    #[must_use]
    pub fn at(&self, keys: &[&str]) -> &Json {
        keys.iter().fold(self, |value, key| value.get(key))
    }

    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(text) => Some(text),
            _ => None,
        }
    }

    #[must_use]
    pub fn number(&self) -> Option<f64> {
        match self {
            Json::Number(number) => Some(*number),
            _ => None,
        }
    }

    /// A whole number that fits a `u32`, as LSP's lines and characters are.
    #[must_use]
    pub fn count(&self) -> Option<u32> {
        let number = self.number()?;
        if number >= 0.0 && number <= f64::from(u32::MAX) && number.fract() == 0.0 {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // checked just above
            Some(number as u32)
        } else {
            None
        }
    }

    #[must_use]
    pub fn boolean(&self) -> Option<bool> {
        match self {
            Json::Bool(value) => Some(*value),
            _ => None,
        }
    }

    #[must_use]
    pub fn list(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }

    #[must_use]
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }

    /// Reads JSON text.
    ///
    /// # Errors
    ///
    /// Says where the text stops being JSON.
    pub fn read(text: &str) -> Result<Json, String> {
        let mut reader = Reader { bytes: text.as_bytes(), at: 0, depth: 0 };
        reader.space();
        let value = reader.value()?;
        reader.space();
        if reader.at == reader.bytes.len() {
            Ok(value)
        } else {
            Err(format!("more after the JSON at byte {}", reader.at))
        }
    }

    /// The value as JSON text, on one line.
    #[must_use]
    pub fn write(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out);
        out
    }

    fn write_into(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            Json::Number(number) => {
                if number.is_finite() {
                    if number.fract() == 0.0 && number.abs() < 1e15 {
                        let _ = write!(out, "{number:.0}");
                    } else {
                        let _ = write!(out, "{number}");
                    }
                } else {
                    out.push_str("null");
                }
            }
            Json::Text(text) => write_text(out, text),
            Json::List(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write_into(out);
                }
                out.push(']');
            }
            Json::Object(members) => {
                out.push('{');
                for (index, (name, value)) in members.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    write_text(out, name);
                    out.push(':');
                    value.write_into(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_text(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if u32::from(control) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(control));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

/// An object from its members, as `object([("id", 1.into())])`.
#[must_use]
pub fn object<const COUNT: usize>(members: [(&str, Json); COUNT]) -> Json {
    Json::Object(members.into_iter().map(|(name, value)| (name.to_owned(), value)).collect())
}

impl From<&str> for Json {
    fn from(text: &str) -> Json {
        Json::Text(text.to_owned())
    }
}

impl From<String> for Json {
    fn from(text: String) -> Json {
        Json::Text(text)
    }
}

impl From<bool> for Json {
    fn from(value: bool) -> Json {
        Json::Bool(value)
    }
}

impl From<u32> for Json {
    fn from(value: u32) -> Json {
        Json::Number(f64::from(value))
    }
}

impl From<i64> for Json {
    #[allow(clippy::cast_precision_loss)] // the protocols' numbers are small counts
    fn from(value: i64) -> Json {
        Json::Number(value as f64)
    }
}

impl From<usize> for Json {
    #[allow(clippy::cast_precision_loss)] // the protocols' numbers are small counts
    fn from(value: usize) -> Json {
        Json::Number(value as f64)
    }
}

impl From<Vec<Json>> for Json {
    fn from(items: Vec<Json>) -> Json {
        Json::List(items)
    }
}

/// Reads one message from a stream framed as LSP and DAP frame them: `Content-Length` headers, a blank line, then
/// the JSON. `None` at the end of the stream.
///
/// # Errors
///
/// When the stream can't be read, or a message isn't JSON.
pub fn read_message(input: &mut impl std::io::BufRead) -> std::io::Result<Option<Json>> {
    let mut length = None;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header)? == 0 {
            return Ok(None);
        }
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("Content-Length:") {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let invalid = |why: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, why.to_owned());
    let Some(length) = length else { return Err(invalid("a message without a Content-Length")) };
    // A message of more than 64 MB isn't one an editor sends.
    if length > 64 * 1024 * 1024 {
        return Err(invalid("a message too long to be one"));
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body)?;
    let text = String::from_utf8(body).map_err(|_| invalid("a message that isn't UTF-8"))?;
    Json::read(&text).map(Some).map_err(|why| invalid(&why))
}

/// Writes one message, framed as [`read_message`] reads it.
///
/// # Errors
///
/// When the stream can't be written.
pub fn write_message(output: &mut impl std::io::Write, message: &Json) -> std::io::Result<()> {
    let text = message.write();
    write!(output, "Content-Length: {}\r\n\r\n{text}", text.len())?;
    output.flush()
}

/// How deeply JSON may nest, so a hostile message can't overrun the stack.
const DEEPEST: u32 = 128;

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: u32,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn expect(&mut self, word: &[u8]) -> Result<(), String> {
        if self.bytes.get(self.at..self.at + word.len()) == Some(word) {
            self.at += word.len();
            Ok(())
        } else {
            Err(format!("not JSON at byte {}", self.at))
        }
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek() {
            Some(b'n') => self.expect(b"null").map(|()| Json::Null),
            Some(b't') => self.expect(b"true").map(|()| Json::Bool(true)),
            Some(b'f') => self.expect(b"false").map(|()| Json::Bool(false)),
            Some(b'"') => self.text().map(Json::Text),
            Some(b'[') => self.list(),
            Some(b'{') => self.object(),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(format!("not JSON at byte {}", self.at)),
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > DEEPEST { Err("JSON nested too deeply".to_owned()) } else { Ok(()) }
    }

    fn list(&mut self) -> Result<Json, String> {
        self.deeper()?;
        self.at += 1;
        let mut items = Vec::new();
        self.space();
        if self.peek() == Some(b']') {
            self.at += 1;
            self.depth -= 1;
            return Ok(Json::List(items));
        }
        loop {
            self.space();
            items.push(self.value()?);
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    self.depth -= 1;
                    return Ok(Json::List(items));
                }
                _ => return Err(format!("a list isn't closed at byte {}", self.at)),
            }
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.deeper()?;
        self.at += 1;
        let mut members = Vec::new();
        self.space();
        if self.peek() == Some(b'}') {
            self.at += 1;
            self.depth -= 1;
            return Ok(Json::Object(members));
        }
        loop {
            self.space();
            if self.peek() != Some(b'"') {
                return Err(format!("an object's key isn't text at byte {}", self.at));
            }
            let name = self.text()?;
            self.space();
            self.expect(b":")?;
            self.space();
            members.push((name, self.value()?));
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    self.depth -= 1;
                    return Ok(Json::Object(members));
                }
                _ => return Err(format!("an object isn't closed at byte {}", self.at)),
            }
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.at;
        while matches!(self.peek(), Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')) {
            self.at += 1;
        }
        let written = std::str::from_utf8(self.bytes.get(start..self.at).unwrap_or_default()).unwrap_or("");
        written.parse::<f64>().map(Json::Number).map_err(|_| format!("not a number at byte {start}"))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self.bytes.get(self.at..self.at + 4).ok_or("a `\\u` escape is cut short")?;
        let digits = std::str::from_utf8(digits).map_err(|_| "a `\\u` escape isn't hex")?;
        self.at += 4;
        u32::from_str_radix(digits, 16).map_err(|_| "a `\\u` escape isn't hex".to_owned())
    }

    fn text(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut bytes = Vec::new();
        loop {
            let Some(byte) = self.peek() else { return Err("text isn't closed".to_owned()) };
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(bytes).map_err(|_| "text isn't UTF-8".to_owned()),
                b'\\' => {
                    let Some(escaped) = self.peek() else { return Err("text isn't closed".to_owned()) };
                    self.at += 1;
                    let character = match escaped {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let first = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&first)
                                && self.bytes.get(self.at..self.at + 2) == Some(b"\\u")
                            {
                                self.at += 2;
                                let second = self.hex4()?;
                                0x10000 + ((first - 0xD800) << 10) + (second.wrapping_sub(0xDC00) & 0x3FF)
                            } else {
                                first
                            };
                            char::from_u32(code).unwrap_or('\u{fffd}')
                        }
                        other => char::from(other),
                    };
                    let mut buffer = [0u8; 4];
                    bytes.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                }
                other => bytes.push(other),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Json, object};

    #[test]
    fn json_reads_and_writes_back() {
        let text = r#"{"id":1,"method":"initialize","params":{"a":[true,false,null,-2.5,"x\"y\né😀"]}}"#;
        let Ok(value) = Json::read(text) else { panic!("didn't read") };
        assert_eq!(value.get("id").count(), Some(1));
        assert_eq!(value.at(&["params", "a"]).list().len(), 5);
        assert_eq!(value.at(&["params", "a"]).list()[4].text(), Some("x\"y\né😀"));
        assert_eq!(Json::read(&value.write()), Ok(value));
        assert_eq!(object([("a", 1u32.into()), ("b", "c".into())]).write(), r#"{"a":1,"b":"c"}"#);
        assert!(Json::read("[1,").is_err());
        assert!(Json::read(&"[".repeat(500)).is_err());
    }
}
