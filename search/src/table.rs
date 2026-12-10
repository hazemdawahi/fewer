//! `fewer table FILE...` (2026-11-24): a table's facts in one call.
//!
//! A question about a CSV file ("the total amount for each region, and which product sold the most
//! units") took an agent two programs when its first one guessed a column's name ("amount" for
//! amount_cents): a step more, re-read by every later step. `table` reads the file once and prints
//! every column (its name and kind), each number column's sum, smallest and largest (exact: sums
//! of decimals are kept as whole numbers of their smallest unit, never rounded), each text column's
//! values with their counts (20 values at most, else the most common), and the sums of every
//! number column by every text column of 2 to 20 values, the largest marked: such questions are
//! answered from it. Comma-, tab-, semicolon- or |-separated, by the header (Excel's `sep=X` first
//! line read); quoted fields as in RFC 4180; rows with another number of fields are counted and
//! named. Secrets are hidden.
//!
//! A log of key=value words is a table too (a log question, "how many 5xx per endpoint", took an
//! agent 3 to 4 steps): each line a row, each key a column, the plain words every line has
//! columns by their place, named by what they hold (time, level, method, path, else wordN). A
//! column of 2 to 20 values that repeat is a category (a number column too, such as a status:
//! its values counted); for each pair of categories the counts of one by the other are given
//! ("counts of status by path: /api/pay: 200 3801, 500 12; ...").

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::Path;

/// A text column of this many values or fewer is listed whole, and sums are given by it.
const LIST_VALUES: usize = 20;
/// Different values kept per column (past it, a column is "many values").
const TRACK_VALUES: usize = 10_000;
/// The most common values shown of a column of many.
const TOP: usize = 5;
/// A column is a number column when its filled cells are numbers but for this share at most.
const NOT_NUMBERS_PER_10: u64 = 1;
/// Files larger than this are not read.
const MAX_BYTES: u64 = 1 << 30;
/// Counts of one category by another: pairs shown at most; characters of one such line at most.
const MAX_PAIRS: usize = 15;
const PAIR_CHARS: usize = 800;

const HELP: &str = "usage: fewer table FILE...

A table's facts in one call (CSV, TSV, ;- or |-separated, by its header): rows and columns, each
column's kind; for a number column its sum (exact), smallest and largest; for a text column its
values with their counts (20 at most, else the most common); and the sum of every number column
by every column of 2 to 20 values that repeat (a category), the largest marked (most), and for
each pair of categories the counts of one by the other. A log of key=value words is read as a
table too: each key a column, and the plain words every line has, by their place (time, level,
method, path, ...). Rows with another number of fields are counted and named. Secrets are
hidden. Numbers from 10,000 up are written in groups of three digits (36,116,815); a column
named in cents (amount_cents) has its sums in whole units too.";

pub fn cmd_table(args: Vec<OsString>) -> i32 {
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{HELP}");
        return if args.is_empty() { 2 } else { 0 };
    }
    let mut out = String::new();
    let mut ok = true;
    // (one numbering of hidden secrets for the whole answer: the same secret the same number in
    // every file)
    let mut numbers: HashMap<String, usize> = HashMap::new();
    // (Claude Code's Read rules, which never see a file read through Bash: perms.rs)
    let cwd = std::env::current_dir().unwrap_or_default();
    let rules = crate::perms::Rules::load(&cwd);
    for f in &args {
        let p = Path::new(f);
        if let Some(line) = crate::perms::refused_read(&shown(p), &rules.read(p, &cwd)) {
            out.push_str(&format!("== {line}\n"));
            ok = false;
            continue;
        }
        match summarize(p, &mut numbers) {
            Ok(s) => out.push_str(&s),
            Err(e) => {
                out.push_str(&format!("== {}: {e}\n", shown(p)));
                ok = false;
            }
        }
    }
    // (secrets are hidden in the cells, before anything is counted: summarize)
    print!("{out}");
    if ok { 0 } else { 1 }
}

/// An exact decimal: `int` / 10^`scale`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dec {
    int: i128,
    scale: u32,
}

impl Dec {
    fn parse(s: &str) -> Option<Dec> {
        let t = s.trim();
        let (neg, body) = match t.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, t.strip_prefix('+').unwrap_or(t)),
        };
        let (ip, fp) = body.split_once('.').unwrap_or((body, ""));
        if (ip.is_empty() && fp.is_empty()) || ip.len() + fp.len() > 30 || !ip.bytes().chain(fp.bytes()).all(|c| c.is_ascii_digit()) {
            return None;
        }
        let digits = format!("{ip}{fp}");
        let v: i128 = digits.parse().ok()?;
        Some(Dec { int: if neg { -v } else { v }, scale: fp.len() as u32 })
    }

    /// The same value at a larger scale.
    fn at(self, scale: u32) -> Option<i128> {
        self.int.checked_mul(10i128.checked_pow(scale.checked_sub(self.scale)?)?)
    }

    fn text(self) -> String {
        let neg = self.int < 0;
        let digits = self.int.unsigned_abs().to_string();
        let s = if self.scale == 0 {
            digits
        } else {
            let d = format!("{:0>w$}", digits, w = self.scale as usize + 1);
            let (a, b) = d.split_at(d.len() - self.scale as usize);
            format!("{a}.{b}")
        };
        if neg { format!("-{s}") } else { s }
    }
}

/// A running exact sum: whole numbers of the smallest unit seen so far (None: too large).
#[derive(Clone, Copy, Debug)]
struct Sum {
    int: Option<i128>,
    scale: u32,
}

impl Sum {
    fn new() -> Sum {
        Sum { int: Some(0), scale: 0 }
    }

    fn add(&mut self, d: Dec) {
        if d.scale > self.scale {
            self.int = self.int.and_then(|v| v.checked_mul(10i128.checked_pow(d.scale - self.scale)?));
            self.scale = d.scale;
        }
        self.int = self.int.and_then(|v| v.checked_add(d.at(self.scale)?));
    }

    fn text(&self) -> String {
        match self.int {
            Some(v) => grouped(&Dec { int: v, scale: self.scale }.text()),
            None => "too large to add up exactly".into(),
        }
    }
}

/// Whether a column holds money in cents, by its name (amount_cents, priceCents: the Rails money
/// convention), and not percents: its sums are given in whole units too (bench T5, 2026-12-03:
/// Claude turned a total of cents into dollars by hand wrong in 5 of 115 runs, 36,116,815 as
/// $363,168.15).
fn in_cents(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    l.contains("cents") && !l.contains("percent")
}

/// A sum of a cents column (`cents`) in whole units, " (361,168.15)" (`words`: with "in whole
/// units" after it); else nothing.
fn whole_units(s: &Sum, cents: bool, words: bool) -> String {
    match (cents, s.int) {
        (true, Some(v)) => format!(" ({}{})", grouped(&Dec { int: v, scale: s.scale + 2 }.text()), if words { " in whole units" } else { "" }),
        _ => String::new(),
    }
}

/// A number as people read a large one: its whole part from 10,000 up in groups of three digits
/// (36,116,815), so that a long one is not misread (bench T5, 2026-12-03: Claude wrote a region's
/// 36116815 cents as $360,168.15 in 4 of 72 runs); smaller ones, and words, as they are.
fn grouped(s: &str) -> String {
    let (sign, rest) = s.strip_prefix('-').map(|r| ("-", r)).unwrap_or(("", s));
    let (whole, frac) = rest.split_once('.').map(|(a, b)| (a, Some(b))).unwrap_or((rest, None));
    if whole.len() < 5 || !whole.bytes().all(|b| b.is_ascii_digit()) {
        return s.to_string();
    }
    let mut out = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{sign}{out}{}", frac.map(|f| format!(".{f}")).unwrap_or_default())
}

struct Col {
    name: String,
    filled: u64,
    empty: u64,
    numbers: u64,
    /// cells that are not numbers: how many, and the first few (row, value)
    not_numbers: Vec<(u64, String)>,
    not_number_count: u64,
    sum: Sum,
    min: Option<Dec>,
    max: Option<Dec>,
    whole: bool,
    values: HashMap<String, u64>,
    many: bool,
    /// the first and last values in the file's order
    first: Option<String>,
    last: Option<String>,
    /// a whole number written with leading zeros (000123): an id, not an amount
    padded: bool,
    /// cells written as numbers in a form Dec::parse does not take (other_number_form), and the
    /// first with a decimal comma and the first in e-notation
    other: u64,
    comma_eg: Option<String>,
    exp_eg: Option<String>,
}

fn less(a: Dec, b: Dec) -> bool {
    let s = a.scale.max(b.scale);
    match (a.at(s), b.at(s)) {
        (Some(x), Some(y)) => x < y,
        _ => (a.int as f64) / 10f64.powi(a.scale as i32) < (b.int as f64) / 10f64.powi(b.scale as i32),
    }
}

/// The fields of each record of `text` (quotes as in RFC 4180), each given to `each`.
fn records(text: &str, sep: char, mut each: impl FnMut(Vec<String>)) {
    let mut fields: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut at_start = true;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '"' if at_start => {
                quoted = true;
                at_start = false;
            }
            c if c == sep => {
                fields.push(std::mem::take(&mut cur));
                at_start = true;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                fields.push(std::mem::take(&mut cur));
                each(std::mem::take(&mut fields));
                at_start = true;
            }
            c => {
                cur.push(c);
                at_start = false;
            }
        }
    }
    if !cur.is_empty() || !fields.is_empty() {
        fields.push(cur);
        each(fields);
    }
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n).collect::<String>()) }
}

/// A table read: its columns' names and its rows (cells in the columns' order), what kind of file
/// it is, and the records with another number of fields.
struct Table {
    names: Vec<String>,
    rows: Vec<Vec<String>>,
    kind: String,
    odd: Vec<u64>,
    odd_count: u64,
    /// the columns named as secrets (password, api_token, ...), whose cells are hidden, and the
    /// kind each one's cells had
    secret: Vec<bool>,
    secret_kind: Vec<Option<String>>,
    /// rows with another number of fields in a table with a column named as a secret: hidden
    /// whole, left out of the facts (their fields may have moved past the secret's column)
    hidden_rows: u64,
    /// a .csv or .tsv whose header no separator splits: one column
    no_sep: bool,
}

/// Secrets hidden in the cells before anything is counted (the text was hidden line by line
/// already, as `read` hides it: summarize): a column named as a secret (as `password=`,
/// `api_token:` or `Authorization: Bearer` name one, in any case, its spaces as '_': "API Key")
/// has every filled cell hidden; in a table with such a column, a row with another number of
/// fields has every cell hidden (its fields may have moved into the next column); any other cell
/// loses the shapes found in it, and a cell that is a Bearer or Basic credential is hidden whole;
/// the columns' names too. The finished lines are not scanned again: in "api_token: text" the
/// word after the colon is the column's kind, not its value.
fn hide_secrets(t: &mut Table, extras: &[crate::secrets::Extra], numbers: &mut HashMap<String, usize>) {
    let one = t.names.len() == 1;
    let markers: Vec<Option<String>> = t.names.iter().map(|n| secret_name(n, one)).collect();
    let any = markers.iter().any(Option::is_some);
    let n = t.names.len();
    // (a column named as a secret keeps its kind, from its cells as read: max_token's 4096 is
    // still a whole number, only not shown)
    t.secret_kind = markers.iter().enumerate().map(|(k, m)| m.as_ref().map(|_| kind_of_cells(t.rows.iter().filter_map(|r| r.get(k)).map(String::as_str)))).collect();
    let mut hidden_in = vec![false; n];
    // (a row whose fields may have moved past a secret's column: hidden whole and left out, so
    // that the columns keep their kinds and sums over the other rows)
    if any {
        let before = t.rows.len();
        t.rows.retain(|r| r.len() == n || (r.len() == 1 && r[0].trim().is_empty()));
        t.hidden_rows = (before - t.rows.len()) as u64;
    }
    // (different secrets stay different: each secret hidden gets its own number in the answer,
    // by its value, so that counts and sums by it stay right, "[hidden: AWS key 2]")
    for row in &mut t.rows {
        for (k, cell) in row.iter_mut().enumerate() {
            if cell.trim().is_empty() {
                continue;
            }
            *cell = match markers.get(k) {
                // (true, false and null are no secret, as SECRETS.md's JSON rule keeps them)
                Some(Some(_)) if is_flag(cell) => cell.clone(),
                Some(Some(m)) => {
                    hidden_in[k] = true;
                    m.clone()
                }
                _ => {
                    let h = hide_cell(cell, extras);
                    if h == *cell { h } else { numbered(cell, &h, numbers) }
                }
            };
        }
    }
    t.secret = markers.iter().zip(&hidden_in).map(|(m, h)| m.is_some() && *h).collect();
    for n in &mut t.names {
        *n = crate::secrets::hide_str(n, extras);
        if n.chars().any(char::is_control) {
            *n = format!("{n:?}");
        }
    }
}

/// true, false or null (in any case): no secret, kept in a column named as one.
fn is_flag(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "false" | "null")
}

/// The kind of a column's cells as read: "whole numbers", "numbers" or "text".
fn kind_of_cells<'a>(cells: impl Iterator<Item = &'a str>) -> String {
    let mut whole = true;
    let mut any = false;
    for c in cells.map(str::trim).filter(|c| !c.is_empty()) {
        match Dec::parse(c) {
            Some(d) => {
                any = true;
                whole &= d.scale == 0;
            }
            None => return "text".into(),
        }
    }
    if !any { "text".into() } else if whole { "whole numbers".into() } else { "numbers".into() }
}

/// Each marker of a hidden cell numbered by the secret it stands for: "[hidden: AWS key]" as
/// "[hidden: AWS key 2]", the same secret the same number wherever it is in the answer.
fn numbered(cell: &str, hidden: &str, numbers: &mut HashMap<String, usize>) -> String {
    let originals = secrets_in(cell, hidden);
    let mut out = String::with_capacity(hidden.len() + 4);
    let mut rest = hidden;
    let mut k = 0;
    while let Some(i) = rest.find("[hidden: ") {
        let Some(j) = rest[i..].find(']') else { break };
        out.push_str(&rest[..i + j]);
        let key = originals.get(k).cloned().unwrap_or_else(|| cell.to_string());
        let next = numbers.len() + 1;
        let id = *numbers.entry(key).or_insert(next);
        out.push_str(&format!(" {id}]"));
        rest = &rest[i + j + 1..];
        k += 1;
    }
    out.push_str(rest);
    out
}

/// The text of `orig` that each marker of `hidden` stands for, in order (the text between the
/// markers is the same in both); markers with nothing between them stand for one text together;
/// when the two cannot be matched, the whole text for each.
fn secrets_in(orig: &str, hidden: &str) -> Vec<String> {
    let mut lits: Vec<&str> = Vec::new();
    let mut rest = hidden;
    while let Some((i, e)) = rest.find("[hidden: ").and_then(|i| rest[i..].find(']').map(|j| (i, i + j + 1))) {
        lits.push(&rest[..i]);
        rest = &rest[e..];
    }
    lits.push(rest);
    let markers = lits.len() - 1;
    let whole = || vec![orig.to_string(); markers];
    if !orig.starts_with(lits[0]) {
        return whole();
    }
    let mut pos = lits[0].len();
    let mut out = Vec::with_capacity(markers);
    let mut run = 0;
    for m in 0..markers {
        run += 1;
        let lit = lits[m + 1];
        if lit.is_empty() && m + 1 < markers {
            continue;
        }
        let end = if m + 1 == markers {
            if !orig.ends_with(lit) || orig.len() < pos + lit.len() {
                return whole();
            }
            orig.len() - lit.len()
        } else {
            match orig[pos..].find(lit) {
                Some(i) => pos + i,
                None => return whole(),
            }
        };
        out.extend(std::iter::repeat_n(orig[pos..end].to_string(), run));
        run = 0;
        pos = end + lit.len();
    }
    out
}

/// The marker of a column named as a secret's key, else None: the name as a key (its spaces as
/// '_'), and each part of it a separator would split (a header read as one name when the file's
/// separator was not found: "user,password,region"; `one`, the only column: also at its runs of
/// spaces, "user  password  note"), each tried as `NAME=x` and as `NAME: Bearer x`.
fn secret_name(name: &str, one: bool) -> Option<String> {
    let mut keys: Vec<String> = vec![name.trim().replace([' ', '\t'], "_")];
    keys.extend(name.split([',', ';', '|', '\t']).map(|p| p.trim().trim_matches('"').replace(' ', "_")).filter(|p| !p.is_empty()));
    if one {
        keys.extend(name.split_whitespace().map(|p| p.trim_matches('"').to_string()));
    }
    for key in keys {
        for probe in [format!("{key}=x"), format!("{key}: Bearer x")] {
            let (h, c) = crate::secrets::hide(probe.as_bytes(), &[]);
            if c.total() > 0 {
                let h = String::from_utf8_lossy(&h).into_owned();
                let m = h.find("[hidden: ").and_then(|i| h[i..].find(']').map(|j| h[i..=i + j].to_string()));
                return Some(m.unwrap_or_else(|| "[hidden: secret]".to_string()));
            }
        }
    }
    None
}

/// A cell with its secrets hidden: the shapes found in it, and a Bearer or Basic credential whole
/// (an Authorization header's value, in a column of any name).
fn hide_cell(cell: &str, extras: &[crate::secrets::Extra]) -> String {
    let t = cell.trim_start();
    let lower = t.get(..6).map(str::to_ascii_lowercase).unwrap_or_default();
    if lower.starts_with("bearer") || lower.starts_with("basic ") {
        let (h, c) = crate::secrets::hide(format!("Authorization: {t}").as_bytes(), extras);
        if c.total() > 0 {
            return String::from_utf8_lossy(&h)["Authorization: ".len()..].to_string();
        }
    }
    crate::secrets::hide_str(cell, extras)
}

/// A file's name as the answer shows it (with its secrets hidden, as a cell's are).
fn shown(p: &Path) -> String {
    crate::secrets::hide_str(&p.display().to_string(), &crate::secrets::store_extras())
}

/// A value as the lists show it: in quotes when it could be read as more than one (", " or "; "
/// inside, a space at an end) or holds a control character (written escaped).
fn shown_value(v: &str) -> String {
    if v.contains(", ") || v.contains("; ") || v.starts_with(' ') || v.ends_with(' ') || v.chars().any(char::is_control) {
        format!("{v:?}")
    } else {
        v.to_string()
    }
}

/// A log line's words: split at spaces, but a quoted value (msg="two words") and a marker of a
/// hidden secret ("[hidden: password]") stay one word.
fn words(line: &str) -> Vec<String> {
    // (a quote after an odd number of backslashes is part of the value: msg="user \"ann\" in")
    let closes = |w: &str| w.ends_with('"') && w[..w.len() - 1].bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 0;
    let mut out: Vec<String> = Vec::new();
    let mut open: Option<char> = None;
    for w in line.split_ascii_whitespace() {
        if open.is_some() {
            let last = out.last_mut().expect("a word is open");
            last.push(' ');
            last.push_str(w);
            if (open == Some('"') && closes(w)) || (open == Some(']') && w.contains(']')) {
                open = None;
            }
            continue;
        }
        out.push(w.to_string());
        let quoted = w.split_once("=\"").is_some_and(|(_, v)| v.is_empty() || !closes(v));
        if quoted {
            open = Some('"');
        } else if w.contains("[hidden:") && !w.contains(']') {
            open = Some(']');
        }
    }
    out
}

/// A table of `text` (from its header on; `base`: the header's record number, 2 after Excel's
/// `sep=` line).
fn csv_table(text: &str, sep: char, sep_name: &str, base: u64) -> Table {
    let mut names: Option<Vec<String>> = None;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let (mut odd, mut odd_count) = (Vec::new(), 0u64);
    records(text, sep, |fields| {
        let Some(n) = &names else {
            names = Some(fields.iter().map(|f| f.trim().to_string()).collect());
            return;
        };
        if fields.len() == 1 && fields[0].trim().is_empty() {
            return;
        }
        if fields.len() != n.len() {
            odd_count += 1;
            if odd.len() < 5 {
                odd.push(rows.len() as u64 + base + 1);
            }
        }
        rows.push(fields);
    });
    Table { names: names.unwrap_or_default(), rows, kind: sep_name.to_string(), odd, odd_count, secret: Vec::new(), secret_kind: Vec::new(), hidden_rows: 0, no_sep: false }
}

/// A `key=value` word: (key, value).
fn key_value(t: &str) -> Option<(&str, &str)> {
    let (k, v) = t.split_once('=')?;
    let first = k.chars().next()?;
    ((first.is_ascii_alphabetic() || first == '_') && k.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))).then_some((k, v))
}

/// A log of `key=value` words (or a .log file): read as a table, not as a CSV.
fn looks_like_log(p: &Path, text: &str) -> bool {
    let first: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(100).collect();
    if first.is_empty() || first[0].contains('\t') || (first[0].contains(',') && !p.extension().is_some_and(|e| e == "log")) {
        return false;
    }
    let kv = first.iter().filter(|l| words(l).iter().any(|t| key_value(t).is_some())).count();
    p.extension().is_some_and(|e| e == "log") || kv * 10 >= first.len() * 8
}

/// A name for a column of plain words, by what its values look like.
fn word_name(values: &[&str], k: usize) -> String {
    let all = |f: &dyn Fn(&str) -> bool| !values.is_empty() && values.iter().all(|v| f(v));
    const LEVELS: [&str; 11] = ["TRACE", "DEBUG", "INFO", "NOTICE", "WARN", "WARNING", "ERROR", "ERR", "FATAL", "CRITICAL", "CRIT"];
    const METHODS: [&str; 7] = ["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];
    let bare = |v: &str| v.trim_matches(|c| c == '[' || c == ']' || c == ':').to_ascii_uppercase();
    if all(&|v| v.len() >= 8 && v.starts_with(|c: char| c.is_ascii_digit()) && (v.contains(':') || v.contains('-'))) {
        "time".into()
    } else if all(&|v| LEVELS.contains(&bare(v).as_str())) {
        "level".into()
    } else if all(&|v| METHODS.contains(&v)) {
        "method".into()
    } else if all(&|v| v.starts_with('/')) {
        "path".into()
    } else {
        format!("word{k}")
    }
}

/// A log read as a table: the plain words every line has (by place: time, level, method, path,
/// word3 ...; a message's words past them left out) and the keys of its key=value words. The
/// plain words come from the line with its secrets hidden (a key and its value as words,
/// "password: x", "Authorization: Bearer x"); the key=value words' values as written, hidden
/// cell by cell after (hide_secrets: a column named as a secret keeps its kind and its flags,
/// different secrets get different numbers).
fn log_table(text: &str, extras: &[crate::secrets::Extra]) -> Table {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let plain: Vec<Vec<String>> = lines.iter().map(|l| words(&crate::secrets::hide_str(l, extras)).into_iter().filter(|t| key_value(t).is_none()).collect()).collect();
    let places = plain.iter().map(Vec::len).min().unwrap_or(0).min(8);
    let mut keys: Vec<String> = Vec::new();
    for l in &lines {
        for t in &words(l) {
            if let Some((k, _)) = key_value(t)
                && keys.len() < 40
                && !keys.iter().any(|x| x == k)
            {
                keys.push(k.to_string());
            }
        }
    }
    let mut rows: Vec<Vec<String>> = Vec::with_capacity(lines.len());
    for (l, plain) in lines.iter().zip(&plain) {
        let mut row: Vec<String> = plain.iter().take(places).cloned().collect();
        let ws = words(l);
        let kv: Vec<(&str, &str)> = ws.iter().filter_map(|t| key_value(t)).collect();
        for k in &keys {
            // (a quoted value counted without its quotes, its \" and \\ as written)
            row.push(kv.iter().rev().find(|(x, _)| x == k).map(|(_, v)| unquoted(v)).unwrap_or_default());
        }
        rows.push(row);
    }
    let mut names: Vec<String> = Vec::new();
    for k in 0..places {
        let sample: Vec<&str> = rows.iter().take(200).map(|r| r[k].as_str()).collect();
        let mut n = word_name(&sample, k + 1);
        if names.contains(&n) || keys.contains(&n) {
            n = format!("word{}", k + 1);
        }
        names.push(n);
    }
    names.extend(keys);
    Table { names, rows, kind: "a log: its words by place and its key=value words".into(), odd: Vec::new(), odd_count: 0, secret: Vec::new(), secret_kind: Vec::new(), hidden_rows: 0, no_sep: false }
}

/// A key=value word's value without its quotes ("two words" as two words), \" and \\ inside read
/// as " and \.
fn unquoted(v: &str) -> String {
    let Some(inner) = v.strip_prefix('"').and_then(|v| v.strip_suffix('"')) else { return v.to_string() };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match (c, chars.clone().next()) {
            ('\\', Some(n @ ('"' | '\\'))) => {
                out.push(n);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// The name of a separator, as the answer says it.
fn sep_name(c: char) -> String {
    match c {
        ',' => "comma-separated".into(),
        '\t' => "tab-separated".into(),
        ';' => "semicolon-separated".into(),
        c => format!("separated by {c:?}"),
    }
}

/// A table's separator, by its header: the one that splits it most (outside quotes), the file's
/// ending only breaking a tie (.tsv: a tab; else a comma). Excel's `sep=X` as the first line
/// names it (that line is not the header). (the separator, the text from the header on, the
/// header's record number, whether a separator was found)
fn separator<'a>(p: &Path, text: &'a str) -> (char, &'a str, u64, bool) {
    let first = text.lines().next().unwrap_or("").trim_end_matches('\r');
    if first.len() >= 5 && first.is_char_boundary(4) && first[..4].eq_ignore_ascii_case("sep=") && first[4..].chars().count() == 1 {
        let c = first[4..].chars().next().unwrap_or(',');
        return (c, text.split_once('\n').map_or("", |(_, r)| r), 2, true);
    }
    let tsv = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("tsv"));
    let count = |c: char| {
        let mut quoted = false;
        first.chars().filter(|&x| {
            if x == '"' {
                quoted = !quoted;
            }
            x == c && !quoted
        }).count()
    };
    let order: [char; 4] = if tsv { ['\t', ',', ';', '|'] } else { [',', '\t', ';', '|'] };
    let best = order.iter().copied().max_by_key(|&c| (count(c), std::cmp::Reverse(order.iter().position(|&x| x == c))));
    match best.filter(|&c| count(c) > 0) {
        Some(c) => (c, text, 1, true),
        None => (order[0], text, 1, false),
    }
}

/// Each record's fields as byte ranges of `text` (a quoted field's range holds its quotes), as
/// `records` reads them; `sep` is one byte.
fn record_spans(text: &str, sep: u8) -> Vec<Vec<(usize, usize)>> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut fields = Vec::new();
    let (mut start, mut i) = (0, 0);
    let (mut quoted, mut at_start) = (false, true);
    while i < b.len() {
        let c = b[i];
        if quoted {
            if c == b'"' {
                if b.get(i + 1) == Some(&b'"') {
                    i += 2;
                    continue;
                }
                quoted = false;
            }
        } else if c == b'"' && at_start {
            quoted = true;
            at_start = false;
        } else if c == sep {
            fields.push((start, i));
            start = i + 1;
            at_start = true;
        } else if c == b'\n' {
            fields.push((start, if i > start && b[i - 1] == b'\r' { i - 1 } else { i }));
            out.push(std::mem::take(&mut fields));
            start = i + 1;
            at_start = true;
        } else {
            at_start = false;
        }
        i += 1;
    }
    if start < b.len() || !fields.is_empty() {
        fields.push((start, b.len()));
        out.push(fields);
    }
    out
}

/// A .csv or .tsv file's cells under a column named as a secret hidden, as `table` hides them
/// (true, false and null kept; in such a table a row with another number of fields has each of
/// its cells hidden, as its fields may have moved), every other byte and every line kept: for
/// `read`, which shows files whole. The text and how many cells were hidden; None when the file
/// is not such a table or has no such column.
pub fn hide_columns(p: &Path, text: &str) -> Option<(String, u64)> {
    let ext = p.extension()?.to_str()?.to_ascii_lowercase();
    if ext != "csv" && ext != "tsv" {
        return None;
    }
    let bom = if text.starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };
    let (sep, body, _, _) = separator(p, &text[bom..]);
    if !sep.is_ascii() {
        return None;
    }
    let offset = text.len() - body.len();
    let recs = record_spans(body, sep as u8);
    let header = recs.first()?;
    let names: Vec<&str> = header.iter().map(|&(s, e)| body[s..e].trim().trim_matches('"')).collect();
    let one = names.len() == 1;
    let markers: Vec<Option<String>> = names.iter().map(|n| secret_name(n, one)).collect();
    if !markers.iter().any(Option::is_some) {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..offset]);
    let (mut last, mut count) = (0, 0u64);
    for rec in &recs[1..] {
        let moved = rec.len() != names.len();
        for (k, &(s, e)) in rec.iter().enumerate() {
            let cell = &body[s..e];
            let v = cell.trim().trim_matches('"').trim();
            if v.is_empty() || is_flag(v) {
                continue;
            }
            let Some(m) = (if moved { Some("[hidden: secret]".to_string()) } else { markers.get(k).cloned().flatten() }) else { continue };
            out.push_str(&body[last..s]);
            out.push_str(&m);
            // (a quoted cell's line ends kept, so that every line stays the file's)
            out.extend(std::iter::repeat_n('\n', cell.matches('\n').count()));
            last = e;
            count += 1;
        }
    }
    out.push_str(&body[last..]);
    Some((out, count))
}

/// The first bytes of a file not_text looks at.
const HEAD_BYTES: usize = 8_192;

/// What a file is when its first bytes say it is not text fewer table reads (a zip, as .xlsx,
/// .docx and .pptx files are; a PDF; a picture; an older Office file; gzip; UTF-16; any other
/// with a NUL byte in its first HEAD_BYTES), that it holds no table fewer table can read, and how
/// to read it; None for text. SkillsBench (2026-12-09): `fewer table data.xlsx` gave "1441 rows,
/// 2 columns" of the zip's bytes.
pub(crate) fn not_text(p: &Path) -> Option<String> {
    use std::io::Read;
    let mut b = Vec::with_capacity(HEAD_BYTES);
    std::fs::File::open(p).ok()?.take(HEAD_BYTES as u64).read_to_end(&mut b).ok()?;
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let read_tool = "read it with Claude Code's own Read tool";
    let picture = if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("PNG")
    } else if b.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("JPEG")
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        Some("GIF")
    } else if b.len() >= 12 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        Some("WebP")
    } else {
        None
    };
    let (what, how): (String, &str) = if b.starts_with(b"PK\x03\x04") || b.starts_with(b"PK\x05\x06") {
        match ext.as_str() {
            "xlsx" | "xlsm" => ("a zip archive by its first bytes, as an Excel workbook (.xlsx) is".into(), "read its sheets with python3 (openpyxl, or pandas.read_excel)"),
            "docx" => ("a zip archive by its first bytes, as a Word document (.docx) is".into(), "read it with python3 (python-docx)"),
            "pptx" => ("a zip archive by its first bytes, as a PowerPoint deck (.pptx) is".into(), "read it with python3 (python-pptx)"),
            _ => ("a zip archive by its first bytes".into(), "list what it holds with python3's zipfile or unzip -l"),
        }
    } else if b.starts_with(b"%PDF-") {
        ("a PDF by its first bytes".into(), read_tool)
    } else if let Some(kind) = picture {
        (format!("a picture ({kind}) by its first bytes"), read_tool)
    } else if b.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) {
        let how = if ext == "xls" { "read its sheets with python3 (xlrd, or pandas.read_excel)" } else { "read it with python3" };
        ("an OLE2 file by its first bytes, as an older Office file (.xls, .doc, .ppt) is".into(), how)
    } else if b.starts_with(&[0x1f, 0x8b]) {
        ("a gzip file by its first bytes".into(), "unpack it first (gunzip -k FILE), then fewer table what it holds")
    } else if (b.starts_with(&[0xff, 0xfe]) && !b.starts_with(&[0xff, 0xfe, 0, 0]) || b.starts_with(&[0xfe, 0xff])) && b.contains(&0) {
        ("UTF-16 text by its first bytes (a byte-order mark and NUL bytes)".into(), "fewer table reads UTF-8: convert it first (iconv -f UTF-16 -t UTF-8 FILE)")
    } else if nul_heavy(&b) {
        (format!("not text: a NUL byte in its first {} bytes", grouped(&b.len().to_string())), "read it with python3")
    } else {
        return None;
    };
    Some(format!("{what}: it holds no table fewer table can read; {how}"))
}

/// Whether first bytes are binary by their NUL bytes: more than 1 in 10 of them past a leading
/// run of NULs (log rotation that truncates in place leaves one). A stray NUL in a CSV, or a
/// log's leading NULs, is text as before.
fn nul_heavy(b: &[u8]) -> bool {
    let rest = &b[b.iter().take_while(|&&c| c == 0).count()..];
    rest.iter().filter(|&&c| c == 0).count() * 10 > rest.len()
}

/// The summary of one table file.
fn summarize(p: &Path, numbers: &mut HashMap<String, usize>) -> Result<String, String> {
    summarize_with(p, numbers, !crate::config::off("number_forms"))
}

/// summarize, with or without the line on numbers written in other forms (`number_forms = off`
/// in the store's config: without, as before).
fn summarize_with(p: &Path, numbers: &mut HashMap<String, usize>, forms: bool) -> Result<String, String> {
    let meta = std::fs::metadata(p).map_err(|e| e.to_string())?;
    if meta.is_dir() {
        return Err("a folder: give the files in it".into());
    }
    if meta.len() > MAX_BYTES {
        return Err(format!("{} bytes: larger than fewer reads as a table", meta.len()));
    }
    if let Some(what) = not_text(p) {
        return Err(what);
    }
    let bytes = std::fs::read(p).map_err(|e| e.to_string())?;
    let extras = crate::secrets::store_extras();
    // a text holding a private key's block: its secrets hidden line by line first, as `read`
    // hides them (a key's lines, each a row of its own), before it is cut into cells; else the
    // cells are hidden one by one after (hide_secrets), so that different secrets stay different
    // and a column named as a secret keeps its kind (a log's plain words: log_table)
    let bytes = if bytes.windows(10).any(|w| w == b"-----BEGIN") { crate::secrets::hide(&bytes, &extras).0 } else { bytes };
    let text = String::from_utf8_lossy(&bytes);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut t = if looks_like_log(p, text) {
        log_table(text, &extras)
    } else {
        let (sep, body, base, found) = separator(p, text);
        let mut t = csv_table(body, sep, &sep_name(sep), base);
        t.no_sep = !found && t.names.len() <= 1 && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("csv") || e.eq_ignore_ascii_case("tsv"));
        t
    };
    hide_secrets(&mut t, &extras, numbers);
    Ok(describe(p, &t, forms))
}

/// Whether a value is written as a number in a form Dec::parse does not take (on purpose: its
/// test holds that 1e5 is not a number): ',' for a decimal comma (18,6), 'e' for e-notation
/// (1.2110e+02, 2E-3). An optional sign, digits, at most one comma or one dot with digits after
/// it, an optional e-part (e or E, an optional sign, digits). It only looks at the characters:
/// no value is ever made of it, so no sum, smallest or largest can come of it. Not counted
/// (2026-12-09 review: "1,234" was said to be a decimal comma, a sum worked out by hand from it
/// off by 1,000, and part codes such as 12e4 were said to be numbers): a comma that may part
/// thousands (one to three digits before it, the first not 0, and three after it: 1,234; 12,500),
/// and an e-part with neither a fraction before it nor a sign of its own (12e4, 7E2): programs
/// write 1.5e3 or 1e+05.
fn other_number_form(v: &str) -> Option<char> {
    let b = v.trim().as_bytes();
    let digits = |i: &mut usize| {
        let s = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i > s
    };
    let sign = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    let mut i = sign;
    if !digits(&mut i) {
        return None;
    }
    let lead = i - sign;
    let (mut comma, mut fraction) = (false, false);
    if i < b.len() && (b[i] == b',' || b[i] == b'.') {
        comma = b[i] == b',';
        i += 1;
        let after = i;
        if !digits(&mut i) {
            return None;
        }
        if comma && i - after == 3 && lead <= 3 && b[sign] != b'0' {
            return None;
        }
        fraction = true;
    }
    let mut exp = false;
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        let signed = i < b.len() && (b[i] == b'+' || b[i] == b'-');
        i += usize::from(signed);
        if !digits(&mut i) || !(fraction || signed) {
            return None;
        }
        exp = true;
    }
    if i < b.len() {
        None
    } else if exp {
        Some('e')
    } else if comma {
        Some(',')
    } else {
        None
    }
}

/// The line after the columns for those shown as text although most of their values are numbers
/// written with a decimal comma or in e-notation (2026-12-09: 62 lab columns of a CSV shown as
/// text with their most common values, and no line said that their sums and ranges were not
/// there): one line for all of them, with an example of each form.
fn number_forms_line(cols: &[&Col]) -> String {
    let comma = cols.iter().find_map(|c| c.comma_eg.as_deref()).map(|v| cut(&shown_value(v), 30));
    let exp = cols.iter().find_map(|c| c.exp_eg.as_deref()).map(|v| cut(&shown_value(v), 30));
    let how = match (&comma, &exp) {
        (Some(c), Some(e)) => format!("with a decimal comma or in e-notation (as in {c}; {e})"),
        (Some(c), None) => format!("with a decimal comma (as in {c})"),
        (None, Some(e)) => format!("in e-notation (as in {e})"),
        (None, None) => String::new(),
    };
    let names = if cols.len() <= 3 { format!(" ({})", cols.iter().map(|c| cut(&c.name, 40)).collect::<Vec<_>>().join(", ")) } else { String::new() };
    let (hold, are, theirs) = if cols.len() == 1 { ("holds", "is", "its sum and range are") } else { ("hold", "are", "their sums and ranges are") };
    format!("{}{names} {hold} numbers written {how} and {are} shown as text: {theirs} not worked out here\n", plural_of(cols.len() as u64, "column"))
}

/// "1 row", "2 rows".
fn plural_of(n: u64, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

/// What a table holds: its columns, sums, and counts by category. With `forms`, a line after the
/// columns for those shown as text that hold numbers in other forms (number_forms_line).
fn describe(p: &Path, t: &Table, forms: bool) -> String {
    // first pass: each column on its own
    let mut cols: Vec<Col> = t
        .names
        .iter()
        .map(|n| Col { name: n.clone(), filled: 0, empty: 0, numbers: 0, not_numbers: Vec::new(), not_number_count: 0, sum: Sum::new(), min: None, max: None, whole: true, values: HashMap::new(), many: false, first: None, last: None, padded: false, other: 0, comma_eg: None, exp_eg: None })
        .collect();
    for (r, fields) in t.rows.iter().enumerate() {
        for (i, c) in cols.iter_mut().enumerate() {
            let v = fields.get(i).map(|s| s.trim()).unwrap_or("");
            if v.is_empty() {
                c.empty += 1;
                continue;
            }
            c.filled += 1;
            if c.first.is_none() {
                c.first = Some(v.to_string());
            }
            c.last = Some(v.to_string());
            c.padded |= v.len() > 1 && v.starts_with('0') && v.bytes().all(|b| b.is_ascii_digit());
            match Dec::parse(v) {
                Some(d) => {
                    c.numbers += 1;
                    c.sum.add(d);
                    c.whole &= d.scale == 0;
                    if c.min.is_none_or(|m| less(d, m)) {
                        c.min = Some(d);
                    }
                    if c.max.is_none_or(|m| less(m, d)) {
                        c.max = Some(d);
                    }
                }
                None => {
                    match other_number_form(v) {
                        Some(',') => {
                            c.other += 1;
                            c.comma_eg.get_or_insert_with(|| v.to_string());
                        }
                        Some(_) => {
                            c.other += 1;
                            c.exp_eg.get_or_insert_with(|| v.to_string());
                        }
                        None => {}
                    }
                    c.not_number_count += 1;
                    if c.not_numbers.len() < 3 {
                        c.not_numbers.push((r as u64 + 2, v.to_string()));
                    }
                }
            }
            if !c.many {
                if c.values.len() < TRACK_VALUES || c.values.contains_key(v) {
                    *c.values.entry(v.to_string()).or_insert(0) += 1;
                } else {
                    c.many = true;
                }
            }
        }
    }
    let is_number = |c: &Col| c.numbers > 0 && c.not_number_count * 10 <= c.filled * NOT_NUMBERS_PER_10;
    // a category: 2 to 20 values that repeat; a measure: a number column that is not one
    let category = |c: &Col| !c.many && c.values.len() >= 2 && c.values.len() <= LIST_VALUES && (c.values.len() as u64) < c.filled;
    // an id: whole numbers, all different, written with leading zeros or in a column named so
    let id_name = |n: &str| {
        let n = n.to_ascii_lowercase();
        n == "id" || n == "req" || n == "request" || n.ends_with("_id") || n.ends_with("id") && n.len() <= 6
    };
    let all_different = |c: &Col| c.many || c.values.len() as u64 == c.filled;
    let id = |c: &Col| is_number(c) && c.whole && (c.padded || id_name(&c.name)) && all_different(c);
    let measure = |c: &Col| is_number(c) && !category(c) && !id(c);
    let listed = |c: &Col| !c.many && !c.values.is_empty() && c.values.len() <= LIST_VALUES;
    let sorted_values = |c: &Col| -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = c.values.iter().map(|(k, n)| (k.clone(), *n)).collect();
        if is_number(c) {
            v.sort_by(|a, b| match (Dec::parse(&a.0), Dec::parse(&b.0)) {
                (Some(x), Some(y)) if less(x, y) => std::cmp::Ordering::Less,
                (Some(x), Some(y)) if less(y, x) => std::cmp::Ordering::Greater,
                _ => a.0.cmp(&b.0),
            });
        } else {
            v.sort();
        }
        v
    };
    let rows = t.rows.len() as u64 + t.hidden_rows;
    let mut out = format!("== {}: {}, {} ({})", shown(p), plural_of(rows, "row"), plural_of(cols.len() as u64, "column"), t.kind);
    if t.no_sep {
        out.push_str(", no separator found in its header: each line read as one value");
    }
    if t.odd_count > 0 {
        let lines: Vec<String> = t.odd.iter().map(|l| l.to_string()).collect();
        out.push_str(&format!(", {} with another number of fields (records {}{})", plural_of(t.odd_count, "row"), lines.join(", "), if t.odd_count as usize > t.odd.len() { ", ..." } else { "" }));
        if t.hidden_rows > 0 {
            out.push_str(", hidden whole and left out of what follows (a column is named as a secret, and their fields may have moved past it)");
        }
    }
    out.push('\n');
    for (i, c) in cols.iter().enumerate() {
        let empty = if c.empty > 0 { format!(", {} empty", c.empty) } else { String::new() };
        if t.secret.get(i) == Some(&true) {
            let kind = t.secret_kind.get(i).cloned().flatten().unwrap_or_else(|| "text".into());
            out.push_str(&format!("{}: {kind}, {} filled{empty}, values hidden (secrets)\n", c.name, c.filled));
            continue;
        }
        let values = |c: &Col| sorted_values(c).iter().map(|(k, n)| format!("{} {n}", cut(&shown_value(k), 40))).collect::<Vec<_>>().join(", ");
        let ends = |c: &Col| format!("first {}, last {}", cut(&shown_value(c.first.as_deref().unwrap_or("")), 40), cut(&shown_value(c.last.as_deref().unwrap_or("")), 40));
        if c.filled == 0 {
            out.push_str(&format!("{}: empty in every row\n", c.name));
            continue;
        }
        if id(c) {
            out.push_str(&format!("{}: ids, {} filled{empty}, all different; {}\n", c.name, c.filled, ends(c)));
        } else if is_number(c) && category(c) {
            out.push_str(&format!("{}: {}, {} filled{empty}, {}: {}\n", c.name, if c.whole { "whole numbers" } else { "numbers" }, c.filled, plural_of(c.values.len() as u64, "value"), values(c)));
        } else if is_number(c) {
            let kind = if c.whole { "whole numbers" } else { "numbers" };
            let filled = if c.not_number_count > 0 {
                let s: Vec<String> = c.not_numbers.iter().map(|(r, v)| format!("{:?} in record {r}", cut(v, 30))).collect();
                format!(
                    "{} of {} filled (not a number: {}{}, left out of the sums)",
                    c.numbers,
                    c.filled,
                    s.join(", "),
                    if c.not_number_count as usize > c.not_numbers.len() { format!(" and {} more", c.not_number_count as usize - c.not_numbers.len()) } else { String::new() }
                )
            } else {
                format!("{} filled", c.filled)
            };
            out.push_str(&format!(
                "{}: {kind}, {filled}{empty}; sum {}{}, smallest {}, largest {}\n",
                c.name,
                c.sum.text(),
                whole_units(&c.sum, in_cents(&c.name), true),
                c.min.map(|d| grouped(&d.text())).unwrap_or_default(),
                c.max.map(|d| grouped(&d.text())).unwrap_or_default()
            ));
        } else if listed(c) {
            out.push_str(&format!("{}: text, {} filled{empty}, {}: {}\n", c.name, c.filled, plural_of(c.values.len() as u64, "value"), values(c)));
        } else if all_different(c) && c.values.values().all(|n| *n == 1) {
            out.push_str(&format!("{}: text, {} filled{empty}, all different; {}\n", c.name, c.filled, ends(c)));
        } else {
            let mut v: Vec<(&String, &u64)> = c.values.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let top: Vec<String> = v.iter().take(TOP).map(|(k, n)| format!("{} ({n})", cut(k, 40))).collect();
            let n = if c.many { format!("more than {TRACK_VALUES} different values") } else { format!("{} different values", c.values.len()) };
            out.push_str(&format!("{}: text, {} filled{empty}, {n}; the most common: {}\n", c.name, c.filled, top.join(", ")));
        }
    }
    // (the columns shown as text although most of their values are numbers written with a decimal
    // comma or in e-notation: one line for all of them, the line that says their sums and ranges
    // are not here)
    if forms {
        let odd: Vec<&Col> = cols.iter().enumerate().filter(|&(i, c)| t.secret.get(i) != Some(&true) && c.filled > 0 && !is_number(c) && c.other > 0 && (c.numbers + c.other) * 2 > c.filled).map(|(_, c)| c).collect();
        if !odd.is_empty() {
            out.push_str(&number_forms_line(&odd));
        }
    }
    // second pass: each measure's sums by each category, and each pair of categories' counts
    let cats: Vec<usize> = (0..cols.len()).filter(|&i| category(&cols[i])).collect();
    let measures: Vec<usize> = (0..cols.len()).filter(|&i| measure(&cols[i])).collect();
    let mut sums: HashMap<(usize, String, usize), Sum> = HashMap::new();
    let pairs: Vec<(usize, usize)> = {
        let mut v = Vec::new();
        for (x, &i) in cats.iter().enumerate() {
            for &j in &cats[x + 1..] {
                // the first of a pair: the text column when one is text, else the one of more values
                let (ti, tj) = (is_number(&cols[i]), is_number(&cols[j]));
                let a_first = match (ti, tj) {
                    (false, true) => true,
                    (true, false) => false,
                    _ => cols[i].values.len() >= cols[j].values.len(),
                };
                v.push(if a_first { (i, j) } else { (j, i) });
            }
        }
        v.truncate(MAX_PAIRS);
        v
    };
    let mut counts: HashMap<(usize, String, String), u64> = HashMap::new();
    for fields in &t.rows {
        let cell = |i: usize| fields.get(i).map(|s| s.trim()).unwrap_or("");
        for &a in &cats {
            let av = cell(a);
            if av.is_empty() {
                continue;
            }
            for &m in &measures {
                if let Some(d) = Dec::parse(cell(m)) {
                    sums.entry((a, av.to_string(), m)).or_insert_with(Sum::new).add(d);
                }
            }
        }
        for (k, &(a, b)) in pairs.iter().enumerate() {
            let (av, bv) = (cell(a), cell(b));
            if !av.is_empty() && !bv.is_empty() {
                *counts.entry((k, av.to_string(), bv.to_string())).or_insert(0) += 1;
            }
        }
    }
    for &a in &cats {
        let values = sorted_values(&cols[a]);
        for &m in &measures {
            if m == a {
                continue;
            }
            // (a value with no number in that column: "none", not 0)
            let ss: Vec<(&String, Option<Sum>)> = values.iter().map(|(v, _)| (v, sums.get(&(a, v.clone(), m)).copied())).collect();
            let top = ss.iter().filter_map(|(_, s)| s.and_then(|s| s.int.map(|x| Dec { int: x, scale: s.scale }))).fold(None, |m: Option<Dec>, d| if m.is_none_or(|m| less(m, d)) { Some(d) } else { m });
            let parts: Vec<String> = ss
                .iter()
                .map(|(v, s)| match s {
                    Some(s) => {
                        let d = s.int.map(|x| Dec { int: x, scale: s.scale });
                        let most = top.is_some_and(|t| d.is_some_and(|d| !less(d, t) && !less(t, d)));
                        format!("{} {}{}{}", cut(v, 40), s.text(), whole_units(s, in_cents(&cols[m].name), false), if most { " (most)" } else { "" })
                    }
                    None => format!("{} none", cut(v, 40)),
                })
                .collect();
            // (a semicolon between the values when one holds a comma, a sum such as 36,116,815)
            let sep = if parts.iter().any(|p| p.contains(',')) { "; " } else { ", " };
            out.push_str(&format!("{} by {}: {}\n", cols[m].name, cols[a].name, parts.join(sep)));
        }
    }
    for (k, &(a, b)) in pairs.iter().enumerate() {
        let bvals = sorted_values(&cols[b]);
        let groups: Vec<String> = sorted_values(&cols[a])
            .iter()
            .map(|(av, _)| {
                let inner: Vec<String> = bvals.iter().filter_map(|(bv, _)| counts.get(&(k, av.clone(), bv.clone())).map(|n| format!("{} {n}", cut(bv, 30)))).collect();
                format!("{}: {}", cut(av, 40), inner.join(", "))
            })
            .collect();
        let line = format!("counts of {} by {}: {}", cols[b].name, cols[a].name, groups.join("; "));
        out.push_str(&cut(&line, PAIR_CHARS));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary_of(name: &str, text: &str) -> String {
        let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-table-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join(name);
        std::fs::write(&p, text).unwrap();
        let s = summarize(&p, &mut HashMap::new()).unwrap().replace(&format!("{}", p.display()), name);
        std::fs::remove_dir_all(&d).unwrap();
        s
    }

    #[test]
    fn secrets_hidden_in_the_cells_not_the_kinds() {
        // a column named as a secret: every value hidden, its kind kept ("api_token: text" once
        // lost "text" and showed the passwords); a token in another column: hidden in its cell
        let csv = "user,password,api_token,note,region\nann,hunter2,abc,ok,North\nbob,letmein,AKIAABCDEFGHIJKLMNOP,key AKIAQRSTUVWXYZ234567 here,South\ncy,hunter2,abc,ok,North\n";
        let s = summary_of("users.csv", csv);
        for secret in ["hunter2", "letmein", "abc", "AKIA"] {
            assert!(!s.contains(secret), "{secret} shown:\n{s}");
        }
        assert!(s.contains("\npassword: text, 3 filled, values hidden (secrets)\napi_token: text, 3 filled, values hidden (secrets)\n"), "{s}");
        // (a hidden value numbered: different secrets stay different)
        assert!(s.contains("note: text, 3 filled, 2 values: key [hidden: AWS key 1] here 1, ok 2\n"), "{s}");
        assert!(s.contains("region: text, 3 filled, 2 values: North 2, South 1\n"), "{s}");
        // a log's key=value words: the same
        let s = summary_of("k.log", "ts INFO user=ann password=hunter2 msg=ok\nts INFO user=bob password=letmein msg=ok\n");
        assert!(!s.contains("hunter2") && !s.contains("letmein"), "{s}");
        assert!(s.contains("\npassword: text, 2 filled, values hidden (secrets)\n"), "{s}");
    }

    #[test]
    fn secrets_hidden_however_the_table_is_written() {
        let leaks = |s: &str, secrets: &[&str]| secrets.iter().filter(|x| s.contains(*x)).map(|x| x.to_string()).collect::<Vec<_>>();
        // names with spaces and capitals, an Authorization column, Bearer and Basic values
        let s = summary_of("w-a.csv", "user,API Key,Secret Key,Access Key,Private Key,Authorization,region\nann,k1x,s1x,a1x,p1x,Bearer tok1x,North\nbob,k2x,s2x,a2x,p2x,Basic dXNlcjpwYXNz,South\n");
        assert!(leaks(&s, &["k1x", "s1x", "a1x", "p1x", "tok1x", "dXNlcjpwYXNz", "k2x"]).is_empty(), "{s}");
        assert!(s.contains("\nAPI Key: text, 2 filled, values hidden (secrets)\n") && s.contains("\nAuthorization: text, 2 filled, values hidden (secrets)\n"), "{s}");
        // a row with more fields than names: its fields may have moved past the secret's column
        let s = summary_of("w-shift.csv", "user,password,region\nann,hunter2,North\nbob,let,me,in,South\n");
        // (left out whole: the other columns keep their kinds and values over the other rows)
        assert!(leaks(&s, &["hunter2", "bob", "let ", "me 1", "in 1", "South"]).is_empty() && s.contains("\nuser: text, 1 filled, 1 value: ann 1\n"), "{s}");
        // the separator not found: the header is one name, named as a secret by its parts
        let s = summary_of("w-sep.csv", "user;password;region\nann,hunter2,North\n");
        assert!(leaks(&s, &["hunter2"]).is_empty(), "{s}");
        // a log: a key and its value as words ("password: x"), a header line's credential, a
        // quoted value kept whole
        let s = summary_of("w-k.log", "2026-11-25T10:00:00 INFO password: hunter2 Authorization: Bearer tok9x msg=\"two words\" user=ann\n2026-11-25T10:00:01 INFO password: letmein msg=\"two words\" user=bob\n");
        assert!(leaks(&s, &["hunter2", "letmein", "tok9x"]).is_empty(), "{s}");
        assert!(s.contains("msg: text, 2 filled, 1 value: two words 2\n"), "{s}");
        // different secrets stay different: numbered, their sums apart
        let s = summary_of("w-m.csv", "key,amount\nAKIAQRSTUVWXYZ234567,100\nAKIAQRSTUVWXYZ234568,200\nAKIAQRSTUVWXYZ234567,300\nnone,5\n");
        assert!(!s.contains("AKIA") && s.contains("amount by key: [hidden: AWS key 1] 400 (most), [hidden: AWS key 2] 200, none 5\n"), "{s}");
        // a column named like a secret keeps its kind; true and false are shown
        let s = summary_of("w-k.csv", "model,max_token,has_password\na,4096,true\nb,8192,false\nc,4096,true\n");
        assert!(s.contains("max_token: whole numbers, 3 filled, values hidden (secrets)\n") && s.contains("has_password: text, 3 filled, 2 values: false 1, true 2\n"), "{s}");
        // an empty column; a value holding ", " quoted
        let s = summary_of("w-e.csv", "id,notes,who\n1,,\"Smith, Ann\"\n2,,\"Smith, Ann\"\n3,,Lee\n");
        assert!(s.contains("notes: empty in every row\n") && s.contains("\"Smith, Ann\" 2"), "{s}");
    }

    #[test]
    fn separators_numbers_and_moved_rows() {
        let leaks = |s: &str, secrets: &[&str]| secrets.iter().filter(|x| s.contains(*x)).map(|x| x.to_string()).collect::<Vec<_>>();
        // Excel's sep= line names the separator; that line is not the header
        let s = summary_of("e1.csv", "sep=;\nuser;password;amount\nalice;Hunter2xyzSEPa;10\nbob;Swordfish9SEPb;20\n");
        assert!(leaks(&s, &["Hunter2", "Swordfish9"]).is_empty() && s.starts_with("== e1.csv: 2 rows, 3 columns (semicolon-separated)\n") && s.contains("amount: whole numbers, 2 filled; sum 30,"), "{s}");
        // a header no separator splits, its names apart by spaces: named as a secret by its words
        let s = summary_of("w3.csv", "user  password  note\nalice  Hunter2xyzSPACE2a  hello\nbob  Swordfish9SPACE2b  hi\n");
        assert!(leaks(&s, &["Hunter2", "Swordfish9"]).is_empty() && s.contains("no separator found in its header"), "{s}");
        // the separator by the header, not by the ending: commas in a .tsv, | in a .csv
        let s = summary_of("wrongsep.tsv", "id,password,amount\n1,pwcommamadeup1,5\n2,pwcommamadeup2,7\n");
        assert!(leaks(&s, &["pwcomma"]).is_empty() && s.starts_with("== wrongsep.tsv: 2 rows, 3 columns (comma-separated)\n") && s.contains("amount: whole numbers, 2 filled; sum 12,"), "{s}");
        let s = summary_of("pipes.csv", "id|token|amount\n1|pipetokenmadeup01|5\n2|pipetokenmadeup02|7\n");
        assert!(leaks(&s, &["pipetoken"]).is_empty() && s.contains("3 columns (separated by '|')"), "{s}");
        // one secret, one number, wherever it is; two secrets in one cell, each its own
        let s = summary_of("n1.csv", "user,cred,note\nalice,AKIAAAAAAAAAAAAAAAA1,uses AKIAAAAAAAAAAAAAAAA1 daily\nbob,AKIAAAAAAAAAAAAAAAB2,uses AKIAAAAAAAAAAAAAAAB2 daily\n");
        assert!(!s.contains("AKIA") && s.contains("uses [hidden: AWS key 1] daily 1") && s.contains("uses [hidden: AWS key 2] daily 1") && s.contains("cred: text, 2 filled, 2 values: [hidden: AWS key 1] 1, [hidden: AWS key 2] 1"), "{s}");
        let s = summary_of("n4.csv", "k,n\nAKIAAAAAAAAAAAAAAAA1 AKIAAAAAAAAAAAAAAAB2,1\nAKIAAAAAAAAAAAAAAAA1 AKIAAAAAAAAAAAAAAAA1,2\n");
        assert!(s.contains("[hidden: AWS key 1] [hidden: AWS key 2] 1") && s.contains("[hidden: AWS key 1] [hidden: AWS key 1] 1"), "{s}");
        // a log: cells first, then hidden; different keys stay apart, their sums right
        let s = summary_of("awskeys.log", "ts=1 key_id=AKIAAAAAMADEUP000001 amount=10\nts=2 key_id=AKIAAAAAMADEUP000001 amount=20\nts=3 key_id=AKIAAAAAMADEUP000002 amount=5\nts=4 key_id=AKIAAAAAMADEUP000001 amount=30\nts=5 key_id=AKIAAAAAMADEUP000002 amount=7\nts=6 key_id=AKIAAAAAMADEUP000003 amount=100\n");
        assert!(!s.contains("AKIA") && s.contains("amount by key_id: [hidden: AWS key 1] 60, [hidden: AWS key 2] 12, [hidden: AWS key 3] 100 (most)\n"), "{s}");
        // a log's column named as a secret keeps its kind; true and false are shown
        let s = summary_of("app.log", "ts=1 model=a max_token=4096 has_password=true\nts=2 model=b max_token=2048 has_password=false\nts=3 model=a max_token=4096 has_password=true\n");
        assert!(s.contains("max_token: whole numbers, 3 filled, values hidden (secrets)\n") && s.contains("has_password: text, 3 filled, 2 values: false 1, true 2\n"), "{s}");
        // a row with another number of fields in a table with a secret's column: left out whole,
        // the number columns keep their kinds and sums
        let s = summary_of("odd.csv", "id,user,api_key,amount\n1,u1,k1madeup,10\n2,u2,k2madeup,20\n3,u3,k3madeup\n4,u4,k4madeup,40,extra\n");
        assert!(leaks(&s, &["madeup", "extra"]).is_empty() && s.contains("amount: whole numbers, 2 filled; sum 30, smallest 10, largest 20\n") && s.contains("id: whole numbers") || s.contains("id: ids"), "{s}");
        assert!(s.starts_with("== odd.csv: 4 rows, 4 columns (comma-separated), 2 rows with another number of fields (records 4, 5), hidden whole"), "{s}");
        // a log value's escaped quotes stay in it
        let s = summary_of("q2.log", "ts=1 msg=\"user \\\"ann\\\" logged in\" bytes=10\nts=2 msg=\"user \\\"ann\\\" logged out\" bytes=20\nts=3 msg=\"user \\\"ann\\\" logged in\" bytes=30\n");
        assert!(s.contains("msg: text, 3 filled, 2 values: \"user \\\"ann\\\" logged in\" 2, \"user \\\"ann\\\" logged out\" 1\n") || s.contains("msg: text, 3 filled, 2 values: user \"ann\" logged in 2, user \"ann\" logged out 1\n"), "{s}");
        assert!(!s.contains("word1") && s.contains("bytes by msg:"), "{s}");
    }

    #[test]
    fn read_hides_a_secret_column() {
        // a .csv's cells under a secret's name hidden for read, every other byte and line kept
        let text = "user,password,amount\nann,hunter2,10\nbob,\"multi\nline\",20\ncy,true,30\ndee,x9secret,40,extra\n";
        let (h, n) = hide_columns(Path::new("x.csv"), text).unwrap();
        assert_eq!(n, 6, "{h}");
        assert!(!h.contains("hunter2") && !h.contains("multi") && !h.contains("x9secret") && !h.contains("extra") && h.contains("cy,true,30\n"), "{h}");
        assert_eq!(h.lines().count(), text.lines().count(), "{h}");
        assert!(h.starts_with("user,password,amount\nann,[hidden: ") && h.ends_with("\n[hidden: secret],[hidden: secret],[hidden: secret],[hidden: secret]\n"), "{h}");
        // no such column, or not a .csv or .tsv: None
        assert!(hide_columns(Path::new("x.csv"), "a,b\n1,2\n").is_none() && hide_columns(Path::new("x.txt"), text).is_none());
        // a .tsv with Excel's line
        let (h, _) = hide_columns(Path::new("k.tsv"), "sep=\t\nname\tAPI Key\nann\tmadeuptsvkey01\n").unwrap();
        assert!(!h.contains("madeuptsvkey01") && h.starts_with("sep=\t\nname\tAPI Key\nann\t[hidden: "), "{h}");
    }

    #[test]
    fn large_numbers_in_groups_of_three() {
        // from 10,000 up, the whole part grouped; the sign and the decimals kept; words as they are
        for (n, want) in [("9999", "9999"), ("10000", "10,000"), ("36116815", "36,116,815"), ("136558975", "136,558,975"), ("-1234567", "-1,234,567"), ("1365589.75", "1,365,589.75"), ("-12345.006", "-12,345.006"), ("1234.5", "1234.5"), ("0.12345", "0.12345"), ("too large to add up exactly", "too large to add up exactly")] {
            assert_eq!(grouped(n), want, "{n}");
        }
        // a sum keeps every digit: exact, only grouped
        let mut s = Sum::new();
        for d in ["36116815", "0.5", "-0.25"] {
            s.add(Dec::parse(d).unwrap());
        }
        assert_eq!(s.text(), "36,116,815.25");
        // a column of cents by its name (not percents): its sums in whole units too
        for (name, cents) in [("amount_cents", true), ("priceCents", true), ("CENTS", true), ("amount", false), ("percents", false), ("tax_percent_cents", false)] {
            assert_eq!(in_cents(name), cents, "{name}");
        }
        let mut c = Sum::new();
        c.add(Dec::parse("36116815").unwrap());
        assert_eq!((whole_units(&c, true, false), whole_units(&c, true, true), whole_units(&c, false, true)), (" (361,168.15)".to_string(), " (361,168.15 in whole units)".to_string(), String::new()));
        assert_eq!(whole_units(&Sum { int: None, scale: 0 }, true, true), "");
    }

    #[test]
    fn sums_by_category_exact() {
        let csv = "region,product,units,amount_cents\neast,dowel,37,8790\nnorth,easel,28,20052\nnorth,dowel,18,54107\nwest,easel,7,47683\neast,easel,3,1\n";
        let s = summary_of("sales.csv", csv);
        assert_eq!(
            s,
            "== sales.csv: 5 rows, 4 columns (comma-separated)\n\
region: text, 5 filled, 3 values: east 2, north 2, west 1\n\
product: text, 5 filled, 2 values: dowel 2, easel 3\n\
units: whole numbers, 5 filled; sum 93, smallest 3, largest 37\n\
amount_cents: whole numbers, 5 filled; sum 130,633 (1306.33 in whole units), smallest 1, largest 54,107\n\
units by region: east 40, north 46 (most), west 7\n\
amount_cents by region: east 8791 (87.91); north 74,159 (741.59) (most); west 47,683 (476.83)\n\
units by product: dowel 55 (most), easel 38\n\
amount_cents by product: dowel 62,897 (628.97); easel 67,736 (677.36) (most)\n\
counts of product by region: east: dowel 1, easel 1; north: dowel 1, easel 1; west: easel 1\n"
        );
    }

    #[test]
    fn numbers_in_other_forms_said_in_one_line() {
        for (v, want) in [("18,6", Some(',')), ("-3,25", Some(',')), (" 7,5 ", Some(',')), ("0,125", Some(',')), ("1234,567", Some(',')), ("12,5000", Some(',')), ("1.2110e+02", Some('e')), ("1e+05", Some('e')), ("1.5e3", Some('e')), ("2E-3", Some('e')), ("+4,1e2", Some('e'))] {
            assert_eq!(other_number_form(v), want, "{v}");
        }
        // (2026-12-09 review: a comma that may part thousands, and an e-part with neither a
        // fraction nor a sign, as in codes; 1e5 was Some('e') before)
        for v in ["1,234", "12,500", "-3,075", "+950,000", "1e5", "12e4", "3E10", "7e2", "15e1"] {
            assert_eq!(other_number_form(v), None, "{v}");
        }
        for v in ["12", "1.5", "-0.05", "1,2,3", "1,", ",5", "e5", "1.5e", "1e+", "a,b", "", "1,5 mg", "1.2.3", "--1,5"] {
            assert_eq!(other_number_form(v), None, "{v}");
        }
        // (Dec::parse as it was: neither form is a number to it)
        assert!(Dec::parse("18,6").is_none() && Dec::parse("1.2110e+02").is_none());
        let d = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-table-forms", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let both = |name: &str, text: Option<&str>| -> (String, String) {
            let p = match text {
                Some(t) => {
                    let p = d.join(name);
                    std::fs::write(&p, t).unwrap();
                    p
                }
                None => std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("data").join("made_up").join(name),
            };
            (summarize_with(&p, &mut HashMap::new(), true).unwrap(), summarize_with(&p, &mut HashMap::new(), false).unwrap())
        };
        // hb and ldl: most values in those forms, shown as text; city: text; note: one such value
        let csv = "id,hb,ldl,city,note\n1,\"13,2\",\"2,5\",Paris,ok\n2,12.5,\"3,1\",Lyon,\"1,5\"\n3,1.4e+01,\"2,9\",Paris,late\n4,14,\"4,0\",Nice,ok\n5,\"11,8\",\"2,2\",Lyon,ok\n6,\"12,9\",\"3,3\",Paris,redo\n";
        let (on, off) = both("labs.csv", Some(csv));
        let line = "2 columns (hb, ldl) hold numbers written with a decimal comma or in e-notation (as in 13,2; 1.4e+01) and are shown as text: their sums and ranges are not worked out here\n";
        assert_eq!(on.matches(line).count(), 1, "{on}");
        // (after the columns, the rest as without it)
        assert_eq!(on.replace(line, ""), off);
        assert!(on.split(line).next().unwrap().contains("\nnote: text, "), "{on}");
        let (one, _) = both("one.csv", Some("k,v\na,1e+03\nb,2e+03\nc,x\n"));
        assert!(one.contains("1 column (v) holds numbers written in e-notation (as in 1e+03) and is shown as text: its sum and range are not worked out here\n"), "{one}");
        // (2026-12-09 review) amounts with commas parting thousands, and part codes: no line, the
        // same as with the line off
        for (name, text) in [("amounts.csv", "id,amount\n1,\"1,234\"\n2,\"12,500\"\n3,950\n4,\"3,075\"\n"), ("codes.csv", "part,code\na,12e4\nb,3E10\nc,7e2\nd,15e1\n")] {
            let (on, off) = both(name, Some(text));
            assert!(!on.contains("numbers written"), "{on}");
            assert_eq!(on, off);
        }
        // a table with no such column: the same with the line on or off, byte for byte (the
        // fixtures, and the tables of the tests above)
        for (name, text) in [
            ("events.csv", None),
            ("events.tsv", None),
            ("t.csv", Some("name,price,note\n\"Smith, J\",0.1,\"say \"\"hi\"\"\"\nLee,0.2,x\nAli,N/A,\nKim,1.25,y\nRay,2,z\nBo,3,w\nJo,4,v\nAl,5,u\nEd,6,t\nOz,7,s\nIo,8\n")),
            ("g.csv", Some("k,v\na,1\na,2\nb,x\nb,\nc,3\nc,4\nc,5\nd,6\nd,7\ne,8\ne,9\nf,10\nf,11\ng,12\ng,13\nh,14\nh,15\ni,16\ni,17\nj,18\nj,19\n")),
            ("s.csv", Some("a;b\nx;1\ny;2\n")),
        ] {
            let (on, off) = both(name, text);
            assert_eq!(on, off, "{name}");
            assert!(!on.contains("shown as text: "), "{name}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn decimals_quotes_and_odd_rows() {
        // decimals added exactly (0.1 + 0.2 is 0.3), quoted fields with commas and quotes, a row
        // with too few fields, a cell that is not a number, an empty cell
        let csv = "name,price,note\n\"Smith, J\",0.1,\"say \"\"hi\"\"\"\nLee,0.2,x\nAli,N/A,\nKim,1.25,y\nRay,2,z\nBo,3,w\nJo,4,v\nAl,5,u\nEd,6,t\nOz,7,s\nIo,8\n";
        let s = summary_of("t.csv", csv);
        assert!(s.starts_with("== t.csv: 11 rows, 3 columns (comma-separated), 1 row with another number of fields (records 12)\n"), "{s}");
        assert!(s.contains("price: numbers, 10 of 11 filled (not a number: \"N/A\" in record 4, left out of the sums); sum 36.55, smallest 0.1, largest 8\n"), "{s}");
        // (a column whose values are all different gives no sums by it)
        assert!(!s.contains(" by name:"), "{s}");
        assert!(s.contains("name: text, 11 filled, 11 values: Al 1, Ali 1, Bo 1, Ed 1, Io 1, Jo 1, Kim 1, Lee 1, Oz 1, Ray 1, \"Smith, J\" 1\n"), "{s}");
        assert!(s.contains("note: text, 9 filled, 2 empty, 9 values: s 1, say \"hi\" 1, t 1, u 1, v 1, w 1, x 1, y 1, z 1\n"), "{s}");
        // a category with no number in a column: none, not 0
        let g = summary_of("g.csv", "k,v\na,1\na,2\nb,x\nb,\nc,3\nc,4\nc,5\nd,6\nd,7\ne,8\ne,9\nf,10\nf,11\ng,12\ng,13\nh,14\nh,15\ni,16\ni,17\nj,18\nj,19\n");
        assert!(g.contains("v: whole numbers, 19 of 20 filled (not a number: \"x\" in record 4, left out of the sums), 1 empty; sum 190, smallest 1, largest 19\n"), "{g}");
        assert!(g.contains("v by k: a 3, b none, c 12, d 13, e 17, f 21, g 25, h 29, i 33, j 37 (most)\n"), "{g}");
        // semicolons and tabs by the header
        assert!(summary_of("s.csv", "a;b\nx;1\ny;2\n").contains("(semicolon-separated)"));
        assert!(summary_of("t.tsv", "a\tb\nx\t1\ny\t2\n").contains("b: whole numbers, 2 filled; sum 3, smallest 1, largest 2\n"));
        assert_eq!(Dec::parse("-0.05").unwrap().text(), "-0.05");
        assert!(Dec::parse("1e5").is_none() && Dec::parse(".").is_none() && Dec::parse("").is_none());
    }

    #[test]
    fn a_log_of_key_values() {
        let log = "2025-01-01T00:00:01 INFO req=0001 GET /a status=200 ms=5\n\
2025-01-01T00:00:02 ERROR req=0002 POST /b status=500 ms=7\n\
2025-01-01T00:00:03 INFO req=0003 GET /a status=200 ms=6\n\
2025-01-01T00:00:04 ERROR req=0004 GET /a status=503 ms=9\n\
2025-01-01T00:00:05 INFO req=0005 POST /b status=200 ms=4 and some words of a message\n";
        let s = summary_of("app.log", log);
        assert!(s.starts_with("== app.log: 5 rows, 7 columns (a log: its words by place and its key=value words)\n"), "{s}");
        // the plain words by place, named by what they hold; a message's words left out
        // (a few values all listed; many all different: the first and the last)
        assert!(s.contains("\ntime: text, 5 filled, 5 values: 2025-01-01T00:00:01 1, 2025-01-01T00:00:02 1,") && s.contains("\nlevel: text, 5 filled, 2 values: ERROR 2, INFO 3\n") && s.contains("\nmethod: text") && s.contains("\npath: text, 5 filled, 2 values: /a 3, /b 2\n") && !s.contains("message"), "{s}");
        // an id; a code as a category; an amount summed by each category
        assert!(s.contains("\nreq: ids, 5 filled, all different; first 0001, last 0005\n") && s.contains("\nstatus: whole numbers, 5 filled, 3 values: 200 3, 500 1, 503 1\n"), "{s}");
        assert!(s.contains("\nms: whole numbers, 5 filled; sum 31, smallest 4, largest 9\n") && s.contains("\nms by path: /a 20 (most), /b 11\n") && !s.contains("\nstatus by") && !s.contains("\nreq by"), "{s}");
        // the counts of one category by another: the 5xx of each path
        assert!(s.contains("\ncounts of status by path: /a: 200 2, 503 1; /b: 200 1, 500 1\n"), "{s}");
        assert!(s.contains("\ncounts of status by level: ERROR: 500 1, 503 1; INFO: 200 3\n"), "{s}");
    }

    #[test]
    fn many_values_the_most_common() {
        let mut csv = String::from("id,city\n");
        for i in 0..100 {
            csv.push_str(&format!("{i},{}\n", if i % 3 == 0 { "Paris".to_string() } else { format!("town{i}") }));
        }
        let s = summary_of("c.csv", &csv);
        assert!(s.contains("city: text, 100 filled, 67 different values; the most common: Paris (34), town1 (1)"), "{s}");
        assert!(s.contains("id: ids, 100 filled, all different; first 0, last 99\n") && !s.contains(" by city:") && !s.contains("id by"), "{s}");
    }
}
