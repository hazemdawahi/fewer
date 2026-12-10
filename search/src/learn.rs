//! Learn once (1.3): the working program a helper wrote for a job is kept, and offered to the
//! next helper that gets a job of the same kind, so that it is not written again (bench A1: one
//! helper wrote its 40-file scan about 3 times; the A1L mock, where the program came with the
//! job: −20%). Only with `learn = on` in fewer's config (`on`; off unless set, and then a
//! helper's job, its result and the store are as without it).
//!
//!   $FEWER_HOME/learned/<pid>.jsonl   a project's programs, one a line: kind, cwd, fp, file,
//!                                     args, said, lines, at
//!   $FEWER_HOME/learned/<pid>/<file>  each program, byte for byte as python3 got it
//!   $FEWER_HOME/learned/lock          held while a project's programs are written again
//!
//! - A PROGRAM is what a helper's own chat shows for sure (`programs_in`, `heredoc`): a Bash call
//!   whose whole command is a python3 heredoc, `python3 [- [ARG...]] <<'TAG'`, its text, and a
//!   line that is TAG: nothing before and nothing after, the tag in quotes (the shell hands the
//!   text over as written), each ARG a plain word; not run in the background; whose result in
//!   that chat is not an error (Claude Code marks every exit but 0 as one) and was not
//!   interrupted. So the text that is kept is the text that ran. Not kept, because the chat does
//!   not hold for sure what ran: a script file made with Write and run by its name (an Edit, a
//!   formatter or the program itself may have changed the file in between), a command with
//!   anything else in it (`cd x &&`, a pipe, `2>&1`), python3's own options, another language.
//! - WORTH KEEPING (`chosen`): MIN_LINES different lines or more, blank ones apart (a shorter one
//!   is written sooner than read), PROGRAM_BYTES at most (a longer one is not kept: never cut), and
//!   no secret in its text or its arguments (secrets.rs: with one hidden it would be another
//!   program, one that never ran, so it is not kept at all). Its helper's own words for the call
//!   (the Bash tool's description) are kept with it, secrets hidden, when they are one line of
//!   SAID_CHARS at most. A program half of whose lines an earlier one has (`again`) is that
//!   program written again: the later one stays.
//! - THE KIND of a job (`kind_of`) is the person's own message, word for word (remember.rs
//!   job_key: each run of white space as one space, any other difference another kind), and only
//!   where that message is the ONLY one the person sent in the chat: a chat's first message says
//!   its job by itself, where a later one ("now the same for the other folder", "ok") leans on
//!   the chat before it, and the same words would name another job. With it: the project (its
//!   pid) and the folder the helper runs in (a program's paths are from there). Where it cannot
//!   be told (no message, a second one, a picture in it, a line that does not parse, a chat past
//!   MAIN_BYTES), nothing is kept and nothing offered: never a guess.
//! - hook.rs agent_done (`keep_from`): the programs of a helper that ended (with a handoff too)
//!   are kept under its chat's kind, the newest PER_KIND of a kind and KEPT of a project (the
//!   oldest go first, their files with them). `fewer memory clear` deletes them all (memory.rs
//!   CLEAR_ALSO).
//! - hook.rs agent_job (`for_helper`): a helper whose chat has the same kind is offered each
//!   kept program whose file is byte for byte as it was kept (`offer`), one line each: how it
//!   ran, what its helper said of it, and the command that runs it now. It is never run for the
//!   helper, and a job is as without `learn` while no program is kept for its kind. The same
//!   store gives the same bytes (no time in the line), for the prompt cache.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

use crate::json::{self, Json};
use crate::remember::Place;
use crate::secrets::Extra;

/// The programs' folder in the store (`fewer memory clear` deletes it: memory.rs CLEAR_ALSO).
pub const DIR: &str = "learned";
/// The first words of each line that goes into a job.
pub const MARK: &str = "fewer learned this job";
/// A program worth keeping has this many different lines or more, blank ones apart.
const MIN_LINES: usize = 8;
/// A program at most, in bytes: a longer one is not kept (a program is whole or not there).
const PROGRAM_BYTES: usize = 16 << 10;
/// A helper's words for its program at most, in characters: longer ones are left out.
const SAID_CHARS: usize = 160;
/// python3's arguments after `-` at most: a command with more is no program here.
const ARGS: usize = 16;
/// The programs of one kind (in one folder) at most, the newest; and of a project.
const PER_KIND: usize = 3;
const KEPT: usize = 60;
/// A helper's chat read for its programs at most, and a main chat read for its only message, in
/// bytes: past either, nothing is kept and nothing offered.
const CHAT_BYTES: u64 = 32 << 20;
const MAIN_BYTES: u64 = 32 << 20;

/// Whether learn once is on: `learn = on` in the store's config. Off unless set.
pub fn on(home: &Path) -> bool {
    crate::config::get(&crate::config::read(home), "learn").is_some_and(|v| v.split('#').next().unwrap_or("").trim().eq_ignore_ascii_case("on"))
}

/// A program a helper ran: python3's arguments after `-`, its text, and its helper's own words
/// for the call (the Bash tool's description; empty: none).
#[derive(Clone, Debug, PartialEq)]
struct Ran {
    args: Vec<String>,
    text: String,
    said: String,
}

/// One kept program: its kind, the folder it ran in (as the project's root sees it), its text's
/// fingerprint, its file's name in the project's folder of programs, python3's arguments, its
/// helper's words for it, how many lines it has and when it was kept (ms).
#[derive(Clone, Debug, PartialEq)]
struct Rec {
    kind: String,
    cwd: String,
    fp: String,
    file: String,
    args: Vec<String>,
    said: String,
    lines: usize,
    at: i64,
}

impl Rec {
    fn json(&self) -> Json {
        let s = |v: &str| Json::Str(v.to_string());
        Json::o(vec![
            ("kind", s(&self.kind)),
            ("cwd", s(&self.cwd)),
            ("fp", s(&self.fp)),
            ("file", s(&self.file)),
            ("args", Json::Arr(self.args.iter().map(|a| s(a)).collect())),
            ("said", s(&self.said)),
            ("lines", Json::Num(self.lines.to_string())),
            ("at", Json::Num(self.at.to_string())),
        ])
    }

    /// (a line whose file's name or arguments are not of fewer's own making is no record: both
    /// go into a command a helper is shown)
    fn of(j: &Json) -> Option<Rec> {
        let s = |k: &str| j.get(k).and_then(|v| v.str()).map(str::to_string);
        let args: Vec<String> = j.get("args")?.arr()?.iter().map(|a| a.str().map(str::to_string)).collect::<Option<_>>()?;
        let (file, said) = (s("file")?, s("said")?);
        let stem = file.strip_suffix(".py")?;
        if stem.is_empty() || !stem.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') || !args.iter().all(|a| plain(a)) || said.chars().any(char::is_control) {
            return None;
        }
        Some(Rec { kind: s("kind")?, cwd: s("cwd")?, fp: s("fp")?, file, args, said, lines: j.get("lines").and_then(|v| v.int()).unwrap_or(0).max(0) as usize, at: j.get("at").and_then(|v| v.int()).unwrap_or(0) })
    }
}

/// A project's list of programs in the store, and the folder that holds them.
fn index(home: &Path, pid: &str) -> PathBuf {
    home.join(DIR).join(format!("{pid}.jsonl"))
}

fn files(home: &Path, pid: &str) -> PathBuf {
    home.join(DIR).join(pid)
}

fn read(index: &Path) -> Vec<Rec> {
    let Ok(text) = fs::read(index) else { return Vec::new() };
    text.split(|&b| b == b'\n').filter(|l| !l.is_empty()).filter_map(|l| json::parse(l).ok()).filter_map(|j| Rec::of(&j)).collect()
}

/// An argument that needs no quotes in a shell and means only itself there.
fn plain(arg: &str) -> bool {
    !arg.is_empty() && arg.bytes().all(|b| b.is_ascii_alphanumeric() || b"_./=:,@%+-".contains(&b))
}

/// A command that is a python3 heredoc and nothing else, `python3 [- [ARG...]] <<'TAG'`, the
/// text, a line that is TAG: python3's arguments after `-`, and the text. None for any other
/// command: one with something before python3 or after the tag, a tag without quotes (the shell
/// would change `$` and backticks in the text), an option or a file for python3, an argument
/// that is not a plain word.
fn heredoc(command: &str) -> Option<(Vec<String>, String)> {
    let (first, rest) = command.trim().split_once('\n')?;
    let (head, tag) = first.rsplit_once("<<")?;
    let tag = tag.trim();
    let tag = ['\'', '"'].iter().find_map(|q| tag.strip_prefix(*q).and_then(|t| t.strip_suffix(*q)))?;
    if tag.is_empty() || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let mut words = head.split_whitespace();
    if words.next() != Some("python3") {
        return None;
    }
    let args: Vec<&str> = match words.next() {
        None => Vec::new(),
        Some("-") => words.collect(),
        Some(_) => return None,
    };
    if args.len() > ARGS || !args.iter().all(|a| plain(a)) {
        return None;
    }
    let mut text = String::new();
    let mut lines = rest.split('\n');
    loop {
        let line = lines.next()?;
        if line == tag {
            break;
        }
        text.push_str(line);
        text.push('\n');
    }
    lines.next().is_none().then(|| (args.iter().map(|a| a.to_string()).collect(), text))
}

/// The programs a helper's own chat (`chat`: its text) shows it ran with success, in the order
/// it ran them: each Bash call that is a python3 heredoc (`heredoc`), not sent to the background,
/// whose result in the chat is not an error and was not interrupted. A call with no result (the
/// chat ended first) is none.
fn programs_in(chat: &[u8]) -> Vec<Ran> {
    let mut calls: Vec<(String, Ran)> = Vec::new();
    let mut fine: BTreeSet<String> = BTreeSet::new();
    for l in chat.split(|&c| c == b'\n') {
        let Ok(s) = std::str::from_utf8(l) else { continue };
        if !s.contains("\"type\":\"assistant\"") && !s.contains("\"type\":\"tool_result\"") {
            continue;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { continue };
        match o.get("type").and_then(Json::str) {
            Some("assistant") => {
                let Some(parts) = o.get("message").and_then(|m| m.get("content")).and_then(Json::arr) else { continue };
                for p in parts {
                    if p.get("type").and_then(Json::str) != Some("tool_use") || p.get("name").and_then(Json::str) != Some("Bash") {
                        continue;
                    }
                    let (Some(id), Some(input)) = (p.get("id").and_then(Json::str), p.get("input")) else { continue };
                    if input.get("run_in_background").and_then(Json::bool) == Some(true) {
                        continue;
                    }
                    let Some((args, text)) = input.get("command").and_then(Json::str).and_then(heredoc) else { continue };
                    let said = input.get("description").and_then(Json::str).unwrap_or("").trim().to_string();
                    calls.push((id.to_string(), Ran { args, text, said }));
                }
            }
            Some("user") => {
                // (the line's toolUseResult says when a call was stopped or went on in the
                // background: its result is then no word on how the program ended)
                let stopped = o.get("toolUseResult").is_some_and(|r| r.get("interrupted").and_then(Json::bool) == Some(true) || r.get("backgroundTaskId").is_some_and(|b| !b.is_null()));
                for (id, error) in crate::edits::results(&o) {
                    if !error && !stopped {
                        fine.insert(id);
                    }
                }
            }
            _ => {}
        }
    }
    calls.into_iter().filter(|(id, _)| fine.contains(id)).map(|(_, r)| r).collect()
}

/// A program's lines, each once, without the white space around them; blank ones apart.
fn lines_of(text: &str) -> BTreeSet<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
}

/// Whether one of two programs is the other written again: half or more of the lines of the one
/// with fewer are lines of the other too (the same text: all of them).
fn again(a: &str, b: &str) -> bool {
    let (a, b) = (lines_of(a), lines_of(b));
    let shared = a.intersection(&b).count();
    shared > 0 && shared * 2 >= a.len().min(b.len())
}

/// The programs of `ran` (a helper's, in the order it ran them) that are worth keeping: MIN_LINES
/// different lines or more, PROGRAM_BYTES at most, no secret in the text or the arguments (`extra`:
/// secrets.rs store_extras); a program written again in place of the earlier one; the newest
/// PER_KIND. A helper's words for one stay when they are one line of SAID_CHARS at most, their
/// secrets hidden.
fn chosen(ran: Vec<Ran>, extra: &[Extra]) -> Vec<Ran> {
    let mut out: Vec<Ran> = Vec::new();
    for mut r in ran {
        if lines_of(&r.text).len() < MIN_LINES || r.text.len() > PROGRAM_BYTES || r.text.contains('\0') {
            continue;
        }
        if crate::secrets::hide(r.text.as_bytes(), extra).1.total() > 0 || r.args.iter().any(|a| crate::secrets::hide_str(a, extra) != *a) {
            continue;
        }
        let said = crate::secrets::hide_str(&r.said, extra);
        r.said = if said.chars().count() > SAID_CHARS || said.chars().any(char::is_control) { String::new() } else { said };
        out.retain(|e| !again(&e.text, &r.text));
        out.push(r);
    }
    if out.len() > PER_KIND {
        out.drain(..out.len() - PER_KIND);
    }
    out
}

/// The kind of the job a chat's helpers work on (`main`: the chat's transcript): the key
/// (remember.rs job_key) of the ONLY message the person sent in it, in their own words. None
/// where it cannot be told: no message of theirs, a second one, a picture or a document in it,
/// a user line that does not parse, a transcript past MAIN_BYTES.
pub fn kind_of(main: &Path) -> Option<String> {
    let f = fs::File::open(main).ok()?;
    if f.metadata().ok()?.len() > MAIN_BYTES {
        return None;
    }
    let mut only: Option<String> = None;
    for line in io::BufReader::new(f).split(b'\n') {
        let line = line.ok()?;
        if !line.windows(13).any(|w| w == b"\"type\":\"user\"") {
            continue;
        }
        let o = json::parse(line.trim_ascii()).ok()?;
        if !crate::tokens::sent(&o) {
            continue;
        }
        if only.is_some() {
            return None;
        }
        only = Some(crate::remember::said_in(&o)?);
    }
    only.map(|said| crate::remember::job_key(&said))
}

/// The helper's folder as its project's root sees it: "" for the root itself, from it with '/',
/// or whole when it is outside.
fn folder_in(at: &Place) -> Option<String> {
    let (cwd, root) = (crate::remember::canonical(at.cwd), crate::remember::canonical(at.root));
    match cwd.strip_prefix(&root) {
        Ok(rel) => rel.components().map(|c| c.as_os_str().to_str()).collect::<Option<Vec<&str>>>().map(|v| v.join("/")),
        Err(_) => cwd.to_str().map(str::to_string),
    }
}

/// Keep `programs` (a helper's, as `chosen` gives them, the oldest first) for the kind `kind`
/// in the folder of `at`: how many. A kept program of this kind and folder that one of them is
/// written again from (`again`) gives way to it; then the newest PER_KIND of this kind and
/// folder stay, and the newest `cap` of the project. A program's file no line names any more is
/// deleted.
fn keep(at: &Place, kind: &str, programs: &[Ran], now: i64, cap: usize) -> io::Result<usize> {
    use crate::portable::DirBuilderExt;
    let Some(cwd) = folder_in(at) else { return Ok(0) };
    if programs.is_empty() || kind.len() < 12 || !kind.is_ascii() {
        return Ok(0);
    }
    let folder = files(at.home, at.pid);
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder)?;
    let _lock = crate::store::Lock::take(&at.home.join(DIR))?;
    let index = index(at.home, at.pid);
    let mut all = read(&index);
    for p in programs {
        let fp = crate::remember::fingerprint(p.text.as_bytes());
        let file = format!("{}-{fp}.py", &kind[..12]);
        all.retain(|r| !(r.kind == kind && r.cwd == cwd && (r.fp == fp || fs::read_to_string(folder.join(&r.file)).is_ok_and(|t| again(&t, &p.text)))));
        crate::store::write_atomic(&folder.join(&file), p.text.as_bytes())?;
        all.push(Rec { kind: kind.to_string(), cwd: cwd.clone(), fp, file, args: p.args.clone(), said: p.said.clone(), lines: p.text.lines().count(), at: now });
    }
    let mut over = all.iter().filter(|r| r.kind == kind && r.cwd == cwd).count().saturating_sub(PER_KIND);
    all.retain(|r| {
        let goes = over > 0 && r.kind == kind && r.cwd == cwd;
        over -= goes as usize;
        !goes
    });
    if all.len() > cap {
        all.drain(..all.len() - cap);
    }
    let mut out = String::new();
    for r in &all {
        json::write(&r.json(), &mut out);
        out.push('\n');
    }
    crate::store::write_atomic(&index, out.as_bytes())?;
    if let Ok(entries) = fs::read_dir(&folder) {
        for e in entries.flatten() {
            if !all.iter().any(|r| e.file_name().to_str() == Some(r.file.as_str())) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
    Ok(programs.len())
}

/// A path as one word of a shell: as it is when plain, in single quotes otherwise; none for one
/// that is not text, or that holds a single quote or a control character.
fn quoted(p: &Path) -> Option<String> {
    let s = p.to_str()?;
    if s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_./-".contains(&b)) {
        return Some(s.to_string());
    }
    (!s.contains('\'') && !s.chars().any(char::is_control)).then(|| format!("'{s}'"))
}

/// What goes into the job of a helper of the kind `kind` in the folder of `at`: one line for
/// each program kept for that kind and folder whose file is byte for byte as it was kept (the
/// newest first): how it ran, its helper's words for it, and the command that runs it now. None
/// when there is none. The same store gives the same bytes.
fn offer(at: &Place, kind: &str) -> Option<String> {
    let cwd = folder_in(at)?;
    let folder = files(at.home, at.pid);
    let mut lines: Vec<String> = Vec::new();
    for r in read(&index(at.home, at.pid)).iter().rev().filter(|r| r.kind == kind && r.cwd == cwd) {
        let file = folder.join(&r.file);
        if crate::remember::fingerprint_of(&file).as_deref() != Some(r.fp.as_str()) {
            continue;
        }
        let Some(path) = quoted(&file) else { continue };
        let args: String = r.args.iter().map(|a| format!(" {a}")).collect();
        let said = if r.said.is_empty() { String::new() } else { format!("; its helper's words for it: \"{}\"", r.said) };
        lines.push(format!(
            "{MARK}: an earlier helper started by this same message of the person's ran a python3 program of {} lines with success in this folder (as `python3 -{args}`, its text on standard input){said}. fewer kept it as it ran and offers it, not run and not checked: read it, and where it does what your job needs run it, `python3 {path}{args}`, rather than write it again.",
            r.lines
        ));
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The project and folder of a hook's input, in the store `home`, given to `then`.
fn placed<T>(input: &Json, home: &Path, then: impl FnOnce(&Place) -> Option<T>) -> Option<T> {
    let cwd = crate::remember::folder(input)?;
    let root = crate::store::project_root(&cwd);
    let pid = crate::store::pid_for(home, &root).0;
    then(&Place { home, pid: &pid, root: &root, cwd: &cwd })
}

/// What learn once adds to a helper's job (hook.rs agent_job: `input` its input, `home` the
/// store): `offer`'s lines for the kind of the helper's chat (`kind_of`). None: `learn` not on,
/// no program kept for this project (nothing else is read then), a kind that cannot be told, no
/// program of that kind and folder.
pub fn for_helper(input: &Json, home: &Path) -> Option<String> {
    if !on(home) {
        return None;
    }
    placed(input, home, |at| {
        if !index(at.home, at.pid).is_file() {
            return None;
        }
        offer(at, &kind_of(Path::new(input.get("transcript_path").and_then(Json::str)?))?)
    })
}

/// hook.rs agent_done (`input`: PostToolUse's input for the Agent tool, `home` the store): the
/// programs the helper ran with success kept (`kept`), with `learn = on`: how many.
pub fn keep_from(input: &Json, home: &Path, now: i64) -> usize {
    if !on(home) {
        return 0;
    }
    kept(input, home, &crate::secrets::store_extras(), now).unwrap_or(0)
}

/// keep_from's work: the programs of the helper's own chat (programs_in, chosen) kept under the
/// kind of the chat that started it (kind_of). None: no helper's result, a helper that has not
/// ended (one sent to the background), one whose chat is not found or is past CHAT_BYTES, no
/// program worth keeping, a kind that cannot be told.
fn kept(input: &Json, home: &Path, extra: &[Extra], now: i64) -> Option<usize> {
    if !matches!(input.get("tool_name").and_then(Json::str), Some("Agent" | "Task")) {
        return None;
    }
    let resp = input.get("tool_response")?;
    if resp.get("status").and_then(Json::str).is_some_and(|s| s != "completed") {
        return None;
    }
    let id = resp.get("agentId").or_else(|| resp.get("agent_id")).and_then(Json::str)?;
    let main = input.get("transcript_path").and_then(Json::str)?;
    // (a chat a /clear split, hook::helper_parts: every part, the first to the last, as one)
    let parts = crate::hook::helper_parts(main, id);
    let mut bytes = 0;
    for p in &parts {
        bytes += fs::metadata(p).ok()?.len();
    }
    if parts.is_empty() || bytes > CHAT_BYTES {
        return None;
    }
    let chat = match &parts[..] {
        [one] => fs::read(one).ok()?,
        _ => {
            let mut all = Vec::new();
            for p in &parts {
                all.extend(fs::read(p).ok()?);
                all.push(b'\n');
            }
            all
        }
    };
    let programs = chosen(programs_in(&chat), extra);
    if programs.is_empty() {
        return None;
    }
    let kind = kind_of(Path::new(main))?;
    placed(input, home, |at| keep(at, &kind, &programs, now, KEPT).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &str = "Use one helper: review ledger/l01.py to ledger/l03.py with a program and report each RATE.";
    const JOB: &str = "Review ledger/l01.py to ledger/l03.py with a program; report each RATE.";
    /// A program worth keeping: 10 lines.
    const SCAN: &str = "import glob, os, sys\nbase = sys.argv[1] if len(sys.argv) > 1 else \"ledger\"\nrates = dict()\nfor path in sorted(glob.glob(os.path.join(base, \"l*.py\"))):\n    for line in open(path):\n        if line.startswith(\"RATE\"):\n            rates[os.path.basename(path)] = line.split(\"=\")[1].strip()\nfor name in sorted(rates):\n    print(name, rates[name])\nprint(len(rates), \"files\")\n";
    /// Another one, with no line of SCAN's: 9 lines.
    const COUNT: &str = "import pathlib\ntotal = 0\nfor f in sorted(pathlib.Path(\"ledger\").iterdir()):\n    n = len(f.read_text().splitlines())\n    total += n\n    print(f.name, n)\nprint(\"total\", total)\nprint(\"mean\", total / 3)\nprint(\"done\")\n";

    /// The command of a python3 heredoc with `args` after `-` (each with a space before it).
    fn here(args: &str, text: &str) -> String {
        format!("python3 -{args} <<'EOF'\n{text}EOF")
    }

    /// A helper's Bash call as its chat holds it.
    fn bash(id: &str, command: &str, said: &str, background: bool) -> String {
        let mut input = vec![("command", Json::from(command)), ("description", said.into())];
        if background {
            input.push(("run_in_background", true.into()));
        }
        let part = Json::o(vec![("type", "tool_use".into()), ("id", id.into()), ("name", "Bash".into()), ("input", Json::o(input))]);
        Json::o(vec![("type", "assistant".into()), ("isSidechain", true.into()), ("message", Json::o(vec![("role", "assistant".into()), ("content", Json::Arr(vec![part]))]))]).to_string()
    }

    /// A call's result as Claude Code 2.1.332 writes it: toolUseResult an object on success
    /// (`stopped`: interrupted), a string on failure.
    fn result(id: &str, error: bool, stopped: bool) -> String {
        let mut block = Json::o(vec![("type", "tool_result".into()), ("tool_use_id", id.into()), ("content", (if error { "Error: Exit code 1\nTraceback" } else { "l01.py 1" }).into())]);
        let copy = if error {
            block.set("is_error", true.into());
            Json::from("Error: Exit code 1\nTraceback")
        } else {
            Json::o(vec![("stdout", "l01.py 1".into()), ("stderr", "".into()), ("interrupted", stopped.into())])
        };
        Json::o(vec![("type", "user".into()), ("isSidechain", true.into()), ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![block]))])), ("toolUseResult", copy)]).to_string()
    }

    /// A program that ran with success: its call and its result.
    fn ran(id: &str, args: &str, text: &str, said: &str) -> String {
        format!("{}\n{}", bash(id, &here(args, text), said, false), result(id, false, false))
    }

    fn text_of(lines: &[String]) -> Vec<u8> {
        (lines.join("\n") + "\n").into_bytes()
    }

    /// A made-up project (proj/, three files in ledger/), store (`learn = on`) and chats.
    struct Case(PathBuf);

    impl Case {
        fn new(name: &str) -> Case {
            let d = std::env::temp_dir().join(format!("fewer-learn-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            for sub in ["proj/.git", "proj/ledger", "other/.git", "store", "chats"] {
                fs::create_dir_all(d.join(sub)).unwrap();
            }
            let c = Case(fs::canonicalize(&d).unwrap());
            for n in 1..=3 {
                fs::write(c.proj().join(format!("ledger/l0{n}.py")), format!("RATE = {n}\n")).unwrap();
            }
            c.config("learn = on\n");
            c
        }

        fn proj(&self) -> PathBuf {
            self.0.join("proj")
        }

        fn store(&self) -> PathBuf {
            self.0.join("store")
        }

        fn config(&self, text: &str) {
            fs::write(self.store().join("config"), text).unwrap();
        }

        fn chat(&self, chat: &str) -> PathBuf {
            self.0.join("chats").join(format!("{chat}.jsonl"))
        }

        /// A user line with `content` at the end of the chat `chat`.
        fn says(&self, chat: &str, content: Json) {
            use std::io::Write;
            let line = Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", content)]))]).to_string();
            writeln!(fs::OpenOptions::new().create(true).append(true).open(self.chat(chat)).unwrap(), "{line}").unwrap();
        }

        /// A hook's input for the Agent tool in the chat `chat`, run in `cwd`; with `id`, its
        /// helper's result.
        fn input(&self, chat: &str, cwd: &Path, id: Option<&str>) -> Json {
            let path = |p: &Path| -> Json { p.to_string_lossy().as_ref().into() };
            let mut fields = vec![
                ("tool_name", "Agent".into()),
                ("transcript_path", path(&self.chat(chat))),
                ("cwd", path(cwd)),
                ("tool_input", Json::o(vec![("prompt", JOB.into()), ("subagent_type", "general-purpose".into())])),
            ];
            if let Some(id) = id {
                let text = Json::o(vec![("type", "text".into()), ("text", "RATE 1, 2 and 3.".into())]);
                fields.push(("tool_response", Json::o(vec![("status", "completed".into()), ("agentId", id.into()), ("content", Json::Arr(vec![text]))])));
            }
            Json::o(fields)
        }

        /// The helper `id` of `chat` with `lines` in its own chat after its job; then its
        /// result passes (in the project's root): how many programs were kept.
        fn helper(&self, chat: &str, id: &str, lines: &[String]) -> usize {
            let dir = self.0.join("chats").join(chat).join("subagents");
            fs::create_dir_all(&dir).unwrap();
            let job = Json::o(vec![("type", "user".into()), ("isSidechain", true.into()), ("message", Json::o(vec![("role", "user".into()), ("content", JOB.into())]))]).to_string();
            fs::write(dir.join(format!("agent-{id}.jsonl")), format!("{job}\n{}\n", lines.join("\n"))).unwrap();
            keep_from(&self.input(chat, &self.proj(), Some(id)), &self.store(), 7)
        }

        /// What a helper started in `chat`, in the project's root, is offered.
        fn offered(&self, chat: &str) -> Option<String> {
            for_helper(&self.input(chat, &self.proj(), None), &self.store())
        }

        /// The files of the project's programs in the store, in order.
        fn kept_files(&self) -> Vec<PathBuf> {
            let Ok(dirs) = fs::read_dir(self.store().join(DIR)) else { return Vec::new() };
            let mut all: Vec<PathBuf> = dirs.flatten().filter(|d| d.path().is_dir()).flat_map(|d| fs::read_dir(d.path()).unwrap().flatten().map(|e| e.path())).collect();
            all.sort();
            all
        }
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_python3_heredoc_alone_is_a_program_and_no_other_command_is() {
        let p = "import sys\nprint(sys.argv)\n";
        assert_eq!(heredoc(&here(" ledger", p)), Some((vec!["ledger".to_string()], p.to_string())));
        assert_eq!(heredoc(&format!("python3 - a/b.py --all x=1 << \"PY_1\"\n{p}PY_1\n")), Some((vec!["a/b.py".to_string(), "--all".to_string(), "x=1".to_string()], p.to_string())));
        assert_eq!(heredoc(&format!("  python3 <<'EOF'\n{p}EOF  \n")), Some((Vec::new(), p.to_string())));
        // (a text with a `$`, a backtick and a blank line is kept as written: the tag is quoted)
        let odd = "x = \"$HOME `id`\"\n\nprint(x)\n";
        assert_eq!(heredoc(&here("", odd)).unwrap().1, odd);
        for other in [
            format!("python3 - <<EOF\n{p}EOF"),                    // the shell reads the text: `$`, backticks
            format!("cd ledger && python3 - <<'EOF'\n{p}EOF"),     // something before
            format!("python3 - <<'EOF'\n{p}EOF\nrm -rf x"),        // something after
            format!("python3 - <<'EOF' | head -5\n{p}EOF"),        // a pipe
            format!("python3 - <<'EOF' 2>&1\n{p}EOF"),             // a redirect
            format!("python3 - > out.txt <<'EOF'\n{p}EOF"),        // a redirect before
            format!("python3 - \"$X\" <<'EOF'\n{p}EOF"),           // an argument the shell changes
            format!("python3 - a;b <<'EOF'\n{p}EOF"),              // two commands
            format!("python3 -u - <<'EOF'\n{p}EOF"),               // an option of python3's
            format!("python3 scan.py <<'EOF'\n{p}EOF"),            // a file runs, not the text
            format!("python - <<'EOF'\n{p}EOF"),                   // another program
            format!("python3 - <<'EOF'\n{p}"),                     // no end
            format!("python3 - <<'EOF'\n{p}EOF \nprint(1)\nEOF2"), // the tag's line is not the tag alone
            format!("python3 - <<-'EOF'\n{p}EOF"),                 // tabs taken off
            "python3 -c 'print(1)'".to_string(),
            "python3 scan.py ledger".to_string(),
            String::new(),
        ] {
            assert_eq!(heredoc(&other), None, "{other}");
        }
    }

    #[test]
    fn only_a_program_that_ran_with_success_is_taken_from_a_helpers_chat() {
        let lines = vec![
            ran("t1", " ledger", SCAN, "Scan the ledger"),
            format!("{}\n{}", bash("t2", &here("", COUNT), "failed", false), result("t2", true, false)),
            format!("{}\n{}", bash("t3", &here("", COUNT), "stopped", false), result("t3", false, true)),
            format!("{}\n{}", bash("t4", &here("", COUNT), "in the background", true), result("t4", false, false)),
            bash("t5", &here("", COUNT), "no result: the chat ended first", false),
            format!("{}\n{}", bash("t6", "python3 scan.py", "a file, not a heredoc", false), result("t6", false, false)),
            ran("t7", "", COUNT, ""),
        ];
        let got = programs_in(&text_of(&lines));
        assert_eq!(
            got,
            vec![
                Ran { args: vec!["ledger".to_string()], text: SCAN.to_string(), said: "Scan the ledger".to_string() },
                Ran { args: Vec::new(), text: COUNT.to_string(), said: String::new() },
            ]
        );
        // (a result that went on in the background says only that it started)
        let late = Json::o(vec![
            ("type", "user".into()),
            ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![Json::o(vec![("type", "tool_result".into()), ("tool_use_id", "t8".into()), ("content", "started".into())])]))])),
            ("toolUseResult", Json::o(vec![("stdout", "".into()), ("backgroundTaskId", "b1".into())])),
        ]);
        assert_eq!(programs_in(&text_of(&[bash("t8", &here("", COUNT), "", false), late.to_string()])), Vec::new());
        assert_eq!(programs_in(b""), Vec::new());
    }

    #[test]
    fn a_program_is_kept_whole_with_no_secret_and_one_written_again_takes_the_earlier_ones_place() {
        let one = |text: &str, said: &str| Ran { args: Vec::new(), text: text.to_string(), said: said.to_string() };
        let texts = |v: &[Ran]| -> Vec<String> { v.iter().map(|r| r.text.clone()).collect() };
        // too short, too long: not kept, and never cut
        let short: String = SCAN.lines().take(MIN_LINES - 1).map(|l| format!("{l}\n")).collect();
        let long = format!("{SCAN}{}", "print('x')\n".repeat(PROGRAM_BYTES / 11));
        assert!(long.len() > PROGRAM_BYTES);
        assert_eq!(chosen(vec![one(&short, ""), one(&long, "")], &[]), Vec::new());
        let blanks = format!("{short}\n\n\n\n");
        assert_eq!(chosen(vec![one(&blanks, "")], &[]), Vec::new(), "blank lines do not count");
        // a secret in the text or in an argument: not kept at all
        let key = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
        let with_key = format!("{SCAN}KEY = \"{key}\"\n");
        let by_arg = Ran { args: vec![key.clone()], text: SCAN.to_string(), said: String::new() };
        assert_eq!(chosen(vec![one(&with_key, ""), by_arg], &[]), Vec::new());
        // its helper's words: kept when one line of SAID_CHARS at most, a secret in them hidden
        let said = chosen(vec![one(SCAN, &format!("scan with {key}"))], &[]);
        assert!(said.len() == 1 && !said[0].said.contains(&key) && said[0].said.starts_with("scan with "), "{said:?}");
        for odd in ["two\nlines".to_string(), "x".repeat(SAID_CHARS + 1)] {
            assert_eq!(chosen(vec![one(SCAN, &odd)], &[]), vec![one(SCAN, "")]);
        }
        // written again (a line changed, two added): the later one stays; another program stays too
        let second = format!("{}print(\"checked\")\nprint(\"twice\")\n", SCAN.replace("\"files\"", "\"modules\""));
        assert!(again(SCAN, &second) && again(&second, SCAN) && again(SCAN, SCAN) && !again(SCAN, COUNT));
        assert_eq!(texts(&chosen(vec![one(SCAN, "v1"), one(COUNT, ""), one(&second, "v2"), one(&second, "v2 once more")], &[])), vec![COUNT.to_string(), second.clone()]);
        // the newest PER_KIND of a helper's
        let many: Vec<Ran> = (0..PER_KIND + 2).map(|n| one(&(0..MIN_LINES).map(|l| format!("print({n}, {l})\n")).collect::<String>(), "")).collect();
        assert_eq!(chosen(many.clone(), &[]), many[2..].to_vec());
    }

    #[test]
    fn the_kind_of_a_job_is_the_only_message_the_person_sent_in_the_chat_word_for_word() {
        let c = Case::new("kind");
        assert_eq!(kind_of(&c.chat("none")), None, "no chat");
        c.says("a", MESSAGE.into());
        let kind = kind_of(&c.chat("a")).unwrap();
        assert_eq!(kind, crate::remember::job_key(MESSAGE));
        // how it is wrapped does not matter; Claude Code's own lines are no message of theirs
        c.says("b", Json::Arr(vec![Json::o(vec![("type", "text".into()), ("text", format!("<system-reminder>\nnote\n</system-reminder>\n{}", MESSAGE.replace(": ", ":\n   ")).into())])]));
        c.says("b", Json::Arr(vec![Json::o(vec![("type", "tool_result".into()), ("tool_use_id", "t1".into()), ("content", "a second message? no: a tool's result".into())])]));
        fs::write(c.chat("b"), format!("{}{}\n", fs::read_to_string(c.chat("b")).unwrap(), Json::o(vec![("type", "assistant".into()), ("message", Json::o(vec![("content", "\"type\":\"user\"".into())]))]))).unwrap();
        assert_eq!(kind_of(&c.chat("b")), Some(kind.clone()));
        // any other word: another kind
        c.says("c", MESSAGE.replace("RATE", "OWNER").into());
        assert!(kind_of(&c.chat("c")).is_some_and(|k| k != kind));
        // a second message of theirs: the job leans on the chat, no kind
        c.says("a", "ok".into());
        assert_eq!(kind_of(&c.chat("a")), None);
        // a picture in it, or a user line that does not parse: cannot be told
        c.says("d", Json::Arr(vec![Json::o(vec![("type", "text".into()), ("text", MESSAGE.into())]), Json::o(vec![("type", "image".into())])]));
        assert_eq!(kind_of(&c.chat("d")), None);
        c.says("e", MESSAGE.into());
        fs::write(c.chat("e"), format!("{}{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"cut he", fs::read_to_string(c.chat("e")).unwrap())).unwrap();
        assert_eq!(kind_of(&c.chat("e")), None);
    }

    #[test]
    fn a_helpers_program_is_kept_and_offered_to_the_next_helper_of_the_same_kind() {
        let c = Case::new("offer");
        c.says("first", MESSAGE.into());
        assert_eq!(c.offered("first"), None, "nothing kept yet");
        assert!(!c.store().join(DIR).exists(), "and nothing written by asking");
        assert_eq!(c.helper("first", "h1", &[ran("t1", " ledger", SCAN, "Scan the ledger for each RATE")]), 1);
        // kept byte for byte, in a folder of the store only its owner reads
        let files = c.kept_files();
        assert_eq!(files.len(), 1, "{files:?}");
        assert_eq!(fs::read_to_string(&files[0]).unwrap(), SCAN);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(c.store().join(DIR)).unwrap().permissions().mode() & 0o777, 0o700);
        }
        // the same message in a fresh chat: offered in one line, with how it ran and how to run it
        c.says("again", MESSAGE.into());
        let line = c.offered("again").unwrap();
        let path = quoted(&files[0]).unwrap();
        assert!(line.starts_with(MARK) && !line.contains('\n'), "{line}");
        assert!(line.contains("a python3 program of 10 lines") && line.contains("(as `python3 - ledger`, its text on standard input)"), "{line}");
        assert!(line.contains("its helper's words for it: \"Scan the ledger for each RATE\"") && line.contains(&format!("`python3 {path} ledger`")), "{line}");
        assert_eq!(c.offered("again").unwrap(), line, "the same store, the same bytes");
        // the next helper of the chat that made it (as after a handoff) is offered it too
        assert_eq!(c.offered("first").unwrap(), line);
        // another message, a second message in the chat, another folder, another project: not offered
        c.says("other", MESSAGE.replace("RATE", "OWNER").into());
        assert_eq!(c.offered("other"), None);
        c.says("again", "and now the OWNER of each".into());
        assert_eq!(c.offered("again"), None);
        c.says("third", MESSAGE.into());
        assert_eq!(for_helper(&c.input("third", &c.proj().join("ledger"), None), &c.store()), None);
        assert_eq!(for_helper(&c.input("third", &c.0.join("other"), None), &c.store()), None);
        assert_eq!(c.offered("third").unwrap(), line);
        // off: nothing offered, with the program in the store
        // (a setting's first line is its value, as every reader of the store's config takes it)
        for off in ["", "learn = off\n", "learn = off # not yet\nlearn = on\n", "learn = yes\n"] {
            c.config(off);
            assert_eq!(c.offered("third"), None, "{off:?}");
        }
        c.config("learn = ON  # mine\n");
        assert_eq!(c.offered("third").unwrap(), line);
        // a kept file that is not as it was kept is not offered
        fs::write(&files[0], format!("{SCAN}import os\n")).unwrap();
        assert_eq!(c.offered("third"), None);
    }

    #[test]
    fn a_helpers_chat_split_by_a_clear_is_read_as_one() {
        let c = Case::new("split");
        c.says("fresh", MESSAGE.into());
        // a /clear of the main chat while the helper's program runs: its job and the program's
        // call stay under the chat it started in, the program's result goes under the fresh chat,
        // whose first line names the last line of the part before (hook::helper_parts)
        let job = Json::o(vec![("type", "user".into()), ("isSidechain", true.into()), ("message", Json::o(vec![("role", "user".into()), ("content", JOB.into())]))]).to_string();
        let ran = ran("t1", " ledger", SCAN, "Scan the ledger");
        let (call, done) = ran.split_once('\n').unwrap();
        let line = |l: &str, parent: &str, uuid: &str| format!(r#"{{"parentUuid":{parent},"uuid":"{uuid}",{}"#, &l[1..]);
        let part = |chat: &str, lines: &[String]| {
            let dir = c.0.join("chats").join(chat).join("subagents");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("agent-sp.jsonl"), lines.join("\n") + "\n").unwrap();
        };
        part("first", &[line(&job, "null", "u1"), line(call, "\"u1\"", "u2")]);
        part("fresh", &[line(done, "\"u2\"", "u3")]);
        // its result passes in the fresh chat: the call and its result read as one, so it ran
        let keep = || keep_from(&c.input("fresh", &c.proj(), Some("sp")), &c.store(), 7);
        assert_eq!(keep(), 1);
        let files = c.kept_files();
        assert_eq!(files.len(), 1, "{files:?}");
        assert_eq!(fs::read_to_string(&files[0]).unwrap(), SCAN);
        // the first part gone: a result with no call, nothing kept
        fs::remove_file(c.0.join("chats").join("first").join("subagents").join("agent-sp.jsonl")).unwrap();
        assert_eq!(keep(), 0);
    }

    #[test]
    fn nothing_is_kept_with_learn_off_or_where_the_kind_or_the_helper_cannot_be_told() {
        let c = Case::new("unsure");
        let lines = [ran("t1", " ledger", SCAN, "Scan")];
        // off unless set
        for off in ["", "learn = off\n", "remember = on\n"] {
            c.config(off);
            c.says("off", MESSAGE.into());
            assert_eq!(c.helper("off", "h1", &lines), 0, "{off:?}");
            fs::remove_file(c.chat("off")).unwrap();
        }
        assert!(!c.store().join(DIR).exists());
        c.config("learn = on\n");
        // a second message of the person's while the helper ran: the kind cannot be told
        c.says("two", MESSAGE.into());
        c.says("two", "and hurry".into());
        assert_eq!(c.helper("two", "h1", &lines), 0);
        // a helper sent to the background (its result says it started), one with no chat, a
        // call that is not the Agent tool's, a helper with no program worth keeping
        c.says("one", MESSAGE.into());
        assert_eq!(c.helper("one", "h2", &[ran("t1", "", "print(1)\n", "")]), 0);
        let mut launched = c.input("one", &c.proj(), Some("h2"));
        launched.set("tool_response", Json::o(vec![("status", "async_launched".into()), ("agentId", "h2".into())]));
        fs::write(c.0.join("chats/one/subagents/agent-h2.jsonl"), text_of(&lines)).unwrap();
        assert_eq!(keep_from(&launched, &c.store(), 7), 0);
        assert_eq!(keep_from(&c.input("one", &c.proj(), Some("h9")), &c.store(), 7), 0);
        let mut bash = c.input("one", &c.proj(), Some("h2"));
        bash.set("tool_name", "Bash".into());
        assert_eq!(keep_from(&bash, &c.store(), 7), 0);
        assert!(!c.store().join(DIR).exists(), "{:?}", c.kept_files());
        // and the same helper, ended: kept
        assert_eq!(keep_from(&c.input("one", &c.proj(), Some("h2")), &c.store(), 7), 1);
    }

    #[test]
    fn the_kept_programs_are_bounded_and_one_written_again_takes_the_kept_ones_place() {
        let c = Case::new("bounds");
        let numbered = |n: usize| -> String { (0..MIN_LINES).map(|l| format!("print({n}, {l})\n")).collect() };
        c.says("a", MESSAGE.into());
        // one helper's programs: the newest PER_KIND; a later helper's: the kind's newest PER_KIND
        let first: Vec<String> = (0..PER_KIND + 1).map(|n| ran(&format!("t{n}"), "", &numbered(n), "")).collect();
        assert_eq!(c.helper("a", "h1", &first), PER_KIND);
        assert_eq!(c.kept_files().len(), PER_KIND);
        assert_eq!(c.helper("a", "h2", &[ran("t1", "", &numbered(9), "")]), 1);
        let offered = c.offered("a").unwrap();
        assert_eq!(offered.lines().count(), PER_KIND);
        assert_eq!(c.kept_files().len(), PER_KIND, "the file of the one that went is deleted");
        // the newest first, each line whole
        let shown: Vec<String> = c.kept_files().iter().map(|f| fs::read_to_string(f).unwrap()).collect();
        assert!(shown.contains(&numbered(9)) && !shown.contains(&numbered(0)) && !shown.contains(&numbered(1)), "{shown:?}");
        assert!(offered.lines().all(|l| l.starts_with(MARK)), "{offered}");
        // the same program kept again: once; written again (a line more): the later one only
        assert_eq!(c.helper("a", "h3", &[ran("t1", " x", &numbered(9), "again")]), 1);
        assert_eq!(c.kept_files().len(), PER_KIND);
        assert!(c.offered("a").unwrap().lines().next().unwrap().contains("`python3 - x`"));
        let more = format!("{}print(\"and more\")\n", numbered(9));
        assert_eq!(c.helper("a", "h4", &[ran("t1", "", &more, "")]), 1);
        let shown: Vec<String> = c.kept_files().iter().map(|f| fs::read_to_string(f).unwrap()).collect();
        assert!(shown.contains(&more) && !shown.contains(&numbered(9)) && shown.len() == PER_KIND, "{shown:?}");
        // a project's bound: the oldest kinds' programs go, their files with them
        let at = |cwd: &Path| -> (PathBuf, String) { (crate::store::project_root(cwd), crate::store::pid_for(&c.store(), &crate::store::project_root(cwd)).0) };
        let (root, pid) = at(&c.proj());
        let place = Place { home: &c.store(), pid: &pid, root: &root, cwd: &root };
        let one = |n: usize| vec![Ran { args: Vec::new(), text: numbered(100 + n), said: String::new() }];
        for n in 0..4 {
            assert_eq!(keep(&place, &crate::remember::job_key(&format!("job {n}")), &one(n), 7, 4).unwrap(), 1);
        }
        assert_eq!(read(&index(&c.store(), &pid)).iter().map(|r| r.lines).collect::<Vec<_>>(), vec![MIN_LINES; 4]);
        assert_eq!(c.kept_files().len(), 4);
        assert_eq!(c.offered("a"), None, "the oldest went first");
        assert!(offer(&place, &crate::remember::job_key("job 3")).is_some() && offer(&place, &crate::remember::job_key("job 4")).is_none());
    }

    #[test]
    fn the_benchmark_has_a_setup_that_turns_learn_on_with_the_line_fewer_reads() {
        let bench = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("bench/bench.py")).unwrap();
        assert!(bench.contains("\nLEARN_SETUPS = (\"fewer-learn\",)\n") && bench.contains("if s in LEARN_SETUPS:") && bench.contains("f.write(\"learn = on\\n\")"));
        let c = Case::new("bench");
        c.config("agent_memory = on\nlearn = on\n");
        assert!(on(&c.store()));
        // (and the mock's program, the one a helper would write for A1, is one worth keeping)
        let mock = bench.split_once("LEARNED_SCAN = r'''").unwrap().1.split_once("'''").unwrap().0;
        let ran = Ran { args: vec!["ledger".to_string()], text: mock.to_string(), said: String::new() };
        assert_eq!(chosen(vec![ran.clone()], &[]), vec![ran]);
        assert_eq!(heredoc(&here(" ledger", mock)), Some((vec!["ledger".to_string()], mock.to_string())));
    }

    #[test]
    fn a_line_of_the_list_that_is_not_of_fewers_making_is_no_record() {
        let good = Rec { kind: crate::remember::job_key("job"), cwd: String::new(), fp: crate::remember::fingerprint(b"x"), file: "0123456789ab-00ff-1.py".to_string(), args: vec!["ledger".to_string()], said: "Scan".to_string(), lines: 9, at: 7 };
        assert_eq!(Rec::of(&good.json()), Some(good.clone()));
        for (key, bad) in [("file", Json::from("../../x.py")), ("file", "x.sh".into()), ("file", ".py".into()), ("args", Json::Arr(vec!["$(id)".into()])), ("args", Json::Arr(vec!["a b".into()])), ("said", "two\nlines".into()), ("kind", Json::Null)] {
            let mut j = good.json();
            j.set(key, bad);
            assert_eq!(Rec::of(&j), None, "{key}");
        }
        // a path with a space goes in quotes; one with a quote in it is not offered
        assert_eq!(quoted(Path::new("/a/b-c_d.py")).as_deref(), Some("/a/b-c_d.py"));
        assert_eq!(quoted(Path::new("/a b/c.py")).as_deref(), Some("'/a b/c.py'"));
        assert_eq!(quoted(Path::new("/a'b/c.py")), None);
    }
}
