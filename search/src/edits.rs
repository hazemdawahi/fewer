//! Files a Bash command writes (2026-12-01). Claude changes files through the shell too: python3
//! programs (`python3 -c`, `python3 - <<'EOF'`), `sed -i`, `perl -pi`, `tee`, and cat, echo or
//! printf redirected into a file. Wherever Fewer lists the files a chat edited, those count as
//! edits beside Edit's and Write's: history's start card, `history session` and `history file`
//! (view.rs `facts`), the session catalog (sessions.rs), the handoff's "Files changed"
//! (handoff.rs `tail_in`). The token card shows no edits.
//!
//! Precision over recall: a file is named only when the command names it literally, so a
//! read-only script never names one, and a path the shell or the program builds is never guessed
//! at. The rule (the research's card-details/probe/edit_rule.py with its six verified fixes; and
//! a heredoc tag may hold a dash, `+=` binds a name again, a redirection's file is no argument):
//! 1. The shell's words: quotes, escapes, comments, `$(...)` read through to its ")" (quotes and
//!    heredocs inside it too: a commit message's `"$(cat <<'EOF' ... EOF\n)"` is one word); a
//!    heredoc's body goes with the command that opens it (`cat <<'EOF' | python3` feeds python3);
//!    cut into simple commands at ; && || | & ( ) and newlines. A word with an unquoted $ ($VAR,
//!    ${VAR}, $(...)), a backtick or a glob is not literal, and a path holding $ or a backtick is
//!    never named (the shell expands a `-c` program in double quotes and an unquoted heredoc
//!    first: `open('$F', 'w')` writes $F's value).
//! 2. python, python3 or python3.N, its own options before -c or - passed over (-I, -u, -B, -E,
//!    -s, -S, -O, -q, ..., -X and -W with their values), running `-c PROGRAM` or a heredoc (`-` or
//!    nothing): `open(PATH, MODE)` and `open(PATH, mode=MODE)` (codecs.open and io.open too) with
//!    w, a or x in MODE (a bare 'r+' reads and may write: not named); `Path(PATH)`,
//!    `pathlib.Path(PATH)` or `PurePath(PATH)`, also bound to a name, with `.write_text(`,
//!    `.write_bytes(` or `.open('w')` / `.open(mode='w')`; `shutil.copy|copy2|copyfile|move(SRC,
//!    DST)` and `os.replace|rename(SRC, DST)`: DST (copy, copy2 and move into a folder, a DST
//!    ending in / or being . or ..: DST/SRC's name; to a DST whose name has no dot and is not
//!    SRC's, a folder or a file: nothing). PATH is a string, os.path.join of strings,
//!    Path(...) of one, or a name bound once to one of those (bound again, by `for`, `as`, `+=`
//!    ...: not literal). A script file (`python3 x.py`), writes through subprocess, a name made
//!    in a loop: never.
//! 3. sed and gsed in place (GNU -i, -i.bak, --in-place; BSD -i '' and -i .bak): the files after
//!    the script; perl with -i among its switches (-pi, -i.bak, -0777 -i -pe): the files after
//!    -e's script; tee [-a] FILE...; > >> >| &> 1> into a file after cat, echo and printf only
//!    (another command's output kept in a file is a log, not an edit; 2> never). Switches go in
//!    clusters (-pi, -lane, -ne's/a/b/p'), and the rest of a word after one that takes a value is
//!    that value (perl -MList::Util=sum, -Ilib, -i.bak, -e...; sed -e..., -f..., -l...), so a
//!    module's or a script's i turns nothing in place.
//! 4. Where: a relative path against the command's working folder (the transcript line's `cwd`),
//!    moved by a literal `cd DIR` or `pushd DIR` before it (in a `{ ... }` group too); a
//!    subshell's cd ends at its ")". After a cd to anything else (`cd "$D"`, `cd $D`, `cd -`,
//!    `cd ~`), one that may not have run (in if, while, until, for or case, or beside || but
//!    `|| exit`), or `popd`, relative paths are not named. A path is made plain (`a/./b/../c` is
//!    `a/c`); from a Windows folder (a `cwd` like C:\Users\me\p) `C:/x` and Git Bash's `/c/x` are
//!    named `C:\x`, as Edit names files there. `~/...` is never named (the shell expands it).
//!    /tmp, /private/tmp, /var/folders, /dev, Windows' AppData\Local\Temp and $CLAUDE_CODE_TMPDIR
//!    are scratch (a helper's scratchpad is there), not the project's: not named, unless inside
//!    the working folder. Any other folder's files are named, as Edit's and Write's are.
//! 5. The callers count a file only when the command's result is not an error (`is_error` of its
//!    tool_result block; its toolUseResult is an object on success and a string on failure, so it
//!    is not read). The limits: a file written before a later failure (`python3 -c "..." &&
//!    false`) is missed; a failure hidden by `; cmd` (the result is the last command's) still
//!    counts. A file written then deleted, or by a branch that did not run, counts too: the
//!    words name it. A call run in the background (`run_in_background`) counts when it starts:
//!    its result says it started, not how it ended.
//!
//! The Fewer map's analyzer (analyze.rs `command_kind`, on another branch) classifies writing
//! commands on its own; at integration it is to call `bash_writes`.

use std::collections::HashMap;

use crate::json::{self, Json};

const OPS: [&str; 18] = ["&&", "||", ";;", "|&", ">>", "<<<", "<<-", "<<", ">&", "&>", ">|", ";", "|", "&", "<", ">", "(", ")"];
const SEPARATORS: [&str; 9] = [";", ";;", "&&", "||", "|", "|&", "&", "(", ")"];
const WRITE_REDIRECTS: [&str; 6] = [">", ">>", ">|", "&>", "1>", "1>>"];
const SCRATCH: [&str; 5] = ["/dev/", "/tmp/", "/private/tmp/", "/var/folders/", "/private/var/folders/"];
/// python's own options before -c or - (-X and -W take a value)
const PY_FLAGS: [&str; 16] = ["-I", "-u", "-B", "-E", "-s", "-S", "-O", "-OO", "-q", "-b", "-bb", "-d", "-v", "-x", "-i", "-P"];
/// (module, function) whose second argument is where a file goes
const MOVES: [(&str, &str); 6] = [("shutil", "copy"), ("shutil", "copy2"), ("shutil", "copyfile"), ("shutil", "move"), ("os", "replace"), ("os", "rename")];

/// The files a Bash `command` writes, as its words name them (the rule above), each resolved
/// against `cwd` (the transcript line's working folder; None: only absolute paths), first written
/// first, once. Shared by view.rs, sessions.rs and handoff.rs; the Fewer map's analyzer is to
/// call it too, so keep it pub(crate) and its rule here.
pub(crate) fn bash_writes(command: &str, cwd: Option<&str>) -> Vec<String> {
    let cwd = cwd.filter(|c| !c.is_empty());
    let mut found: Vec<String> = Vec::new();
    let mut here: Option<String> = cwd.map(str::to_string);
    // (where each open subshell started)
    let mut outer: Vec<Option<String>> = Vec::new();
    // (if, while, until, for, case not yet closed: a cd in them may not run)
    let mut branch = 0usize;
    // (the separator before the command; a heredoc's body `cat <<'EOF' |` pipes to the next)
    let (mut before, mut piped) = (String::new(), None::<String>);
    let cmds = commands(shell_tokens(command));
    for (k, (cmd, sep)) in cmds.iter().enumerate() {
        let after = std::mem::replace(&mut before, sep.clone());
        let stdin = piped.take();
        if let [Sh::Op(o)] = cmd.as_slice() {
            if o == "(" {
                outer.push(here.clone());
            } else {
                here = outer.pop().flatten();
            }
            continue;
        }
        // (a redirection's file is no argument: `sed -i ... f 2>&1` names no file "1", `pushd D >
        // /dev/null` moves to D)
        let words: Vec<(&str, bool)> = cmd
            .iter()
            .enumerate()
            .filter_map(|(j, t)| match t {
                Sh::Word(w, l) if !(j > 0 && matches!(&cmd[j - 1], Sh::Op(o) if o.contains(['<', '>']))) => Some((w.as_str(), *l)),
                _ => None,
            })
            .collect();
        // (assignments and the shell's keywords before the program: `{ cd sub`, `then cd sub`)
        let mut skip = words.iter().take_while(|(w, _)| assignment(w)).count();
        while let Some(&(w, _)) = words.get(skip) {
            match w {
                "if" | "while" | "until" | "for" | "case" | "select" => branch += 1,
                "fi" | "done" | "esac" => branch = branch.saturating_sub(1),
                "{" | "}" | "then" | "else" | "elif" | "do" | "!" | "time" => {}
                _ => break,
            }
            skip += 1;
        }
        let Some(&(prog, _)) = words.get(skip) else { continue };
        let args = &words[skip + 1..];
        let body = cmd.iter().find_map(|t| if let Sh::Body(b) = t { Some(b.clone()) } else { None });
        if prog == "cat" && sep == "|" {
            piped = body.clone();
        }
        let mut files: Vec<String> = Vec::new();
        // a redirection into a file: only for cat, echo and printf (another command's output
        // kept in a file is a log, not an edit)
        if matches!(prog, "cat" | "echo" | "printf") {
            for (j, t) in cmd.iter().enumerate() {
                if let Sh::Op(o) = t
                    && WRITE_REDIRECTS.contains(&o.as_str())
                    && let Some(Sh::Word(w, l)) = cmd.get(j + 1)
                    && literal_path(w, *l)
                {
                    files.push(w.clone());
                }
            }
        }
        match prog {
            "cd" | "pushd" => {
                // (where it went is not known, or it may not have run: relative paths after it
                // are not named; `cd D || exit` runs what follows in D; in a pipe or in the
                // background, a cd moves only its own subshell)
                let or_exit = cmds.get(k + 1).is_some_and(|(c, _)| matches!(c.first(), Some(Sh::Word(w, _)) if w == "exit" || w == "return"));
                let sure = branch == 0 && (sep != "||" || or_exit) && !matches!(sep.as_str(), "&" | "|" | "|&") && !matches!(after.as_str(), "||" | "|" | "|&");
                here = match args {
                    [(a, true)] if sure && !a.starts_with('~') && *a != "-" && !a.contains(['$', '`']) => {
                        if a.starts_with('/') || drive(a) {
                            Some(join(here.as_deref().or(cwd).unwrap_or(""), a))
                        } else {
                            here.as_deref().map(|h| join(h, a))
                        }
                    }
                    _ => None,
                };
                continue;
            }
            "popd" => {
                here = None;
                continue;
            }
            "tee" => files.extend(args.iter().filter(|(a, l)| literal_path(a, *l)).map(|(a, _)| a.to_string())),
            "sed" | "gsed" => files.extend(sed_files(args)),
            "perl" => files.extend(perl_files(args)),
            _ if python(prog) => {
                let mut a = args;
                loop {
                    match a.first() {
                        Some((f, _)) if *f == "-X" || *f == "-W" => a = a.get(2..).unwrap_or(&[]),
                        Some((f, _)) if PY_FLAGS.contains(f) => a = &a[1..],
                        _ => break,
                    }
                }
                let src = match a {
                    [("-c", _), (program, _), ..] => Some(program.to_string()),
                    [] | [("-", _), ..] => body.or(stdin),
                    _ => None,
                };
                if let Some(src) = src {
                    files.extend(py_writes(&src));
                }
            }
            _ => {}
        }
        for f in files {
            // (~ is the shell's to expand; a path holding $ or a backtick is never named)
            if f.contains(['$', '`']) || f.starts_with('~') {
                continue;
            }
            let p = if f.starts_with('/') || drive(&f) {
                join(here.as_deref().or(cwd).unwrap_or(""), &f)
            } else if let Some(h) = &here {
                join(h, &f)
            } else {
                continue;
            };
            // (scratch folders hold no project's files, unless the chat works in one)
            let inside = cwd.is_some_and(|c| within(&p, c));
            if (inside || !scratch(&p)) && !p.contains(['$', '`']) && !found.contains(&p) {
                found.push(p);
            }
        }
    }
    found
}

/// A Bash tool_use block's call id and the files its command writes (`bash_writes` against the
/// working folder of `line`, the transcript line holding it); None for another block, or for a
/// command that names no file.
pub(crate) fn call_writes(block: &Json, line: &Json) -> Option<(String, Vec<String>)> {
    if block.get("type").and_then(Json::str) != Some("tool_use") || block.get("name").and_then(Json::str) != Some("Bash") {
        return None;
    }
    let command = block.get("input").and_then(|i| i.get("command")).and_then(Json::str)?;
    let id = block.get("id").and_then(Json::str)?;
    let files = bash_writes(command, line.get("cwd").and_then(Json::str));
    (!files.is_empty()).then(|| (id.to_string(), files))
}

/// The results a transcript line gives: each tool_result block's call id, and whether it is an
/// error (`is_error` true; the line's toolUseResult, an object on success and a string on
/// failure, is not read).
pub(crate) fn results(line: &Json) -> Vec<(String, bool)> {
    let Some(blocks) = line.get("message").and_then(|m| m.get("content")).and_then(Json::arr) else { return Vec::new() };
    blocks
        .iter()
        .filter(|b| b.get("type").and_then(Json::str) == Some("tool_result"))
        .filter_map(|b| Some((b.get("tool_use_id").and_then(Json::str)?.to_string(), b.get("is_error").and_then(Json::bool) == Some(true))))
        .collect()
}

/// handoff.rs `tail_in`'s one call: the files the Bash call `block` (of the transcript line `o`,
/// whose bytes `line` are a part of the transcript's `text`) wrote, each moved to the end of
/// `files` (the newest last, once, as tail_in keeps Edit's files), when the call's result, further
/// on in `text`, is not an error. No result (the chat ended first): not counted.
pub(crate) fn note_writes(files: &mut Vec<String>, block: &Json, o: &Json, text: &[u8], line: &[u8]) {
    let Some((id, wrote)) = call_writes(block, o) else { return };
    if result_after(text, line, &id) != Some(false) {
        return;
    }
    for f in wrote {
        files.retain(|x| *x != f);
        files.push(f);
    }
}

/// Whether the result of the call `id`, in `text` after its line `line` (a part of `text`; else
/// all of `text` is looked at), is an error; None when no line gives it.
fn result_after(text: &[u8], line: &[u8], id: &str) -> Option<bool> {
    let start = (line.as_ptr() as usize).wrapping_sub(text.as_ptr() as usize);
    let rest = match start.checked_add(line.len()) {
        Some(end) if start <= text.len() && end <= text.len() => &text[end..],
        _ => text,
    };
    for l in rest.split(|&c| c == b'\n') {
        if !holds(l, id.as_bytes()) || !holds(l, b"\"tool_result\"") {
            continue;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { continue };
        if let Some((_, failed)) = results(&o).into_iter().find(|(r, _)| r == id) {
            return Some(failed);
        }
    }
    None
}

fn holds(hay: &[u8], needle: &[u8]) -> bool {
    needle.is_empty() || hay.windows(needle.len()).any(|w| w == needle)
}

// ---------------------------------------------------------------- the shell's words

#[derive(Clone, Debug, PartialEq)]
enum Sh {
    /// a word, its quotes taken off, and whether it is literal (no unquoted $, backtick or glob)
    Word(String, bool),
    Op(String),
    /// a heredoc's tag (its body comes after the line's end)
    Tag,
    /// a heredoc's body
    Body(String),
}

#[derive(Default)]
struct Word {
    text: String,
    expands: bool,
    started: bool,
}

impl Word {
    fn push(&mut self, c: char) {
        self.text.push(c);
        self.started = true;
    }

    fn flush(&mut self, out: &mut Vec<Sh>) {
        let w = std::mem::take(self);
        if w.started {
            out.push(Sh::Word(w.text, !w.expands));
        }
    }
}

fn at(c: &[char], i: usize, s: &str) -> bool {
    s.chars().enumerate().all(|(k, x)| c.get(i + k) == Some(&x))
}

/// The command's tokens; a heredoc's body, read at its line's end, takes its tag's place (so it
/// goes with the command that opens it, even with two heredocs on one line).
fn shell_tokens(s: &str) -> Vec<Sh> {
    let c: Vec<char> = s.chars().collect();
    let n = c.len();
    let mut out: Vec<Sh> = Vec::new();
    let mut w = Word::default();
    // heredocs whose bodies start at the next newline: (tag, tabs taken off, its Tag's index)
    let mut pending: Vec<(String, bool, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        let ch = c[i];
        match ch {
            ' ' | '\t' => {
                w.flush(&mut out);
                i += 1;
            }
            '\n' => {
                w.flush(&mut out);
                i += 1;
                for (tag, strip, at_tag) in std::mem::take(&mut pending) {
                    let (body, next) = heredoc_body(&c, i, &tag, strip);
                    i = next;
                    out[at_tag] = Sh::Body(body);
                }
                out.push(Sh::Op(";".into()));
            }
            '#' if !w.started => {
                while i < n && c[i] != '\n' {
                    i += 1;
                }
            }
            '\\' => {
                if i + 1 < n && c[i + 1] != '\n' {
                    w.push(c[i + 1]);
                }
                i += 2;
            }
            '\'' => {
                let end = c[i + 1..].iter().position(|&x| x == '\'').map_or(n, |p| i + 1 + p);
                w.text.extend(&c[i + 1..end]);
                w.started = true;
                i = end + 1;
            }
            '"' => {
                i += 1;
                w.started = true;
                while i < n && c[i] != '"' {
                    if c[i] == '\\' && i + 1 < n && matches!(c[i + 1], '"' | '\\' | '$' | '`' | '\n') {
                        w.text.push(c[i + 1]);
                        i += 2;
                        continue;
                    }
                    if at(&c, i, "$(") {
                        let e = subst_end(&c, i);
                        w.text.extend(&c[i..e]);
                        w.expands = true;
                        i = e;
                        continue;
                    }
                    if c[i] == '$' || c[i] == '`' {
                        w.expands = true;
                    }
                    w.text.push(c[i]);
                    i += 1;
                }
                i += 1;
            }
            '$' if c.get(i + 1) == Some(&'(') => {
                let e = subst_end(&c, i);
                w.text.extend(&c[i..e]);
                w.expands = true;
                w.started = true;
                i = e;
            }
            '$' => {
                // ($VAR, ${VAR}, $1: the shell's value, not literal)
                w.expands = true;
                w.push(ch);
                i += 1;
            }
            '|' | '&' | ';' | '<' | '>' | '(' | ')' => {
                // (digits right before < or > are the redirection's file descriptor: 2>, 1>)
                let fd = if w.started && !w.text.is_empty() && w.text.chars().all(|x| x.is_ascii_digit()) && (ch == '<' || ch == '>') {
                    std::mem::take(&mut w).text
                } else {
                    String::new()
                };
                w.flush(&mut out);
                let op = OPS.iter().copied().find(|o| at(&c, i, o)).unwrap_or(";");
                i += op.len();
                out.push(Sh::Op(format!("{fd}{op}")));
                if op == "<<" || op == "<<-" {
                    while i < n && (c[i] == ' ' || c[i] == '\t') {
                        i += 1;
                    }
                    if let Some((tag, len)) = heredoc_tag(&c[i..]) {
                        pending.push((tag, op == "<<-", out.len()));
                        out.push(Sh::Tag);
                        i += len;
                    }
                }
            }
            '`' | '*' | '?' | '[' => {
                w.expands = true;
                w.push(ch);
                i += 1;
            }
            _ => {
                w.push(ch);
                i += 1;
            }
        }
    }
    w.flush(&mut out);
    out
}

/// A heredoc's tag at the start of `c` (EOF, 'EOF', "EOF", PY-END): the tag and its length.
fn heredoc_tag(c: &[char]) -> Option<(String, usize)> {
    let quote = c.first().copied().filter(|&q| q == '\'' || q == '"');
    let s = usize::from(quote.is_some());
    let first = *c.get(s)?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    let mut e = s + 1;
    while e < c.len() && (c[e].is_ascii_alphanumeric() || c[e] == '_' || c[e] == '-') {
        e += 1;
    }
    let tag: String = c[s..e].iter().collect();
    match quote {
        Some(q) if c.get(e) == Some(&q) => Some((tag, e + 1)),
        Some(_) => None,
        None => Some((tag, e)),
    }
}

/// A heredoc's body from `i` (a line's start) to its tag's line: the body, and the index past it.
fn heredoc_body(c: &[char], mut i: usize, tag: &str, strip: bool) -> (String, usize) {
    let n = c.len();
    let mut body: Vec<String> = Vec::new();
    while i < n {
        let end = c[i..].iter().position(|&x| x == '\n').map_or(n, |p| i + p);
        let line: String = c[i..end].iter().collect();
        i = if end < n { end + 1 } else { n };
        if (if strip { line.trim_start_matches('\t') } else { line.as_str() }) == tag {
            break;
        }
        body.push(line);
    }
    (body.join("\n"), i)
}

/// The end of the `$(...)` at `i` (`c[i]` is $, `c[i + 1]` is "("): the index past its ")", read
/// as the shell reads it, with the quotes, escapes, `$(...)` and heredocs inside it (a commit
/// message's `"$(cat <<'EOF' ... EOF\n)"` may hold any quote); `c.len()` when it does not end.
fn subst_end(c: &[char], i: usize) -> usize {
    let n = c.len();
    // ($((...)): arithmetic, where << shifts)
    let arith = at(c, i, "$((");
    let (mut depth, mut j) = (0i64, i + 1);
    let mut pending: Vec<(String, bool)> = Vec::new();
    while j < n {
        match c[j] {
            '\\' => {
                j += 2;
                continue;
            }
            '\'' if !arith => {
                j = c[j + 1..].iter().position(|&x| x == '\'').map_or(n, |p| j + 2 + p);
                continue;
            }
            '"' => {
                j += 1;
                while j < n && c[j] != '"' {
                    if c[j] == '\\' {
                        j += 2;
                    } else if at(c, j, "$(") {
                        j = subst_end(c, j);
                    } else {
                        j += 1;
                    }
                }
                j += 1;
                continue;
            }
            '$' if c.get(j + 1) == Some(&'(') => {
                j = subst_end(c, j);
                continue;
            }
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return j + 1;
                }
            }
            '<' if !arith && at(c, j, "<<") && !at(c, j, "<<<") => {
                let strip = c.get(j + 2) == Some(&'-');
                let mut k = j + 2 + usize::from(strip);
                while k < n && (c[k] == ' ' || c[k] == '\t') {
                    k += 1;
                }
                j = match heredoc_tag(&c[k..]) {
                    Some((tag, len)) => {
                        pending.push((tag, strip));
                        k + len
                    }
                    None => k,
                };
                continue;
            }
            '\n' => {
                j += 1;
                for (tag, strip) in std::mem::take(&mut pending) {
                    j = heredoc_body(c, j, &tag, strip).1;
                }
                continue;
            }
            _ => {}
        }
        j += 1;
    }
    n
}

/// The tokens cut into simple commands at ; && || | & ( ), each with the separator after it (""
/// at the end), a subshell's ( and ) kept as commands of their own (its cd ends at its ")").
fn commands(tokens: Vec<Sh>) -> Vec<(Vec<Sh>, String)> {
    let (mut cmds, mut cur) = (Vec::new(), Vec::new());
    for t in tokens {
        if let Sh::Op(o) = &t
            && SEPARATORS.contains(&o.as_str())
        {
            if !cur.is_empty() {
                cmds.push((std::mem::take(&mut cur), o.clone()));
            }
            if o == "(" || o == ")" {
                cmds.push((vec![t.clone()], o.clone()));
            }
            continue;
        }
        cur.push(t);
    }
    if !cur.is_empty() {
        cmds.push((cur, String::new()));
    }
    cmds
}

/// NAME=value before a program.
fn assignment(w: &str) -> bool {
    let b = w.as_bytes();
    let n = b.iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
    n > 0 && !b[0].is_ascii_digit() && b.get(n) == Some(&b'=')
}

fn literal_path(w: &str, literal: bool) -> bool {
    literal && !w.is_empty() && !w.starts_with('-')
}

/// python, python3, python3.12, with a folder before it or not.
fn python(prog: &str) -> bool {
    let base = prog.rsplit('/').next().unwrap_or(prog);
    base == "python" || base == "python3" || base.strip_prefix("python3.").is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
}

/// A Windows path from its drive (C:\Users\..., as Claude Code on Windows writes `cwd`; C:/...),
/// not a name holding a colon (a:b.txt).
fn drive(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic() && (b.len() == 2 || b[2] == b'\\' || b[2] == b'/')
}

/// Git Bash's spelling of a drive path (/c/Users/me) as Windows writes it (C:\Users\me).
fn msys(p: &str) -> Option<String> {
    let b = p.as_bytes();
    (b.len() >= 2 && b[0] == b'/' && b[1].is_ascii_alphabetic() && (b.len() == 2 || b[2] == b'/'))
        .then(|| format!("{}:\\{}", char::from(b[1]).to_ascii_uppercase(), p.get(3..).unwrap_or("")))
}

/// A drive path made plain, with backslashes (C:/a/./b/../c is C:\a\c).
fn win_plain(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for c in p.split(['\\', '/']) {
        match c {
            "" | "." => {}
            ".." => {
                if parts.len() > 1 {
                    parts.pop();
                }
            }
            c => parts.push(c),
        }
    }
    if parts.len() == 1 { format!("{}\\", parts[0]) } else { parts.join("\\") }
}

/// Whether `p` is the folder `dir` or inside it.
fn within(p: &str, dir: &str) -> bool {
    let d = dir.trim_end_matches(['/', '\\']);
    p == dir || (p.len() > d.len() && p.starts_with(d) && p[d.len()..].starts_with(['/', '\\']))
}

/// A scratch folder's file (rule 4): /tmp and the like, Windows' temp folder, $CLAUDE_CODE_TMPDIR.
fn scratch(p: &str) -> bool {
    SCRATCH.iter().any(|s| p.starts_with(s))
        || (drive(p) && p.to_ascii_lowercase().contains("\\appdata\\local\\temp\\"))
        || std::env::var("CLAUDE_CODE_TMPDIR").is_ok_and(|t| !t.trim_end_matches(['/', '\\']).is_empty() && within(p, &t))
}

/// `p` from the folder `base`, made plain (Python's normpath(join(base, p))); from a Windows
/// folder, with backslashes, as Claude Code names files there (C:/x and Git Bash's /c/x too).
fn join(base: &str, p: &str) -> String {
    let p = if drive(base) { msys(p).unwrap_or_else(|| p.to_string()) } else { p.to_string() };
    if drive(&p) {
        return win_plain(&p);
    }
    if drive(base) && !p.starts_with('/') {
        return win_plain(&format!("{base}\\{p}"));
    }
    let joined = if p.starts_with('/') {
        p
    } else if base.is_empty() || base.ends_with('/') {
        format!("{base}{p}")
    } else {
        format!("{base}/{p}")
    };
    normpath(&joined)
}

/// Python's posixpath.normpath.
fn normpath(p: &str) -> String {
    if p.is_empty() {
        return ".".into();
    }
    let initial = if p.starts_with("//") && !p.starts_with("///") { 2 } else { usize::from(p.starts_with('/')) };
    let mut comps: Vec<&str> = Vec::new();
    for comp in p.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        if comp != ".." || (initial == 0 && comps.is_empty()) || comps.last() == Some(&"..") {
            comps.push(comp);
        } else if !comps.is_empty() {
            comps.pop();
        }
    }
    let s = "/".repeat(initial) + &comps.join("/");
    if s.is_empty() { ".".into() } else { s }
}

/// sed's file operands when it edits in place (-i, -i.bak, -i '' on macOS, --in-place).
fn sed_files(args: &[(&str, bool)]) -> Vec<String> {
    let (mut inplace, mut script, mut files, mut i) = (false, false, Vec::new(), 0);
    while i < args.len() {
        let a = args[i].0;
        if let Some(long) = a.strip_prefix("--") {
            match long {
                "expression" | "file" | "line-length" => {
                    script = script || long != "line-length";
                    i += 2;
                }
                _ => {
                    inplace = inplace || long.starts_with("in-place");
                    script = script || long.starts_with("expression=") || long.starts_with("file=");
                    i += 1;
                }
            }
            continue;
        }
        if a.starts_with('-') && a.len() > 1 {
            // (a cluster, -ni or -Ei: after e, f or l the rest of the word is that switch's value,
            // after i the backup's suffix)
            let mut next = 1;
            for (k, ch) in a.char_indices().skip(1) {
                let rest = &a[k + ch.len_utf8()..];
                match ch {
                    'i' => {
                        inplace = true;
                        // (macOS: -i takes its suffix as the next word: '' or one starting with .)
                        if rest.is_empty() && i + 2 < args.len() && (args[i + 1].0.is_empty() || args[i + 1].0.starts_with('.')) {
                            next = 2;
                        }
                    }
                    'e' | 'f' | 'l' => {
                        script = script || ch != 'l';
                        if rest.is_empty() {
                            next = 2;
                        }
                    }
                    _ => continue,
                }
                break;
            }
            i += next;
            continue;
        }
        if !script {
            script = true;
        } else if literal_path(a, args[i].1) {
            files.push(a.to_string());
        } else {
            return Vec::new();
        }
        i += 1;
    }
    if inplace { files } else { Vec::new() }
}

/// perl's file operands with -i (-pi -e, -i.bak, -0777 -pi -e ...).
fn perl_files(args: &[(&str, bool)]) -> Vec<String> {
    let (mut inplace, mut script, mut files, mut i) = (false, false, Vec::new(), 0);
    // (switches come before the first other word, or `--`)
    let mut switches = true;
    while i < args.len() {
        let a = args[i].0;
        if switches && a == "--" {
            switches = false;
            i += 1;
            continue;
        }
        if switches && a.starts_with('-') && a.len() > 1 {
            // (a cluster, -pi or -lane: after i the rest of the word is the backup's extension,
            // after e or E the script, after M, m, I, d, D, x, C or F that switch's value)
            let mut next = 1;
            for (k, ch) in a.char_indices().skip(1) {
                let rest = &a[k + ch.len_utf8()..];
                match ch {
                    'i' => inplace = true,
                    'e' | 'E' | 'I' => {
                        script = script || ch != 'I';
                        if rest.is_empty() {
                            next = 2;
                        }
                    }
                    'M' | 'm' | 'd' | 'D' | 'x' | 'C' | 'F' => {}
                    _ => continue,
                }
                break;
            }
            i += next;
            continue;
        }
        switches = false;
        if !script {
            script = true;
        } else if literal_path(a, args[i].1) {
            files.push(a.to_string());
        } else {
            return Vec::new();
        }
        i += 1;
    }
    if inplace { files } else { Vec::new() }
}

// ---------------------------------------------------------------- python programs

#[derive(Clone, Debug, PartialEq)]
enum Py {
    /// a string's value, and whether it is plain (no {} of an f-string)
    Str(String, bool),
    Name(String),
    Op(char),
    /// a statement's end (a newline or ; outside brackets)
    Nl,
    End,
}

static END: Py = Py::End;

/// A program's tokens, read from any index (past either end: End).
struct Toks(Vec<Py>);

impl Toks {
    fn k(&self, i: isize) -> &Py {
        usize::try_from(i).ok().and_then(|i| self.0.get(i)).unwrap_or(&END)
    }
}

fn is_op(p: &Py, c: char) -> bool {
    *p == Py::Op(c)
}

fn is_name(p: &Py, n: &str) -> bool {
    matches!(p, Py::Name(x) if x == n)
}

/// A string's start at `i`: (raw, f-string, its quote, where its text starts).
fn py_string(c: &[char], i: usize) -> Option<(bool, bool, &'static str, usize)> {
    let pre = c[i..].iter().take(2).take_while(|x| "rbufRBUF".contains(**x)).count();
    let at_q = i + pre;
    let q = if at(c, at_q, "'''") {
        "'''"
    } else if at(c, at_q, "\"\"\"") {
        "\"\"\""
    } else if c.get(at_q) == Some(&'\'') {
        "'"
    } else if c.get(at_q) == Some(&'"') {
        "\""
    } else {
        return None;
    };
    let prefix = c[i..at_q].iter().collect::<String>().to_lowercase();
    Some((prefix.contains('r'), prefix.contains('f'), q, at_q + q.len()))
}

/// A Python program's tokens, comments left out.
fn py_tokens(src: &str) -> Vec<Py> {
    let c: Vec<char> = src.chars().collect();
    let n = c.len();
    let (mut out, mut i, mut depth) = (Vec::new(), 0usize, 0i64);
    while i < n {
        let ch = c[i];
        if ch == '\n' && depth == 0 {
            out.push(Py::Nl);
            i += 1;
            continue;
        }
        if matches!(ch, ' ' | '\t' | '\r' | '\n' | '\\') {
            i += 1;
            continue;
        }
        if ch == '#' {
            while i < n && c[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if let Some((raw, f, q, start)) = py_string(&c, i) {
            let (mut v, mut j) = (String::new(), start);
            while j < n && !at(&c, j, q) {
                if c[j] == '\\' && !raw && j + 1 < n {
                    v.push(match c[j + 1] {
                        'n' => '\n',
                        't' => '\t',
                        x => x,
                    });
                    j += 2;
                    continue;
                }
                v.push(c[j]);
                j += 1;
            }
            let plain = !(f && v.contains('{'));
            out.push(Py::Str(v, plain));
            i = j + q.len();
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let s = i;
            while i < n && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(Py::Name(c[s..i].iter().collect()));
            continue;
        }
        if ch.is_ascii_digit() {
            i += 1;
            while i < n && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '.') {
                i += 1;
            }
            continue;
        }
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        depth = (depth
            + match ch {
                '(' | '[' | '{' => 1,
                ')' | ']' | '}' => -1,
                _ => 0,
            })
        .max(0);
        out.push(if ch == ';' && depth == 0 { Py::Nl } else { Py::Op(ch) });
        i += 1;
    }
    out
}

fn write_mode(m: &str) -> bool {
    m.contains(['w', 'a', 'x'])
}

/// The files a Python program writes, named literally (rule 2).
fn py_writes(src: &str) -> Vec<String> {
    let t = Toks(py_tokens(src));
    let len = t.0.len() as isize;
    // names given a literal path exactly once (any other binding of the name: not literal)
    let mut binds: HashMap<&str, u32> = HashMap::new();
    let mut value: HashMap<&str, String> = HashMap::new();
    let none: HashMap<&str, String> = HashMap::new();
    for i in 0..len {
        let Py::Name(x) = t.k(i) else { continue };
        if is_op(t.k(i + 1), '=') && !is_op(t.k(i + 2), '=') && !is_op(t.k(i - 1), '.') {
            *binds.entry(x).or_default() += 1;
            // (the whole right-hand side a literal path)
            if let Some((p, end)) = path_at(&t, i + 2, &none)
                && matches!(t.k(end), Py::Nl | Py::End)
            {
                value.insert(x, p);
            }
        }
        // (`p += '.bak'`, `p := ...`: bound again)
        if let Py::Op(a) = t.k(i + 1)
            && "+-*/%&|^@:<>".contains(*a)
            && (is_op(t.k(i + 2), '=') || (t.k(i + 2) == t.k(i + 1) && is_op(t.k(i + 3), '=')))
        {
            *binds.entry(x).or_default() += 2;
        }
        if matches!(x.as_str(), "for" | "as" | "global" | "nonlocal" | "del" | "import" | "def" | "lambda") {
            let mut j = i + 1;
            loop {
                match t.k(j) {
                    Py::Name(y) => *binds.entry(y).or_default() += 2,
                    Py::Op(',') => {}
                    _ => break,
                }
                j += 1;
            }
        }
    }
    let names: HashMap<&str, String> = value.into_iter().filter(|(n, _)| binds.get(n) == Some(&1)).collect();
    let mut out = Vec::new();
    for i in 0..len {
        let Py::Name(x) = t.k(i) else { continue };
        let after_dot = is_op(t.k(i - 1), '.');
        if x == "open"
            && is_op(t.k(i + 1), '(')
            && !(after_dot && is_op(t.k(i - 2), ')'))
            && let Some((p, end)) = path_at(&t, i + 2, &names)
            && is_op(t.k(end), ',')
        {
            let mut mode = t.k(end + 1);
            if is_name(mode, "mode") && is_op(t.k(end + 2), '=') {
                mode = t.k(end + 3);
            }
            if let Py::Str(m, _) = mode
                && write_mode(m)
            {
                out.push(p);
            }
        }
        if (x == "Path" || x == "PurePath")
            && is_op(t.k(i + 1), '(')
            && let Some((p, end)) = path_at(&t, i + 2, &names)
            && is_op(t.k(end), ')')
            && is_op(t.k(end + 1), '.')
        {
            out.extend(receiver_writes(&t, end + 2, p));
        }
        if let Some(p) = names.get(x.as_str())
            && !after_dot
            && is_op(t.k(i + 1), '.')
        {
            out.extend(receiver_writes(&t, i + 2, p.clone()));
        }
        if after_dot
            && let Py::Name(m) = t.k(i - 2)
            && MOVES.contains(&(m.as_str(), x.as_str()))
            && is_op(t.k(i + 1), '(')
            && let Some((src, end)) = path_at(&t, i + 2, &names)
            && is_op(t.k(end), ',')
            && let Some((dst, end2)) = path_at(&t, end + 1, &names)
            && (is_op(t.k(end2), ')') || is_op(t.k(end2), ','))
            && let Some(q) = move_target(x, &src, &dst)
        {
            out.push(q);
        }
    }
    out
}

/// The file `shutil.<f>(src, dst)` or `os.<f>(src, dst)` writes: dst; for copy, copy2 and move
/// into a folder (dst ending in / or being . or ..), dst/src's name; None when dst may be a folder
/// or a file (a name with no dot that is not src's: `shutil.move('build/out.js', 'dist')`).
fn move_target(f: &str, src: &str, dst: &str) -> Option<String> {
    if matches!(f, "copyfile" | "replace" | "rename") {
        return Some(dst.to_string());
    }
    let name = src.rsplit('/').next().unwrap_or("");
    let dst_name = dst.rsplit('/').next().unwrap_or("");
    if dst_name.is_empty() || dst_name == "." || dst_name == ".." {
        return (!name.is_empty() && name != "." && name != "..").then(|| py_join(&[dst.to_string(), name.to_string()]));
    }
    (dst_name.contains('.') || dst_name == name).then(|| dst.to_string())
}

/// At `i`, past a path's `.`: write_text( / write_bytes( / open('w') / open(mode='w') write it.
fn receiver_writes(t: &Toks, i: isize, path: String) -> Option<String> {
    if matches!(t.k(i), Py::Name(m) if m == "write_text" || m == "write_bytes") && is_op(t.k(i + 1), '(') {
        return Some(path);
    }
    if is_name(t.k(i), "open") && is_op(t.k(i + 1), '(') {
        let mut m = t.k(i + 2);
        if is_name(m, "mode") && is_op(t.k(i + 3), '=') {
            m = t.k(i + 4);
        }
        if let Py::Str(v, _) = m
            && write_mode(v)
        {
            return Some(path);
        }
    }
    None
}

/// A literal path starting at token `i`, and the index past it (rule 2); never one holding $ or
/// a backtick.
fn path_at(t: &Toks, i: isize, names: &HashMap<&str, String>) -> Option<(String, isize)> {
    // pathlib.Path(...), pathlib.PurePath(...)
    if is_name(t.k(i), "pathlib") && is_op(t.k(i + 1), '.') && matches!(t.k(i + 2), Py::Name(x) if x == "Path" || x == "PurePath") && is_op(t.k(i + 3), '(') {
        let (p, end) = path_at(t, i + 4, names)?;
        return is_op(t.k(end), ')').then_some((p, end + 1));
    }
    let (p, end) = literal_at(t, i, names)?;
    (!p.contains('$') && !p.contains('`')).then_some((p, end))
}

fn literal_at(t: &Toks, i: isize, names: &HashMap<&str, String>) -> Option<(String, isize)> {
    match t.k(i) {
        Py::Str(v, true) => Some((v.clone(), i + 1)),
        Py::Name(x) => {
            if let Some(p) = names.get(x.as_str())
                && !matches!(t.k(i + 1), Py::Op('.' | '(' | '['))
            {
                return Some((p.clone(), i + 1));
            }
            if (x == "Path" || x == "PurePath")
                && is_op(t.k(i + 1), '(')
                && let Some((p, end)) = path_at(t, i + 2, names)
                && is_op(t.k(end), ')')
            {
                return Some((p, end + 1));
            }
            if x == "os" && is_op(t.k(i + 1), '.') && is_name(t.k(i + 2), "path") && is_op(t.k(i + 3), '.') && is_name(t.k(i + 4), "join") && is_op(t.k(i + 5), '(') {
                let (mut parts, mut j) = (Vec::new(), i + 6);
                loop {
                    let (p, next) = path_at(t, j, names)?;
                    parts.push(p);
                    if is_op(t.k(next), ')') {
                        return Some((py_join(&parts), next + 1));
                    }
                    if !is_op(t.k(next), ',') {
                        return None;
                    }
                    j = next + 1;
                }
            }
            None
        }
        _ => None,
    }
}

/// Python's os.path.join on POSIX.
fn py_join(parts: &[String]) -> String {
    let mut out = String::new();
    for (k, p) in parts.iter().enumerate() {
        if k == 0 || p.starts_with('/') {
            out = p.clone();
        } else if out.is_empty() || out.ends_with('/') {
            out.push_str(p);
        } else {
            out.push('/');
            out.push_str(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The names under the folder /w from there.
    fn rel(v: Vec<String>) -> Vec<String> {
        v.into_iter().map(|p| p.strip_prefix("/w/").map(str::to_string).unwrap_or(p)).collect()
    }

    /// The research's 36 examples (card-details/probe/edit_rule.py): 16 commands that write,
    /// with the files they write, and 20 that do not.
    const WRITES: [(&str, &[&str]); 16] = [
        ("python3 - <<'EOF'\nfrom pathlib import Path\np = Path('src/app.py')\nt = p.read_text()\np.write_text(t.replace('return 1', 'return 2'))\nprint('patched', p)\nEOF", &["src/app.py"]),
        ("python3 -c \"open('notes.md', 'a').write('more\\n')\"", &["notes.md"]),
        ("sed -i '' 's/return 2/return 3/' src/app.py", &["src/app.py"]),
        ("cat > out.txt <<'EOF'\nhello\nEOF", &["out.txt"]),
        ("echo hi | tee -a log.txt", &["log.txt"]),
        ("perl -pi -e 's/return 3/return 4/' src/app.py", &["src/app.py"]),
        ("python3 -c \"import shutil; shutil.copy('notes.md', 'notes.bak')\"", &["notes.bak"]),
        ("python3 <<EOF\nwith open('a.py', 'w') as f:\n    f.write('x = 1\\n')\nEOF", &["a.py"]),
        ("python3 - << 'PY'\nimport json\nd = json.load(open('cfg.json'))\nd['v'] = 2\njson.dump(d, open('cfg.json', 'w'), indent=1)\nPY", &["cfg.json"]),
        ("python3 -c \"import os; os.replace('x.tmp', 'x.json')\"", &["x.json"]),
        ("cd sub && python3 - <<'EOF'\nfrom pathlib import Path\nPath('m.rs').write_text('fn main() {}\\n')\nEOF", &["sub/m.rs"]),
        ("python3 - <<'EOF'\nimport os\nopen(os.path.join('docs', 'a.md'), mode='w').write('# a')\nEOF", &["docs/a.md"]),
        ("sed -i.bak -e 's/a/b/' -e 's/c/d/' a.txt b.txt", &["a.txt", "b.txt"]),
        ("sed -i 's/a/b/' f.txt", &["f.txt"]),
        ("printf 'x\\n' >> notes.md && cargo test 2>&1 | tail -5", &["notes.md"]),
        ("python3 - <<'EOF'\nfrom pathlib import Path\nPath('/abs/x.py').open('w').write('')\nEOF", &["/abs/x.py"]),
    ];
    const NO_WRITES: [&str; 20] = [
        "python3 - <<'EOF'\nimport json\nprint(len(open('notes.md').read()))\nEOF",
        "python3 -c \"print(open('a.txt', 'r').read())\"",
        "python3 - <<'EOF'\n# open('x', 'w') would write\nprint(\"open('y', 'w')\")\nEOF",
        "python3 script.py",
        "mkdir -p gen && python3 - <<'EOF'\nimport os\nfor n in ['a.txt', 'b.txt']:\n    with open(os.path.join('gen', n), 'w') as f:\n        f.write(n)\nEOF",
        "grep -rn 'open(' . > /tmp/hits.txt",
        "cargo test 2>&1 | tail -5",
        "echo \"a > b\"",
        "sed 's/a/b/' file.txt",
        "perl -ne 'print if /x/' f.txt",
        "cat file.txt; cat big.log > /dev/null; echo hi > /tmp/x",
        "python3 -c \"import json; json.load(open('cfg.json'))\"",
        "python3 -c \"from pathlib import Path; print(Path('x').read_text())\"",
        "python3 - <<'EOF'\np = 'a.txt'\np = 'b.txt'\nopen(p, 'w').write('')\nEOF",
        "python3 -c \"import sys; open(sys.argv[1], 'w').write('')\" a.txt",
        "python3 - <<'EOF'\nfor n in range(3):\n    open(f'out/{n}.txt', 'w').write('')\nEOF",
        "ls | tee",
        "cd \"$DIR\" && echo x > a.txt",
        "git diff > changes.patch",
        "python3 - <<'EOF'\nimport subprocess\nsubprocess.run(['sed', '-i', 's/a/b/', 'f.txt'])\nEOF",
    ];

    #[test]
    fn the_researchs_36_examples() {
        for (cmd, want) in WRITES {
            assert_eq!(rel(bash_writes(cmd, Some("/w"))), want, "{cmd}");
        }
        for cmd in NO_WRITES {
            assert_eq!(bash_writes(cmd, Some("/w")), Vec::<String>::new(), "{cmd}");
        }
    }

    /// The 68 realistic commands of card-details/verify/edit_battery.py, each run for real in a
    /// sandbox of its own (bash, under env -i): (case, command, its exit status was 0, the files
    /// the rule names, the files it really created or changed), under the folder /w.
    type Case = (u32, &'static str, bool, &'static [&'static str], &'static [&'static str]);
    #[rustfmt::skip]
    const BATTERY: [Case; 68] = [
        (1, "python3 -c \"import json; print(json.load(open('package.json'))['version'])\"", true, &[], &[]),
        (2, "python3 - <<'EOF'\nimport csv\nrows = list(csv.reader(open('data.csv')))\nprint(len(rows), rows[0])\nEOF", true, &[], &[]),
        (3, "python3 -c \"import sys; print(sys.version)\"", true, &[], &[]),
        (4, "python3 - <<'EOF'\nwith open('src/app.py', 'rb') as f:\n    print(len(f.read()))\nEOF", true, &[], &[]),
        (5, "python3 - <<'EOF'\nwith open('notes.md', encoding='utf-8') as f:\n    for line in f:\n        print(line.rstrip())\nEOF", true, &[], &[]),
        (6, "python3 -m json.tool cfg.json", true, &[], &[]),
        (7, "python3 -c \"import ast; ast.parse(open('src/app.py').read()); print('ok')\"", true, &[], &[]),
        (8, "python3 - <<'EOF'\nmode = 'r'\nprint(open('a.txt', mode).read())\nEOF", true, &[], &[]),
        (9, "python3 - <<'EOF'\nprint(\"with open('x.txt', 'w') as f: f.write(data)\")\n# open('y.txt', 'w')\nEOF", true, &[], &[]),
        (10, "python3 - <<'EOF'\n\"\"\"Usage: open('out.txt', 'w') writes the report.\"\"\"\nimport json\nprint(json.dumps(dict(open='w')))\nEOF", true, &[], &[]),
        (11, "python3 -c \"import pathlib; print(pathlib.Path('README.md').exists())\"", true, &[], &[]),
        (12, "python3 - <<'EOF'\nimport io, sys\nbuf = io.StringIO()\nbuf.write('x')\nsys.stdout.write(buf.getvalue() + '\\n')\nEOF", true, &[], &[]),
        (13, "python3 - <<'EOF'\nimport re, glob\nfor p in sorted(glob.glob('src/*.py')):\n    t = open(p).read()\n    print(p, len(re.findall('def ', t)))\nEOF", true, &[], &[]),
        (14, "python3 -c \"import os; print(os.listdir('.'))\" | head -5", true, &[], &[]),
        (15, "cat notes.md | python3 -c \"import sys; print(sys.stdin.read().upper())\"", true, &[], &[]),
        (16, "python3 - <<'EOF'\nimport json\nd = json.load(open('cfg.json'))\nprint(json.dumps(d, indent=2))\nEOF", true, &[], &[]),
        (17, "python3 -c \"print(open('a.txt', 'r+').read())\"", true, &[], &[]),
        (18, "python3 - <<'EOF'\nimport json\njson.dump(dict(a=1), open('/tmp/out.json', 'w'))\nEOF", true, &[], &[]),
        (19, "python3 -c \"open('/private/tmp/claude-501/x/scratchpad/notes.txt', 'w').write('n')\"", true, &[], &[]),
        (20, "grep -rn 'def ' src > /tmp/defs.txt && wc -l /tmp/defs.txt", true, &[], &[]),
        (21, "cat > /private/tmp/claude-501/x/scratchpad/plan.md <<'EOF'\n# plan\nEOF", true, &[], &[]),
        (22, "echo hi | tee /tmp/log.txt", true, &[], &[]),
        (23, "python3 - <<'EOF'\nfrom pathlib import Path\np = Path('src/app.py')\ns = p.read_text()\ns = s.replace('return 1', 'return 2')\np.write_text(s)\nEOF", true, &["src/app.py"], &["src/app.py"]),
        (24, "python3 - <<'EOF'\nimport json\nwith open('package.json') as f:\n    d = json.load(f)\nd['version'] = '1.0.1'\nwith open('package.json', 'w') as f:\n    json.dump(d, f, indent=2)\nEOF", true, &["package.json"], &["package.json"]),
        (25, "python3 -c \"open('CHANGELOG.md', 'a').write('- fix\\n')\"", true, &["CHANGELOG.md"], &["CHANGELOG.md"]),
        (26, "python3 -c \"open('blob.bin', 'wb').write(bytes(4))\"", true, &["blob.bin"], &["blob.bin"]),
        (27, "python3 - <<'EOF'\nimport pathlib\npathlib.Path('README.md').write_text('# new\\n')\nEOF", true, &["README.md"], &["README.md"]),
        (28, "python3 -c \"import re, pathlib; p = pathlib.Path('src/lib.rs'); p.write_text(re.sub('a', 'b', p.read_text()))\"", true, &["src/lib.rs"], &["src/lib.rs"]),
        (29, "python3 - <<'EOF'\nimport shutil\nshutil.move('build/out.js', 'dist/out.js')\nEOF", true, &["dist/out.js"], &["dist/out.js"]),
        (30, "python3 -c \"import os; os.rename('old.py', 'new.py')\"", true, &["new.py"], &["new.py"]),
        (31, "python3 - <<'EOF'\nimport codecs\nwith codecs.open('docs/a.md', 'w', 'utf-8') as f:\n    f.write('# a')\nEOF", true, &["docs/a.md"], &["docs/a.md"]),
        (32, "python3 - <<'EOF'\nfrom pathlib import Path as P\nP('a.txt').write_text('A')\nEOF", true, &[], &["a.txt"]),
        (33, "python3 - <<'EOF'\nwith open(file='b.txt', mode='w') as f:\n    f.write('B')\nEOF", true, &[], &["b.txt"]),
        (34, "python3 -I - <<'EOF'\nfrom pathlib import Path\nPath('f.txt').write_text('F')\nEOF", true, &["f.txt"], &["f.txt"]),
        (35, "python3 -u -c \"open('notes.md', 'a').write('u\\n')\"", true, &["notes.md"], &["notes.md"]),
        (36, "python3 - <<'EOF'\nimport os\nROOT = os.getcwd()\nopen(os.path.join(ROOT, 'out.txt'), 'w').write('x')\nEOF", true, &[], &["out.txt"]),
        (37, "python3 - <<'EOF'\nimport fileinput\nfor line in fileinput.input('config.toml', inplace=True):\n    print(line.replace('OLD', 'NEW'), end='')\nEOF", true, &[], &["config.toml"]),
        (38, "python3 gen_fixture.py > fixture.json || true", true, &[], &["fixture.json"]),
        (39, "python3 - <<'EOF'\nfrom pathlib import Path\nPath('src/app.py').open(mode='w').write('x = 2\\n')\nEOF", true, &["src/app.py"], &["src/app.py"]),
        (40, "sed -i '' -e 's/a/b/' f.txt", true, &["f.txt"], &["f.txt"]),
        (41, "sed -i 's/a/b/' f.txt", false, &["f.txt"], &[]),
        (42, "sed -i '' 's/x/y/' src/*.rs", true, &[], &[]),
        (43, "sed -n '1,2p' notes.md", true, &[], &[]),
        (44, "perl -i -pe 's/x/y/' a.conf", true, &["a.conf"], &["a.conf"]),
        (45, "perl -0777 -i -pe 's/a/z/s' a.txt", true, &["a.txt"], &["a.txt"]),
        (46, "cat <<'EOF' > src/new.rs\nfn main() {}\nEOF", true, &["src/new.rs"], &["src/new.rs"]),
        (47, "tee README.md <<'EOF' > /dev/null\n# readme\nEOF", true, &["README.md"], &["README.md"]),
        (48, "cat a.txt b.txt > combined.txt", true, &["combined.txt"], &["combined.txt"]),
        (49, "printf '%s\\n' one two >> notes.md", true, &["notes.md"], &["notes.md"]),
        (50, "sed -i '' \"s/$OLD/NEW/\" config.toml", true, &["config.toml"], &[]),
        (51, "npm test > test.log 2>&1 || true", true, &[], &["test.log"]),
        (52, "ls > files.txt", true, &[], &["files.txt"]),
        (53, "echo \"$HOME\" > where.txt", true, &["where.txt"], &["where.txt"]),
        (54, "echo x > \"$OUT\" || true", true, &[], &[]),
        (55, "find . -name '*.txt' -exec sed -i '' 's/a/q/' {} +", true, &[], &["a.txt", "f.txt", "file.txt"]),
        (56, "echo done >&2", true, &[], &[]),
        (57, "cd sub && sed -i '' 's/m/n/' m.rs", true, &["sub/m.rs"], &["sub/m.rs"]),
        (58, "OUT=gen; python3 - <<EOF\nopen('$OUT/a.txt', 'w').write('x')\nEOF", true, &[], &["gen/a.txt"]),
        (59, "F=b.txt; python3 -c \"open('$F', 'w').write('x')\"", true, &[], &["b.txt"]),
        (60, "(cd sub && echo hi > s.txt) && echo top > top.txt", true, &["sub/s.txt", "top.txt"], &["sub/s.txt", "top.txt"]),
        (61, "pushd sub > /dev/null && echo hi > p.txt", true, &["sub/p.txt"], &["sub/p.txt"]),
        (62, "python3 - <<'EOF'\nfrom pathlib import Path\nPath('t.txt').write_text('t')\nPath('t.txt').unlink()\nEOF", true, &["t.txt"], &[]),
        (63, "python3 - <<'EOF'\nimport sys\nif len(sys.argv) > 5:\n    open('never.txt', 'w').write('x')\nprint('dry run')\nEOF", true, &["never.txt"], &[]),
        (64, "python3 -c \"open('missing/dir/x.txt', 'w').write('x')\"", false, &["missing/dir/x.txt"], &[]),
        (65, "python3 -c \"open('a.txt', 'w').write('x')\" && false", false, &["a.txt"], &["a.txt"]),
        (66, "python3 -c \"open('nope/b.txt', 'w')\"; echo ok", true, &["nope/b.txt"], &[]),
        (67, "cat <<'EOF' | python3\nopen('piped.txt', 'w').write('p')\nEOF", true, &["piped.txt"], &["piped.txt"]),
        (68, "python3 - <<'PY-END'\nopen('dash.txt', 'w').write('d')\nPY-END\necho after > after.txt", true, &["dash.txt", "after.txt"], &["after.txt", "dash.txt"]),
    ];

    #[test]
    fn the_68_commands_run_for_real() {
        let (mut exact, mut misses, mut wrong) = (Vec::new(), Vec::new(), Vec::new());
        for (n, cmd, ok, names, truth) in BATTERY {
            let got = rel(bash_writes(cmd, Some("/w")));
            assert_eq!(got, names, "case {n}: {cmd}");
            // (rule 5: a failed command's files are not counted)
            let counted: Vec<&str> = if ok { got.iter().map(String::as_str).collect() } else { Vec::new() };
            let named_wrong: Vec<String> = counted.iter().filter(|p| !truth.contains(p)).map(|p| p.to_string()).collect();
            let missed: Vec<&str> = truth.iter().copied().filter(|p| !counted.contains(p)).collect();
            match (named_wrong.is_empty(), missed.is_empty()) {
                (true, true) => exact.push(n),
                (true, false) => misses.push((n, missed)),
                (false, _) => wrong.push((n, named_wrong, missed)),
            }
        }
        println!("68 commands: {} exact; {} misses: {misses:?}; {} named what they did not change: {wrong:?}", exact.len(), misses.len(), wrong.len());
        // misses are allowed (`Path as P`, open(file=...), a name made by the program, the shell
        // or fileinput, a log, find -exec, a file written before `&& false`)
        assert_eq!(misses.iter().map(|m| m.0).collect::<Vec<_>>(), [32, 33, 36, 37, 38, 51, 52, 55, 58, 59, 65]);
        // no wrong path, no read-only script: the only names of files the command left as they
        // were are the files its words do write, where the words cannot tell: a sed -i that
        // matched nothing (50), a file written then deleted (62), a write in a branch that did
        // not run (63), a failure hidden by `; echo ok` (66, rule 5's limit)
        let wrong: Vec<String> = wrong.iter().map(|w| format!("{} {} missed {}", w.0, w.1.join(","), w.2.len())).collect();
        assert_eq!(wrong, ["50 config.toml missed 0", "62 t.txt missed 0", "63 never.txt missed 0", "66 nope/b.txt missed 0"]);
        assert_eq!(exact.len(), 53);
        for (n, ..) in BATTERY.iter().filter(|c| (1..=17).contains(&c.0)) {
            assert!(exact.contains(n), "a read-only script (case {n}) names nothing");
        }
    }

    #[test]
    fn the_rule_in_detail() {
        let w = |c: &str| rel(bash_writes(c, Some("/w")));
        // the subshell's cd ends at its ")"; pushd moves like cd, popd forgets
        assert_eq!(w("(cd sub && python3 -c \"open('a.txt', 'w')\"); echo x > b.txt"), ["sub/a.txt", "b.txt"]);
        assert_eq!(w("pushd lib && sed -i '' 's/a/b/' x.rs && popd && echo y > z.txt"), ["lib/x.rs"]);
        assert_eq!(w("cd /elsewhere/p && echo x > n.txt && cd .. && echo y > m.txt"), ["/elsewhere/p/n.txt", "/elsewhere/m.txt"]);
        assert_eq!(w("cd - && echo x > a.txt; cd ~ && echo y > b.txt"), Vec::<String>::new());
        // a redirection's file is no argument
        assert_eq!(w("sed -i 's/a/b/' f.txt 2>&1; tee t.txt < in.txt; cd sub 2>/dev/null && echo x > s.txt"), ["f.txt", "t.txt", "sub/s.txt"]);
        // python's own options, a folder before python, python3.12, -X with its value
        assert_eq!(w("/usr/bin/python3.12 -X utf8 -B -c \"open('a.txt', 'x').write('1')\""), ["a.txt"]);
        assert_eq!(w("python3 -m pip install x > log.txt"), Vec::<String>::new());
        // pathlib bound to a name; .open(mode='w'); r+ alone is not a write, w+ is
        assert_eq!(w("python3 - <<'EOF'\nimport pathlib\nout = pathlib.PurePath('gen/o.txt')\nout.open(mode='w').write('o')\nEOF"), ["gen/o.txt"]);
        assert_eq!(w("python3 -c \"open('a.txt', 'r+'); open('b.txt', 'w+')\""), ["b.txt"]);
        // a name bound again (+=, a loop) is not literal; a path built by the shell is never named
        assert_eq!(w("python3 - <<'EOF'\np = 'a.txt'\np += '.bak'\nopen(p, 'w').write('')\nEOF"), Vec::<String>::new());
        assert_eq!(w("python3 - <<EOF\nopen('$HOME/x.txt', 'w')\nopen('`date`.txt', 'w')\nEOF"), Vec::<String>::new());
        // redirections: > >> >| &> 1> after cat, echo, printf; not 2>, not another program's
        assert_eq!(w("echo a > a.txt; echo b >> b.txt; echo c >| c.txt; echo d &> d.txt; echo e 1> e.txt; echo f 2> f.txt; make > g.txt"), ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"]);
        // a heredoc tag with a dash, tee, gsed and perl -i.bak
        assert_eq!(w("cat <<'END-OF-NOTE' > n.md\n> not a redirect\nEND-OF-NOTE\ntee -a l.txt < n.md; gsed -i 's/a/b/' g.txt; perl -i.bak -pe 's/a/b/' p.txt"), ["n.md", "l.txt", "g.txt", "p.txt"]);
        // scratch folders are not the project's, unless the chat works there; no folder: only
        // absolute paths; the same file once
        assert_eq!(rel(bash_writes("echo x > /tmp/a.txt; echo y > b.txt", Some("/tmp/w"))), ["/tmp/w/b.txt"]);
        assert_eq!(bash_writes("echo x > a.txt; echo y > /w/b.txt; echo z >> /w/b.txt", None), ["/w/b.txt"]);
        // Windows: Claude Code's cwd there, joined with backslashes as Edit names files there
        assert_eq!(bash_writes("cd sub && echo x > a.txt; echo y > ../../b.txt", Some("C:\\Users\\me\\p")), ["C:\\Users\\me\\p\\sub\\a.txt", "C:\\Users\\me\\b.txt"]);
        // nothing at all to read: no panic
        for odd in ["", "'", "\"", "$(", "<<", "python3 -c", "python3 - <<'EOF'", "python3 -c \"open(\"", "echo >", "sed -i", "perl -i", "cd", "(((", ")))"] {
            let _ = bash_writes(odd, Some("/w"));
        }
    }

    /// The review's cases (card-edits-review/review_cases.py, run for real where they can run):
    /// no false name, no path holding $, no read-only one-liner.
    #[test]
    fn the_reviews_cases() {
        let w = |c: &str| rel(bash_writes(c, Some("/w")));
        let none = Vec::<String>::new();
        // read-only one-liners: a module, a lib folder or -e's script in the word turns no -i on
        for c in [
            "perl -MList::Util=sum -lane 'print sum @F' numbers.txt",
            "perl -Ilib -ne 'print if /^sub /' lib/App.pm",
            "perl -I lib -ne 'print' lib/App.pm",
            "perl -MTime::Piece -ne 'print Time::Piece->strptime($1, \"%Y-%m-%d\")->epoch, \"\\n\" if /^(\\d{4}-\\d\\d-\\d\\d)/' access.log",
            "perl -MDigest::MD5=md5_hex -0777 -ne 'print md5_hex($_), \"\\n\"' dist/app.bin",
            "perl -MFile::Basename -le 'print basename($ARGV[0])' src/main.rs",
            "perl -Mstrict -Mwarnings -ne 'print if /a/' a.txt",
            "sed -ne's/^fix: //p' notes.md CHANGELOG.md",
            "sed -n -e '/fn main/,/^}/p' src/main.rs",
            "sed -f fix.sed src/main.rs",
        ] {
            assert_eq!(w(c), none, "{c}");
        }
        // in place, however it is spelled
        assert_eq!(w("perl -pi.orig -e 's/a/b/' -e 's/c/d/' a.txt; perl -i -Mstrict -pe 's/a/b/' -- b.txt"), ["a.txt", "b.txt"]);
        assert_eq!(w("sed -Ei 's/a/b/' c.txt; sed -e's/a/b/' -i d.txt; sed --in-place=.bak --expression='s/a/b/' e.txt"), ["c.txt", "d.txt", "e.txt"]);
        // a path holding $ is never named, nor one after a cd to such a path
        for c in [
            "cd $SUB && echo x > a.txt",
            "cd ${SUB} && sed -i '' 's/a/b/' x.rs",
            "pushd $SUB > /dev/null && python3 -c \"open('p.txt', 'w').write('p')\"",
            "cd $SUB/deeper && cat > notes.txt <<'EOF'\nx\nEOF",
            "cd '$X' && echo x > a.txt",
            "echo x > $OUT; sed -i '' 's/a/b/' $F; echo y > pre$X.txt",
        ] {
            assert_eq!(w(c), none, "{c}");
        }
        // a cd that may not have run: relative paths after it are not named; a { } group's is
        assert_eq!(w("{ cd sub; echo x > a.txt; }"), ["sub/a.txt"]);
        assert_eq!(w("if [ -d sub ]; then cd sub; fi; echo x > a.txt"), none);
        assert_eq!(w("cd nosuch 2>/dev/null || true; echo x > a.txt"), none);
        assert_eq!(w("test -d sub || cd other; echo x > a.txt"), none);
        assert_eq!(w("cd sub || exit 1; echo x > a.txt"), ["sub/a.txt"]);
        assert_eq!(w("cd sub & echo x > a.txt; echo | cd other; echo y > b.txt"), none);
        // a commit message or a PR body in "$(cat <<'EOF' ... EOF\n)", an odd " in it: one word
        assert_eq!(w("git commit -q -m \"$(cat <<'EOF'\nSupport 12\" screens\n\necho done > status.txt\nEOF\n)\""), none);
        assert_eq!(w("echo \"$(cat <<'EOF'\n## Summary\nAdds the 5\" icons.\n\n    sed -i '' 's/a/b/' config.toml\nEOF\n)\" && echo ok > ok.txt"), ["ok.txt"]);
        assert_eq!(w("echo $(( 7 > 3 )) > n.txt"), ["n.txt"]);
        // two heredocs on one line: each body with its own command
        assert_eq!(w("cat <<'A' > notes.md && python3 - <<'B'\nTo save, call open('config.json', 'w') once.\nA\nprint('hi')\nB"), ["notes.md"]);
        assert_eq!(w("python3 - <<'EOF' && echo done\nopen('w.txt', 'w').write('w')\nEOF"), ["w.txt"]);
        // shutil into a folder: the file there; to a name that may be a folder: nothing
        assert_eq!(w("python3 -c \"import shutil; shutil.copy('a.txt', 'backup/')\""), ["backup/a.txt"]);
        assert_eq!(w("python3 -c \"import shutil; shutil.move('build/out.js', 'dist')\""), none);
        assert_eq!(w("python3 -c \"import shutil; shutil.copy('sub/x.rs', '.')\""), ["x.rs"]);
        assert_eq!(w("python3 -c \"import shutil; shutil.copy('LICENSE', 'pkg/LICENSE'); shutil.copyfile('a', 'b')\""), ["pkg/LICENSE", "b"]);
        // ~ is never named; an absolute path is made plain; a name holding : is no drive
        assert_eq!(w("echo 'export X=1' >> ~/.bashrc; echo x > /ABS/./p/../a.txt; python3 -c \"open('a:b.txt', 'w')\""), ["/ABS/a.txt", "a:b.txt"]);
        // Windows: a cd to a drive path, C:/ and Git Bash's /c/ named as Edit names them there;
        // its temp folder is scratch
        let win = |c: &str| bash_writes(c, Some("C:\\Users\\me\\p"));
        assert_eq!(win("cd \"C:\\Users\\me\\p\\sub\" && echo x > a.txt"), ["C:\\Users\\me\\p\\sub\\a.txt"]);
        assert_eq!(win("cd C:/Users/me/p/sub && sed -i 's/a/b/' x.rs"), ["C:\\Users\\me\\p\\sub\\x.rs"]);
        assert_eq!(win("echo x > C:/Users/me/p/a.txt; cd /c/Users/me/p/sub && echo y > b.txt"), ["C:\\Users\\me\\p\\a.txt", "C:\\Users\\me\\p\\sub\\b.txt"]);
        assert_eq!(win("cat > \"C:\\Users\\me\\AppData\\Local\\Temp\\claude\\p\\s1\\scratchpad\\plan.md\" <<'EOF'\nplan\nEOF"), none);
        // on POSIX, /c/x is a folder like any other
        assert_eq!(bash_writes("echo x > /c/x.txt", Some("/w")), ["/c/x.txt"]);
    }

    // ------------------------------------------------------------ the handoff (handoff.rs tail_in)

    fn said(ts: &str, text: &str) -> String {
        format!(r#"{{"type":"user","timestamp":"{ts}","message":{{"content":{}}}}}"#, Json::from(text))
    }

    fn call(id: &str, tool: &str, input: Json, side: bool) -> String {
        call_in(id, tool, input, side, "/w/p")
    }

    fn call_in(id: &str, tool: &str, input: Json, side: bool, cwd: &str) -> String {
        let block = Json::o(vec![("type", "tool_use".into()), ("id", id.into()), ("name", tool.into()), ("input", input)]);
        let o = Json::o(vec![("type", "assistant".into()), ("isSidechain", side.into()), ("cwd", cwd.into()), ("message", Json::o(vec![("content", Json::Arr(vec![block]))]))]);
        o.to_string()
    }

    /// The other session's condition 3: a file once, however Edit and the shell spell it.
    #[test]
    fn the_handoff_shows_a_file_once_however_it_is_spelled() {
        let edit = |p: &str| Json::o(vec![("file_path", p.into()), ("old_string", "a".into()), ("new_string", "b".into())]);
        let cmd = |c: &str| Json::o(vec![("command", c.into())]);
        let posix = [
            said("1", "fix it"),
            call_in("t1", "Edit", edit("/w/p/src/a.rs"), false, "/w/p"),
            result("t1", false),
            call_in("t2", "Bash", cmd("sed -i '' 's/a/b/' /w/p/./src/a.rs"), false, "/w/p"),
            result("t2", false),
            // (a folder from the shell: not named)
            call_in("t3", "Bash", cmd("cd $PKG_DIR && sed -i '' 's/a/b/' setup.cfg"), false, "/w/p"),
            result("t3", false),
        ];
        assert_eq!(crate::handoff::tail_in(posix.join("\n").as_bytes()).unwrap().files, ["/w/p/src/a.rs"]);
        let at = "C:\\Users\\me\\p";
        let windows = [
            said("1", "fix it"),
            call_in("t1", "Edit", edit("C:\\Users\\me\\p\\src\\a.rs"), false, at),
            result("t1", false),
            call_in("t2", "Bash", cmd("sed -i 's/a/b/' C:/Users/me/p/src/a.rs && sed -i 's/c/d/' /c/Users/me/p/src/a.rs"), false, at),
            result("t2", false),
            call_in("t3", "Bash", cmd("cd \"C:\\Users\\me\\p\\src\" && echo x > b.rs"), false, at),
            result("t3", false),
        ];
        assert_eq!(crate::handoff::tail_in(windows.join("\n").as_bytes()).unwrap().files, ["C:\\Users\\me\\p\\src\\a.rs", "C:\\Users\\me\\p\\src\\b.rs"]);
    }

    fn bash(id: &str, command: &str) -> String {
        call(id, "Bash", Json::o(vec![("command", command.into())]), false)
    }

    /// A call's result as Claude Code 2.1.332 writes it: toolUseResult an object on success, a
    /// string on failure.
    fn result(id: &str, error: bool) -> String {
        let mut block = Json::o(vec![("type", "tool_result".into()), ("tool_use_id", id.into()), ("content", (if error { "Error: Exit code 1\nTraceback" } else { "(Bash completed with no output)" }).into())]);
        let copy = if error {
            block.set("is_error", true.into());
            Json::from("Error: Exit code 1\nTraceback")
        } else {
            Json::o(vec![("stdout", "".into()), ("stderr", "".into()), ("interrupted", false.into())])
        };
        Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![block]))])), ("toolUseResult", copy)]).to_string()
    }

    fn reply(text: &str) -> String {
        format!(r#"{{"type":"assistant","message":{{"id":"m","content":[{{"type":"text","text":{}}}],"usage":{{"input_tokens":1}}}}}}"#, Json::from(text))
    }

    #[test]
    fn the_handoff_lists_shell_writes() {
        let heredoc = "python3 - <<'EOF'\nfrom pathlib import Path\np = Path('src/a.rs')\np.write_text(p.read_text().replace('x', 'y'))\nEOF";
        let lines = [
            said("1", "fix the parser"),
            call("t1", "Edit", Json::o(vec![("file_path", "/w/p/src/a.rs".into()), ("old_string", "a".into()), ("new_string", "b".into())]), false),
            result("t1", false),
            // the same file by a python3 heredoc: shown once
            bash("t2", heredoc),
            result("t2", false),
            // a write that failed; a read-only script
            bash("t3", "python3 -c \"open('missing/x.txt', 'w').write('x')\""),
            result("t3", true),
            bash("t4", "python3 -c \"print(open('notes.md').read())\""),
            result("t4", false),
            bash("t5", "sed -i '' 's/a/b/' notes.md && cargo test"),
            result("t5", false),
            // a helper's write (its sidechain): not the chat's
            call("h1", "Bash", Json::o(vec![("command", "echo x > helper.txt".into())]), true),
            result("h1", false),
            reply("Done."),
            // a write whose result never came (the chat ended first)
            bash("t6", "echo x > unsure.txt"),
        ];
        let t = crate::handoff::tail_in(lines.join("\n").as_bytes()).unwrap();
        assert_eq!(t.files, ["/w/p/src/a.rs", "/w/p/notes.md"]);
        assert_eq!(t.said, ["fix the parser"]);
        let c = crate::handoff::card(&t, "the chat before this compaction", Path::new("/w/p")).unwrap();
        assert!(c.contains("  Files changed: src/a.rs, notes.md\n"), "{c}");
        // an Edit after the shell write moves the file to the end, still once
        let mut more = lines.to_vec();
        more.push(call("t7", "Write", Json::o(vec![("file_path", "/w/p/src/a.rs".into()), ("content", "z".into())]), false));
        assert_eq!(crate::handoff::tail_in(more.join("\n").as_bytes()).unwrap().files, ["/w/p/notes.md", "/w/p/src/a.rs"]);
    }

    #[test]
    fn the_handoff_keeps_its_caps_with_many_shell_writes() {
        let mut lines = vec![said("1", "first ask"), said("2", "second ask"), said("3", "now write the forty modules")];
        let deep = "very/deep/folder/".repeat(6);
        for i in 0..40 {
            lines.push(bash(&format!("b{i}"), &format!("python3 - <<'EOF'\nopen('{deep}m{i:02}.py', 'w').write('x = {i}')\nEOF")));
            lines.push(result(&format!("b{i}"), false));
            if i % 10 == 0 {
                lines.push(call(&format!("e{i}"), "Edit", Json::o(vec![("file_path", format!("/w/p/src/e{i:02}.rs").into())]), false));
            }
        }
        lines.push(reply(&"All forty are written. ".repeat(60)));
        let t = crate::handoff::tail_in(lines.join("\n").as_bytes()).unwrap();
        // FILES (12): the newest, Edit's and the shell's in the order written, the last last
        let mut all: Vec<String> = Vec::new();
        for i in 0..40 {
            all.push(format!("/w/p/{deep}m{i:02}.py"));
            if i % 10 == 0 {
                all.push(format!("/w/p/src/e{i:02}.rs"));
            }
        }
        assert_eq!(t.files, all[all.len() - 12..]);
        assert!(t.files.contains(&"/w/p/src/e30.rs".to_string()) && t.files[11].ends_with("m39.py"));
        assert_eq!(t.said, ["first ask", "second ask", "now write the forty modules"]);
        let c = crate::handoff::card(&t, "your chat before /clear", Path::new("/w/p")).unwrap();
        // the card within the start's room (hook.rs START_ROOM, 9,000 characters), the person's
        // last messages before the files, so no file can crowd them out
        assert!(c.chars().count() < 9_000, "{}", c.chars().count());
        let (msgs, files) = (c.find("  Their last messages").unwrap(), c.find("  Files changed: ").unwrap());
        assert!(msgs < files && c[msgs..files].contains("now write the forty modules"), "{c}");
        assert_eq!(c[files..].lines().next().unwrap().matches(", ").count(), 11);
    }
}
