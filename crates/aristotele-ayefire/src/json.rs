//! Zero-dependency RFC-8259 JSON parser and serializer.

use std::fmt::{self, Write};

/// Minimal JSON DOM value with preserved object key ordering for deterministic hashing.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<JsonValue>),
    Obj(Vec<(String, JsonValue)>),
}

impl JsonValue {
    pub fn obj(pairs: Vec<(&str, JsonValue)>) -> Self {
        Self::Obj(
            pairs
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            Self::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            Self::Float(f) if f.fract() == 0.0 => Some(*f as i64),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.as_i64().and_then(|v| u64::try_from(v).ok())
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Arr(a) => Some(a.as_slice()),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, JsonValue)]> {
        match self {
            Self::Obj(o) => Some(o.as_slice()),
            _ => None,
        }
    }

    pub fn parse(input: &str) -> Result<Self, JsonError> {
        let mut parser = Parser {
            bytes: input.as_bytes(),
            pos: 0,
            depth: 0,
        };
        let val = parser.parse_value()?;
        parser.skip_ws();
        if parser.pos != parser.bytes.len() {
            return Err(JsonError::TrailingCharacters(parser.pos));
        }
        Ok(val)
    }

    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write_to(&mut out);
        out
    }

    fn write_to(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(true) => out.push_str("true"),
            Self::Bool(false) => out.push_str("false"),
            Self::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Self::Float(f) => {
                if f.is_finite() {
                    let _ = write!(out, "{f}");
                } else {
                    out.push_str("null");
                }
            }
            Self::Str(s) => write_escaped_str(s, out),
            Self::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_to(out);
                }
                out.push(']');
            }
            Self::Obj(entries) => {
                out.push('{');
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_escaped_str(k, out);
                    out.push(':');
                    v.write_to(out);
                }
                out.push('}');
            }
        }
    }
}

/// Serialize an ASCII/UTF-8 string as a quoted JSON literal.
pub fn write_escaped_str(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JsonError {
    UnexpectedEof,
    UnexpectedByte { pos: usize, byte: u8 },
    InvalidEscape(usize),
    InvalidNumber(usize),
    InvalidUtf8(usize),
    NestingTooDeep,
    TrailingCharacters(usize),
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof => f.write_str("unexpected end of JSON input"),
            Self::UnexpectedByte { pos, byte } => {
                write!(f, "unexpected byte 0x{byte:02x} at offset {pos}")
            }
            Self::InvalidEscape(pos) => write!(f, "invalid string escape at offset {pos}"),
            Self::InvalidNumber(pos) => write!(f, "invalid number at offset {pos}"),
            Self::InvalidUtf8(pos) => write!(f, "invalid UTF-8 sequence at offset {pos}"),
            Self::NestingTooDeep => f.write_str("JSON nesting exceeds depth limit"),
            Self::TrailingCharacters(pos) => write!(f, "trailing JSON characters at offset {pos}"),
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Result<u8, JsonError> {
        let b = self.peek().ok_or(JsonError::UnexpectedEof)?;
        self.pos += 1;
        Ok(b)
    }

    fn expect_bytes(&mut self, literal: &[u8]) -> Result<(), JsonError> {
        if self.pos + literal.len() > self.bytes.len() {
            return Err(JsonError::UnexpectedEof);
        }
        if &self.bytes[self.pos..self.pos + literal.len()] != literal {
            return Err(JsonError::UnexpectedByte {
                pos: self.pos,
                byte: self.bytes[self.pos],
            });
        }
        self.pos += literal.len();
        Ok(())
    }

    fn parse_value(&mut self) -> Result<JsonValue, JsonError> {
        self.skip_ws();
        let b = self.peek().ok_or(JsonError::UnexpectedEof)?;
        match b {
            b'n' => {
                self.expect_bytes(b"null")?;
                Ok(JsonValue::Null)
            }
            b't' => {
                self.expect_bytes(b"true")?;
                Ok(JsonValue::Bool(true))
            }
            b'f' => {
                self.expect_bytes(b"false")?;
                Ok(JsonValue::Bool(false))
            }
            b'"' => Ok(JsonValue::Str(self.parse_string()?)),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(JsonError::UnexpectedByte {
                pos: self.pos,
                byte: other,
            }),
        }
    }

    fn parse_array(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= 64 {
            return Err(JsonError::NestingTooDeep);
        }
        self.depth += 1;
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Arr(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.next()? {
                b',' => continue,
                b']' => break,
                byte => {
                    return Err(JsonError::UnexpectedByte {
                        pos: self.pos - 1,
                        byte,
                    });
                }
            }
        }
        self.depth -= 1;
        Ok(JsonValue::Arr(items))
    }

    fn parse_object(&mut self) -> Result<JsonValue, JsonError> {
        if self.depth >= 64 {
            return Err(JsonError::NestingTooDeep);
        }
        self.depth += 1;
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Obj(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(JsonError::UnexpectedByte {
                    pos: self.pos,
                    byte: self.peek().unwrap_or(0),
                });
            }
            let key = self.parse_string()?;
            self.skip_ws();
            let colon = self.next()?;
            if colon != b':' {
                return Err(JsonError::UnexpectedByte {
                    pos: self.pos - 1,
                    byte: colon,
                });
            }
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.next()? {
                b',' => continue,
                b'}' => break,
                byte => {
                    return Err(JsonError::UnexpectedByte {
                        pos: self.pos - 1,
                        byte,
                    });
                }
            }
        }
        self.depth -= 1;
        Ok(JsonValue::Obj(entries))
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        let quote = self.next()?;
        if quote != b'"' {
            return Err(JsonError::UnexpectedByte {
                pos: self.pos - 1,
                byte: quote,
            });
        }
        let mut raw = Vec::new();
        while let Some(b) = self.peek() {
            if b == b'"' {
                self.pos += 1;
                return String::from_utf8(raw).map_err(|_| JsonError::InvalidUtf8(self.pos));
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self.next()?;
                match esc {
                    b'"' => raw.push(b'"'),
                    b'\\' => raw.push(b'\\'),
                    b'/' => raw.push(b'/'),
                    b'b' => raw.push(0x08),
                    b'f' => raw.push(0x0c),
                    b'n' => raw.push(b'\n'),
                    b'r' => raw.push(b'\r'),
                    b't' => raw.push(b'\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        let ch = if (0xD800..=0xDBFF).contains(&code) {
                            self.expect_bytes(b"\\u")
                                .map_err(|_| JsonError::InvalidEscape(self.pos))?;
                            let low = self.parse_hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err(JsonError::InvalidEscape(self.pos));
                            }
                            let cp = 0x10000
                                + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                            char::from_u32(cp).ok_or(JsonError::InvalidEscape(self.pos))?
                        } else {
                            char::from_u32(code as u32)
                                .ok_or(JsonError::InvalidEscape(self.pos))?
                        };
                        let mut utf = [0u8; 4];
                        raw.extend_from_slice(ch.encode_utf8(&mut utf).as_bytes());
                    }
                    _ => return Err(JsonError::InvalidEscape(self.pos - 1)),
                }
            } else {
                if b < 0x20 {
                    return Err(JsonError::UnexpectedByte {
                        pos: self.pos,
                        byte: b,
                    });
                }
                raw.push(b);
                self.pos += 1;
            }
        }
        Err(JsonError::UnexpectedEof)
    }

    fn parse_hex4(&mut self) -> Result<u16, JsonError> {
        let mut val = 0u16;
        for _ in 0..4 {
            let b = self.next()?;
            let d = (b as char)
                .to_digit(16)
                .ok_or(JsonError::InvalidEscape(self.pos - 1))? as u16;
            val = (val << 4) | d;
        }
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<JsonValue, JsonError> {
        let start = self.pos;
        let mut is_float = false;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let digit_start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == digit_start {
            return Err(JsonError::InvalidNumber(start));
        }
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            let frac_start = self.pos;
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if self.pos == frac_start {
                return Err(JsonError::InvalidNumber(self.pos));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if self.pos == exp_start {
                return Err(JsonError::InvalidNumber(self.pos));
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| JsonError::InvalidUtf8(start))?;
        if is_float {
            let f = s.parse::<f64>().map_err(|_| JsonError::InvalidNumber(start))?;
            Ok(JsonValue::Float(f))
        } else if let Ok(n) = s.parse::<i64>() {
            Ok(JsonValue::Int(n))
        } else {
            let f = s.parse::<f64>().map_err(|_| JsonError::InvalidNumber(start))?;
            Ok(JsonValue::Float(f))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip_and_escapes() {
        let input = r#"{"ok":true,"n":-42,"f":0.3183,"s":"line1\nline2\t\"quoted\"\u2764","arr":[null,1,2]}"#;
        let val = JsonValue::parse(input).unwrap();
        assert_eq!(val.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert_eq!(val.get("n").and_then(|v| v.as_i64()), Some(-42));
        assert_eq!(
            val.get("s").and_then(|v| v.as_str()),
            Some("line1\nline2\t\"quoted\"❤")
        );
        let serialized = val.to_json_string();
        let reparsed = JsonValue::parse(&serialized).unwrap();
        assert_eq!(val, reparsed);
    }

    #[test]
    fn json_rejects_excessive_nesting_depth() {
        let mut deep = String::new();
        for _ in 0..80 {
            deep.push('[');
        }
        for _ in 0..80 {
            deep.push(']');
        }
        assert_eq!(JsonValue::parse(&deep), Err(JsonError::NestingTooDeep));
    }
}
