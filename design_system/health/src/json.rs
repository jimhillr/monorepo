//! A small JSON reader and string writer, so the crate needs no
//! dependencies. It reads only what a health report needs: input is capped
//! at [`crate::MAX_HEALTH_BYTES`] and nesting at [`MAX_DEPTH`].

/// The deepest nesting the reader follows. A health report nests three deep.
pub const MAX_DEPTH: usize = 8;

/// A parsed JSON value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    /// The value under `key`, if this is an object that has it.
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub const fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub const fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> &[Self] {
        match self {
            Self::Array(items) => items,
            _ => &[],
        }
    }
}

/// Parses one JSON document, or `None` if it isn't valid, is too big or
/// nests too deep.
pub fn parse(text: &str) -> Option<Value> {
    if text.len() > crate::MAX_HEALTH_BYTES {
        return None;
    }
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    let value = reader.value(0)?;
    reader.skip_space();
    (reader.at == reader.bytes.len()).then_some(value)
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> Option<()> {
        self.skip_space();
        (self.peek()? == byte).then(|| self.at += 1)
    }

    fn word(&mut self, word: &str, value: Value) -> Option<Value> {
        let end = self.at + word.len();
        (self.bytes.get(self.at..end)? == word.as_bytes()).then(|| {
            self.at = end;
            value
        })
    }

    // P10-1: recursion through `array` and `object`, bounded by MAX_DEPTH.
    fn value(&mut self, depth: usize) -> Option<Value> {
        if depth > MAX_DEPTH {
            return None;
        }
        self.skip_space();
        match self.peek()? {
            b'n' => self.word("null", Value::Null),
            b't' => self.word("true", Value::Bool(true)),
            b'f' => self.word("false", Value::Bool(false)),
            b'"' => self.string().map(Value::String),
            b'[' => self.array(depth),
            b'{' => self.object(depth),
            _ => self.number(),
        }
    }

    fn array(&mut self, depth: usize) -> Option<Value> {
        self.at += 1;
        let mut items = Vec::new();
        if self.eat(b']').is_some() {
            return Some(Value::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            if self.eat(b']').is_some() {
                return Some(Value::Array(items));
            }
            self.eat(b',')?;
        }
    }

    fn object(&mut self, depth: usize) -> Option<Value> {
        self.at += 1;
        let mut fields = Vec::new();
        if self.eat(b'}').is_some() {
            return Some(Value::Object(fields));
        }
        loop {
            self.skip_space();
            let key = self.string()?;
            self.eat(b':')?;
            fields.push((key, self.value(depth + 1)?));
            if self.eat(b'}').is_some() {
                return Some(Value::Object(fields));
            }
            self.eat(b',')?;
        }
    }

    fn number(&mut self) -> Option<Value> {
        let start = self.at;
        while matches!(
            self.peek(),
            Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        ) {
            self.at += 1;
        }
        let text = std::str::from_utf8(self.bytes.get(start..self.at)?).ok()?;
        text.parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(Value::Number)
    }

    fn string(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            out.push_str(self.plain_run()?);
            let quote_or_slash = self.peek()?;
            self.at += 1;
            if quote_or_slash == b'"' {
                return Some(out);
            }
            out.push(self.escape()?);
        }
    }

    /// The run of plain characters up to the next quote or backslash.
    fn plain_run(&mut self) -> Option<&str> {
        let start = self.at;
        while !matches!(self.peek()?, b'"' | b'\\') {
            if self.peek()? < 0x20 {
                return None;
            }
            self.at += 1;
        }
        std::str::from_utf8(self.bytes.get(start..self.at)?).ok()
    }

    fn escape(&mut self) -> Option<char> {
        let byte = self.peek()?;
        self.at += 1;
        Some(match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            // A lone or paired surrogate isn't needed in a health report;
            // `from_u32` turns it into the replacement character.
            b'u' => char::from_u32(self.hex4()?).unwrap_or('\u{fffd}'),
            _ => return None,
        })
    }

    fn hex4(&mut self) -> Option<u32> {
        let digits = std::str::from_utf8(self.bytes.get(self.at..self.at + 4)?).ok()?;
        self.at += 4;
        u32::from_str_radix(digits, 16).ok()
    }
}

/// Writes `text` as a JSON string, quotes included.
pub fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let n = u32::from(c);
                out.push_str("\\u00");
                out.push(char::from_digit(n >> 4, 16).unwrap_or('0'));
                out.push(char::from_digit(n & 0xf, 16).unwrap_or('0'));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::{MAX_DEPTH, Value, parse, write_string};

    #[test]
    fn reads_every_kind_of_value() {
        let v = parse(r#" {"a": null, "b": [true, false], "c": -1.5e2, "d": "x\"\u00e9\n"} "#);
        let v = v.unwrap_or(Value::Null);
        assert_eq!(v.get("a"), Some(&Value::Null));
        assert_eq!(v.get("b").map(Value::as_array).map(<[Value]>::len), Some(2));
        assert_eq!(v.get("c").and_then(Value::as_f64), Some(-150.0));
        assert_eq!(v.get("d").and_then(Value::as_str), Some("x\"\u{e9}\n"));
        assert_eq!(v.get("e"), None);
    }

    #[test]
    fn refuses_broken_documents() {
        for text in [
            "",
            "{",
            "[1,]",
            "{\"a\" 1}",
            "{\"a\":1} x",
            "nul",
            "\"\u{1}\"",
            "1e999",
            "{a:1}",
            "\"\\q\"",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn refuses_deep_nesting_and_big_input() {
        let deep = "[".repeat(MAX_DEPTH + 2) + &"]".repeat(MAX_DEPTH + 2);
        assert_eq!(parse(&deep), None);
        let ok = "[".repeat(MAX_DEPTH) + &"]".repeat(MAX_DEPTH);
        assert!(parse(&ok).is_some());
        let big = format!("\"{}\"", "a".repeat(crate::MAX_HEALTH_BYTES));
        assert_eq!(parse(&big), None);
    }

    #[test]
    fn written_strings_read_back() {
        let text = "a \"quote\", a \\ and a\nnew line\u{1}";
        let mut out = String::new();
        write_string(&mut out, text);
        assert_eq!(parse(&out), Some(Value::String(text.to_string())));
    }
}
