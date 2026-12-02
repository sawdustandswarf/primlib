//! A small JSON reader (RFC 8259): what a `.prim` file is written in.
//! Objects keep their keys in the order the file gives them. A number
//! written without a fraction or exponent is an [`Value::Int`] (when it fits
//! an i64), any other an f64, so `1` and `1.0` write back as they were read.
//!
//! [`to_string`] writes a value as Python's `json.dumps(v, ensure_ascii=False)`
//! does, byte for byte: the `.prim` files are written by both.

use crate::Error;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    /// A whole number written without `.` or an exponent.
    Int(i64),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    /// The value at `key`, if this is an object that has it.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// Any number, whole or not.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Int(i) => Some(*i as f64),
            Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    /// A number that is a whole number, not negative.
    pub fn as_index(&self) -> Option<usize> {
        match self {
            Value::Int(i) if (0..u32::MAX as i64).contains(i) => Some(*i as usize),
            Value::Number(n) if *n >= 0.0 && n.fract() == 0.0 && *n < u32::MAX as f64 => Some(*n as usize),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Value::Object(o) => Some(o),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }
}

/// The value `text` holds, or where and why it isn't JSON.
pub fn parse(text: &str) -> Result<Value, Error> {
    let mut p = Parser { s: text.as_bytes(), pos: 0, text };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.pos != p.s.len() {
        return Err(p.error("more after the value"));
    }
    Ok(v)
}

/// Arrays and objects nested deeper than this are refused, not followed
/// until the stack runs out.
const MAX_DEPTH: usize = 256;

struct Parser<'a> {
    s: &'a [u8],
    pos: usize,
    text: &'a str,
}

impl Parser<'_> {
    fn error(&self, what: &str) -> Error {
        let before = &self.text.as_bytes()[..self.pos.min(self.s.len())];
        let line = before.iter().filter(|&&b| b == b'\n').count() + 1;
        let col = before.iter().rev().take_while(|&&b| b != b'\n').count() + 1;
        Error(format!("JSON line {line} column {col}: {what}"))
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.pos).copied()
    }

    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, b: u8) -> Result<(), Error> {
        if self.peek() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error(&format!("expected '{}'", b as char)))
        }
    }

    fn word(&mut self, w: &str, v: Value) -> Result<Value, Error> {
        if self.s[self.pos..].starts_with(w.as_bytes()) {
            self.pos += w.len();
            Ok(v)
        } else {
            Err(self.error("not a value"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > MAX_DEPTH {
            return Err(self.error("nested too deeply"));
        }
        match self.peek() {
            None => Err(self.error("ends early")),
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => Ok(Value::String(self.string()?)),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'n') => self.word("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("not a value")),
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, Error> {
        self.pos += 1;
        let mut out = Vec::new();
        self.ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Array(out));
        }
        loop {
            self.ws();
            out.push(self.value(depth + 1)?);
            self.ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(out));
                }
                _ => return Err(self.error("expected ',' or ']'")),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, Error> {
        self.pos += 1;
        let mut out = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Object(out));
        }
        loop {
            self.ws();
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a key"));
            }
            let k = self.string()?;
            self.ws();
            self.expect(b':')?;
            self.ws();
            let v = self.value(depth + 1)?;
            out.push((k, v));
            self.ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(out));
                }
                _ => return Err(self.error("expected ',' or '}'")),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, Error> {
        let h = self.s.get(self.pos..self.pos + 4).ok_or_else(|| self.error("\\u ends early"))?;
        let h = std::str::from_utf8(h).ok().and_then(|h| u32::from_str_radix(h, 16).ok());
        let h = h.ok_or_else(|| self.error("bad \\u escape"))?;
        self.pos += 4;
        Ok(h)
    }

    fn string(&mut self) -> Result<String, Error> {
        self.pos += 1; // the opening quote
        let mut out = String::new();
        loop {
            let start = self.pos;
            while !matches!(self.peek(), None | Some(b'"' | b'\\' | 0..=0x1f)) {
                self.pos += 1;
            }
            // The text is valid UTF-8 and runs stop only at ASCII bytes.
            out.push_str(&self.text[start..self.pos]);
            match self.peek() {
                None => return Err(self.error("string never ends")),
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    let e = self.peek().ok_or_else(|| self.error("string never ends"))?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let mut c = self.hex4()?;
                            if (0xd800..0xdc00).contains(&c) && self.s[self.pos..].starts_with(b"\\u") {
                                let at = self.pos;
                                self.pos += 2;
                                let lo = self.hex4()?;
                                if (0xdc00..0xe000).contains(&lo) {
                                    c = 0x10000 + ((c - 0xd800) << 10) + (lo - 0xdc00);
                                } else {
                                    self.pos = at;
                                }
                            }
                            out.push(char::from_u32(c).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err(self.error("bad escape")),
                    }
                }
                Some(_) => return Err(self.error("control character in a string")),
            }
        }
    }

    fn number(&mut self) -> Result<Value, Error> {
        let start = self.pos;
        let digits = |p: &mut Self| {
            let s = p.pos;
            while matches!(p.peek(), Some(b'0'..=b'9')) {
                p.pos += 1;
            }
            p.pos > s
        };
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        if self.peek() == Some(b'0') {
            self.pos += 1;
        } else if !digits(self) {
            return Err(self.error("bad number"));
        }
        let mut whole = true;
        if self.peek() == Some(b'.') {
            whole = false;
            self.pos += 1;
            if !digits(self) {
                return Err(self.error("bad number"));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            whole = false;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !digits(self) {
                return Err(self.error("bad number"));
            }
        }
        let text = &self.text[start..self.pos];
        if whole && let Ok(i) = text.parse() {
            return Ok(Value::Int(i));
        }
        text.parse().map(Value::Number).map_err(|_| self.error("bad number"))
    }
}

/// `v` as one line of JSON, as Python's `json.dumps(v, ensure_ascii=False)`
/// writes it: `", "` and `": "` between items, floats as Python's `repr`
/// (`1.0`, `1e-05`), text unescaped beyond what JSON needs. A float that
/// isn't finite (never read from JSON) is written `null`.
pub fn to_string(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(i) => out.push_str(&i.to_string()),
        Value::Number(n) => out.push_str(&float(*n)),
        Value::String(s) => string(s, false, out),
        Value::Array(a) => {
            out.push('[');
            for (n, x) in a.iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (n, (k, x)) in o.iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                string(k, false, out);
                out.push_str(": ");
                write(x, out);
            }
            out.push('}');
        }
    }
}

/// `s` quoted. With `ascii`, as `json.dumps(s)` (every character past ASCII
/// as `\uXXXX`, in surrogate pairs past the BMP); without, as
/// `json.dumps(s, ensure_ascii=False)`.
pub fn quote(s: &str, ascii: bool) -> String {
    let mut out = String::new();
    string(s, ascii, &mut out);
    out
}

fn string(s: &str, ascii: bool, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (ascii && (c as u32) > 0x7e) => {
                let mut units = [0u16; 2];
                for u in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{u:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// `x` as Python's `repr(float)`: the shortest digits that read back the
/// same, fixed from 1e-4 up to 1e16, otherwise `d.ddde+XX`.
fn float(x: f64) -> String {
    if !x.is_finite() {
        return "null".into();
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if x == 0.0 {
        return format!("{sign}0.0");
    }
    // Rust's `{:e}` gives the same shortest digits: `d.ddde-N`.
    let e = format!("{:e}", x.abs());
    let (mantissa, exp) = e.split_once('e').expect("{:e} has an exponent");
    let digits: String = mantissa.chars().filter(|&c| c != '.').collect();
    let exp: i32 = exp.parse().expect("{:e} exponent is a number");
    let point = exp + 1; // digits before the decimal point
    let body = if -4 < point && point <= 16 {
        let p = point as usize;
        if point <= 0 {
            format!("0.{}{digits}", "0".repeat(-point as usize))
        } else if p >= digits.len() {
            format!("{digits}{}.0", "0".repeat(p - digits.len()))
        } else {
            format!("{}.{}", &digits[..p], &digits[p..])
        }
    } else {
        let rest = if digits.len() > 1 { format!(".{}", &digits[1..]) } else { String::new() };
        let es = if exp < 0 { '-' } else { '+' };
        format!("{}{rest}e{es}{:02}", &digits[..1], exp.abs())
    };
    format!("{sign}{body}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(fields: &[(&str, Value)]) -> Value {
        Value::Object(fields.iter().map(|(k, v)| (k.to_string(), v.clone())).collect())
    }

    #[test]
    fn values() {
        assert_eq!(parse(" null ").unwrap(), Value::Null);
        assert_eq!(parse("[true, false]").unwrap(), Value::Array(vec![Value::Bool(true), Value::Bool(false)]));
        assert_eq!(parse("-0.5e2").unwrap(), Value::Number(-50.0));
        assert_eq!(parse("[]").unwrap(), Value::Array(vec![]));
        assert_eq!(
            parse(r#"{"b": 1, "a": {"c": []}}"#).unwrap(),
            obj(&[("b", Value::Int(1)), ("a", obj(&[("c", Value::Array(vec![]))]))])
        );
    }

    #[test]
    fn keys_keep_their_order() {
        let v = parse(r#"{"z": 1, "a": 2, "m": 3}"#).unwrap();
        let keys: Vec<_> = v.as_object().unwrap().iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["z", "a", "m"]);
        assert_eq!(v.get("a"), Some(&Value::Int(2)));
    }

    #[test]
    fn strings() {
        assert_eq!(parse(r#""a\"b\\c\/\n\t""#).unwrap(), Value::String("a\"b\\c/\n\t".into()));
        assert_eq!(parse(r#""é é ±""#).unwrap(), Value::String("é é ±".into()));
        assert_eq!(parse(r#""😀""#).unwrap(), Value::String("😀".into()));
        assert_eq!(parse(r#""\ud83d""#).unwrap(), Value::String("\u{fffd}".into()));
    }

    #[test]
    fn whole_numbers_stay_whole() {
        assert_eq!(parse("1").unwrap(), Value::Int(1));
        assert_eq!(parse("-0").unwrap(), Value::Int(0));
        assert_eq!(parse("1.0").unwrap(), Value::Number(1.0));
        assert_eq!(parse("1e2").unwrap(), Value::Number(100.0));
        assert_eq!(parse("99999999999999999999").unwrap(), Value::Number(1e20));
        assert_eq!(parse("3").unwrap().as_index(), Some(3));
        assert_eq!(parse("-3").unwrap().as_index(), None);
    }

    #[test]
    fn floats_as_python_repr() {
        // repr(float(x)) in Python.
        for (x, py) in [
            (1.0, "1.0"),
            (-1.0, "-1.0"),
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (0.1, "0.1"),
            (-0.5773502691896258, "-0.5773502691896258"),
            (123.456, "123.456"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (0.000012345, "1.2345e-05"),
            (1e15, "1000000000000000.0"),
            (1e16, "1e+16"),
            (1.5e16, "1.5e+16"),
            (1e300, "1e+300"),
            (5e-324, "5e-324"),
            (2.0 / 3.0, "0.6666666666666666"),
        ] {
            assert_eq!(to_string(&Value::Number(x)), py, "{x}");
        }
        assert_eq!(to_string(&Value::Number(f64::NAN)), "null");
    }

    #[test]
    fn written_as_json_dumps() {
        let v = parse(r#"{"a": [1, 2.5, null, true], "b": {}, "c": [], "d": "x\"\\\n\u0001\u007f é 😀"}"#).unwrap();
        assert_eq!(
            to_string(&v),
            "{\"a\": [1, 2.5, null, true], \"b\": {}, \"c\": [], \"d\": \"x\\\"\\\\\\n\\u0001\u{7f} é 😀\"}"
        );
        assert_eq!(quote("é😀\u{7f}", true), "\"\\u00e9\\ud83d\\ude00\\u007f\"");
    }

    #[test]
    fn errors() {
        for bad in ["", "[1,]", "{\"a\" 1}", "01", "1.", "-", "\"a", "[1 2]", "nul", "{1: 2}", "1 1", "\"\t\""] {
            assert!(parse(bad).is_err(), "{bad:?} parsed");
        }
        let e = parse("{\n  \"a\": [1,\n  x]}").unwrap_err();
        assert_eq!(e.0, "JSON line 3 column 3: not a value");
        let deep = "[".repeat(1000);
        assert!(parse(&deep).unwrap_err().0.contains("nested too deeply"));
    }
}
