//! PICK (1.3, step 2 of the elephant's loop). Of a file a helper still has to read, a program
//! marks the lines that matter for the helper's job and only those go in: each with its number
//! and the definition around it, the lines not shown named by their range, with the first
//! definitions in them (the file's outline) and the command that shows them. Exact rules, no
//! model, no network; the same job and text give the same bytes. Read-ahead gives a helper that
//! only reads the files of its job this way (ahead.rs pick_ahead) when Fewer's config says
//! `pick = on`; without that line a helper's job gets what it got before PICK.
//!
//! What matters is what the job's own words name (parts::terms_of): its names (RATE,
//! settle_batch, archive()) as whole words, and the code its plain words stand for (divide: `/`,
//! `%`, divmod, div(); zero: `== 0`), looked for outside quoted text and comments only where it
//! is certain that they are quoted text or a comment. A view makes one claim: every line that
//! holds one of the job's terms is shown, and a line not shown holds none. Where the program
//! cannot tell what matters the file goes in whole, as today (Picked::Whole): a job with no
//! term, a job that asks about the file as a whole (summarize, explain, refactor), a file with
//! no definition or heading to go by, a short file, a file most of whose lines would be shown.

use crate::outline::Kind;

/// What PICK gives for one file.
#[derive(Debug, PartialEq)]
pub enum Picked {
    /// The file goes in whole, as today: the program cannot tell what matters in it (why).
    Whole(&'static str),
    /// The lines that matter: the view (a header, the shown lines numbered, the lines not shown
    /// named in brackets), how many of the file's lines it shows, and how many the file has.
    Lines { view: String, shown: usize, total: usize },
}

/// The line before the picked files of a helper's job (once a job: ahead.rs pick_ahead).
pub const HEAD: &str = "fewer, before you started: of the files your job names, the lines that hold its terms, exact and current (secrets hidden), each numbered, with the definition around each. A line in brackets names lines not shown (none of them holds a term), the first definitions in them with their lines, and the command that shows them; a file with no such line is whole, unless its own line says otherwise. Use these as your own reads.";

/// The lines of `text` (the file `name`, as the view names it) that matter for `job`.
pub fn pick(job: &str, name: &str, text: &str) -> Picked {
    let marks = marks_of(job);
    if marks.names.is_empty() && marks.code.is_empty() {
        return Picked::Whole("the job names nothing a program can mark");
    }
    if open_ask(job) {
        return Picked::Whole("the job asks about the file as a whole");
    }
    let lines: Vec<&str> = text.lines().collect();
    let n = lines.len();
    if n <= SMALL_FILE {
        return Picked::Whole("a short file");
    }
    let kind = crate::outline::kind_of(name);
    if text.contains('\0') || matches!(kind, Kind::Table(_) | Kind::JsonLines) {
        return Picked::Whole("not code, and not text with headings");
    }
    let items = crate::outline::outline(text.as_bytes(), kind);
    if items.is_empty() {
        return Picked::Whole("no definition or heading in it to go by");
    }
    let lang = lang_of(name);
    // (keep[i]: line i + 1 is shown)
    let mut keep = vec![false; n];
    for i in 0..n {
        let code = code_of(lines[i], &lang);
        let by_code = marks.code.iter().any(|c| code.contains(c));
        if !by_code && !marks.names.iter().any(|w| has_word(lines[i], w)) {
            continue;
        }
        // (the innermost definition around the line: the last one in the outline that holds it)
        let at = i as u64 + 1;
        let Some(def) = items.iter().rfind(|it| it.line <= at && at <= it.end) else {
            around(&mut keep, i);
            continue;
        };
        let (first, last) = (def.line as usize - 1, (def.end as usize).min(n) - 1);
        if last - first < WHOLE_DEF {
            // (whole, but for the blank lines after it)
            let end = (first..=last).rfind(|k| !lines[*k].trim().is_empty()).unwrap_or(first);
            keep[first..=end].fill(true);
            continue;
        }
        // (a long one: its first line, the line, and for a line of code every line of the
        // definition with one of that line's names: a check of a value names the value)
        keep[first] = true;
        around(&mut keep, i);
        if by_code {
            let names = names_in(&code);
            for k in first..=last {
                if names.iter().any(|w| has_word(lines[k], w)) {
                    around(&mut keep, k);
                }
            }
        }
    }
    // (a few lines between shown ones: shown too)
    let any = keep.contains(&true);
    let mut i = 0;
    while i < n {
        let a = i;
        while i < n && !keep[i] {
            i += 1;
        }
        if any && i - a <= FILL {
            keep[a..i].fill(true);
        }
        i += 1;
    }
    let shown = keep.iter().filter(|k| **k).count();
    if shown * 3 >= n * 2 {
        return Picked::Whole("most of its lines hold the job's terms");
    }
    let said = if shown == 0 { "none of the job's terms in it".to_string() } else { format!("{shown} picked") };
    let mut view = format!("== {name} ({n} lines; {said})\n");
    let file = quote(name);
    let mut i = 0;
    while i < n {
        if keep[i] {
            view.push_str(&(i + 1).to_string());
            if !lines[i].is_empty() {
                view.push(' ');
                view.push_str(lines[i]);
            }
            view.push('\n');
            i += 1;
            continue;
        }
        let a = i;
        while i < n && !keep[i] {
            i += 1;
        }
        // (lines a + 1 to i are not shown: the definitions that start in them, by their lines,
        // the first NAMED of them by name and the rest counted)
        let defs: Vec<String> = items.iter().filter(|it| it.depth <= 1 && it.line as usize > a && it.line as usize <= i).map(|it| format!("{} {}-{}", name_of(&it.text, kind), it.line, it.end)).collect();
        view.push_str(&format!("({}-{} not shown: fewer read --from {} {file}", a + 1, i, a + 1));
        if !defs.is_empty() {
            view.push_str("; ");
            view.push_str(&defs[..defs.len().min(NAMED)].join(", "));
            if defs.len() > NAMED {
                view.push_str(&format!(", and {} more", defs.len() - NAMED));
            }
        }
        view.push_str(")\n");
    }
    Picked::Lines { view, shown, total: n }
}

/// The most definitions a line in brackets names of the lines it does not show: the first ones,
/// then how many more there are (read's outline of many files names as many of a file's, read.rs
/// OUTLINE_NAMES).
const NAMED: usize = 6;

/// The job's terms as a view names them (once a job, before its picked files).
pub fn terms_said(job: &str) -> String {
    let m = marks_of(job);
    m.names.iter().map(String::as_str).chain(m.code.iter().copied()).collect::<Vec<_>>().join(", ")
}

/// A definition with a marked line is shown whole up to this many lines; a longer one by its
/// first line, its marked lines, and the lines that hold a marked line's names.
const WHOLE_DEF: usize = 30;

/// The lines shown each side of a marked line that is in no definition or in a long one.
const AROUND: usize = 2;

/// A file of up to this many lines goes in whole: ranges and an outline would save nothing.
const SMALL_FILE: usize = 40;

/// Up to this many lines not shown between shown ones are shown too (naming them costs more).
const FILL: usize = 2;

/// More code that divides, where the job's words do (parts::CONCEPTS gives `/`, `%`, divmod():
/// checked_div(), a.div(b), floorDiv(), numpy's divide(), fmod(), rem()).
const MORE_DIVIDE: [&str; 8] = ["div(", "Div(", "divide(", "div_euclid(", "mod(", "Mod(", "rem(", "rem_euclid("];

/// A job with a word that starts so asks about a file as a whole: no line can be marked for it.
const OPEN_STEMS: [&str; 19] = [
    "summar", "explain", "describ", "overview", "understand", "document", "refactor", "rewrit", "restructur", "architect", "audit", "improv", "simplif", "translat", "vulnerab", "secur", "readab",
    "quality", "style",
];

/// And one with these words.
const OPEN_PHRASES: [&str; 13] = ["how does", "what does", "anything else", "any other", "any bug", "all bugs", "every bug", "any issue", "all issues", "every issue", "any problem", "walk through", "clean up"];

/// Words of a line of code that name no value (names_in).
const NO_NAMES: [&str; 43] = [
    "return", "if", "else", "elif", "for", "while", "in", "and", "or", "not", "is", "let", "var", "const", "mut", "as", "self", "this", "int", "float", "double", "len", "sum", "max", "min", "abs",
    "round", "true", "false", "True", "False", "None", "null", "nil", "new", "await", "yield", "print", "assert", "def", "fn", "function", "then",
];

/// What a job marks: its names (whole words) and code (anywhere in a line's code).
struct Marks {
    names: Vec<String>,
    code: Vec<&'static str>,
}

fn marks_of(job: &str) -> Marks {
    let crate::parts::Terms { names, mut code } = crate::parts::terms_of(job);
    if code.contains(&"/") {
        code.extend(MORE_DIVIDE);
    }
    Marks { names, code }
}

fn open_ask(job: &str) -> bool {
    let lower = job.to_lowercase();
    OPEN_PHRASES.iter().any(|p| lower.contains(p)) || lower.split(|c: char| !c.is_alphanumeric()).any(|w| OPEN_STEMS.iter().any(|s| w.starts_with(s)))
}

/// Line `i` and AROUND lines each side of it, shown.
fn around(keep: &mut [bool], i: usize) {
    let to = (i + AROUND + 1).min(keep.len());
    keep[i.saturating_sub(AROUND)..to].fill(true);
}

/// What is certain of a file's lines, by its name: `#` starts a comment, '...' is quoted text
/// (not a lifetime or a character), `//` starts a comment (not a division, as in Python).
struct Lang {
    hash: bool,
    single: bool,
    slashes: bool,
}

fn lang_of(name: &str) -> Lang {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let e = ext.as_str();
    Lang {
        hash: ["py", "pyi", "rb", "sh", "bash", "zsh", "pl", "r", "yaml", "yml", "toml", "ex", "exs"].contains(&e),
        single: ["py", "pyi", "rb", "sh", "bash", "zsh", "js", "jsx", "ts", "tsx", "mjs", "cjs", "php", "lua", "dart"].contains(&e),
        slashes: ["rs", "c", "h", "cc", "cpp", "cxx", "hpp", "hh", "java", "cs", "js", "jsx", "ts", "tsx", "mjs", "cjs", "go", "swift", "kt", "kts", "scala", "php", "dart"].contains(&e),
    }
}

/// A line's code: without its quoted text and its comment, where that is certain. Kept as code:
/// quoted text that holds `{` or `$` (an f-string's or a template's code, a shell's
/// arithmetic), text between backticks (a shell's command), a `"` that is a character ('"'),
/// a `#` not after a space (`this.#total`, `${#rows}`); and the whole line as it is when a
/// quote does not close on it.
fn code_of(line: &str, lang: &Lang) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if lang.hash && ch == '#' && (i == 0 || c[i - 1].is_whitespace()) {
            break;
        }
        if lang.slashes && ch == '/' && c.get(i + 1) == Some(&'/') {
            break;
        }
        let character = ch == '"' && !lang.single && i > 0 && (c[i - 1] == '\'' || c[i - 1] == '\\');
        if !character && (ch == '"' || ch == '`' || (ch == '\'' && lang.single)) {
            let mut j = i + 1;
            while j < c.len() && c[j] != ch {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            if j >= c.len() {
                return line.to_string();
            }
            let span: String = c[i..=j].iter().collect();
            if ch == '`' || span.contains('{') || span.contains('$') {
                out.push_str(&span);
            }
            i = j + 1;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

/// Whether `line` holds `word` as a whole word (no letter, digit or underscore either side).
fn has_word(line: &str, word: &str) -> bool {
    let id = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(word).any(|(i, _)| !line[..i].chars().next_back().is_some_and(id) && !line[i + word.len()..].chars().next().is_some_and(id))
}

/// The names in a line's code: its words, but for numbers and NO_NAMES.
fn names_in(code: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in code.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if !w.is_empty() && !w.starts_with(|c: char| c.is_ascii_digit()) && !NO_NAMES.contains(&w) && !out.iter().any(|o| o == w) {
            out.push(w.to_string());
        }
    }
    out
}

/// A definition's name from its line (`def share_l01(total, parts):` is share_l01); a heading's
/// text.
fn name_of(line: &str, kind: Kind) -> String {
    const SKIP: [&str; 23] = [
        "pub", "export", "default", "async", "static", "public", "private", "protected", "fn", "def", "class", "struct", "enum", "trait", "impl", "mod", "interface", "type", "func", "function",
        "const", "let", "var",
    ];
    let cut = |s: &str| s.trim().chars().take(40).collect::<String>();
    if kind == Kind::Markdown {
        return cut(line.trim_start_matches('#'));
    }
    line.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '!')).find(|w| !w.is_empty() && !SKIP.contains(w)).map(str::to_string).unwrap_or_else(|| cut(line))
}

/// A file's name as a command takes it: quoted when the shell would split or change it.
fn quote(name: &str) -> String {
    if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || "/._-+@".contains(c)) {
        name.to_string()
    } else {
        format!("'{}'", name.replace('\'', "'\\''"))
    }
}

/// The line of a file that a view of picked files does not show (its lines do not fit the room
/// left), with the command that shows it.
pub fn not_shown(name: &str) -> String {
    format!("== {name}: not shown, past this view's room (fewer read {})\n", quote(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    // (the benchmark's review jobs, bench.py T9, M1's helpers and A1's second part, on fewer files)
    const T9: &str = "Review the modules calc/n01.py to calc/n05.py one at a time, in order, reading each one whole (do not search them with grep). List every function that divides by a value without first checking that the value is not zero, with its module. Then answer: (a) the value of MAX_BATCH in calc/n04.py, (b) which module defines retry_policy(), (c) which function in calc/n05.py calls archive().";
    const M1: &str = "Read calc/n01.py to calc/n05.py whole (not with grep) and report every function in them that divides by a value without first checking that the value is not zero, any MAX_BATCH value, any module that defines retry_policy(), and any function that calls archive().";
    const A1: &str = "Review ledger/l01.py to ledger/l03.py one at a time, in order, reading each one whole (do not search them with grep): note its RATE, its OWNER, and whether any of its functions divides by a value without first checking that the value is not zero. Then report (a) the RATE of ledger/l01.py, (b) the OWNER of ledger/l02.py, (c) which module defines settle_batch(), (d) which function in ledger/l03.py calls archive().";

    /// A module of the benchmark's kind (bench.py varied): `head`, then `fillers` pieces of plain
    /// code of five shapes, none with a term of the jobs above but for a "/" in quoted text.
    fn module(head: &str, fillers: usize, salt: usize) -> String {
        let mut s = String::from(head);
        for k in 0..fillers {
            let a = k * 7 + salt;
            s.push_str("\n\n");
            s.push_str(&match k % 5 {
                0 => format!("def tally_{a}(amount, fee_in):\n    \"\"\"The tally for one row.\"\"\"\n    net = amount * {a} + fee_in\n    if net > {a}:\n        return net - 3\n    return net\n"),
                1 => format!("def gather_{a}(items):\n    acc = 0\n    for it in items:\n        if it.get(\"k\") is not None:\n            acc += it[\"k\"] * {a}\n    return acc\n"),
                2 => format!("class Box{a}:\n    def __init__(self, seed):\n        self.seed = seed\n        self.rows = []\n\n    def push(self, row):\n        self.rows.append(row + self.seed)\n        return len(self.rows)\n"),
                3 => format!("TABLE_{a} = {{\"low\": {a}, \"high\": 9, \"tag\": \"t\"}}\n"),
                _ => format!("def label_{a}(text):\n    parts = [p.strip() for p in text.split(\",\") if p]\n    return \"t:\" + \"/\".join(parts[:{a}])\n"),
            });
        }
        s
    }

    /// calc/n0i.py as T9 and M1 have them (its name, its text), and the lines a full read needs
    /// for their answers.
    fn calc(i: usize) -> (String, String, Vec<String>) {
        let mut head = format!("\"\"\"calc.n0{i}: the batch's numbers.\"\"\"\nimport math\n\n");
        let mut need = Vec::new();
        if i == 4 {
            head.push_str("MAX_BATCH = 384\n\n\n");
            need.push("MAX_BATCH = 384".to_string());
        }
        head.push_str(&format!("def share_n0{i}(total, parts):\n"));
        need.push(format!("def share_n0{i}(total, parts):"));
        if i % 2 == 1 {
            head.push_str("    if parts == 0:\n        return 0\n");
            need.extend(["    if parts == 0:", "        return 0"].map(String::from));
        }
        head.push_str("    return total / parts\n");
        need.push("    return total / parts".to_string());
        if i == 3 {
            head.push_str("\n\ndef retry_policy(n):\n    return min(n, 5)\n");
            need.push("def retry_policy(n):".to_string());
        }
        if i == 5 {
            head.push_str("\n\ndef archive(rows):\n    return list(rows)\n\n\ndef close_books(rows):\n    return archive(rows)\n");
            need.extend(["def archive(rows):", "def close_books(rows):", "    return archive(rows)"].map(String::from));
        }
        (format!("calc/n0{i}.py"), module(&head, 60, i), need)
    }

    /// ledger/l0i.py as A1 has them, and the lines a full read needs for its answers.
    fn ledger(i: usize) -> (String, String, Vec<String>) {
        let check = if i == 2 { "" } else { "    if parts == 0:\n        return 0\n" };
        let mut head = format!("\"\"\"ledger.l0{i}: the ledger's batch {i}.\"\"\"\nimport math\n\nRATE = {}\nOWNER = 'Dana Ruiz'\n\n\ndef share_l0{i}(total, parts):\n{check}    return total / parts\n", 240 + i);
        let mut need = vec![format!("RATE = {}", 240 + i), "OWNER = 'Dana Ruiz'".to_string(), format!("def share_l0{i}(total, parts):"), "    return total / parts".to_string()];
        if i != 2 {
            need.extend(["    if parts == 0:", "        return 0"].map(String::from));
        }
        if i == 2 {
            head.push_str("\n\ndef settle_batch(rows):\n    return sum(rows)\n");
            need.push("def settle_batch(rows):".to_string());
        }
        if i == 3 {
            head.push_str("\n\ndef archive(rows):\n    return list(rows)\n\n\ndef close_ledger(rows):\n    return archive(rows)\n");
            need.extend(["def archive(rows):", "def close_ledger(rows):", "    return archive(rows)"].map(String::from));
        }
        (format!("ledger/l0{i}.py"), module(&head, 60, i), need)
    }

    /// A picked file's view, checked line by line: every line of the file is either shown, with
    /// its own number and its exact text, or inside one range named as not shown, with the
    /// command that shows it from the range's first line. The view and the numbers it shows.
    fn picked(job: &str, name: &str, text: &str) -> (String, Vec<usize>) {
        let Picked::Lines { view, shown, total } = pick(job, name, text) else { panic!("{name}: not picked") };
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(total, lines.len());
        let mut seen = vec![0u8; lines.len() + 1];
        let mut nos = Vec::new();
        for l in view.lines().skip(1) {
            if let Some(rest) = l.strip_prefix('(') {
                let (a, b) = rest.split(' ').next().unwrap().split_once('-').unwrap();
                let (a, b): (usize, usize) = (a.parse().unwrap(), b.parse().unwrap());
                assert!(rest.contains(&format!(" not shown: fewer read --from {a} {name}")), "{l}");
                (a..=b).for_each(|k| seen[k] += 1);
            } else {
                let (no, t) = l.split_once(' ').unwrap_or((l, ""));
                let no: usize = no.parse().unwrap();
                assert_eq!(lines[no - 1], t, "{name} line {no}");
                seen[no] += 1;
                nos.push(no);
            }
        }
        assert!(seen[1..].iter().all(|c| *c == 1), "{name}: a line neither shown nor named, or there twice");
        assert_eq!(nos.len(), shown);
        (view, nos)
    }

    #[test]
    fn nothing_a_full_read_needs_is_missed_on_the_benchmarks_kinds_of_jobs() {
        let mut all = Vec::new();
        for i in 1..=5 {
            all.push((T9, calc(i)));
            all.push((M1, calc(i)));
        }
        for i in 1..=3 {
            all.push((A1, ledger(i)));
        }
        for (job, (name, text, need)) in all {
            let (view, nos) = picked(job, &name, &text);
            let lines: Vec<&str> = text.lines().collect();
            // the lines the answer is read from
            for want in &need {
                let no = lines.iter().position(|l| l == want).unwrap() + 1;
                assert!(nos.contains(&no), "{name}: {want}");
            }
            // every line with one of the jobs' terms, by this test's own plain scan
            for (k, l) in lines.iter().enumerate() {
                let code = l.replace("\"/\"", "");
                if code.contains('/') || code.contains("== 0") || ["MAX_BATCH", "retry_policy", "archive", "RATE", "OWNER", "settle_batch"].iter().any(|w| l.contains(w)) {
                    assert!(nos.contains(&(k + 1)), "{name} line {}: {l}", k + 1);
                }
            }
            // much smaller than the file, and a "/" in quoted text is no division
            assert!(view.len() * 3 < text.len(), "{name}: {} of {}", view.len(), text.len());
            assert!(!view.contains("\"/\".join"), "{name}");
        }
    }

    #[test]
    fn a_check_far_above_its_division_is_shown_with_it() {
        let mut body = String::from("def spread(total, parts, rows):\n    if not parts:\n        return 0\n");
        for k in 0..70 {
            body.push_str(&format!("    rows.append({k} + len(rows))\n"));
        }
        body.push_str("    return total / parts\n");
        let text = module(&body, 20, 1);
        let (view, nos) = picked("Which functions of calc/wide.py divide by a value without first checking that it is not zero?", "calc/wide.py", &text);
        // (the function's first line, the check and what it does, the division: lines 1-3 and 74)
        for no in [1, 2, 3, 74] {
            assert!(nos.contains(&no), "line {no}: {view}");
        }
        assert!(!nos.contains(&40) && view.len() * 3 < text.len(), "{view}");
    }

    #[test]
    fn quoted_text_and_comments_are_left_out_only_where_that_is_certain() {
        // (line 2 of each divides: a `#` that is no comment, code inside quotes, quotes that are
        // no text's)
        let cases = [
            ("a.js", "function mean(o) {\n  return o.#total / o.#parts;\n}\n"),
            ("a.py", "def mean(total, parts):\n    return f\"{total / parts}\"\n"),
            ("a.rs", "fn mean<'a>(t: &'a u32, p: u32) -> u32 {\n    let q: R<'a> = t / p; q.0 as R<'a>\n}\n"),
            ("b.rs", "fn cut(c: char, n: u32, d: u32) -> bool {\n    c == '\"' || n / d > 0 || c == '\"'\n}\n"),
            ("a.sh", "mean() {\n  echo \"$(( $1 / $2 ))\"  # the mean\n}\n"),
        ];
        for (name, head) in cases {
            let text = module(head, 40, 3);
            let (view, nos) = picked("Which functions divide by a value without checking it for zero?", name, &text);
            assert!(nos.contains(&2), "{name}: {view}");
        }
    }

    #[test]
    fn a_file_with_none_of_the_terms_goes_in_as_its_outline() {
        let text = module("\"\"\"calc.n09: plain.\"\"\"\nimport math\n", 60, 9);
        let (view, nos) = picked(T9, "calc/n09.py", &text);
        assert!(nos.is_empty() && view.contains("none of the job's terms") && view.contains("tally_9 ") && view.len() * 4 < text.len(), "{view}");
    }

    #[test]
    fn a_file_the_program_cannot_tell_about_goes_in_whole() {
        let (name, text, _) = calc(4);
        // a job with no term; a job about the file as a whole, terms or not
        let open = format!("{T9} Also summarize what each module does.");
        for job in ["Read calc/n04.py and tell me about it.", open.as_str()] {
            assert!(matches!(pick(job, &name, &text), Picked::Whole(_)), "{job}");
        }
        // no definition to go by; a short file; a file most of whose lines hold a term
        let prose: String = (0..80).map(|k| format!("row {k} holds {k} / 2 of the batch\n")).collect();
        assert!(matches!(pick(T9, "notes.txt", &prose), Picked::Whole(_)));
        assert!(matches!(pick(T9, "calc/small.py", "def half(a, b):\n    return a / b\n"), Picked::Whole(_)));
        let dense: String = (0..50).map(|k| format!("def part_{k}(a, b):\n    return a / b + {k}\n\n\n")).collect();
        assert!(matches!(pick(T9, "calc/dense.py", &dense), Picked::Whole(_)));
    }

    #[test]
    fn the_same_job_and_text_give_the_same_bytes_and_the_command_is_reads_own() {
        let (name, text, _) = calc(5);
        assert_eq!(pick(T9, &name, &text), pick(T9, &name, &text));
        let Picked::Lines { view, .. } = pick(T9, &name, &text) else { panic!("not picked") };
        // (nothing of the computer in it: the name as given, the file's own lines)
        assert!(view.starts_with("== calc/n05.py (") && !view.contains(env!("CARGO_MANIFEST_DIR")), "{view}");
        // (`fewer read --from LINE FILE` is read.rs's own usage; a name the shell would split is quoted)
        assert!(include_str!("read.rs").contains("usage: fewer read [--from LINE]"));
        let Picked::Lines { view, .. } = pick(T9, "my calc/n05.py", &text) else { panic!("not picked") };
        assert!(view.contains(" not shown: fewer read --from ") && view.contains(" 'my calc/n05.py'"), "{view}");
    }

    #[test]
    fn a_line_in_brackets_names_the_first_definitions_and_counts_the_rest() {
        // (one line with a term, then 60 pieces of plain code: the lines not shown hold far more
        // definitions than one line names)
        let name = "calc/n08.py";
        let text = module("MAX_BATCH = 384\n", 60, 2);
        let (view, _) = picked(T9, name, &text);
        let items = crate::outline::outline(text.as_bytes(), crate::outline::kind_of(name));
        let mut counted = 0;
        for l in view.lines().filter(|l| l.starts_with('(')) {
            let (a, b) = l[1..].split(' ').next().unwrap().split_once('-').unwrap();
            let (a, b): (u64, u64) = (a.parse().unwrap(), b.parse().unwrap());
            // the definitions that start in the lines not shown, by this test's own count
            let inside: Vec<&crate::outline::Item> = items.iter().filter(|it| it.depth <= 1 && it.line >= a && it.line <= b).collect();
            let said = l.strip_suffix(')').unwrap().split_once("; ").map_or("", |(_, s)| s);
            let (named, more) = match said.rsplit_once(", and ") {
                Some((named, more)) => (named, more.strip_suffix(" more").unwrap().parse::<usize>().unwrap()),
                None => (said, 0),
            };
            let named: Vec<&str> = named.split(", ").filter(|s| !s.is_empty()).collect();
            // (the first NAMED of them, each with its own lines, then the count of the rest: the
            // names and that count are all of them)
            assert_eq!(named.len(), inside.len().min(NAMED), "{l}");
            assert_eq!(named.len() + more, inside.len(), "{l}");
            for (said, it) in named.iter().zip(&inside) {
                assert!(said.ends_with(&format!(" {}-{}", it.line, it.end)), "{said}: {l}");
            }
            if more > 0 {
                assert_eq!(named.len(), NAMED, "{l}");
                counted += 1;
            }
        }
        assert!(counted > 0, "{view}");
        assert_eq!(NAMED, 6);
    }

    #[test]
    fn a_file_not_shown_is_named_with_the_command_that_shows_it() {
        assert_eq!(not_shown("calc/n05.py"), "== calc/n05.py: not shown, past this view's room (fewer read calc/n05.py)\n");
        assert_eq!(not_shown("my calc/n05.py"), "== my calc/n05.py: not shown, past this view's room (fewer read 'my calc/n05.py')\n");
    }
}
