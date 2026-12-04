//! `fewer parts FILE... "JOB"` (1.2.19, "the librarian"): the parts of files a job asks about,
//! so that a helper does not read every line of every file to find a few facts. For each file:
//! whole and numbered, every top-level block (a function, a class, a top-level statement) that
//! holds one of the job's terms, and one line naming the definitions left out, with how to read
//! the file whole. The job's terms are its own names (RATE, settle_batch, archive(), MaxBatch)
//! and the code a few of its plain words stand for (divide: `/`, `%`, divmod; zero: `== 0`,
//! `!= 0`; raise: raise, throw, except, catch; import). No model: exact lines only, and it says
//! what it left out. A file with none of the terms is shown whole (nothing is guessed away), and
//! a job with no terms at all gives every file whole.

use std::ffi::OsString;
use std::path::Path;

/// The plain words of a job and the code they stand for (a word matches by its start: "divid"
/// is divide, divides, dividing, divided, divider).
const CONCEPTS: [(&[&str], &[&str]); 5] = [
    (&["divid", "division", "quotient", "divisor"], &["/", "%", "divmod("]),
    (&["zero"], &["== 0", "!= 0", "== 0.0"]),
    (&["raise", "exception", "throw", "error handling"], &["raise ", "throw ", "except", "catch"]),
    (&["import"], &["import ", "require("]),
    (&["todo", "fixme"], &["TODO", "FIXME"]),
];

/// A block past this many lines that holds a term is shown by its inner blocks that hold one
/// (a class with many methods), its first line kept.
const BIG_BLOCK: u64 = 120;

/// The job's terms: its names (matched as whole words) and the code its plain words stand for
/// (matched anywhere in a line).
#[derive(Debug, Default, PartialEq)]
pub struct Terms {
    pub names: Vec<String>,
    pub code: Vec<&'static str>,
}

impl Terms {
    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && self.code.is_empty()
    }

    /// Whether a line holds one of the terms (a name as a whole word; code outside quoted text and
    /// a `#` comment: `"/".join(parts)` divides nothing).
    fn holds(&self, line: &str) -> bool {
        let code = code_of(line);
        self.code.iter().any(|c| code.contains(c)) || self.names.iter().any(|n| has_word(line, n))
    }

    /// The terms as the view names them.
    fn said(&self) -> String {
        self.names.iter().map(String::as_str).chain(self.code.iter().copied()).collect::<Vec<_>>().join(", ")
    }
}

/// The terms of a job's text: names (a word with an underscore, in capitals, in camelCase, or
/// followed by "()"; not a file's name or path) and the code of its plain words (CONCEPTS).
pub fn terms_of(job: &str) -> Terms {
    let mut t = Terms::default();
    let lower = job.to_lowercase();
    for (words, code) in CONCEPTS {
        if words.iter().any(|w| lower.split(|c: char| !c.is_alphanumeric()).any(|x| x.starts_with(w)) || (w.contains(' ') && lower.contains(w))) {
            for c in code {
                if !t.code.contains(c) {
                    t.code.push(c);
                }
            }
        }
    }
    for token in job.split_whitespace() {
        // (a path or a file's name is the job's file, not a term)
        // (a sentence's full stop is not part of a name: "calls archive().")
        let bare = token.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '(' && c != ')' && c != '.' && c != '/').trim_end_matches('.');
        if bare.contains('/') || bare.contains('.') && !bare.ends_with("()") && bare.rsplit('.').next().is_some_and(|e| e.len() <= 4 && e.chars().all(|c| c.is_ascii_alphabetic())) {
            continue;
        }
        let word: String = bare.trim_end_matches("()").chars().filter(|c| c.is_alphanumeric() || *c == '_').collect();
        if word.chars().count() < 2 || word.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            continue;
        }
        let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
        let capitals = letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase());
        let camel = word.chars().zip(word.chars().skip(1)).any(|(a, b)| a.is_lowercase() && b.is_uppercase());
        let called = bare.ends_with("()");
        if (word.contains('_') || capitals || camel || called) && !t.names.contains(&word) {
            t.names.push(word);
        }
    }
    t
}

/// A line's code: its quoted text ('...', "...", `...`, a backslash's next character kept in
/// them) left out, and what follows a `#` outside them.
fn code_of(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut quote: Option<char> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == '\\' {
                    chars.next();
                } else if c == q {
                    quote = None;
                }
            }
            None if c == '\'' || c == '"' || c == '`' => quote = Some(c),
            None if c == '#' => break,
            None => out.push(c),
        }
    }
    out
}

/// Whether `line` holds `word` as a whole word (no letter, digit or underscore either side).
fn has_word(line: &str, word: &str) -> bool {
    let is_id = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(word).any(|(i, _)| {
        let before = line[..i].chars().next_back();
        let after = line[i + word.len()..].chars().next();
        !before.is_some_and(is_id) && !after.is_some_and(is_id)
    })
}

/// One file's parts for `terms`: (the view, whether any of its lines holds a term). A file with
/// none is given whole.
fn file_parts(path: &Path, shown_as: &str, terms: &Terms) -> Result<(String, bool), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{shown_as}: {e}"))?;
    let text = String::from_utf8_lossy(&bytes);
    let text = crate::secrets::hide_str(&text, &crate::secrets::store_extras());
    let lines: Vec<&str> = text.lines().collect();
    let n = lines.len();
    let numbered = |from: usize, to: usize| (from..to.min(n)).map(|i| if lines[i].is_empty() { format!("{}\n", i + 1) } else { format!("{} {}\n", i + 1, lines[i]) }).collect::<String>();
    let hit = |from: u64, to: u64| (from..=to).any(|l| lines.get(l as usize - 1).is_some_and(|x| terms.holds(x)));
    if terms.is_empty() || !lines.iter().any(|l| terms.holds(l)) {
        let why = if terms.is_empty() { "the job names no term" } else { "none of the job's terms in it" };
        return Ok((format!("== {shown_as} ({n} lines; {why}: whole)\n{}", numbered(0, n)), false));
    }
    let items = crate::outline::outline(&bytes, crate::outline::kind_of(shown_as));
    let top: Vec<&crate::outline::Item> = items.iter().filter(|i| i.depth == 0).collect();
    // (the lines to show, as ranges from 1; the definitions left out, by their first line)
    let mut keep: Vec<(u64, u64)> = Vec::new();
    let mut left: Vec<String> = Vec::new();
    for item in &top {
        if !hit(item.line, item.end) {
            left.push(name_of(&item.text));
            continue;
        }
        if item.end - item.line + 1 <= BIG_BLOCK {
            keep.push((item.line, item.end));
            continue;
        }
        // (a big block: its first line and the inner blocks that hold a term)
        keep.push((item.line, item.line));
        let inner: Vec<&crate::outline::Item> = items.iter().filter(|i| i.depth == 1 && i.line > item.line && i.end <= item.end).collect();
        for i in &inner {
            if hit(i.line, i.end) {
                keep.push((i.line, i.end));
            } else {
                left.push(name_of(&i.text));
            }
        }
        if inner.is_empty() {
            keep.push((item.line + 1, item.end));
        }
    }
    // (top-level lines outside every definition: those that hold a term, as RATE = 245)
    for (i, l) in lines.iter().enumerate() {
        let at = i as u64 + 1;
        if !top.iter().any(|t| at >= t.line && at <= t.end) && terms.holds(l) {
            keep.push((at, at));
        }
    }
    keep.sort();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (a, b) in keep {
        match merged.last_mut() {
            Some((_, end)) if a <= *end + 1 => *end = (*end).max(b),
            _ => merged.push((a, b)),
        }
    }
    let shown: u64 = merged.iter().map(|(a, b)| b - a + 1).sum();
    let mut out = format!("== {shown_as} ({n} lines; the parts with the job's terms: {shown} lines; the rest: fewer read {shown_as})\n");
    let mut last = 0u64;
    for (a, b) in &merged {
        if *a > last + 1 {
            out.push_str(&format!("({}-{}: not shown)\n", last + 1, a - 1));
        }
        out.push_str(&numbered(*a as usize - 1, *b as usize));
        last = *b;
    }
    if (last as usize) < n {
        out.push_str(&format!("({}-{n}: not shown)\n", last + 1));
    }
    if !left.is_empty() {
        out.push_str(&format!("left out, none of the job's terms in them: {}\n", left.join(", ")));
    }
    Ok((out, true))
}

/// A definition's name from its line (`def share_l01(total, parts):` → share_l01).
fn name_of(line: &str) -> String {
    let words: Vec<&str> = line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '!')).filter(|w| !w.is_empty()).collect();
    let skip = ["pub", "export", "default", "async", "static", "public", "private", "protected", "fn", "def", "class", "struct", "enum", "trait", "impl", "mod", "interface", "type", "func", "function", "const", "let", "var"];
    words.iter().find(|w| !skip.contains(w)).map(|w| w.to_string()).unwrap_or_else(|| line.trim().chars().take(40).collect())
}

/// The parts of `files` for `job`, within `max` characters: (the view, whether every file was
/// shown, whole or in parts, within it). A file past what is left is named, with how to read it.
pub fn parts_view(files: &[OsString], job: &str, max: usize) -> (String, bool) {
    let terms = terms_of(job);
    let mut out = if terms.is_empty() { String::new() } else { format!("fewer parts: the job's terms: {}\n", terms.said()) };
    let mut all = true;
    for f in files {
        let shown_as = f.to_string_lossy().into_owned();
        let view = match file_parts(Path::new(f), &shown_as, &terms) {
            Ok((v, _)) => v,
            Err(e) => format!("== {e}\n"),
        };
        if out.len() + view.len() > max {
            all = false;
            out.push_str(&format!("== {shown_as}: not shown, past this view's room (fewer parts {shown_as} \"...\")\n"));
            continue;
        }
        out.push_str(&view);
    }
    (out, all)
}

/// `fewer parts FILE... "JOB"`.
pub fn cmd_parts(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    if words.is_empty() || words.iter().any(|w| w == "-h" || w == "--help") || words.len() < 2 {
        let usage = "usage: fewer parts FILE... \"THE JOB\"\nThe parts of the files the job asks about: each block (a function, a class, a top-level line) that holds\nthe job's terms, whole and numbered, its own names and the code its plain words stand for (divide: /, %;\nzero: == 0; raise; import); the definitions left out named. A file with none of them is shown whole.\nAll of a file: fewer read FILE.";
        if words.iter().any(|w| w == "-h" || w == "--help") {
            println!("{usage}");
            return 0;
        }
        eprintln!("{usage}");
        return 2;
    }
    let (files, job) = words.split_at(words.len() - 1);
    let files: Vec<OsString> = files.iter().map(OsString::from).collect();
    let (view, _) = parts_view(&files, &job[0], 28_000);
    print!("{view}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jobs_terms_are_its_names_and_the_code_its_words_stand_for() {
        let t = terms_of("Read ledger/l01.py and ledger/l02.py whole and report every function that divides by a value without first checking that the value is not zero, the RATE of ledger/l04.py, the OWNER, and which module defines settle_batch() and calls archive().");
        assert_eq!(t.names, ["RATE", "OWNER", "settle_batch", "archive"]);
        assert!(t.code.contains(&"/") && t.code.contains(&"== 0"));
        // (no term: a plain job)
        assert!(terms_of("Read these files and tell me what they do.").is_empty());
        // (camelCase and a call; a file's name is not one)
        assert_eq!(terms_of("Where is maxBatch set, and who calls retry_policy() in main.go?").names, ["maxBatch", "retry_policy"]);
    }

    #[test]
    fn a_file_gives_the_blocks_with_the_terms_and_names_the_rest() {
        let d = std::env::temp_dir().join(format!("fewer-parts-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("l01.py");
        let body = "\"\"\"ledger.l01\"\"\"\nimport math\n\nRATE = 245\nOWNER = 'Dana'\n\n\ndef share(total, parts):\n    if parts == 0:\n        return 0\n    return total / parts\n\n\ndef scale(v, k):\n    return v * k + 1\n\n\ndef join(parts):\n    return \"a/b:\" + \"/\".join(parts)  # a / in quotes, and in a comment\n\n\ndef settle_batch(rows):\n    return [r for r in rows]\n";
        std::fs::write(&f, body).unwrap();
        let files = [OsString::from(&f)];
        let (view, all) = parts_view(&files, "every function that divides without checking for zero; the RATE; who defines settle_batch()", 28_000);
        assert!(all, "{view}");
        // (the dividing function whole, RATE, settle_batch; scale named as left out)
        for want in ["4 RATE = 245\n", "8 def share(total, parts):\n", "11     return total / parts\n", "22 def settle_batch(rows):\n", "left out, none of the job's terms in them: scale, join\n"] {
            assert!(view.contains(want), "{want}: {view}");
        }
        assert!(!view.contains("return v * k + 1"), "{view}");
        // (a job with none of the file's terms: the file whole)
        let (view, _) = parts_view(&files, "where is maxRetries used", 28_000);
        assert!(view.contains("none of the job's terms in it: whole") && view.contains("return v * k + 1"), "{view}");
        // (past the room: named, with how to read it)
        let (view, all) = parts_view(&files, "the RATE", 30);
        assert!(!all && view.contains("not shown, past this view's room"), "{view}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
