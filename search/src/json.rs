//! Our JSON (RFC 8259): one reader and one writer for MCP messages, runs.jsonl, agents'
//! session files and JSON log lines.
//!
//! - Numbers keep their text, so they round-trip exactly; they are parsed only when read
//!   (`int`, `num`).
//! - Objects keep their key order and duplicate keys; `get` takes the first.
//! - Strings are UTF-8. `\u` escapes take surrogate pairs; a lone surrogate is an error, as
//!   are raw control bytes inside a string and bytes that are not UTF-8. (A settings file is read
//!   as Claude Code reads it, UTF-16LE too, and not past its size: parse_settings,
//!   parse_settings_file.)
//! - At most 64 levels of arrays and objects inside each other. (A settings file may have any
//!   number: parse_settings checks the levels below that without going deeper itself.)
//! - The writer is compact and escapes '"', '\' and every byte below 0x20, so a written
//!   document never holds a raw line end (one MCP message per line).

use std::io::{BufRead, Write};

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    /// the number's text as written (checked against the grammar of RFC 8259)
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

/// Most levels of arrays and objects inside each other (parse_settings: the levels it makes values
/// of).
pub const MAX_DEPTH: usize = 64;

/// One JSON value, then only whitespace.
pub fn parse(b: &[u8]) -> Result<Json, String> {
    let mut p = Parser { b, i: 0, loose: false };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i != b.len() {
        return Err(p.err("more after the end of the value"));
    }
    Ok(v)
}

/// A settings file as Claude Code 2.1.332 reads one (`TC`, `et`, `Ei`, its reader `zwe`): bytes
/// that start with FF FE as UTF-16LE text (Windows PowerShell 5.1 writes files so; an odd last byte
/// left out and a lone surrogate read as U+FFFD; Bun, which runs Claude Code, keeps it as it is,
/// and no path holds one), any others as UTF-8 text (a
/// byte that is not UTF-8 read as U+FFFD; UTF-16BE and UTF-16 without that mark too, as Claude
/// Code reads them: text that is not JSON). Blank text (as JavaScript's trim sees it, a byte-order
/// mark too) is an empty object; else one leading byte-order mark is taken off and the rest read
/// as JavaScript's JSON.parse reads it: a lone surrogate in a `\u` escape is kept (here as U+FFFD,
/// which no path holds), a key given twice keeps both (JavaScript keeps the last; `get_all` gives
/// each), and the levels nest to any depth: those below MAX_DEPTH levels are checked as JSON
/// without going deeper here (no stack to run out of), each kept as null (no rule is read from
/// there).
pub fn parse_settings(b: &[u8]) -> Result<Json, String> {
    let text: std::borrow::Cow<str> = match b {
        // (the mark read too, as U+FEFF, as Node reads it: taken off below)
        [0xFF, 0xFE, ..] => String::from_utf16_lossy(&b.chunks_exact(2).map(|u| u16::from_le_bytes([u[0], u[1]])).collect::<Vec<u16>>()).into(),
        _ => String::from_utf8_lossy(b),
    };
    if text.chars().all(js_space) {
        return Ok(Json::Obj(Vec::new()));
    }
    let t = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut p = Parser { b: t.as_bytes(), i: 0, loose: true };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i != p.b.len() {
        return Err(p.err("more after the end of the value"));
    }
    Ok(v)
}

/// The most levels of arrays and objects inside each other in a JSON text, its strings passed over
/// (perms.rs: fewer 1.2.14 read no settings file of more than 1,000).
pub fn levels(b: &[u8]) -> usize {
    let (mut depth, mut most, mut in_string, mut escaped) = (0usize, 0usize, false, false);
    for &c in b {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == b'\\' {
                escaped = true;
            } else if c == b'"' {
                in_string = false;
            }
            continue;
        }
        match c {
            b'"' => in_string = true,
            b'[' | b'{' => {
                depth += 1;
                most = most.max(depth);
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    most
}

/// The most bytes of a settings file Claude Code 2.1.332 reads (`Bm`, checked by `lRe` before it
/// reads one): a larger file gives it no settings at all.
pub const SETTINGS_MAX_BYTES: usize = 2_097_152;

/// Whether fewer 1.2.14 read a settings file of these bytes: UTF-8 text (not UTF-16LE after FF FE)
/// of 1,000 levels at most, as its parse_settings read one.
pub fn read_by_1214(b: &[u8]) -> bool {
    !b.starts_with(&[0xFF, 0xFE]) && levels(b) <= 1000
}

/// A settings file's bytes as Claude Code 2.1.332 reads them (parse_settings), but none from a file
/// larger than SETTINGS_MAX_BYTES, which Claude Code does not read, unless fewer 1.2.14 read it
/// (read_by_1214): no file refused by its rules then is read now. (Measured against Claude Code
/// 2.1.332: under a project settings.json of 2.2 MB, nested 1.1 million levels, with Read(d9.md),
/// it reads d9.md.)
pub fn parse_settings_file(b: &[u8]) -> Result<Json, String> {
    if b.len() > SETTINGS_MAX_BYTES && !read_by_1214(b) {
        return Err(format!("{} bytes: Claude Code reads no settings file over {SETTINGS_MAX_BYTES} bytes", b.len()));
    }
    parse_settings(b)
}

/// JavaScript's whitespace, as String.prototype.trim takes it out (a byte-order mark too).
pub(crate) fn js_space(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

/// Whether parse failed because the value is nested too deep (MCP answers it as a parse
/// error like the others; kept apart for the tests).
#[cfg(test)]
pub fn too_deep(e: &str) -> bool {
    e.starts_with("nested deeper than")
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
    /// parse_settings: JavaScript's JSON.parse (lone surrogates, any depth)
    loose: bool,
}

impl Parser<'_> {
    fn err(&self, what: &str) -> String {
        format!("{what} at byte {}", self.i)
    }

    fn ws(&mut self) {
        while let Some(&c) = self.b.get(self.i) {
            if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    fn lit(&mut self, word: &[u8], v: Json) -> Result<Json, String> {
        if self.b[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(v)
        } else {
            Err(self.err("not JSON"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        let Some(&c) = self.b.get(self.i) else { return Err(self.err("the text ends where a value should be")) };
        match c {
            b'{' | b'[' if depth >= MAX_DEPTH => {
                if !self.loose {
                    return Err(format!("nested deeper than {MAX_DEPTH} levels at byte {}", self.i));
                }
                // (a settings file: checked to its last level, kept as null)
                self.skip()?;
                Ok(Json::Null)
            }
            b'{' => {
                self.i += 1;
                let mut fields = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(fields));
                }
                loop {
                    self.ws();
                    if self.b.get(self.i) != Some(&b'"') {
                        return Err(self.err("expected a key in quotes"));
                    }
                    let k = self.string()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return Err(self.err("expected ':'"));
                    }
                    self.i += 1;
                    self.ws();
                    let v = self.value(depth + 1)?;
                    fields.push((k, v));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Json::Obj(fields));
                        }
                        _ => return Err(self.err("expected ',' or '}'")),
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    self.ws();
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Json::Arr(items));
                        }
                        _ => return Err(self.err("expected ',' or ']'")),
                    }
                }
            }
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => self.lit(b"true", Json::Bool(true)),
            b'f' => self.lit(b"false", Json::Bool(false)),
            b'n' => self.lit(b"null", Json::Null),
            b'-' | b'0'..=b'9' => self.number(),
            _ => Err(self.err("not JSON")),
        }
    }

    /// One value read as `value` reads it, to any depth, with no value made and no call deeper for
    /// each level (parse_settings, below MAX_DEPTH levels): the arrays and objects open around it in
    /// a list of their own. self.i is at its first byte.
    fn skip(&mut self) -> Result<(), String> {
        let mut open: Vec<u8> = Vec::new();
        loop {
            // a value (self.i at its first byte)
            match self.b.get(self.i) {
                Some(&c @ (b'{' | b'[')) => {
                    self.i += 1;
                    self.ws();
                    if self.b.get(self.i) == Some(if c == b'{' { &b'}' } else { &b']' }) {
                        self.i += 1;
                    } else {
                        open.push(c);
                        if c == b'{' {
                            self.key()?;
                        }
                        continue;
                    }
                }
                Some(b'"') => {
                    self.string()?;
                }
                Some(b't') => {
                    self.lit(b"true", Json::Null)?;
                }
                Some(b'f') => {
                    self.lit(b"false", Json::Null)?;
                }
                Some(b'n') => {
                    self.lit(b"null", Json::Null)?;
                }
                Some(b'-' | b'0'..=b'9') => {
                    self.number()?;
                }
                Some(_) => return Err(self.err("not JSON")),
                None => return Err(self.err("the text ends where a value should be")),
            }
            // then the next item of the array or object it is in, or the ends of those it closes
            loop {
                let Some(&inside) = open.last() else { return Ok(()) };
                self.ws();
                match self.b.get(self.i) {
                    Some(b',') => {
                        self.i += 1;
                        self.ws();
                        if inside == b'{' {
                            self.key()?;
                        }
                        break;
                    }
                    Some(b']') if inside == b'[' => {
                        self.i += 1;
                        open.pop();
                    }
                    Some(b'}') if inside == b'{' => {
                        self.i += 1;
                        open.pop();
                    }
                    _ => return Err(self.err(if inside == b'{' { "expected ',' or '}'" } else { "expected ',' or ']'" })),
                }
            }
        }
    }

    /// An object's key, its ':' and the whitespace after it (skip); self.i at the key's quote.
    fn key(&mut self) -> Result<(), String> {
        if self.b.get(self.i) != Some(&b'"') {
            return Err(self.err("expected a key in quotes"));
        }
        self.string()?;
        self.ws();
        if self.b.get(self.i) != Some(&b':') {
            return Err(self.err("expected ':'"));
        }
        self.i += 1;
        self.ws();
        Ok(())
    }

    /// -? (0 | [1-9][0-9]*) (. [0-9]+)? ([eE] [+-]? [0-9]+)?
    fn number(&mut self) -> Result<Json, String> {
        let s = self.i;
        let digits = |p: &mut Parser| {
            let a = p.i;
            while p.b.get(p.i).is_some_and(u8::is_ascii_digit) {
                p.i += 1;
            }
            p.i - a
        };
        if self.b.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        match self.b.get(self.i) {
            Some(b'0') => self.i += 1,
            Some(b'1'..=b'9') => {
                digits(self);
            }
            _ => return Err(self.err("bad number")),
        }
        if self.b.get(self.i) == Some(&b'.') {
            self.i += 1;
            if digits(self) == 0 {
                return Err(self.err("bad number"));
            }
        }
        if matches!(self.b.get(self.i), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.b.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if digits(self) == 0 {
                return Err(self.err("bad number"));
            }
        }
        // (ASCII only: always UTF-8)
        Ok(Json::Num(String::from_utf8_lossy(&self.b[s..self.i]).into_owned()))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let h = self.b.get(self.i..self.i + 4).ok_or_else(|| self.err("bad \\u escape"))?;
        let mut v = 0u32;
        for &c in h {
            let d = (c as char).to_digit(16).ok_or_else(|| self.err("bad \\u escape"))?;
            v = v * 16 + d;
        }
        self.i += 4;
        Ok(v)
    }

    /// A string; self.i is at its opening quote.
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out = String::new();
        loop {
            // a run of plain bytes, checked as UTF-8 at once
            let s = self.i;
            while let Some(&c) = self.b.get(self.i) {
                if c == b'"' || c == b'\\' || c < 0x20 {
                    break;
                }
                self.i += 1;
            }
            if self.i > s {
                match std::str::from_utf8(&self.b[s..self.i]) {
                    Ok(t) => out.push_str(t),
                    Err(e) => {
                        self.i = s + e.valid_up_to();
                        return Err(self.err("not UTF-8"));
                    }
                }
            }
            let Some(&c) = self.b.get(self.i) else { return Err(self.err("the text ends inside a string")) };
            match c {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.i += 1;
                    let Some(&e) = self.b.get(self.i) else { return Err(self.err("the text ends inside a string")) };
                    self.i += 1;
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
                            let hi = self.hex4()?;
                            // (JSON.parse keeps a lone surrogate: U+FFFD here)
                            let lone = |p: &Parser| if p.loose { Ok(0xFFFD) } else { Err(p.err("a lone surrogate in a \\u escape")) };
                            let cp = if (0xD800..0xDC00).contains(&hi) {
                                // a high surrogate must be followed by a low one
                                let lo = if self.b.get(self.i..self.i + 2) == Some(b"\\u") {
                                    let at = self.i;
                                    self.i += 2;
                                    let lo = self.hex4()?;
                                    if !(0xDC00..0xE000).contains(&lo) {
                                        // (the escape after it is read on its own)
                                        self.i = at;
                                    }
                                    lo
                                } else {
                                    0
                                };
                                if (0xDC00..0xE000).contains(&lo) { 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00) } else { lone(self)? }
                            } else if (0xDC00..0xE000).contains(&hi) {
                                lone(self)?
                            } else {
                                hi
                            };
                            out.push(char::from_u32(cp).ok_or_else(|| self.err("bad \\u escape"))?);
                        }
                        _ => {
                            self.i -= 1;
                            return Err(self.err("bad escape in a string"));
                        }
                    }
                }
                _ => return Err(self.err("a control byte inside a string")),
            }
        }
    }
}

// ---------------------------------------------------------------- writing

/// The compact text of `v`, appended to `out`.
pub fn write(v: &Json, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Num(n) => out.push_str(n),
        Json::Str(s) => write_str(s, out),
        Json::Arr(items) => {
            out.push('[');
            for (k, x) in items.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Json::Obj(fields) => {
            out.push('{');
            for (k, (key, x)) in fields.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                write_str(key, out);
                out.push(':');
                write(x, out);
            }
            out.push('}');
        }
    }
}

/// A string in quotes, with '"', '\' and every byte below 0x20 escaped (UTF-8 kept as is).
pub fn write_str(s: &str, out: &mut String) {
    out.push('"');
    let b = s.as_bytes();
    let mut start = 0;
    for (i, &c) in b.iter().enumerate() {
        let esc: Option<&str> = match c {
            b'"' => Some("\\\""),
            b'\\' => Some("\\\\"),
            b'\n' => Some("\\n"),
            b'\r' => Some("\\r"),
            b'\t' => Some("\\t"),
            0x08 => Some("\\b"),
            0x0c => Some("\\f"),
            0..=0x1f => None,
            _ => continue,
        };
        out.push_str(&s[start..i]);
        match esc {
            Some(e) => out.push_str(e),
            None => out.push_str(&format!("\\u{:04x}", c)),
        }
        start = i + 1;
    }
    out.push_str(&s[start..]);
    out.push('"');
}

impl std::fmt::Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = String::new();
        write(self, &mut s);
        f.write_str(&s)
    }
}

// ---------------------------------------------------------------- reading values

impl Json {
    /// The first field named `key` of an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(f) => f.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    /// The last field named `key` of an object: the one JavaScript keeps of a key given twice.
    #[cfg(test)]
    pub fn get_last(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(f) => f.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    /// Every field named `key` of an object, in order.
    pub fn get_all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a Json> + 'a {
        let f: &[(String, Json)] = match self {
            Json::Obj(f) => f,
            _ => &[],
        };
        f.iter().filter(move |(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    /// A whole number: written as one (within i64), or a number with no fraction left
    /// (1.0, 3e2) within ±2^53.
    pub fn int(&self) -> Option<i64> {
        let Json::Num(t) = self else { return None };
        if let Ok(v) = t.parse::<i64>() {
            return Some(v);
        }
        let f: f64 = t.parse().ok()?;
        (f.is_finite() && f.fract() == 0.0 && f.abs() <= 9_007_199_254_740_992.0).then_some(f as i64)
    }
    #[allow(dead_code)]
    pub fn num(&self) -> Option<f64> {
        match self {
            Json::Num(t) => t.parse().ok(),
            _ => None,
        }
    }
    pub fn bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }
    #[allow(dead_code)]
    pub fn obj(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Obj(f) => Some(f),
            _ => None,
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }

    /// An object from (key, value) pairs.
    pub fn o(fields: Vec<(&str, Json)>) -> Json {
        Json::Obj(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }
    /// Set a field of an object: the first one named `key`, else a new one at the end.
    pub fn set(&mut self, key: &str, v: Json) {
        if let Json::Obj(f) = self {
            match f.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = v,
                None => f.push((key.to_string(), v)),
            }
        }
    }
    /// Remove every field named `key` of an object.
    pub fn remove(&mut self, key: &str) {
        if let Json::Obj(f) = self {
            f.retain(|(k, _)| k != key);
        }
    }
}

impl From<&str> for Json {
    fn from(s: &str) -> Json {
        Json::Str(s.to_string())
    }
}
impl From<String> for Json {
    fn from(s: String) -> Json {
        Json::Str(s)
    }
}
impl From<bool> for Json {
    fn from(b: bool) -> Json {
        Json::Bool(b)
    }
}
impl From<i64> for Json {
    fn from(v: i64) -> Json {
        Json::Num(v.to_string())
    }
}
impl From<u64> for Json {
    fn from(v: u64) -> Json {
        Json::Num(v.to_string())
    }
}
impl From<usize> for Json {
    fn from(v: usize) -> Json {
        Json::Num(v.to_string())
    }
}
impl From<i32> for Json {
    fn from(v: i32) -> Json {
        Json::Num(v.to_string())
    }
}

/// `fewer json-check` (checks/json_check.py): each line of stdin is a document in
/// hex; each answer line is "OK " + the document written back compact, or "ERROR " + why.
pub fn cmd_check() -> i32 {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().split(b'\n') {
        let Ok(line) = line else { return 1 };
        let hex = line.strip_suffix(b"\r").unwrap_or(&line);
        let mut doc = Vec::with_capacity(hex.len() / 2);
        let mut ok = hex.len() % 2 == 0;
        for p in hex.chunks(2) {
            match std::str::from_utf8(p).ok().and_then(|s| u8::from_str_radix(s, 16).ok()) {
                Some(v) => doc.push(v),
                None => ok = false,
            }
        }
        let text = if !ok {
            "ERROR bad hex".to_string()
        } else {
            match parse(&doc) {
                Ok(v) => format!("OK {v}"),
                Err(e) => format!("ERROR {e}"),
            }
        };
        if writeln!(out, "{text}").is_err() {
            return 1;
        }
    }
    if out.flush().is_err() { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str) -> Json {
        parse(s.as_bytes()).unwrap_or_else(|e| panic!("{s:?}: {e}"))
    }
    fn bad(b: &[u8]) {
        assert!(parse(b).is_err(), "accepted {:?}", String::from_utf8_lossy(b));
    }

    /// Valid documents (our own list, in the spirit of JSONTestSuite's y_ cases), each
    /// written back to the given compact text.
    #[test]
    fn valid_documents() {
        let cases: &[(&str, &str)] = &[
            ("null", "null"),
            (" true ", "true"),
            ("false", "false"),
            ("0", "0"),
            ("-0", "-0"),
            ("-0.0e-0", "-0.0e-0"),
            ("123456789012345678901234567890", "123456789012345678901234567890"),
            ("1E+2", "1E+2"),
            ("1.5e300", "1.5e300"),
            ("\"\"", "\"\""),
            ("\"a\\\"b\\\\c\\/d\"", "\"a\\\"b\\\\c/d\""),
            ("\"\\b\\f\\n\\r\\t\"", "\"\\b\\f\\n\\r\\t\""),
            ("\"\\u0000\\u001f\"", "\"\\u0000\\u001f\""),
            ("\"\\u00e9\\u20ac\\ud83d\\ude00\"", "\"é€😀\""),
            ("\"é€😀\"", "\"é€😀\""),
            ("[]", "[]"),
            ("{}", "{}"),
            ("[ 1 , [ 2 , [ ] ] , { } ]", "[1,[2,[]],{}]"),
            ("{\"a\":1,\"a\":2,\"b\":{\"c\":[null]}}", "{\"a\":1,\"a\":2,\"b\":{\"c\":[null]}}"),
            ("\t\r\n {\"k\" : \"v\"}\n", "{\"k\":\"v\"}"),
            ("\"\u{7f}\u{2028}\"", "\"\u{7f}\u{2028}\""),
        ];
        for (src, want) in cases {
            let v = ok(src);
            assert_eq!(v.to_string(), *want, "{src:?}");
            // written text parses back to the same value
            assert_eq!(parse(v.to_string().as_bytes()).unwrap(), v);
        }
        let v = ok("{\"a\":1,\"a\":2}");
        assert_eq!(v.get("a").and_then(Json::int), Some(1));
        assert_eq!(ok("[1.0]").arr().unwrap()[0].int(), Some(1));
        assert_eq!(ok("3e2").int(), Some(300));
        assert_eq!(ok("1.5").int(), None);
        assert_eq!(ok("-9223372036854775808").int(), Some(i64::MIN));
        assert_eq!(ok("1e400").int(), None);
        // 64 levels are fine
        let deep = "[".repeat(64) + &"]".repeat(64);
        ok(&deep);
    }

    /// Invalid documents (JSONTestSuite's n_ cases in spirit).
    #[test]
    fn invalid_documents() {
        let cases: &[&[u8]] = &[
            b"",
            b" ",
            b"nul",
            b"True",
            b"NaN",
            b"Infinity",
            b"-",
            b"01",
            b"1.",
            b".5",
            b"1e",
            b"1e+",
            b"+1",
            b"0x10",
            b"\"abc",
            b"\"\\x41\"",
            b"\"\\u12\"",
            b"\"\\uD800\"",
            b"\"\\uDC00\"",
            b"\"\\uD800\\u0041\"",
            b"\"a\tb\"",
            b"\"a\nb\"",
            b"\"\xff\"",
            b"\"\xc3\"",
            b"\"\xed\xa0\x80\"",
            b"[1,]",
            b"[,1]",
            b"[1 2]",
            b"{\"a\" 1}",
            b"{a:1}",
            b"{\"a\":1,}",
            b"{'a':1}",
            b"[1]]",
            b"[1] x",
            b"[",
            b"{",
            b"\xef\xbb\xbf{}",
            b"[1]\x00",
            b"/* c */ 1",
        ];
        for c in cases {
            bad(c);
        }
        let deep = "[".repeat(65) + &"]".repeat(65);
        let e = parse(deep.as_bytes()).unwrap_err();
        assert!(too_deep(&e), "{e}");
        let deep_obj = "{\"a\":".repeat(65) + "1" + &"}".repeat(65);
        assert!(too_deep(&parse(deep_obj.as_bytes()).unwrap_err()));
    }

    /// Random strings of every kind of byte and character round-trip through write and
    /// parse; written text never holds a raw control byte.
    #[test]
    fn strings_round_trip() {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut rnd = |n: u64| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x % n
        };
        for _ in 0..20_000 {
            let n = rnd(20);
            let s: String = (0..n)
                .map(|_| match rnd(6) {
                    0 => char::from_u32(rnd(0x20) as u32).unwrap(),
                    1 => ['"', '\\', '/', '\u{7f}', '\u{2028}'][rnd(5) as usize],
                    2 => char::from_u32(0x80 + rnd(0x700) as u32).unwrap(),
                    3 => char::from_u32(0x10000 + rnd(0x1000) as u32).unwrap(),
                    _ => (b' ' + rnd(95) as u8) as char,
                })
                .collect();
            let v = Json::Arr(vec![Json::Str(s.clone()), Json::o(vec![(s.as_str(), Json::Null)])]);
            let t = v.to_string();
            assert!(!t.bytes().any(|c| c < 0x20), "{t:?}");
            assert_eq!(parse(t.as_bytes()).unwrap(), v);
        }
    }

    /// Settings files as Claude Code 2.1.332 reads them (JSON.parse after a byte-order mark is
    /// taken off): what the strict reader refuses and JavaScript takes, and what both refuse.
    #[test]
    fn settings_as_javascript_reads_them() {
        let s = |b: &[u8]| parse_settings(b);
        let deny = |j: &Json| j.get_last("permissions").and_then(|p| p.get_last("deny")).map(|d| d.to_string());
        let rule = br#"{"permissions":{"deny":["Read(x)"]}}"#;
        assert_eq!(deny(&s(rule).unwrap()).as_deref(), Some("[\"Read(x)\"]"));
        // a byte-order mark; blank text (a byte-order mark too) is an empty object
        let mut bom = b"\xef\xbb\xbf".to_vec();
        bom.extend_from_slice(rule);
        assert!(parse(&bom).is_err() && deny(&s(&bom).unwrap()).is_some());
        assert_eq!(s(b"").unwrap(), Json::Obj(Vec::new()));
        assert_eq!(s(b" \n\xef\xbb\xbf\t").unwrap(), Json::Obj(Vec::new()));
        // a lone surrogate anywhere, a high one before another escape
        let lone = br#"{"permissions":{"deny":["Read(x)"]},"statusLine":{"command":"echo \ud800"},"y":"\udc00\ud800A"}"#;
        assert!(parse(lone).is_err());
        let v = s(lone).unwrap();
        assert_eq!(v.get("y").and_then(Json::str), Some("\u{fffd}\u{fffd}A"));
        assert!(deny(&v).is_some());
        // a key given twice: both kept, the last JavaScript's
        let twice = br#"{"permissions":{"deny":[]},"permissions":{"deny":["Read(x)"]}}"#;
        let v = s(twice).unwrap();
        assert_eq!((v.get("permissions").map(|p| p.to_string()), deny(&v)), (Some("{\"deny\":[]}".into()), Some("[\"Read(x)\"]".into())));
        assert_eq!(v.get_all("permissions").count(), 2);
        // bytes that are not UTF-8: U+FFFD
        assert_eq!(s(b"{\"a\":\"\xff\"}").unwrap().get("a").and_then(Json::str), Some("\u{fffd}"));
        // deeper than the strict reader takes, to any depth, as JavaScript reads it (the third
        // check's finding 2: Claude Code holds to a file 200,000 levels deep); the levels below
        // MAX_DEPTH checked as JSON and kept as null
        let deep = "[".repeat(900) + &"]".repeat(900);
        assert!(parse(deep.as_bytes()).is_err() && s(deep.as_bytes()).is_ok());
        for n in [65, 1001, 200_000] {
            let inner = r#"[{"a":[1,-2.5e3,"\u00e9",true,false,null,{},[]], "b" : { "c" : [ ] } }]"#;
            let doc = format!(r#"{{"x":{}{inner}{},"permissions":{{"deny":["Read(x)"]}}}}"#, "[".repeat(n), "]".repeat(n));
            let v = s(doc.as_bytes()).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert_eq!(deny(&v).as_deref(), Some("[\"Read(x)\"]"), "{n}");
        }
        let v = s(format!("{}1{}", "[".repeat(70), "]".repeat(70)).as_bytes()).unwrap();
        let mut at = &v;
        for _ in 0..MAX_DEPTH {
            at = &at.arr().unwrap()[0];
        }
        assert_eq!(at, &Json::Null);
        // (what JSON.parse refuses down there, refused: the file gives no rules)
        for bad in ["[1,]", "[1 2]", "{\"a\":1,}", "{\"a\" 1}", "{a:1}", "[\"\\x\"]", "[01]", "[nul]", "[", "{\"a\":", "[1]]", "{\"a\":1]"] {
            for n in [70, 200_000] {
                let doc = format!(r#"{{"permissions":{{"deny":["Read(x)"]}},"x":{}{bad}{}}}"#, "[".repeat(n), "]".repeat(n));
                assert!(s(doc.as_bytes()).is_err(), "{n} {bad}");
            }
        }
        // UTF-16LE after FF FE (the third check's finding 1: Windows PowerShell 5.1 writes files so,
        // Claude Code reads them), with a Windows line end, an odd last byte, a lone surrogate in
        // a string; blank text an empty object
        let utf16 = |t: &str, more: &[u16]| {
            let mut b = vec![0xFF, 0xFE];
            for u in t.encode_utf16().chain(more.iter().copied()) {
                b.extend(u.to_le_bytes());
            }
            b
        };
        for t in [&rule[..], b"{\"permissions\":{\"deny\":[\"Read(x)\"]}}\r\n", b" {\"permissions\" : {\"deny\" : [\"Read(x)\"]}} "] {
            let v = s(&utf16(std::str::from_utf8(t).unwrap(), &[])).unwrap();
            assert_eq!(deny(&v).as_deref(), Some("[\"Read(x)\"]"));
        }
        let mut odd = utf16(std::str::from_utf8(rule).unwrap(), &[]);
        odd.push(b'x');
        assert!(deny(&s(&odd).unwrap()).is_some());
        let lone = utf16("{\"permissions\":{\"deny\":[\"Read(x)\"]},\"y\":\"", &[0xD800, b'"' as u16, b'}' as u16]);
        assert_eq!(s(&lone).unwrap().get("y").and_then(Json::str), Some("\u{fffd}"));
        assert_eq!(s(&utf16(" \u{feff}\r\n", &[])).unwrap(), Json::Obj(Vec::new()));
        assert_eq!(s(&utf16("{\"a\":\"\u{e9}\u{1f600}\"}", &[])).unwrap().get("a").and_then(Json::str), Some("\u{e9}\u{1f600}"));
        // (what Claude Code does not read: UTF-16BE, UTF-16 with no mark, a second mark, UTF-16
        // that is not JSON)
        let be: Vec<u8> = [0xFE, 0xFF].into_iter().chain(std::str::from_utf8(rule).unwrap().encode_utf16().flat_map(u16::to_be_bytes)).collect();
        let no_mark: Vec<u8> = std::str::from_utf8(rule).unwrap().encode_utf16().flat_map(u16::to_le_bytes).collect();
        for bad in [be, no_mark, utf16("\u{feff}{}", &[]), utf16("{\"a\":1,}", &[])] {
            assert!(s(&bad).is_err(), "{bad:?}");
        }
        // what JSON.parse refuses too: comments, trailing commas, two byte-order marks, NaN
        for bad in [&b"{/* c */}"[..], b"{\"a\":1,}", b"[1,]", b"\xef\xbb\xbf\xef\xbb\xbf{}", b"NaN", b"\xc2\xa0{}"] {
            assert!(s(bad).is_err(), "{:?}", String::from_utf8_lossy(bad));
        }
        // (what the strict reader takes, this one takes the same way: never fewer rules)
        let plain = br#"{"permissions":{"deny":["Read(a)","Bash(rm:*)"],"ask":["Read(a\/b)"]},"n":[1,2.5e3,{"k":null}],"t":"\t\"x\""}"#;
        assert_eq!(s(plain).unwrap(), parse(plain).unwrap());
    }

    #[test]
    fn a_settings_file_past_claude_codes_size() {
        // (Claude Code 2.1.332 reads no settings file over 2 MiB; fewer 1.2.14 read one in UTF-8
        // of 1,000 levels at most, and still does, so that nothing it refused is read now)
        let deny = |text: &str| parse_settings_file(text.as_bytes()).ok().and_then(|v| v.get("permissions")?.get("deny").cloned());
        let rule = r#""permissions":{"deny":["Read(x)"]}"#;
        let pad = |n: usize, depth: usize| format!("{{\"x\":{}\"{}\"{},{rule}}}", "[".repeat(depth), " ".repeat(n), "]".repeat(depth));
        let at = |depth: usize| SETTINGS_MAX_BYTES - pad(0, depth).len();
        for depth in [1, 1001] {
            assert_eq!(pad(at(depth), depth).len(), SETTINGS_MAX_BYTES);
            assert!(deny(&pad(at(depth), depth)).is_some(), "{depth}: 2 MiB exactly");
        }
        assert!(deny(&pad(at(1) + 1, 1)).is_some(), "UTF-8 of 1,000 levels at most, read before");
        assert!(deny(&pad(at(1001) + 1, 1001)).is_none(), "over 2 MiB and deeper than 1,000 levels");
        let utf16 = |t: &str| [0xFF, 0xFE].into_iter().chain(t.encode_utf16().flat_map(u16::to_le_bytes)).collect::<Vec<u8>>();
        let small = utf16(&pad(SETTINGS_MAX_BYTES / 2 - 100, 1));
        assert!(small.len() <= SETTINGS_MAX_BYTES && parse_settings_file(&small).is_ok());
        let big = utf16(&pad(SETTINGS_MAX_BYTES / 2, 1));
        assert!(big.len() > SETTINGS_MAX_BYTES && parse_settings_file(&big).is_err() && parse_settings(&big).is_ok(), "UTF-16LE over 2 MiB");
        assert!(read_by_1214(b"{}") && !read_by_1214(&utf16("{}")) && !read_by_1214(format!("{}{}", "[".repeat(1001), "]".repeat(1001)).as_bytes()));
    }

    #[test]
    fn set_and_remove() {
        let mut v = ok("{\"a\":1,\"b\":2}");
        v.set("a", Json::from(5i64));
        v.set("c", Json::from("x"));
        v.remove("b");
        assert_eq!(v.to_string(), "{\"a\":5,\"c\":\"x\"}");
    }
}
