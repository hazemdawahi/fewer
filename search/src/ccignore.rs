//! Claude Code 2.1.332's matcher for a Read rule's path pattern, ported so that a Read deny or ask
//! rule covers in fewer every file it covers in Claude Code (perms.rs: `fewer read`, `table`,
//! `look`, `changes`, `test`, read-ahead).
//! From its program text (byte offsets in the macOS arm64 binary):
//! - the rule: its content is the text between its first `(` and its last `)` not escaped by a
//!   `\`, which must end it; `\(`, `\)` and `\\` there are `(`, `)` and `\` (`kH`, `REa`
//!   @305061093); `Read()` and `Read(*)` are the bare tool, every file;
//! - its folder (`Fc` @311178266): `//x` from `/`, `~/x` from the home folder, `/x` from the folder
//!   of the settings it is in, `./x` and `x` from the working folders; on Windows also `//c/x`,
//!   `C:\x` and `C:/x` from that drive's root, and `~\x` and `\x` with every `\` made `/`;
//! - cleaning (`xt`, `wt`, `Lr` @311179046-311180099): runs of `/` made one; `X/**` matched as `X`
//!   (so `secrets/**` takes a `secrets` folder at any depth); a pattern that cannot be compiled
//!   matched as the literal path it spells (`#x` too), else as everything below its folder; one
//!   that starts with `!` only takes back what another rule of its file matched;
//! - the matcher (`Ti` @310913171, class `Fi` @310914243): gitignore's rules made a JavaScript
//!   regular expression, compiled ignoring letter case (`Fi` defaults to `ignorecase: true`; `Dt`
//!   @311181711 builds it with no options), tested on the path relative to the rule's folder (the
//!   folder itself compared as written) and on each folder of that path. `*` and `?` take no `/`,
//!   `**/`, `/**/` and a final `/**` any folders, a `/` before the end anchors the pattern, `[...]`
//!   is a class with ranges (`!` and `^` in it stand for themselves: no negation), and a `\` makes
//!   what follows what JavaScript makes it (`\.` a dot, `\d` a digit, `\1` to `\7` an octal escape
//!   and `\8`, `\9` the digit, as the expression has no group they could name back); trailing
//!   spaces are cut unless escaped;
//! - the path tested is NFC-normalized (`Ot` @306434662; nfc.rs), and so is the real path a
//!   rule's physical twin is made of (its realpath's `fn`).
//!
//! The port builds the same regular expression (`ti`, checked against the program's own on
//! random patterns) and runs it with a small engine of its own (no crate), matching what Claude
//! Code matches or more: letter case folded more widely than JavaScript does, a negated class
//! compared exactly, an expression it cannot read (a backreference, a lookbehind) taken as
//! everything below the rule's folder. Its callers test a path normalized as Claude Code
//! normalizes it (`parts` of nfc::path's). A path without a text every match holds (a pattern's
//! plain letters) is not tested, for time.

use std::path::{Component, Path, PathBuf};

const SLASH: u16 = b'/' as u16;
const STAR: u16 = b'*' as u16;
const BSL: u16 = b'\\' as u16;
const BANG: u16 = b'!' as u16;
const HASH: u16 = b'#' as u16;
const SP: u16 = b' ' as u16;

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// JavaScript's `\s` (and what String.prototype.trimEnd takes off).
fn js_space(u: u16) -> bool {
    matches!(u, 0x09..=0x0D | 0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

/// What JavaScript's `.` does not take.
fn line_end(u: u16) -> bool {
    matches!(u, 0x0A | 0x0D | 0x2028 | 0x2029)
}

/// JavaScript's `\w`.
fn word(u: u16) -> bool {
    u < 128 && ((u as u8).is_ascii_alphanumeric() || u == b'_' as u16)
}

fn starts(s: &[u16], p: &str) -> bool {
    let p = w(p);
    s.len() >= p.len() && s[..p.len()] == p[..]
}

fn ends(s: &[u16], p: &str) -> bool {
    let p = w(p);
    s.len() >= p.len() && s[s.len() - p.len()..] == p[..]
}

// ---------------------------------------------------------------- the rule and its pattern

/// The first (or, `last`, the last) `c` in `s` not escaped by an odd run of `\` (`A`, `b`).
fn unescaped(s: &[u8], c: u8, last: bool) -> Option<usize> {
    let free = |i: usize| s[..i].iter().rev().take_while(|&&b| b == b'\\').count() % 2 == 0;
    if last { (0..s.len()).rev().find(|&i| s[i] == c && free(i)) } else { (0..s.len()).find(|&i| s[i] == c && free(i)) }
}

/// A rule as Claude Code splits it (`kH`, `rr`): its tool's name, and its content (None: the bare
/// tool), `\(`, `\)` and `\\` unescaped. A rule it cannot read is a tool of that whole name.
pub fn split_rule(text: &str) -> (String, Option<String>) {
    let b = text.as_bytes();
    if !text.contains(['(', ')']) {
        return (text.to_string(), None);
    }
    let (t, n) = (unescaped(b, b'(', false), unescaped(b, b')', true));
    let (Some(t), Some(n)) = (t, n) else { return (text.to_string(), None) };
    let tool = &text[..t];
    if n <= t || n != b.len() - 1 || tool.contains(['(', ')']) {
        return (text.to_string(), None);
    }
    let raw = &text[t + 1..n];
    if raw.is_empty() || raw == "*" {
        return (tool.to_string(), None);
    }
    (tool.to_string(), Some(raw.replace("\\(", "(").replace("\\)", ")").replace("\\\\", "\\")))
}

/// Whether a bare tool rule's name names Read: `Read`, or a name with `*` that takes it (`*`,
/// `Re*`), as Claude Code matches a tool's name.
pub fn names_tool(name: &str, tool: &str) -> bool {
    if !name.contains('*') {
        return name == tool;
    }
    let parts: Vec<&str> = name.split('*').collect();
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if tool.len() < first.len() + last.len() || !tool.starts_with(first) || !tool.ends_with(last) {
        return false;
    }
    let mut at = first.len();
    let end = tool.len() - last.len();
    for p in &parts[1..parts.len() - 1] {
        match tool[at..end].find(p) {
            Some(k) => at += k + p.len(),
            None => return false,
        }
    }
    true
}

/// Where a rule's pattern starts (`Fc`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// `//x`: the root folder
    Root,
    /// (Windows) `//c/x`, `C:\x`, `C:/x`: the root of that drive (its letter, in capitals)
    Drive(u8),
    /// `~/x`: the home folder
    Home,
    /// `/x`: the folder of the settings the rule is in
    Settings,
    /// `./x`, `x`: the working folders
    Working,
}

/// A rule's content split as Claude Code splits it (`Fc` @311178266, this system's way): where its
/// pattern starts, and the pattern (`/`-led for the folders).
pub fn split_pattern(content: &str) -> (From, String) {
    split_pattern_for(content, cfg!(windows))
}

/// `split_pattern` as Claude Code splits a rule on Windows (`windows`) or on Mac and Linux. On
/// Windows a rule that starts with `~\` or with `\` (not `\!` or `\#`) has every `\` made `/`
/// first; `//c/x` is from drive C's root, and so are `C:\x` and `C:/x` (their `\` made `/`).
pub fn split_pattern_for(content: &str, windows: bool) -> (From, String) {
    let mut e = content.to_string();
    if windows && (e.starts_with("~\\") || (e.starts_with('\\') && !matches!(e.as_bytes().get(1), Some(b'!' | b'#')))) {
        e = e.replace('\\', "/");
    }
    let b = e.as_bytes();
    let lead = |s: &str| if s.starts_with('/') { s.to_string() } else { format!("/{s}") };
    if e.starts_with("//") {
        let g = &e[1..];
        let gb = g.as_bytes();
        if windows && gb.len() >= 3 && gb[1].is_ascii_alphabetic() && gb[2] == b'/' {
            return (From::Drive(gb[1].to_ascii_uppercase()), lead(&g[2..]));
        }
        (From::Root, g.to_string())
    } else if windows && b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'/' | b'\\') {
        (From::Drive(b[0].to_ascii_uppercase()), lead(&e[2..].replace('\\', "/")))
    } else if e.starts_with("~/") {
        (From::Home, e[1..].to_string())
    } else if e.starts_with('/') {
        (From::Settings, e)
    } else {
        let r = e.strip_prefix("./").map(str::to_string).unwrap_or(e);
        (From::Working, r)
    }
}

/// `xt`: runs of `/` made one; a leading byte-order mark taken off (before `!` or `#`, which it
/// then escapes).
fn xt(e: &[u16]) -> Vec<u16> {
    let mut n: Vec<u16> = Vec::with_capacity(e.len());
    for &u in e {
        if !(u == SLASH && n.last() == Some(&SLASH)) {
            n.push(u);
        }
    }
    // (/^\s*(?:\/\*\*)?$/: kept as it is)
    let lead = n.iter().take_while(|&&u| js_space(u)).count();
    let rest = &n[lead..];
    if rest.is_empty() || rest == w("/**").as_slice() {
        return n;
    }
    if n.first() == Some(&0xFEFF) {
        let mut out = Vec::new();
        match n.get(1) {
            Some(&c) if c == BANG || c == HASH => {
                out.push(BSL);
                out.extend_from_slice(&n[1..]);
            }
            _ => out.extend_from_slice(&n[1..]),
        }
        if out.first() == Some(&0xFEFF) {
            let mut o = w("[\u{feff}]");
            o.extend_from_slice(&out[1..]);
            return o;
        }
        return out;
    }
    n
}

/// `wt` for a deny or an ask rule (not a negation): `X/**` is `X`; one of only slashes `/**`.
fn wt(e: &[u16]) -> Vec<u16> {
    if !ends(e, "/**") {
        return e.to_vec();
    }
    let y = &e[..e.len() - 3];
    if y.iter().any(|&u| u != SLASH) { y.to_vec() } else { w("/**") }
}

/// `Jm`: blank, a comment, or a single trailing backslash: what gitignore passes over.
fn jm(e: &[u16]) -> bool {
    e.iter().all(|&u| js_space(u)) || e.first() == Some(&HASH) || (e.last() == Some(&BSL) && (e.len() == 1 || e[e.len() - 2] != BSL))
}

/// `nd`: whether gitignore takes the pattern at all (not a comment, not blank, not ending in an
/// odd backslash).
fn nd(e: &[u16]) -> bool {
    e.first() != Some(&HASH) && e.iter().any(|&u| !js_space(u)) && (ends(e, "\\\\") || e.last().is_some_and(|&u| u != BSL))
}

/// `qzo`: `\X` as X for X one of `\ [ ] ! # ( ) | + ^ $ * ?` and the spaces.
fn qzo(e: &[u16]) -> Vec<u16> {
    let special = |u: u16| js_space(u) || w("\\[]!#()|+^$*?").contains(&u);
    let mut out = Vec::new();
    let mut i = 0;
    while i < e.len() {
        if e[i] == BSL && i + 1 < e.len() {
            if special(e[i + 1]) {
                out.push(e[i + 1]);
            } else {
                out.extend_from_slice(&e[i..i + 2]);
            }
            i += 2;
        } else {
            out.push(e[i]);
            i += 1;
        }
    }
    out
}

/// `rSt`: a path as a pattern that spells it (`globs`: `*` escaped too).
fn rst(e: &[u16], globs: bool) -> Vec<u16> {
    let mut n = Vec::new();
    for &u in e {
        if u == BSL || w("[]()|+^$").contains(&u) || (globs && u == STAR) {
            n.push(BSL);
        }
        n.push(u);
    }
    if n.first().is_some_and(|&u| u == BANG || u == HASH) {
        n.insert(0, BSL);
    }
    let lead = n.len() - n.iter().rev().take_while(|&&u| js_space(u)).count();
    let mut out = n[..lead].to_vec();
    for &u in &n[lead..] {
        out.push(BSL);
        out.push(u);
    }
    out
}

/// `Ai`: the literal path a pattern spells, as a pattern (a leading `!` and a final `/**` kept).
fn ai(e: &[u16]) -> Vec<u16> {
    let bang = usize::from(e.first() == Some(&BANG));
    let tail = if ends(&e[bang..], "/**") { 3 } else { 0 };
    let mut out = e[..bang].to_vec();
    out.extend(rst(&qzo(&e[bang..e.len() - tail]), false));
    out.extend_from_slice(&e[e.len() - tail..]);
    out
}

/// `Ti`: gitignore's pattern as Claude Code's regular expression (its source, UTF-16).
fn ti(e: &[u16]) -> Vec<u16> {
    let n = if e.first() == Some(&0xFEFF) { &e[1..] } else { e };
    let end = n.len() - n.iter().rev().take_while(|&&u| js_space(u)).count();
    let r0 = &n[..end];
    if r0.is_empty() {
        return Vec::new();
    }
    let mut g = usize::from(r0.first() == Some(&SLASH));
    let h = starts(&r0[g..], "**/");
    if h {
        g += 3;
    }
    let slash_inside = n.len() > 1 && n[..n.len() - 1].contains(&SLASH);
    let mut y = w(if h {
        "^(?:.*\\/)?"
    } else if g > 0 || slash_inside {
        "^"
    } else {
        "(?:^|\\/)"
    });
    let mut r = r0[g..].to_vec();
    if end != n.len() && r0.last() == Some(&BSL) {
        r.push(SP);
    }
    let len = r.len();
    let (mut k, mut a, mut x): (Vec<u16>, Vec<u16>, Vec<u16>) = (Vec::new(), Vec::new(), Vec::new());
    let mut pos = 0;
    loop {
        // (\*+(?=.)) | (\\*)(\/\*\*(?![^/]) | \w+ | [^]?)
        let mut stars = 0;
        if pos < len && r[pos] == STAR {
            let run = r[pos..].iter().take_while(|&&u| u == STAR).count();
            if pos + run < len && !line_end(r[pos + run]) {
                stars = run;
            } else if run >= 2 {
                stars = run - 1;
            }
        }
        let (d_end, i_end, j): (usize, usize, Vec<u16>) = if stars > 0 {
            (pos + stars, pos, Vec::new())
        } else {
            let q = pos + r[pos..].iter().take_while(|&&u| u == BSL).count();
            let j_end = if starts(&r[q..], "/**") && (q + 3 == len || r[q + 3] == SLASH) {
                q + 3
            } else if q < len && word(r[q]) {
                q + r[q..].iter().take_while(|&&u| word(u)).count()
            } else if q < len {
                q + 1
            } else {
                q
            };
            (j_end, q, r[q..j_end].to_vec())
        };
        let i = r[pos..i_end].to_vec();
        let d_len = d_end - pos;
        let at_end = d_end == len;
        let yy = i[i.len() % 2..].to_vec();
        let js = |s: &str| j == w(s);
        if !k.is_empty() && (js("]") || d_end == i_end) {
            let mut out = k.clone();
            if !a.is_empty() {
                out.push(b'[' as u16);
                out.extend(&y);
                out.extend(&yy);
                out.extend(&j);
            } else if !j.is_empty() && yy == i {
                out.push(b'[' as u16);
                out.extend(no_reversed_ranges(&y));
                out.extend(&i);
                out.push(b']' as u16);
            } else {
                out.extend(w("[]"));
            }
            y = out;
            k.clear();
        } else if k.is_empty() && js("[") {
            k = y.clone();
            k.extend(&i);
            a = i.clone();
            y.clear();
        } else if stars > 0 || js("?") || j.first() == Some(&SLASH) {
            let mut out = Vec::new();
            if !k.is_empty() {
                out.extend(&k);
                out.push(b'[' as u16);
            }
            out.extend(&y);
            if js("/**") && !at_end {
                out.extend(if i.len() > 1 { &i[1..] } else { &i[..] });
                out.extend(w("(?:\\/[^\\/]+)*"));
            } else {
                out.extend(&i);
                out.extend(w(if stars > 0 {
                    "[^\\/]*"
                } else if js("?") {
                    "[^\\/]"
                } else if js("/") {
                    "\\/"
                } else {
                    "\\/.+"
                }));
            }
            y = out;
            k.clear();
        } else if js("*") && at_end {
            y.extend(if i.len() > 1 { &i[1..] } else { &[][..] });
            y.extend(w("[^/]"));
            y.extend(w(if x == w("/") && i.len() < 2 { "+" } else { "*" }));
        } else if !i.is_empty() && j.iter().any(|&u| js_space(u)) {
            if at_end && yy == i {
                y.extend(&i);
            } else {
                y.extend(&yy);
                y.push(SP);
            }
        } else {
            if !i.is_empty() {
                y.extend(&i);
            } else if j.len() == 1 && w(".$()+^{|*").contains(&j[0]) {
                y.push(BSL);
            }
            y.extend(&j);
        }
        x = j;
        if d_len == 0 {
            break;
        }
        pos = d_end;
    }
    y.extend(w(if r.last() == Some(&SLASH) { "$" } else { "(?=$|\\/$)" }));
    y
}

/// The regular expression Claude Code makes of a gitignore pattern (its `Ti`; the dev command
/// read-rule-cases, for the comparison with Claude Code's own).
pub fn expression(pattern: &str) -> String {
    String::from_utf16_lossy(&ti(&w(pattern)))
}

/// A class's content with its ranges of `0`-`z` that run backwards taken out
/// (`y.replace(/[0-z]-[0-z]/g, ...)`).
fn no_reversed_ranges(y: &[u16]) -> Vec<u16> {
    let oz = |u: u16| (0x30..=0x7A).contains(&u);
    let mut out = Vec::new();
    let mut i = 0;
    while i < y.len() {
        if i + 2 < y.len() && oz(y[i]) && y[i + 1] == b'-' as u16 && oz(y[i + 2]) {
            if y[i] <= y[i + 2] {
                out.extend_from_slice(&y[i..i + 3]);
            }
            i += 3;
        } else {
            out.push(y[i]);
            i += 1;
        }
    }
    out
}

// ---------------------------------------------------------------- the regular expression

#[derive(Debug, PartialEq)]
enum Bad {
    /// JavaScript refuses it (a SyntaxError)
    Invalid,
    /// this engine does not read it (as JavaScript reads it, or at all)
    Unsupported,
}

#[derive(Clone, Debug)]
enum Item {
    U(u16),
    R(u16, u16),
    /// \d \D \w \W \s \S
    Esc(u8),
}

#[derive(Clone, Debug)]
enum Pred {
    Ch(u16),
    Dot,
    Class(bool, Vec<Item>),
}

#[derive(Debug)]
enum Node {
    Unit(Pred),
    Start,
    End,
    WordB(bool),
    Look(Box<Node>),
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    Rep(Box<Node>, u32, Option<u32>),
}

/// A JavaScript regular expression (no flags but `i`, not unicode: Annex B's grammar), read.
struct Parser<'a> {
    s: &'a [u16],
    i: usize,
    /// its capturing groups: `\N` names one back when N is at most this many
    groups: usize,
}

/// How many capturing groups an expression's source opens: each `(` outside a class not escaped,
/// but `(?:`, `(?=`, `(?!`, `(?<=` and `(?<!`.
fn groups(s: &[u16]) -> usize {
    let (mut n, mut i, mut class) = (0, 0, false);
    let at = |k: usize, c: char| s.get(k) == Some(&(c as u16));
    while i < s.len() {
        if s[i] == BSL {
            i += 2;
            continue;
        }
        if class {
            class = !at(i, ']');
        } else if at(i, '[') {
            class = true;
        } else if at(i, '(') && (!at(i + 1, '?') || (at(i + 2, '<') && !at(i + 3, '=') && !at(i + 3, '!'))) {
            n += 1;
        }
        i += 1;
    }
    n
}

impl Parser<'_> {
    fn peek(&self) -> Option<u16> {
        self.s.get(self.i).copied()
    }

    fn at(&self, k: usize) -> Option<u16> {
        self.s.get(self.i + k).copied()
    }

    fn is(&self, k: usize, c: char) -> bool {
        self.at(k) == Some(c as u16)
    }

    fn disj(&mut self) -> Result<Node, Bad> {
        let mut alts = vec![self.alt()?];
        while self.is(0, '|') {
            self.i += 1;
            alts.push(self.alt()?);
        }
        Ok(if alts.len() == 1 { alts.pop().unwrap_or(Node::Cat(Vec::new())) } else { Node::Alt(alts) })
    }

    fn alt(&mut self) -> Result<Node, Bad> {
        let mut items = Vec::new();
        while let Some(c) = self.peek() {
            if c == b'|' as u16 || c == b')' as u16 {
                break;
            }
            items.push(self.term()?);
        }
        Ok(Node::Cat(items))
    }

    /// `{n}`, `{n,}` or `{n,m}` at `k`: (n, m, the index after it).
    fn braces(&self, k: usize) -> Option<(u32, Option<u32>, usize)> {
        let s = self.s;
        if s.get(k) != Some(&(b'{' as u16)) {
            return None;
        }
        let digits = |from: usize| s[from..].iter().take_while(|&&u| (0x30..=0x39).contains(&u)).count();
        let num = |from: usize, n: usize| s[from..from + n].iter().fold(0u32, |v, &u| v.saturating_mul(10).saturating_add(u32::from(u - 0x30)));
        let a = digits(k + 1);
        if a == 0 {
            return None;
        }
        let min = num(k + 1, a);
        let mut j = k + 1 + a;
        let mut max = Some(min);
        if s.get(j) == Some(&(b',' as u16)) {
            let b = digits(j + 1);
            max = if b == 0 { None } else { Some(num(j + 1, b)) };
            j += 1 + b;
        }
        (s.get(j) == Some(&(b'}' as u16))).then_some((min, max, j + 1))
    }

    fn term(&mut self) -> Result<Node, Bad> {
        let c = self.peek().unwrap_or(0);
        let atom = match char::from_u32(u32::from(c)).unwrap_or('\0') {
            '^' => {
                self.i += 1;
                return Ok(Node::Start);
            }
            '$' => {
                self.i += 1;
                return Ok(Node::End);
            }
            '\\' if self.is(1, 'b') || self.is(1, 'B') => {
                let neg = self.is(1, 'B');
                self.i += 2;
                return Ok(Node::WordB(neg));
            }
            '(' => {
                let look = self.is(1, '?') && self.is(2, '=');
                if self.is(1, '?') && !look && !self.is(2, ':') {
                    // (?! (?<= (?<! (?<name>: not read here; (?x: refused by JavaScript
                    return Err(if self.is(2, '!') || self.is(2, '<') { Bad::Unsupported } else { Bad::Invalid });
                }
                self.i += if self.is(1, '?') { 3 } else { 1 };
                let inner = self.disj()?;
                if !self.is(0, ')') {
                    return Err(Bad::Invalid);
                }
                self.i += 1;
                if look { Node::Look(Box::new(inner)) } else { inner }
            }
            '*' | '+' | '?' => return Err(Bad::Invalid),
            '{' if self.braces(self.i).is_some() => return Err(Bad::Invalid),
            '.' => {
                self.i += 1;
                Node::Unit(Pred::Dot)
            }
            '[' => self.class()?,
            '\\' => self.escape()?,
            _ => {
                self.i += 1;
                Node::Unit(Pred::Ch(c))
            }
        };
        self.quant(atom)
    }

    fn quant(&mut self, atom: Node) -> Result<Node, Bad> {
        let (min, max) = match self.peek().and_then(|u| char::from_u32(u32::from(u))) {
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some('{') => match self.braces(self.i) {
                Some((mn, mx, end)) => {
                    if mx.is_some_and(|m| m < mn) {
                        return Err(Bad::Invalid);
                    }
                    self.i = end - 1;
                    (mn, mx)
                }
                None => return Ok(atom),
            },
            _ => return Ok(atom),
        };
        self.i += 1;
        if self.is(0, '?') {
            self.i += 1;
        }
        if min > 64 || max.is_some_and(|m| m > 64) {
            return Err(Bad::Unsupported);
        }
        Ok(Node::Rep(Box::new(atom), min, max))
    }

    /// `\xHH` (n = 2) or `\uHHHH` (n = 4) at the letter: its value.
    fn hex(&self, n: usize) -> Option<u16> {
        let digits: Vec<u16> = (1..=n).map(|k| self.at(k)).collect::<Option<_>>()?;
        digits.iter().try_fold(0u16, |v, &d| char::from_u32(u32::from(d))?.to_digit(16).map(|x| v * 16 + x as u16))
    }

    /// A character escape after `\` (at the letter), in a class or not: the unit, or a class
    /// escape's letter, or None for `\c` not followed by a control letter (then the `\` is itself).
    fn char_escape(&mut self, in_class: bool) -> Result<Option<Item>, Bad> {
        let Some(e) = self.peek() else { return Err(Bad::Invalid) };
        let ch = char::from_u32(u32::from(e)).unwrap_or('\0');
        let (unit, used) = match ch {
            'd' | 'D' | 'w' | 'W' | 's' | 'S' => {
                self.i += 1;
                return Ok(Some(Item::Esc(e as u8)));
            }
            'f' => (0x0C, 1),
            'n' => (0x0A, 1),
            'r' => (0x0D, 1),
            't' => (0x09, 1),
            'v' => (0x0B, 1),
            'b' if in_class => (0x08, 1),
            'c' => match self.at(1).and_then(|u| char::from_u32(u32::from(u))) {
                Some(l) if l.is_ascii_alphabetic() || (in_class && (l.is_ascii_digit() || l == '_')) => ((l as u16) % 32, 2),
                _ => return Ok(None),
            },
            '0'..='9' => {
                // (outside a class, a group named back when the number, not led by 0, is at most
                // the expression's groups; else, as Annex B reads it, an octal escape of up to
                // three digits (none above \377), or `8` or `9` itself)
                let digits = |max: usize, top: u16| self.s[self.i..].iter().take(max).take_while(|&&u| (0x30..=top).contains(&u)).count();
                let n = self.s[self.i..self.i + digits(usize::MAX, 0x39)].iter().fold(0usize, |v, &u| v.saturating_mul(10).saturating_add(usize::from(u - 0x30)));
                if !in_class && e != b'0' as u16 && n <= self.groups {
                    return Err(Bad::Unsupported);
                }
                if e >= b'8' as u16 {
                    (e, 1)
                } else {
                    let k = digits(if e <= b'3' as u16 { 3 } else { 2 }, 0x37);
                    (self.s[self.i..self.i + k].iter().fold(0u16, |v, &u| v * 8 + (u - 0x30)), k)
                }
            }
            'x' => self.hex(2).map_or((e, 1), |v| (v, 3)),
            'u' => self.hex(4).map_or((e, 1), |v| (v, 5)),
            _ => (e, 1),
        };
        self.i += used;
        Ok(Some(Item::U(unit)))
    }

    fn escape(&mut self) -> Result<Node, Bad> {
        self.i += 1;
        Ok(match self.char_escape(false)? {
            Some(Item::U(u)) => Node::Unit(Pred::Ch(u)),
            Some(it) => Node::Unit(Pred::Class(false, vec![it])),
            None => Node::Unit(Pred::Ch(BSL)),
        })
    }

    fn class_atom(&mut self) -> Result<Item, Bad> {
        let c = self.peek().ok_or(Bad::Invalid)?;
        self.i += 1;
        if c != BSL {
            return Ok(Item::U(c));
        }
        Ok(self.char_escape(true)?.unwrap_or(Item::U(BSL)))
    }

    fn class(&mut self) -> Result<Node, Bad> {
        self.i += 1;
        let neg = self.is(0, '^');
        if neg {
            self.i += 1;
        }
        let mut items = Vec::new();
        loop {
            match self.peek() {
                None => return Err(Bad::Invalid),
                Some(c) if c == b']' as u16 => {
                    self.i += 1;
                    break;
                }
                _ => {}
            }
            let a = self.class_atom()?;
            if self.is(0, '-') && self.at(1).is_some_and(|u| u != b']' as u16) {
                self.i += 1;
                let b = self.class_atom()?;
                match (a, b) {
                    (Item::U(lo), Item::U(hi)) => {
                        if lo > hi {
                            return Err(Bad::Invalid);
                        }
                        items.push(Item::R(lo, hi));
                    }
                    (a, b) => items.extend([a, Item::U(b'-' as u16), b]),
                }
            } else {
                items.push(a);
            }
        }
        Ok(Node::Unit(Pred::Class(neg, items)))
    }
}

fn parse(src: &[u16]) -> Result<Node, Bad> {
    let mut p = Parser { s: src, i: 0, groups: groups(src) };
    let n = p.disj()?;
    if p.i < src.len() {
        // (a `)` with no `(`)
        return Err(Bad::Invalid);
    }
    Ok(n)
}

// ---------------------------------------------------------------- letter case

/// A unit's upper case when that is one unit, as JavaScript's Canonicalize makes it (not unicode):
/// a letter outside ASCII never one inside, so that `ſ` and `ı` are not `S` and `I`, as in Claude
/// Code (the fifth check's differential run).
fn fold(u: u16) -> u16 {
    if u < 128 {
        return u16::from((u as u8).to_ascii_uppercase());
    }
    let Some(c) = char::from_u32(u32::from(u)) else { return u };
    let mut up = c.to_uppercase();
    match (up.next(), up.next()) {
        (Some(x), None) if (128..=0xFFFF).contains(&(x as u32)) => x as u16,
        _ => u,
    }
}

fn same(a: u16, b: u16) -> bool {
    a == b || fold(a) == fold(b)
}

/// A text's units, their letter case folded as the matcher folds them (the dev command
/// read-rule-cases, compared with JavaScript's Canonicalize).
pub fn folded(text: &str) -> Vec<u16> {
    text.encode_utf16().map(fold).collect()
}

impl Item {
    /// In a class not negated: the unit or one of its other cases (more than JavaScript takes).
    fn loose(&self, u: u16) -> bool {
        match *self {
            Item::U(c) => same(c, u),
            Item::R(lo, hi) => (lo..=hi).contains(&u) || hi - lo > 1024 || (lo..=hi).any(|x| fold(x) == fold(u)),
            Item::Esc(b'w') => word(u) || word(fold(u)),
            Item::Esc(_) => self.exact(u),
        }
    }

    /// In a negated class: the unit itself (so the class takes more than JavaScript's).
    fn exact(&self, u: u16) -> bool {
        match *self {
            Item::U(c) => c == u,
            Item::R(lo, hi) => (lo..=hi).contains(&u),
            Item::Esc(e) => match e {
                b'd' => (0x30..=0x39).contains(&u),
                b'D' => !(0x30..=0x39).contains(&u),
                b'w' => word(u),
                b'W' => !word(u),
                b's' => js_space(u),
                _ => !js_space(u),
            },
        }
    }
}

impl Pred {
    /// Whether it takes `u`, letter case ignored (as the deny rules' expressions are compiled).
    fn matches(&self, u: u16) -> bool {
        match self {
            Pred::Ch(c) => same(*c, u),
            Pred::Dot => !line_end(u),
            Pred::Class(false, items) => items.iter().any(|it| it.loose(u)),
            Pred::Class(true, items) => !items.iter().any(|it| it.exact(u)),
        }
    }
}

// ---------------------------------------------------------------- the engine

#[derive(Clone, Debug)]
enum Tr {
    Eps,
    Unit(Pred),
    Start,
    End,
    WordB(bool),
    Look(usize),
}

/// The expression as a graph of states (Thompson's construction).
#[derive(Debug, Default)]
struct Nfa {
    tr: Vec<Vec<(Tr, usize)>>,
    start: usize,
    accept: usize,
    looks: Vec<Nfa>,
}

impl Nfa {
    fn of(n: &Node) -> Nfa {
        let mut g = Nfa::default();
        let (s, e) = g.frag(n);
        g.start = s;
        g.accept = e;
        g
    }

    fn state(&mut self) -> usize {
        self.tr.push(Vec::new());
        self.tr.len() - 1
    }

    fn edge(&mut self, from: usize, t: Tr, to: usize) {
        self.tr[from].push((t, to));
    }

    fn frag(&mut self, n: &Node) -> (usize, usize) {
        let s = self.state();
        let single = |g: &mut Nfa, t: Tr| {
            let e = g.state();
            g.edge(s, t, e);
            (s, e)
        };
        match n {
            Node::Unit(p) => single(self, Tr::Unit(p.clone())),
            Node::Start => single(self, Tr::Start),
            Node::End => single(self, Tr::End),
            Node::WordB(neg) => single(self, Tr::WordB(*neg)),
            Node::Look(inner) => {
                let sub = Nfa::of(inner);
                self.looks.push(sub);
                let k = self.looks.len() - 1;
                single(self, Tr::Look(k))
            }
            Node::Cat(items) => {
                let mut at = s;
                for it in items {
                    let (a, b) = self.frag(it);
                    self.edge(at, Tr::Eps, a);
                    at = b;
                }
                (s, at)
            }
            Node::Alt(alts) => {
                let e = self.state();
                for it in alts {
                    let (a, b) = self.frag(it);
                    self.edge(s, Tr::Eps, a);
                    self.edge(b, Tr::Eps, e);
                }
                (s, e)
            }
            Node::Rep(inner, min, max) => {
                let mut at = s;
                for _ in 0..*min {
                    let (a, b) = self.frag(inner);
                    self.edge(at, Tr::Eps, a);
                    at = b;
                }
                let e = self.state();
                self.edge(at, Tr::Eps, e);
                match max {
                    None => {
                        let (a, b) = self.frag(inner);
                        self.edge(at, Tr::Eps, a);
                        self.edge(b, Tr::Eps, at);
                    }
                    Some(m) => {
                        for _ in *min..*m {
                            let (a, b) = self.frag(inner);
                            self.edge(at, Tr::Eps, a);
                            self.edge(b, Tr::Eps, e);
                            at = b;
                        }
                    }
                }
                (s, e)
            }
        }
    }

    /// Whether it matches somewhere in `subj` (JavaScript's `test`); `from`: only from that place.
    fn test(&self, subj: &[u16], from: Option<usize>) -> bool {
        let n = subj.len();
        let places = n + 1;
        let mut seen = vec![false; self.tr.len() * places];
        let mut todo: Vec<(usize, usize)> = match from {
            Some(p) => vec![(self.start, p)],
            None => (0..=n).map(|p| (self.start, p)).collect(),
        };
        let mut looks: std::collections::HashMap<(usize, usize), bool> = std::collections::HashMap::new();
        while let Some((q, p)) = todo.pop() {
            if std::mem::replace(&mut seen[q * places + p], true) {
                continue;
            }
            if q == self.accept {
                return true;
            }
            for (t, to) in &self.tr[q] {
                let ok = match t {
                    Tr::Eps => true,
                    Tr::Start => p == 0,
                    Tr::End => p == n,
                    Tr::WordB(neg) => boundary(subj, p, *neg),
                    Tr::Look(k) => *looks.entry((*k, p)).or_insert_with(|| self.looks[*k].test(subj, Some(p))),
                    Tr::Unit(pred) => {
                        if p < n && pred.matches(subj[p]) {
                            todo.push((*to, p + 1));
                        }
                        false
                    }
                };
                if ok {
                    todo.push((*to, p));
                }
            }
        }
        false
    }
}

/// `\b` (or `\B`, `neg`) at a place.
fn boundary(subj: &[u16], p: usize, neg: bool) -> bool {
    let is_word = |u: Option<&u16>| u.is_some_and(|&u| word(u));
    (is_word(p.checked_sub(1).and_then(|i| subj.get(i))) != is_word(subj.get(p))) != neg
}

// ---------------------------------------------------------------- a rule's pattern

#[derive(Debug)]
enum Matcher {
    Nothing,
    Everything,
    Re(Nfa),
}

enum Compiled {
    Ok(Nfa),
    /// gitignore passes it over: it matches nothing
    Skipped,
    Bad(Bad),
}

/// A pattern as Claude Code's matcher compiles it (`Xm` and `Li`).
fn compile(pe: &[u16]) -> Compiled {
    if !nd(pe) {
        return Compiled::Skipped;
    }
    // (a leading `!` is a negation, taken out before; `\!` and `\#` lose their `\`)
    let body = if pe.first() == Some(&BSL) && pe.get(1).is_some_and(|&u| u == BANG || u == HASH) { &pe[1..] } else { pe };
    match parse(&ti(body)) {
        Ok(n) => Compiled::Ok(Nfa::of(&n)),
        Err(b) => Compiled::Bad(b),
    }
}

/// A deny or an ask rule's pattern, compiled as Claude Code compiles it: where it starts is the
/// caller's (`From`), the pattern itself is given as `split_pattern` gives it.
#[derive(Debug)]
pub struct Pattern {
    m: Matcher,
    /// the pattern as Claude Code files it (`Lr`'s): `/**` and `**` also name the folder itself
    key: Vec<u16>,
    /// the pattern the physical twin is made of (`fe`)
    fe: Vec<u16>,
    /// texts every path the expression matches holds (in capitals), when that can be told from the
    /// pattern: a path without one of them is not tested (time, with thousands of rules)
    need: Vec<Vec<u16>>,
}

/// A path cut into its names once (`parts`), for testing it against many patterns.
#[derive(Debug)]
pub struct Parts {
    rooted: bool,
    names: Vec<String>,
    /// its names joined by `/`, in capitals (may_cover)
    folded: Vec<u16>,
}

/// `p` cut into its names, as it is spelled (Claude Code tests a path normalized: its callers cut
/// nfc::path's).
pub fn parts(p: &Path) -> Parts {
    let names: Vec<String> = p.components().filter(|c| !matches!(c, Component::RootDir)).map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    let folded = names.join("/").encode_utf16().map(fold).collect();
    Parts { rooted: p.has_root(), names, folded }
}

/// The texts every match of a gitignore pattern holds (`need`): its runs of letters, digits, `.`,
/// `-` and `_`, in capitals, but those a `\` stands before (`\d`, `\x41`: no longer plain text);
/// none (nothing told) for a pattern with a character whose meaning in Claude Code's expression is
/// not plain (`|`, parentheses, braces, a `[` not closed simply, a character outside ASCII).
fn needed(pattern: &[u16]) -> Vec<Vec<u16>> {
    let plain = |u: u16| u < 128 && ((u as u8).is_ascii_alphanumeric() || matches!(u as u8, b'.' | b'-' | b'_'));
    let mut out = Vec::new();
    let mut run: Vec<u16> = Vec::new();
    // (a run a `\` began: not kept)
    let mut tainted = false;
    let mut i = 0;
    while i < pattern.len() {
        let u = pattern[i];
        if u >= 128 || matches!(u as u8, b'|' | b'(' | b')' | b'{' | b'}' | b']') {
            return Vec::new();
        }
        if u == BSL {
            if !run.is_empty() && !tainted {
                out.push(std::mem::take(&mut run));
            }
            run.clear();
            tainted = true;
            i += 2;
            continue;
        }
        if tainted {
            if plain(u) {
                i += 1;
                continue;
            }
            tainted = false;
        }
        if u == b'[' as u16 {
            // (a class: one character; `[...]` with no `[` or `\` in it, else nothing is told)
            let close = pattern[i + 1..].iter().position(|&x| x == b']' as u16).map(|k| i + 1 + k);
            match close {
                Some(c) if c > i + 1 && !pattern[i + 1..c].iter().any(|&x| x == b'[' as u16 || x == BSL) => {
                    if !run.is_empty() {
                        out.push(std::mem::take(&mut run));
                    }
                    i = c + 1;
                    continue;
                }
                _ => return Vec::new(),
            }
        }
        if plain(u) {
            run.push(fold(u));
        } else if !run.is_empty() {
            out.push(std::mem::take(&mut run));
        }
        i += 1;
    }
    if !run.is_empty() {
        out.push(run);
    }
    out
}

/// Whether `hay` (in capitals) holds `needle`.
fn holds(hay: &[u16], needle: &[u16]) -> bool {
    needle.is_empty() || hay.windows(needle.len()).any(|x| x == needle)
}

impl Pattern {
    /// The pattern of a deny or an ask rule (None: it denies nothing, as a negation).
    pub fn deny(pattern: &str) -> Option<Pattern> {
        let x = xt(&w(pattern));
        if x.first() == Some(&BANG) {
            return None;
        }
        let r = wt(&x);
        let first = if jm(&r) { Compiled::Bad(Bad::Invalid) } else { compile(&r) };
        let ie = match first {
            // (compiled as it is: that expression, made once)
            Compiled::Ok(n) => return Some(Pattern { m: Matcher::Re(n), need: needed(&r), key: x.clone(), fe: x }),
            Compiled::Skipped => x.clone(),
            Compiled::Bad(Bad::Unsupported) => return Some(Pattern { m: Matcher::Everything, key: x.clone(), fe: x, need: Vec::new() }),
            // (the literal path it spells, else everything below its folder)
            Compiled::Bad(Bad::Invalid) => {
                let k = ai(&x);
                match compile(&wt(&k)) {
                    Compiled::Ok(_) | Compiled::Skipped => k,
                    Compiled::Bad(Bad::Invalid) => w("**"),
                    Compiled::Bad(Bad::Unsupported) => return Some(Pattern { m: Matcher::Everything, fe: ai(&x), key: k, need: Vec::new() }),
                }
            }
        };
        let fe = if ie == x { x } else { ai(&x) };
        Some(Pattern::of(ie, fe))
    }

    fn of(ie: Vec<u16>, fe: Vec<u16>) -> Pattern {
        let r = wt(&ie);
        let m = match compile(&r) {
            Compiled::Ok(n) => Matcher::Re(n),
            Compiled::Skipped => Matcher::Nothing,
            Compiled::Bad(_) => Matcher::Everything,
        };
        Pattern { m, need: needed(&r), key: ie, fe }
    }

    /// Whether it covers `path` from the folder `root` (both absolute and normal), the path
    /// normalized as Claude Code normalizes it: the path below the folder (its names compared
    /// ignoring letter case), or each folder of it on the way.
    pub fn covers(&self, root: &Path, path: &Path) -> bool {
        let p = parts(&crate::nfc::path(path).unwrap_or_else(|| path.to_path_buf()));
        self.may_cover(&p) && self.covers_parts(&parts(root), &p)
    }

    /// Whether it may cover the path `p` from some folder above it: false when the path lacks a
    /// text every match holds (the part below any folder is a piece of the whole path's text).
    pub fn may_cover(&self, p: &Parts) -> bool {
        self.need.iter().all(|n| holds(&p.folded, n))
    }

    /// `covers`, the folder and the path cut into their names already.
    pub fn covers_parts(&self, root: &Parts, path: &Parts) -> bool {
        let Some(rel) = below_parts(root, path) else { return false };
        if rel.is_empty() {
            // (the folder itself: a rule for everything below it, as Claude Code's p3t)
            return matches!(self.m, Matcher::Everything) || self.key == w("/**") || self.key == w("**");
        }
        match &self.m {
            Matcher::Nothing => false,
            Matcher::Everything => true,
            Matcher::Re(nfa) => {
                let full = rel.join("/");
                // (a text the pattern needs, missing: no match)
                if !self.need.is_empty() {
                    let hay: Vec<u16> = full.encode_utf16().map(fold).collect();
                    if !self.need.iter().all(|n| holds(&hay, n)) {
                        return false;
                    }
                }
                // (the path, and each folder on its way with its `/`)
                let units: Vec<u16> = full.encode_utf16().collect();
                let mut ends = vec![units.len()];
                let mut at = 0;
                for r in &rel[..rel.len() - 1] {
                    at += r.encode_utf16().count() + 1;
                    ends.push(at);
                }
                ends.iter().any(|&e| nfa.test(&units[..e], None))
            }
        }
    }

    /// Claude Code's "physical twin" of the pattern from `root` (`mg` @311180503): the folder and
    /// the names after it up to the first with a wildcard, where they really are (`real_far`),
    /// normalized as Claude Code's realpath normalizes them (`fn`), when that is another path (a
    /// link on the way, or names written in another form, `é` as `e` and its accent), with the rest
    /// of the pattern, from `/`. None when it is the same path, or the pattern starts with a
    /// wildcard.
    pub fn twin(&self, root: &Path, real_far: &dyn Fn(&Path) -> PathBuf) -> Option<Pattern> {
        if self.fe.first() != Some(&SLASH) {
            return None;
        }
        let segs: Vec<&[u16]> = self.fe[1..].split(|&u| u == SLASH).collect();
        let lit = segs.iter().take_while(|s| !s.is_empty() && !glob_char(s)).count();
        if lit == 0 {
            return None;
        }
        let mut h = root.to_path_buf();
        for s in &segs[..lit] {
            h.push(String::from_utf16_lossy(&qzo(s)));
        }
        let h = normal(&h);
        let y = real_far(&h);
        let y = crate::nfc::path(&y).unwrap_or(y);
        if y == h || y.parent().is_none() {
            return None;
        }
        let mut a = rst(&w(&y.to_string_lossy()), true);
        for s in &segs[lit..] {
            a.push(SLASH);
            a.extend_from_slice(s);
        }
        let a = xt(&a);
        let x = wt(&a);
        let c = if jm(&x) { Compiled::Bad(Bad::Invalid) } else { compile(&x) };
        if matches!(c, Compiled::Bad(Bad::Invalid)) || (x != a && [&x[..], &w("/**")].concat() != a) {
            return None;
        }
        if matches!(c, Compiled::Bad(Bad::Unsupported)) {
            // (a rest this engine does not read: everything below where the folder really is)
            let mut all = rst(&w(&y.to_string_lossy()), true);
            all.extend(w("/**"));
            return Some(Pattern::of(all.clone(), all));
        }
        Some(Pattern::of(a.clone(), a))
    }
}

/// Whether a part of a pattern holds a wildcard not escaped (`dg`).
fn glob_char(s: &[u16]) -> bool {
    let mut odd = false;
    for &u in s {
        if u == BSL {
            odd = !odd;
            continue;
        }
        if !odd && (u == STAR || u == b'?' as u16 || u == b'[' as u16) {
            return true;
        }
        odd = false;
    }
    false
}

/// A path with its `.` and `..` worked out (path.join's way).
fn normal(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The names of `path` below `root`, compared ignoring letter case: None when it is not below it.
fn below_parts<'a>(root: &Parts, path: &'a Parts) -> Option<&'a [String]> {
    let (r, p) = (&root.names, &path.names);
    if p.len() < r.len() || root.rooted != path.rooted {
        return None;
    }
    let same_name = |a: &str, b: &str| a == b || (a.encode_utf16().count() == b.encode_utf16().count() && a.encode_utf16().zip(b.encode_utf16()).all(|(x, y)| same(x, y)));
    r.iter().zip(p).all(|(a, b)| same_name(a, b)).then(|| &p[r.len()..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn src(p: &str) -> String {
        String::from_utf16_lossy(&ti(&w(p)))
    }

    /// Whether the deny pattern covers `rel` (a path below a folder /f).
    fn hit(pattern: &str, rel: &str) -> bool {
        Pattern::deny(pattern).is_some_and(|p| p.covers(Path::new("/f"), &Path::new("/f").join(rel)))
    }

    #[test]
    fn the_expression_is_claude_codes() {
        // (each as Claude Code 2.1.332's own Ti made it, run under node)
        for (p, want) in [
            ("secret.md", "(?:^|\\/)secret\\.md(?=$|\\/$)"),
            ("**/[s]ecret.md", "^(?:.*\\/)?[s]ecret\\.md(?=$|\\/$)"),
            ("/.claude/rules/s[e]cret.md", "^\\.claude\\/rules\\/s[e]cret\\.md(?=$|\\/$)"),
            ("[^a]b", "(?:^|\\/)[\\^a]b(?=$|\\/$)"),
            ("[z-a]x", "(?:^|\\/)[]x(?=$|\\/$)"),
            ("a\\\\|b", "(?:^|\\/)a\\\\|b(?=$|\\/$)"),
            ("[a*b]", "(?:^|\\/)[a[^\\/]*b](?=$|\\/$)"),
            ("x\\ ", "(?:^|\\/)x (?=$|\\/$)"),
            ("[ab", "(?:^|\\/)[](?=$|\\/$)"),
            ("a/**/b", "^a(?:\\/[^\\/]+)*\\/b(?=$|\\/$)"),
            ("**", "(?:^|\\/)[^\\/]*[^/]*(?=$|\\/$)"),
            ("sec?et.md", "(?:^|\\/)sec[^\\/]et\\.md(?=$|\\/$)"),
            ("a/*", "^a\\/[^/]+(?=$|\\/$)"),
            ("sub/", "(?:^|\\/)sub\\/$"),
        ] {
            assert_eq!(src(p), want, "{p}");
        }
    }

    #[test]
    fn deny_patterns_as_claude_code_matches_them() {
        // letter case: the pattern and the path below the folder ignore it (Linux too)
        assert!(hit("claude.local.md", "CLAUDE.local.md") && hit("**/Secret.md", ".claude/rules/secret.md") && hit("*.MD", "a/b.md"));
        assert!(hit(".claude/RULES/sub", ".claude/rules/sub/deep.md") && !hit(".claude/RULES/sub", "x/.claude/rules/sub/deep.md"));
        // classes: ranges, `!` and `^` themselves, a reversed range or an open one nothing
        assert!(hit("**/[s]ecret.md", "a/secret.md") && hit("[os]*.md", "open.md") && hit("CLAUDE.[l]ocal.md", "CLAUDE.local.md") && hit("[a-c]x", "bx"));
        assert!(hit("[!a]b", "!b") && !hit("[!a]b", "cb") && hit("[^a]b", "^b") && !hit("[z-a]x", "ax") && !hit("[ab", "a"));
        // escapes: as JavaScript reads them
        assert!(hit("secret\\.md", "secret.md") && !hit("secret\\.md", "secretxmd") && hit("\\d.md", "7.md") && hit("\\bsecret.md", "secret.md"));
        assert!(hit("x\\ ", "x ") && hit("x  ", "x") && hit("\\#x", "#x") && hit("#x", "#x") && !hit("!x", "x"));
        assert!(hit("a\\\\|b", "zzb"), "a raw `|` splits the expression, as in Claude Code");
        // globs: `*` and `?` within a name, `**` any folders, a slash before the end anchors,
        // `X/**` any depth, a folder covers what is in it
        assert!(hit("sec?et.md", "x/secret.md") && !hit("sec?et.md", "sec/et.md") && hit("a/**/b", "a/x/y/b") && !hit("a/b", "x/a/b"));
        assert!(hit("secrets/**", "lib/secrets/a.txt") && hit("/secrets/**", "secrets/a") && !hit("/secrets/**", "lib/secrets/a") && hit("sub/", "x/sub/y.md"));
        // a pattern Claude Code cannot compile: the literal path it spells
        assert!(hit("[é-a]x", "[é-a]x") && !hit("[é-a]x", "éx"));
        // non-ASCII names: as written, the path normalized as Claude Code normalizes it (NFC), so
        // that a pattern written decomposed names no file by itself; a unit whose low byte is a
        // quantifier's is itself (Kelvin's sign, U+212A, is not `*`)
        assert!(hit("é.md", "É.md") && hit("café.md", "cafe\u{301}.md") && !hit("café.md", "cafe.md") && hit("key.pem", "\u{212A}ey.pem"));
        assert!(!hit("cafe\u{301}.md", "cafe\u{301}.md") && !hit("cafe\u{301}.md", "café.md"));
        assert!(!hit("\u{212A}", "a") && !hit("\u{12B}x", "x") && hit("\u{12B}x", "\u{12A}X") && !hit("x.md", "\u{212A}.md"));
        // (a name in another script is a name like any other: the fifth check's finding 4, a folder
        // in Hebrew, Thai, Devanagari or emoji matched `.env` and `secrets/**`)
        for name in ["\u{5DE}\u{5E1}\u{5DE}\u{5DB}\u{5D9}\u{5DD}", "\u{E17}\u{E35}\u{E48}", "\u{E01}\u{E48}\u{E01}\u{E48}", "\u{92A}\u{94D}\u{930}\u{94B}", "\u{1F600}", "\u{5E9}\u{5C1}\u{5BC}", "\u{627}\u{64E}"] {
            for rule in [".env", "secrets/**", "/.env", "*/x.md", "**/notes/*.md"] {
                assert!(!hit(rule, &format!("{name}/a.md")) && !hit(rule, &format!("{name}/notes.md")), "{rule} {name}");
            }
            // (a pattern as written: shin's dot before its dagesh, which NFC puts after it, names
            // the folder composed alone, as in Claude Code)
            assert!(hit("**/*.md", &format!("{name}/a.md")) && hit(&format!("{}/**", crate::nfc::nfc(name)), &format!("{name}/a.md")), "{name}");
        }
        assert!(!hit("\u{5E9}\u{5C1}\u{5BC}/**", "\u{5E9}\u{5C1}\u{5BC}/a.md"));
        // `\1` to `\7` an octal escape, `\8` and `\9` the digit, as the expression has no group to
        // name back (the fifth check's finding 5: a Windows path on Mac and Linux names one file,
        // not every file); a group named back, everything
        assert!(hit("a\\8.md", "a8.md") && hit("x\\101", "xA") && hit("x\\1011", "xa1") && !hit("\\1", "a") && !hit("C:\\Users\\me\\2024\\notes.md", "docs/a.md"));
        assert!(!hit(".\\logs\\1.log", "logs/1.log") && !hit("D:\\backup\\1\\**", "src/main.rs") && hit("\\\\(a\\\\)\\1", "anything"));
        // (the long s and the dotless i are not s and I, as JavaScript keeps them apart: the fifth
        // check's differential run; other letters' cases as JavaScript folds them)
        assert!(!hit("\u{17F}ecret.md", "secret.md") && !hit("\u{131}d.md", "Id.md") && !hit("**/DOSYASI.TXT", "dosyas\u{131}.txt"));
        assert!(hit("\u{17F}ecret.md", "\u{17F}ECRET.md") && hit("**/\u{3C3}\u{3B1}.md", "\u{3A3}\u{391}.MD") && hit("stra\u{df}e", "STRA\u{df}E"));
    }

    #[test]
    fn the_rule_and_its_folder() {
        assert_eq!(split_rule("Read(./a\\(b\\).md)"), ("Read".to_string(), Some("./a(b).md".to_string())));
        assert_eq!(split_rule("Read()"), ("Read".to_string(), None));
        assert_eq!(split_rule("Read(*)"), ("Read".to_string(), None));
        assert_eq!(split_rule("Read(x"), ("Read(x".to_string(), None));
        assert_eq!(split_rule(" Read(x)").0, " Read");
        assert!(names_tool("*", "Read") && names_tool("Re*", "Read") && names_tool("R*d", "Read") && !names_tool("Rea", "Read") && !names_tool("Bash*", "Read"));
        let sp = |c: &str, win: bool| {
            let (f, p) = split_pattern_for(c, win);
            (f, p.to_string())
        };
        let r = |f: From, p: &str| (f, p.to_string());
        for win in [false, true] {
            assert_eq!(sp("//etc/x", win), r(From::Root, "/etc/x"));
            assert_eq!(sp("~/w/x", win), r(From::Home, "/w/x"));
            assert_eq!(sp("/w/x", win), r(From::Settings, "/w/x"));
            assert_eq!(sp("./w/x", win), r(From::Working, "w/x"));
            assert_eq!(sp("~x", win), r(From::Working, "~x"));
        }
        // (Windows, `Fc` @311178266: `//c/x`, `C:\x` and `C:/x` from drive C's root; `~\` and
        // `\x` (not `\!`, `\#`) with every `\` made `/`; Mac and Linux take them as names)
        assert_eq!(sp("//c/Users/me/p/CLAUDE.local.md", true), r(From::Drive(b'C'), "/Users/me/p/CLAUDE.local.md"));
        assert_eq!(sp("C:\\Users\\me\\x.md", true), r(From::Drive(b'C'), "/Users/me/x.md"));
        assert_eq!(sp("d:/x/**", true), r(From::Drive(b'D'), "/x/**"));
        assert_eq!(sp("~\\p\\CLAUDE.local.md", true), r(From::Home, "/p/CLAUDE.local.md"));
        assert_eq!(sp("\\p\\x.md", true), r(From::Settings, "/p/x.md"));
        assert_eq!(sp("\\!x", true), r(From::Working, "\\!x"));
        assert_eq!(sp("//c", true), r(From::Root, "/c"));
        assert_eq!(sp("//c/Users/x", false), r(From::Root, "/c/Users/x"));
        assert_eq!(sp("C:\\Users\\x", false), r(From::Working, "C:\\Users\\x"));
        assert_eq!(sp("~\\p\\x", false), r(From::Working, "~\\p\\x"));
        // (the folder compared ignoring letter case too: more than Claude Code, never less)
        let p = Pattern::deny("/a/b.md").unwrap();
        assert!(p.covers(Path::new("/Home/Me"), Path::new("/home/me/a/B.md")) && !p.covers(Path::new("/home/me"), Path::new("/home/a/b.md")));
    }
}
