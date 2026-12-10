//! Herd memory, REMEMBER (1.3): a helper's notes on the files it read whole, kept for the next
//! helper that gets the same job, so that a file whose bytes are as they were is not read again:
//! its note goes into the job instead. The recipe is the A3M mock's (bench.py, c3311f4): the
//! unchanged files' notes handed over in the job, one line a file, and the changed files named,
//! to be read.
//!
//!   $FEWER_HOME/notes/<pid>.jsonl   a project's notes, one a line: job, fp, path, note, at
//!   $FEWER_HOME/notes/lock          held while a project's notes are written again
//!
//! - A note is kept by its file's fingerprint (`fingerprint`: the store's own hash of a file's
//!   bytes, add.rs Hash128, and how many they are) and by the job it answers (`job_key`: the
//!   job's own words, each run of white space as one space; any other difference, a capital or a
//!   sign, is another job). So a file that changed has no note, and a note made for one question
//!   is never given for another: a job worded anew is read as before, and its notes are kept too.
//! - Notes come only from a helper's reply in the form it was asked for (`ASK`, `notes_in`): the
//!   line `Notes per file:` and under it `- PATH: NOTE` lines. A reply without it gives none, and
//!   a line that is not whole gives none (never a guess). A note is kept only for a path that is
//!   a file (`keep`), under the file's bytes at that moment.
//! - Bounded: a note of NOTE_CHARS at most (a longer one is not kept: never cut), KEPT notes a
//!   project (the oldest go first), files of FILE_BYTES at most. `fewer memory clear` deletes
//!   them all (memory.rs CLEAR_ALSO), as `fewer uninstall` does.
//! - What goes into a job (`recall`, `for_job`): the notes of the files that are as they were,
//!   one command to read a file after all, and the names of the files that changed. A file with
//!   no note is not named: nothing changes for it. The same notes and files give the same bytes
//!   (the paths in order, no time and no count that moves), for the prompt cache.
//!
//! The wiring (part two), only with `remember = on` in fewer's config (`on`; off unless set, and
//! then a helper's job and the store are as without it):
//! - The job a note answers is the PERSON'S OWN MESSAGE, not the helper's job (the main chat
//!   words each helper's job anew): `asked`, the newest message in their own words in the main
//!   chat when the helper starts, through `job_key`. Where it cannot be told (no message in the
//!   transcript's end, one with a picture), nothing is given and nothing kept.
//! - hook.rs agent_job (`for_helper`): a job that names ASK_FILES files or more, or that gets
//!   notes, gets ASK with its key; and for each file it names (`names`: its path, or its folder)
//!   that has a note for this message, whose bytes are as they were and that the session's Read
//!   rules leave free, the note in place of the file (read-ahead leaves that file out:
//!   `with_noted`, `has_note`).
//! - hook.rs agent_done (`keep_reply`): the notes of a helper's reply are kept under the key its
//!   own job holds, only for the files that helper itself read (the Read tool, `fewer read`) and
//!   did not change (handoff.rs helper_tail_within, JOB_FILES of each). A reply that is itself a
//!   handoff (hook.rs handoff_reply) has its notes kept too, as learn.rs keeps such a helper's
//!   programs: a note is about its file, however the helper ended; and so has the fresh helper
//!   that goes on from its note, as any other.
//!
//! REPORT SMALL, the smaller main chat (part three), only with `short_report = on` in fewer's
//! config (`short_on`; off unless set, and then a helper's job, its reply and the store are as
//! without it). A helper's reply is read by the main chat and read again at each of its later
//! replies (bench M1: the main chat was 54K of the job's 91K tokens):
//! - hook.rs agent_job (`for_helper`): a job that gets ASK, REMEMBER on or not, is asked after it
//!   (SHORT_ASK) to give above its notes its findings only, in a short form. With REMEMBER off
//!   the notes are kept and none is given to a later helper.
//! - hook.rs agent_done (`short_reply`): the reply's notes are kept as keep_reply keeps them, but
//!   every note with its own words stays (a later one for the same file takes no earlier one's
//!   place), and the main chat gets the reply without the lines whose notes are in the store word
//!   for word and are shown by `fewer notes` (looked up after the write, never taken for
//!   granted); where the first was, one line with the command that prints them, `fewer notes KEY
//!   [FILE...]` (`cmd_notes`). A line whose note is not kept as written (a file the helper did
//!   not read or did change, a secret hidden in it, a file a Read rule denies) stays in the
//!   reply, so nothing a helper found is lost; a reply with no such line is left as it is.
//! - A helper in the background reports past PostToolUse (Claude Code's notification carries its
//!   reply): fewer's Claude Code plugin gives that report to the same hook, with the input the
//!   hook gets for a helper in the foreground, and delivers the text it answers
//!   (plugin/hooks/fewer.mjs shortReport; tests/notes_cli.rs runs the hook with that input).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::json::{self, Json};
use crate::secrets::Extra;

/// The notes' folder in the store (`fewer memory clear` deletes it: memory.rs CLEAR_ALSO).
pub const DIR: &str = "notes";
/// The line a helper's reply puts above its notes.
pub const HEAD: &str = "Notes per file:";
/// What a helper is asked, with the recipe.
pub const ASK: &str = "fewer keeps your notes for the next helper that gets this same job: if the job has you read files whole, end your reply with the line `Notes per file:` and under it one line for each of those files, `- PATH: NOTE` (what the job asks about that file, with the names, numbers and line numbers as the file has them, in 300 characters at most; no line for a file you did not read whole in this job).";
/// The first words of what goes into a job.
pub const MARK: &str = "fewer remembers this job";
/// What a helper is asked after ASK and its key with `short_report = on` (short_on).
pub const SHORT_ASK: &str = "The main chat is given only what your reply says above that line (your notes go into fewer's store, and it is told the command that prints them), and it reads that again at each of its later replies: so above the line write your findings only, in a short form, unless the job asks for another: each thing the job asks for once, with its file and line as the file has them, and nothing else (no account of your steps, no file with nothing to report).";
/// The first words of the line a reply gets where its kept notes were (short_reply).
pub const SHORT_MARK: &str = "fewer: this helper's notes on";
/// What one `fewer notes` prints at most, in characters: past it, the files are to be named.
const SHOWN_CHARS: usize = 20_000;
/// A note at most, in characters: a longer one is not kept (a note is whole or not there).
pub const NOTE_CHARS: usize = 400;
/// A path in a note's line at most, in characters.
const PATH_CHARS: usize = 400;
/// The notes a project keeps at most: past it the oldest go.
pub const KEPT: usize = 4_000;
/// A file with a note at most, in bytes (its bytes are read whole for the fingerprint, in a
/// hook), and what one `recall` reads at most: past either, a file is read as before.
const FILE_BYTES: u64 = 4 << 20;
const RECALL_BYTES: u64 = 64 << 20;
/// The files of one job looked up at most, the first in the paths' order; and the notes read
/// from one reply at most.
const JOB_FILES: usize = 400;
/// What goes into a job at most, in characters: its notes (the first in the paths' order that
/// fit), then the changed files' names.
const JOB_CHARS: usize = 12_000;
const CHANGED_CHARS: usize = 2_000;

/// Where a job runs: the store, the project in it (store.rs pid_for), the project's root and the
/// helper's own folder (what a path in its reply is read from).
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    pub home: &'a Path,
    pub pid: &'a str,
    pub root: &'a Path,
    pub cwd: &'a Path,
}

/// What the store has for a job, now: (a file, its note) for each file whose bytes are as they
/// were when the note was written, and the files with notes whose bytes are different now. The
/// paths as the helper's folder sees them, in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recall {
    pub notes: Vec<(String, String)>,
    pub changed: Vec<String>,
}

/// One kept note: the job's key, the file's fingerprint, its path (from the project's root with
/// '/', or whole when it is outside), the note and when it was kept (ms).
#[derive(Clone, Debug, PartialEq)]
struct Rec {
    job: String,
    fp: String,
    path: String,
    note: String,
    at: i64,
}

impl Rec {
    fn json(&self) -> Json {
        let s = |v: &str| Json::Str(v.to_string());
        Json::o(vec![("job", s(&self.job)), ("fp", s(&self.fp)), ("path", s(&self.path)), ("note", s(&self.note)), ("at", Json::Num(self.at.to_string()))])
    }

    fn of(j: &Json) -> Option<Rec> {
        let s = |k: &str| j.get(k).and_then(|v| v.str()).map(str::to_string);
        Some(Rec { job: s("job")?, fp: s("fp")?, path: s("path")?, note: s("note")?, at: j.get("at").and_then(|v| v.int()).unwrap_or(0) })
    }
}

/// The fingerprint of a file's bytes: the store's hash of them (32 hex digits) and how many.
pub fn fingerprint(bytes: &[u8]) -> String {
    let mut h = crate::add::Hash128::new();
    h.update(bytes);
    format!("{}-{}", h.finish(), bytes.len())
}

/// The fingerprint of a file as it is now (none: not a file, larger than FILE_BYTES, not readable).
pub fn fingerprint_of(file: &Path) -> Option<String> {
    let m = fs::metadata(file).ok()?;
    if !m.is_file() || m.len() > FILE_BYTES {
        return None;
    }
    fs::read(file).ok().map(|b| fingerprint(&b))
}

/// A job's key: its own words, each run of white space as one space (how a job is wrapped does
/// not matter; every letter, capital, number and sign does). The words before fewer adds its own.
pub fn job_key(job: &str) -> String {
    fingerprint(job.split_whitespace().collect::<Vec<&str>>().join(" ").as_bytes())
}

/// A project's notes in the store.
pub fn file(home: &Path, pid: &str) -> PathBuf {
    home.join(DIR).join(format!("{pid}.jsonl"))
}

fn read(file: &Path) -> Vec<Rec> {
    let Ok(text) = fs::read(file) else { return Vec::new() };
    text.split(|&b| b == b'\n').filter(|l| !l.is_empty()).filter_map(|l| json::parse(l).ok()).filter_map(|j| Rec::of(&j)).collect()
}

/// The line `Notes per file:`, alone in its line (as a heading or in bold too).
fn is_head(line: &str) -> bool {
    let t: String = line.chars().filter(|c| !matches!(c, '*' | '_' | '#' | '`')).collect();
    let t = t.trim();
    t.strip_suffix(':').unwrap_or(t).trim_end().eq_ignore_ascii_case(HEAD.trim_end_matches(':'))
}

/// A path without the marks around it (backticks, bold, quotes).
fn bare(s: &str) -> &str {
    for (a, b) in [("**`", "`**"), ("`", "`"), ("**", "**"), ("\"", "\""), ("'", "'")] {
        if let Some(x) = s.strip_prefix(a).and_then(|x| x.strip_suffix(b)) {
            return x.trim();
        }
    }
    s
}

/// A line `- PATH: NOTE` (None: not one): its path and note, or nothing when they are not whole
/// (no path, no note, one too long, marks left in the path).
fn item(text: &str) -> Option<Option<(String, String)>> {
    let rest = text.strip_prefix("- ").or_else(|| text.strip_prefix("* "))?;
    let (path, note) = rest.split_once(": ")?;
    let (path, note) = (bare(path.trim()), note.trim());
    let whole = !path.is_empty()
        && !note.is_empty()
        && path.chars().count() <= PATH_CHARS
        && note.chars().count() <= NOTE_CHARS
        && !path.chars().any(|c| c.is_control() || c == '`' || c == '*');
    Some(whole.then(|| (path.to_string(), note.to_string())))
}

/// The notes in a helper's reply, (path, note) as written, in the form ASK gives and no other:
/// under a line `Notes per file:`, the lines `- PATH: NOTE` set in alike, up to the first line
/// that is not one (blank lines and a code fence are passed over before the first only). A note
/// that goes on in a line set further in is not whole: not taken. A path with two notes: neither.
pub fn notes_in(reply: &str) -> Vec<(String, String)> {
    let found: Vec<(String, String)> = note_lines(reply).into_iter().map(|(_, path, note)| (path, note)).collect();
    let mut notes: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (p, n) in &found {
        notes.entry(p).or_default().insert(n);
    }
    let mut seen = BTreeSet::new();
    found.iter().filter(|(p, _)| notes[p.as_str()].len() == 1 && seen.insert(p.as_str())).cloned().collect()
}

/// The lines of a reply that are notes by notes_in's rules, every one (a path's second line
/// too): (the line's number from 0, its path, its note), as written.
fn note_lines(reply: &str) -> Vec<(usize, String, String)> {
    let mut found: Vec<(usize, String, String)> = Vec::new();
    // under a head: how far in its lines are set (once the first is seen), and whether the line
    // before gave a note
    let mut open: Option<(Option<usize>, bool)> = None;
    for (at, line) in reply.lines().enumerate() {
        let line = line.trim_end();
        if is_head(line) {
            open = Some((None, false));
            continue;
        }
        let Some((indent, last)) = open else { continue };
        let text = line.trim_start();
        if text.chars().all(|c| c == '`') {
            if indent.is_some() {
                open = None;
            }
            continue;
        }
        let here = line.len() - text.len();
        match if indent.is_none_or(|i| i == here) { item(text) } else { None } {
            Some(note) => {
                open = Some((Some(here), note.is_some()));
                found.extend(note.map(|(path, note)| (at, path, note)));
            }
            None => {
                if last && indent.is_some_and(|i| here > i) {
                    found.pop();
                }
                open = None;
            }
        }
        if found.len() >= JOB_FILES {
            break;
        }
    }
    found
}

pub(crate) fn canonical(p: &Path) -> PathBuf {
    fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

/// A path's parts with '/' between them (the same on every system).
fn slashed(p: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = p.components().map(|c| c.as_os_str().to_str()).collect();
    parts.map(|v| v.join("/")).filter(|s| !s.is_empty())
}

/// A file as `folder` sees it: from it with '/', or whole when it is outside.
fn seen_from(file: &Path, folder: &Path) -> Option<String> {
    match file.strip_prefix(folder) {
        Ok(rel) => slashed(rel),
        Err(_) => file.to_str().map(str::to_string),
    }
}

/// The file of a kept path (none for one that steps out of the root).
fn whole(root: &Path, kept: &str) -> Option<PathBuf> {
    if Path::new(kept).is_absolute() {
        return Some(PathBuf::from(kept));
    }
    let mut p = root.to_path_buf();
    for part in kept.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return None;
        }
        p.push(part);
    }
    Some(p)
}

/// Keep the notes of a helper's reply (`notes_in`) for the job `job` (`job_key`), each under its
/// file's bytes as they are now: how many were kept. A path that is not a file, or a file past
/// FILE_BYTES, has no note; one file named by two paths with two notes has none. Secrets in a
/// note are hidden (`extra`: secrets.rs store_extras). A note for the same job, file and bytes
/// takes the earlier one's place.
pub fn keep(at: &Place, job: &str, notes: &[(String, String)], extra: &[Extra], now: i64) -> io::Result<usize> {
    keep_at_most(at, job, notes, extra, now, KEPT, false)
}

/// keep's work, `cap` notes a project at most. `each` (short_reply, whose notes are cut from a
/// reply): a note takes an earlier one's place only when its words are the same too, so that two
/// helpers' notes on one file are both there.
fn keep_at_most(at: &Place, job: &str, notes: &[(String, String)], extra: &[Extra], now: i64, cap: usize, each: bool) -> io::Result<usize> {
    use crate::portable::DirBuilderExt;
    let root = canonical(at.root);
    let mut new: BTreeMap<String, Option<Rec>> = BTreeMap::new();
    for (path, note) in notes {
        let Ok(f) = fs::canonicalize(at.cwd.join(path)) else { continue };
        let (Some(fp), Some(kept)) = (fingerprint_of(&f), seen_from(&f, &root)) else { continue };
        let note = crate::secrets::hide_str(note.trim(), extra);
        if note.is_empty() || note.contains('\n') || note.chars().count() > NOTE_CHARS || kept.chars().count() > PATH_CHARS {
            continue;
        }
        match new.get(&kept).map(|r| r.as_ref().is_some_and(|r| r.note == note)) {
            None => {
                new.insert(kept.clone(), Some(Rec { job: job.to_string(), fp, path: kept, note, at: now }));
            }
            Some(true) => {}
            Some(false) => {
                new.insert(kept, None);
            }
        }
    }
    let new: Vec<Rec> = new.into_values().flatten().collect();
    if new.is_empty() {
        return Ok(0);
    }
    let dir = at.home.join(DIR);
    fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    let _lock = crate::store::Lock::take(&dir)?;
    let file = file(at.home, at.pid);
    let mut all = read(&file);
    all.retain(|r| !new.iter().any(|n| n.job == r.job && n.fp == r.fp && n.path == r.path && (!each || n.note == r.note)));
    let kept = new.len();
    all.extend(new);
    if all.len() > cap {
        all.drain(..all.len() - cap);
    }
    let mut out = String::new();
    for r in &all {
        json::write(&r.json(), &mut out);
        out.push('\n');
    }
    crate::store::write_atomic(&file, out.as_bytes())?;
    Ok(kept)
}

/// What the store has for the job `job` (`job_key`) now: each file an earlier helper with this
/// job noted is read and its bytes compared. As they were: its note (the newest for those
/// bytes). Different: a changed file. Gone: nothing. Notes of another job are never looked at.
pub fn recall(at: &Place, job: &str) -> Recall {
    let (root, cwd) = (canonical(at.root), canonical(at.cwd));
    let mut by_path: BTreeMap<String, Vec<Rec>> = BTreeMap::new();
    for r in read(&file(at.home, at.pid)) {
        if r.job == job {
            by_path.entry(r.path.clone()).or_default().push(r);
        }
    }
    let mut out = Recall::default();
    let mut left = RECALL_BYTES;
    for (path, recs) in by_path.into_iter().take(JOB_FILES) {
        let Some(f) = whole(&root, &path) else { continue };
        let Ok(m) = fs::metadata(&f) else { continue };
        let Some(name) = seen_from(&f, &cwd).filter(|_| m.is_file()) else { continue };
        if m.len() > FILE_BYTES {
            out.changed.push(name);
            continue;
        }
        if m.len() > left {
            break;
        }
        left -= m.len();
        match fingerprint_of(&f).and_then(|fp| recs.iter().rev().find(|r| r.fp == fp).map(|r| r.note.clone())) {
            Some(note) => out.notes.push((name, note)),
            None => out.changed.push(name),
        }
    }
    out
}

/// What goes into a job for `r`: the notes, one a line as a helper writes them, the command that
/// reads a file after all, and the changed files' names; nothing when there is no note. The same
/// `r` gives the same bytes.
pub fn for_job(r: &Recall) -> Option<String> {
    let mut lines = String::new();
    let (mut n, mut room) = (0usize, JOB_CHARS);
    for (path, note) in &r.notes {
        let line = format!("- {path}: {note}\n");
        let size = line.chars().count();
        if size > room {
            break;
        }
        room -= size;
        lines.push_str(&line);
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let files = if n == 1 { "1 file".to_string() } else { format!("{n} files") };
    let mut out = format!(
        "{MARK}: a helper did it before, in the same words, and these are its notes on {files} whose bytes are as they were then (checked just now). Take a note as your own reading of its file and do not read that file again; if a note lacks what you need, `fewer read FILE` reads the file after all. A file not named here: as the job says.\n{lines}"
    );
    if !r.changed.is_empty() {
        let mut names = String::new();
        let mut named = 0;
        for c in &r.changed {
            if names.chars().count() + c.chars().count() + 2 > CHANGED_CHARS {
                break;
            }
            if named > 0 {
                names.push_str(", ");
            }
            names.push_str(c);
            named += 1;
        }
        let more = r.changed.len() - named;
        let rest = if more > 0 { format!(" and {more} more") } else { String::new() };
        out.push_str(&format!("Changed since those notes, so read as the job says: {names}{rest}.\n"));
    }
    Some(out)
}

/// The words before a job's key in what a helper is asked (for_helper); the key is read again
/// from the helper's own job when its reply passes (keep_reply).
const KEY_HEAD: &str = "fewer's name for this job: ";
/// A job gets ASK from this many files named by path on (a job about one file is left as it
/// is), or when it gets notes.
const ASK_FILES: usize = 2;
/// The words of a job looked at for files' paths at most.
const JOB_WORDS: usize = 4_000;
/// What is read of a chat for the person's newest message (its end), and of a helper's chat for
/// its job (its head), at most, in bytes.
const ASKED_BYTES: u64 = 8 << 20;

/// Whether REMEMBER is on: `remember = on` in the store's config. Off unless set.
pub fn on(home: &Path) -> bool {
    crate::config::get(&crate::config::read(home), "remember").is_some_and(|v| v.split('#').next().unwrap_or("").trim().eq_ignore_ascii_case("on"))
}

/// Whether REPORT SMALL is on: `short_report = on` in the store's config. Off unless set.
pub fn short_on(home: &Path) -> bool {
    crate::config::get(&crate::config::read(home), "short_report").is_some_and(|v| v.split('#').next().unwrap_or("").trim().eq_ignore_ascii_case("on"))
}

/// The person's newest message in a chat's transcript, in their own words (Claude Code's notices
/// and reminders taken out, ahead.rs own_words; a line that is no message of theirs passed
/// over), for `job_key`. None where it cannot be told: no message in the transcript's end, or
/// one with a picture or a document (its words are not all of it).
pub fn asked(transcript: &Path) -> Option<String> {
    let text = crate::handoff::end_of_file(transcript, ASKED_BYTES)?;
    for l in text.rsplit(|&c| c == b'\n') {
        if !l.windows(13).any(|w| w == b"\"type\":\"user\"") {
            continue;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { continue };
        if !crate::tokens::sent(&o) {
            continue;
        }
        return said_in(&o);
    }
    None
}

/// The words of a message the person sent (`o`: its transcript line), their own (Claude Code's
/// notices and reminders taken out, ahead.rs own_words). None where they cannot be told: a
/// picture or a document in it (its words are not all of it), or no words of theirs.
pub(crate) fn said_in(o: &Json) -> Option<String> {
    let mut words: Vec<String> = Vec::new();
    match o.get("message").and_then(|m| m.get("content")) {
        Some(Json::Str(t)) => words.push(crate::ahead::own_words(t)),
        Some(Json::Arr(parts)) => {
            for p in parts {
                match p.get("type").and_then(Json::str) {
                    Some("text") => words.push(crate::ahead::own_words(p.get("text").and_then(Json::str).unwrap_or(""))),
                    _ => return None,
                }
            }
        }
        _ => return None,
    }
    let said = words.join("\n");
    (!said.trim().is_empty()).then_some(said)
}

/// The folder of a hook's input (its `cwd`; the hook's own where it has none).
pub(crate) fn folder(input: &Json) -> Option<PathBuf> {
    match input.get("cwd").and_then(Json::str) {
        Some(c) if !c.is_empty() => Some(PathBuf::from(c)),
        _ => std::env::current_dir().ok(),
    }
}

/// Whether a job names a file (`file`: its path as the helper's folder sees it): the job holds
/// the path, or the file's folder with '/' after it ("ledger/l01.py to ledger/l40.py" names
/// every file of ledger/).
fn names(job: &str, file: &str) -> bool {
    job.contains(file) || file.rsplit_once('/').is_some_and(|(dir, _)| !dir.is_empty() && job.contains(&format!("{dir}/")))
}

/// How many files a job names by path, ASK_FILES at most: its words with a '.' or a '/' (the
/// marks around them taken off) that are files from `cwd`, the first JOB_WORDS words looked at.
fn files_named(job: &str, cwd: &Path) -> usize {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for w in job.split_whitespace().take(JOB_WORDS) {
        let w = w.trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '(' | ')' | '[' | ']' | '`' | '"' | '\'' | '*' | '<' | '>')).trim_end_matches(['.', '?', '!']);
        if w.len() > 2 && w.contains(['.', '/']) && !seen.contains(w) && cwd.join(w).is_file() {
            seen.insert(w);
            if seen.len() >= ASK_FILES {
                break;
            }
        }
    }
    seen.len()
}

/// What REMEMBER adds to a helper's job (hook.rs agent_job: `input` its input, `job` the job's
/// own words, `home` the store), and the files whose notes are in it (for with_noted). With
/// notes for this message: for_job's text for the files the job names that the session's Read
/// rules leave free, then ASK with the job's key. With none: ASK and the key when the job names
/// ASK_FILES files or more. None: REMEMBER off, a message that cannot be told, a job that names
/// fewer files and gets no note. With `short_report = on` (short_on), REMEMBER on or not: the
/// same jobs get ASK and the key, then SHORT_ASK; notes are given only with REMEMBER on.
pub fn for_helper(input: &Json, job: &str, home: &Path) -> Option<(String, Vec<PathBuf>)> {
    given(input, job, home, None)
}

/// for_helper's work, under `rules` (None: the session's own, read when there is a note).
fn given(input: &Json, job: &str, home: &Path, rules: Option<&crate::perms::Rules>) -> Option<(String, Vec<PathBuf>)> {
    let (remember, short) = (on(home), short_on(home));
    if !(remember || short) || job.contains(KEY_HEAD) {
        return None;
    }
    let key = job_key(&asked(Path::new(input.get("transcript_path").and_then(Json::str)?))?);
    let cwd = folder(input)?;
    let mut r = Recall::default();
    if remember {
        let root = crate::store::project_root(&cwd);
        let pid = crate::store::pid_for(home, &root).0;
        r = recall(&Place { home, pid: &pid, root: &root, cwd: &cwd }, &key);
    }
    if !r.notes.is_empty() || !r.changed.is_empty() {
        let own;
        let rules = match rules {
            Some(r) => r,
            None => {
                own = crate::perms::Rules::load_session(&cwd);
                &own
            }
        };
        // (a file the Read rules deny or ask about gets no note and is not named, as read-ahead
        // does not read it: Claude Code's Read tool asks as usual)
        let free = |name: &str| names(job, name) && crate::perms::refused_read(name, &rules.read(Path::new(name), &cwd)).is_none();
        r.notes.retain(|(name, _)| free(name));
        r.changed.retain(|name| free(name));
    }
    let notes = for_job(&r);
    if notes.is_none() && files_named(job, &cwd) < ASK_FILES {
        return None;
    }
    let ask = if short { format!("{ASK} ({KEY_HEAD}{key}) {SHORT_ASK}") } else { format!("{ASK} ({KEY_HEAD}{key})") };
    let Some(notes) = notes else { return Some((ask, Vec::new())) };
    let noted = r.notes.iter().filter(|(name, note)| notes.contains(&format!("- {name}: {note}\n"))).map(|(name, _)| canonical(&cwd.join(name))).collect();
    Some((format!("{notes}{ask}"), noted))
}

thread_local! {
    /// The files whose notes are in the job being made (with_noted).
    static NOTED: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// `view` (read-ahead's view of a job) made while `files` are the job's files with notes:
/// read-ahead leaves them out (has_note).
pub fn with_noted<T>(files: Vec<PathBuf>, view: impl FnOnce() -> T) -> T {
    NOTED.with(|n| *n.borrow_mut() = files);
    let out = view();
    NOTED.with(|n| n.borrow_mut().clear());
    out
}

/// Whether the file `name` (as a job names it, from `cwd`) has a note in the job being made.
pub fn has_note(name: &str, cwd: &Path) -> bool {
    NOTED.with(|n| {
        let n = n.borrow();
        !n.is_empty() && n.contains(&canonical(&cwd.join(name)))
    })
}

/// A helper's job as it got it: the first message of its own chat.
fn first_job(chat: &Path) -> Option<String> {
    use std::io::Read;
    let mut head = Vec::new();
    fs::File::open(chat).ok()?.take(ASKED_BYTES).read_to_end(&mut head).ok()?;
    let line = head.split(|&c| c == b'\n').find(|l| l.windows(13).any(|w| w == b"\"type\":\"user\""))?;
    let o = json::parse(line.trim_ascii()).ok()?;
    match o.get("message")?.get("content")? {
        Json::Str(t) => Some(t.clone()),
        Json::Arr(parts) => Some(parts.iter().filter_map(|p| p.get("text").and_then(Json::str)).collect::<Vec<_>>().join("\n")),
        _ => None,
    }
}

/// The key in a helper's job (what for_helper put after ASK); none in a job that was not asked.
fn key_in(job: &str) -> Option<String> {
    let lead = format!("{ASK} ({KEY_HEAD}");
    let rest = &job[job.find(&lead)? + lead.len()..];
    let key: String = rest.chars().take_while(|c| c.is_ascii_hexdigit() || *c == '-').collect();
    (key.len() > 33 && key.contains('-') && rest[key.len()..].starts_with(')')).then_some(key)
}

/// hook.rs agent_done (`input`: PostToolUse's input for the Agent tool, `home` the store): the
/// notes of a helper's reply kept (`kept`), with REMEMBER on: how many.
pub fn keep_reply(input: &Json, home: &Path, now: i64) -> usize {
    if !on(home) {
        return 0;
    }
    kept(input, home, &crate::secrets::store_extras(), now).unwrap_or(0)
}

/// keep_reply's work: the notes of the reply (notes_in), under the key the helper's own job
/// holds (key_in: a helper that was not asked has none), only for the files its own chat shows
/// it read and did not change. None: no helper's reply, no notes in it, a helper whose chat or
/// key is not found.
fn kept(input: &Json, home: &Path, extra: &[Extra], now: i64) -> Option<usize> {
    if !matches!(input.get("tool_name").and_then(Json::str), Some("Agent" | "Task")) {
        return None;
    }
    let t = told(input, &crate::hook::result_text(input.get("tool_response")?))?;
    let root = crate::store::project_root(&t.cwd);
    let pid = crate::store::pid_for(home, &root).0;
    keep(&Place { home, pid: &pid, root: &root, cwd: &t.cwd }, &t.key, &t.own, extra, now).ok()
}

/// A helper's reply as it passes (kept, shortened): the key its own job holds, its folder, and
/// the notes of the reply that may be kept: those of the files its own chat shows it read and did
/// not change.
struct Told {
    key: String,
    cwd: PathBuf,
    own: Vec<(String, String)>,
}

/// What `input` (PostToolUse's input for the Agent tool) tells of a helper's reply, `text` being
/// the reply's text (all of it, or one of its parts). None: no helper's reply, no notes in the
/// text, a helper whose chat or key is not found.
fn told(input: &Json, text: &str) -> Option<Told> {
    if !matches!(input.get("tool_name").and_then(Json::str), Some("Agent" | "Task")) {
        return None;
    }
    let resp = input.get("tool_response")?;
    let notes = notes_in(text);
    if notes.is_empty() {
        return None;
    }
    let id = resp.get("agentId").or_else(|| resp.get("agent_id")).and_then(Json::str)?;
    // (a chat a /clear split, hook::helper_parts: its job in its first part)
    let chat = crate::hook::helper_parts(input.get("transcript_path").and_then(Json::str)?, id);
    let key = key_in(&first_job(chat.first()?)?)?;
    let t = crate::handoff::helper_tail_parts(&chat, JOB_FILES, JOB_FILES)?;
    let cwd = folder(input)?;
    let at = |p: &String| canonical(&cwd.join(p));
    let (read, changed): (BTreeSet<PathBuf>, BTreeSet<PathBuf>) = (t.reads.iter().map(at).collect(), t.files.iter().map(at).collect());
    let own: Vec<(String, String)> = notes.into_iter().filter(|(p, _)| read.contains(&at(p)) && !changed.contains(&at(p))).collect();
    Some(Told { key, cwd, own })
}

/// One kept note as `fewer notes` shows it: its file, the file as the folder sees it, the note,
/// and whether the file's bytes are as they were when the note was written.
struct Shown {
    file: PathBuf,
    name: String,
    note: String,
    same: bool,
}

/// The notes kept for the job `job` (its key) that `fewer notes` shows: every one, the files in
/// the paths' order and a file's notes the oldest first. None for a file the Read rules `rules`
/// deny or ask about (as no helper is given its note, for_helper).
fn listed(at: &Place, job: &str, rules: &crate::perms::Rules) -> Vec<Shown> {
    let (root, cwd) = (canonical(at.root), canonical(at.cwd));
    let mut by_path: BTreeMap<String, Vec<Rec>> = BTreeMap::new();
    for r in read(&file(at.home, at.pid)) {
        if r.job == job {
            by_path.entry(r.path.clone()).or_default().push(r);
        }
    }
    let mut out = Vec::new();
    for (path, recs) in by_path {
        let Some(f) = whole(&root, &path) else { continue };
        let Some(name) = seen_from(&f, &cwd) else { continue };
        if crate::perms::refused_read(&name, &rules.read(Path::new(&name), &cwd)).is_some() {
            continue;
        }
        let now = fingerprint_of(&f);
        for r in recs {
            out.push(Shown { file: f.clone(), name: name.clone(), same: now.as_deref() == Some(r.fp.as_str()), note: r.note });
        }
    }
    out
}

/// What `fewer notes KEY [FILE...]` prints for the job `job` (`only`: those files; none: every
/// file with a note): one line a note, `- PATH: NOTE`, as its helper wrote it, SHOWN_CHARS at
/// most (then how many are left, for the files to be named), and the files whose bytes are not
/// as they were when their notes were written. None: no note.
fn notes_text(at: &Place, job: &str, only: &[PathBuf], rules: &crate::perms::Rules) -> Option<String> {
    let shown: Vec<Shown> = listed(at, job, rules).into_iter().filter(|s| only.is_empty() || only.contains(&s.file)).collect();
    if shown.is_empty() {
        return None;
    }
    let (mut out, mut room, mut left) = (String::new(), SHOWN_CHARS, 0usize);
    let mut changed: Vec<&str> = Vec::new();
    for s in &shown {
        let line = format!("- {}: {}\n", s.name, s.note);
        let size = line.chars().count();
        if left > 0 || size > room {
            left += 1;
            continue;
        }
        room -= size;
        out.push_str(&line);
        if !s.same && !changed.contains(&s.name.as_str()) {
            changed.push(&s.name);
        }
    }
    if !changed.is_empty() {
        out.push_str(&format!("Changed since its note was written (a note is of its file as it was then): {}.\n", changed.join(", ")));
    }
    if left > 0 {
        out.push_str(&format!("{left} more notes did not fit in this output: name their files, `fewer notes {job} FILE...`.\n"));
    }
    Some(out)
}

/// hook.rs agent_done with `short_report = on` (`input`: PostToolUse's input for the Agent tool,
/// `text` a text of the helper's reply in it, `home` the store): that text as the main chat gets
/// it (`shortened`). None: REPORT SMALL off, or a text that is left as it is.
pub fn short_reply(input: &Json, text: &str, home: &Path, now: i64) -> Option<String> {
    if !short_on(home) {
        return None;
    }
    shortened(input, text, home, &crate::secrets::store_extras(), None, now)
}

/// short_reply's work, under `rules` (None: the session's own): the text's notes kept (told,
/// each with its own words), then the text without the lines whose notes the store now holds
/// word for word and `fewer notes` shows (listed, read after the write), SHORT_MARK's line with
/// that command where the first of them was. Every other line as it was, a note's line that is
/// not kept as written too. None: no line to take out.
fn shortened(input: &Json, text: &str, home: &Path, extra: &[Extra], rules: Option<&crate::perms::Rules>, now: i64) -> Option<String> {
    let t = told(input, text)?;
    let root = crate::store::project_root(&t.cwd);
    let pid = crate::store::pid_for(home, &root).0;
    let at = Place { home, pid: &pid, root: &root, cwd: &t.cwd };
    keep_at_most(&at, &t.key, &t.own, extra, now, KEPT, true).ok()?;
    let own;
    let rules = match rules {
        Some(r) => r,
        None => {
            own = crate::perms::Rules::load_session(&t.cwd);
            &own
        }
    };
    let shown = listed(&at, &t.key, rules);
    let mut files: BTreeSet<PathBuf> = BTreeSet::new();
    let mut cut: BTreeSet<usize> = BTreeSet::new();
    for (line, path, note) in note_lines(text) {
        let f = canonical(&t.cwd.join(&path));
        if t.own.iter().any(|(p, n)| *p == path && *n == note) && shown.iter().any(|s| s.file == f && s.note == note) {
            cut.insert(line);
            files.insert(f);
        }
    }
    let first = *cut.first()?;
    let n = if files.len() == 1 { "1 file".to_string() } else { format!("{} files", files.len()) };
    let key = &t.key;
    let line = format!("{SHORT_MARK} {n} are in fewer's store, not shown here: `fewer notes {key}` prints them (with FILE... after it: those files' only).");
    let mut out: Vec<&str> = Vec::new();
    for (i, l) in text.split('\n').enumerate() {
        if i == first {
            out.push(&line);
        } else if !cut.contains(&i) {
            out.push(l);
        }
    }
    Some(out.join("\n"))
}

/// `fewer notes KEY [FILE...]`: the notes helpers wrote for the job named KEY (the name a short
/// report gives, short_reply), in this folder's project: all of them, or those of FILE...
pub fn cmd_notes(args: Vec<std::ffi::OsString>) -> i32 {
    const USAGE: &str = "usage: fewer notes KEY [FILE...]\n\nThe notes helpers wrote on the files of a job, kept in fewer's store: one line a note,\n`- PATH: NOTE`, as its helper wrote it. KEY is fewer's name for the job, as a helper's short\nreport gives it (with `short_report = on` in fewer's config a helper's notes are kept, and the\nmain chat gets its report without them). FILE...: the notes of those files only.";
    let args: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    let Some(key) = args.first().filter(|k| !k.starts_with('-')) else {
        let help = matches!(args.first().map(String::as_str), Some("-h" | "--help"));
        if help {
            println!("{USAGE}");
        } else {
            eprintln!("{USAGE}");
        }
        return if help { 0 } else { 2 };
    };
    let (home, cwd) = match (crate::store::home(), std::env::current_dir()) {
        (Ok(home), Ok(cwd)) => (home, cwd),
        (Err(e), _) => {
            eprintln!("fewer notes: {e}");
            return 1;
        }
        (_, Err(e)) => {
            eprintln!("fewer notes: {e}");
            return 1;
        }
    };
    let root = crate::store::project_root(&cwd);
    let pid = crate::store::pid_for(&home, &root).0;
    let only: Vec<PathBuf> = args[1..].iter().map(|f| canonical(&cwd.join(f))).collect();
    match notes_text(&Place { home: &home, pid: &pid, root: &root, cwd: &cwd }, key, &only, &crate::perms::Rules::load_session(&cwd)) {
        Some(text) => {
            print!("{text}");
            0
        }
        None => {
            let of = if only.is_empty() { "" } else { " for those files" };
            eprintln!("fewer notes: no notes kept under {key}{of} in this project ({})", root.display());
            1
        }
    }
}

#[cfg(test)]
mod wired {
    use super::*;

    const MESSAGE: &str = "Use one helper: review ledger/l01.py to ledger/l03.py, reading each one whole with the Read tool, and report each RATE.";
    const JOB: &str = "Review ledger/l01.py to ledger/l03.py one at a time, reading each whole with the Read tool; report each RATE.";
    const AGAIN: &str = "Go through ledger/l01.py to ledger/l03.py and report each RATE.";
    const REPLY: &str = "All three are reviewed.\n\nNotes per file:\n- ledger/l01.py: RATE 245, OWNER 'Dana Ruiz'. No unguarded division.\n- ledger/l02.py: RATE 660. Unguarded: share_l02, line 9.\n- ledger/l03.py: RATE 17.\n";
    const ALL: [&str; 3] = ["ledger/l01.py", "ledger/l02.py", "ledger/l03.py"];

    /// A made-up project (proj/, three files in ledger/), store (REMEMBER on) and chats.
    struct Case(PathBuf);

    impl Case {
        fn new(name: &str) -> Case {
            let d = std::env::temp_dir().join(format!("fewer-remember-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            for sub in ["proj/.git", "proj/ledger", "store", "chats"] {
                fs::create_dir_all(d.join(sub)).unwrap();
            }
            let c = Case(fs::canonicalize(&d).unwrap());
            for n in 1..=3 {
                fs::write(c.proj().join(format!("ledger/l0{n}.py")), format!("RATE = {n}\n")).unwrap();
            }
            c.config("remember = on\n");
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

        /// A hook's input for the Agent tool in the chat `chat`: its job, and with `result` its
        /// helper's id and reply.
        fn input(&self, chat: &str, job: &str, result: Option<(&str, &str)>) -> Json {
            let path = |p: PathBuf| -> Json { p.to_string_lossy().as_ref().into() };
            let mut fields = vec![
                ("tool_name", "Agent".into()),
                ("transcript_path", path(self.chat(chat))),
                ("cwd", path(self.proj())),
                ("tool_input", Json::o(vec![("prompt", job.into()), ("subagent_type", "general-purpose".into())])),
            ];
            if let Some((id, reply)) = result {
                let text = Json::o(vec![("type", "text".into()), ("text", reply.into())]);
                fields.push(("tool_response", Json::o(vec![("status", "completed".into()), ("agentId", id.into()), ("content", Json::Arr(vec![text]))])));
            }
            Json::o(fields)
        }

        /// What a helper started in `chat` with the job `job` gets (no Read rule set).
        fn given(&self, chat: &str, job: &str) -> Option<String> {
            given(&self.input(chat, job, None), job, &self.store(), Some(&crate::perms::Rules::default())).map(|g| g.0)
        }

        /// The helper `id` of `chat`: its job as it got it, the files it reads and the files it
        /// changes in its own chat; then its reply passes: the input of that.
        fn helper(&self, chat: &str, id: &str, job: &str, reads: &[&str], changes: &[&str], reply: &str) -> Json {
            let call = |tool: &str, file: &&str| {
                let file: Json = self.proj().join(file).to_string_lossy().as_ref().into();
                let part = Json::o(vec![("type", "tool_use".into()), ("name", tool.into()), ("input", Json::o(vec![("file_path", file)]))]);
                Json::o(vec![("type", "assistant".into()), ("message", Json::o(vec![("content", Json::Arr(vec![part]))]))]).to_string()
            };
            let mut lines = vec![Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", job.into())]))]).to_string()];
            lines.extend(reads.iter().map(|f| call("Read", f)));
            lines.extend(changes.iter().map(|f| call("Edit", f)));
            let dir = self.chat(chat).with_extension("").join("subagents");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("agent-{id}.jsonl")), lines.join("\n") + "\n").unwrap();
            self.input(chat, job, Some((id, reply)))
        }

        /// `helper`, and how many of its reply's notes are kept.
        fn keeps(&self, chat: &str, id: &str, job: &str, reads: &[&str], changes: &[&str]) -> usize {
            kept(&self.helper(chat, id, job, reads, changes, REPLY), &self.store(), &[], 1_000).unwrap_or(0)
        }
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn notes_kept_from_a_reply_are_given_to_the_next_helper_for_the_same_message() {
        let c = Case::new("same-message");
        c.says("first", MESSAGE.into());
        let asked = format!("{ASK} ({KEY_HEAD}{})", job_key(MESSAGE));
        // the first helper: nothing kept yet, so it is only asked for its notes
        assert_eq!(c.given("first", JOB).as_deref(), Some(asked.as_str()));
        assert_eq!(c.keeps("first", "a1", &format!("{JOB}\n\n{asked}"), &ALL, &[]), 3);
        // the same message again in a fresh chat, wrapped otherwise, its helper's job worded anew,
        // a tool's result after it
        c.says("second", "an earlier message".into());
        c.says("second", MESSAGE.replace(": review ", ":\n  review  ").into());
        c.says("second", Json::Arr(vec![Json::o(vec![("tool_use_id", "t1".into()), ("type", "tool_result".into()), ("content", "ok".into())])]));
        let got = c.given("second", AGAIN).unwrap();
        assert!(got.starts_with(MARK) && got.ends_with(&asked) && !got.contains("Changed since"), "{got}");
        for line in REPLY.lines().filter(|l| l.starts_with("- ")) {
            assert!(got.contains(&format!("{line}\n")), "{line}: {got}");
        }
        assert_eq!(c.given("second", AGAIN).unwrap(), got, "the same input gives the same bytes");
        // read-ahead leaves the files with notes out while the job is made, and only then
        let (_, noted) = given(&c.input("second", AGAIN, None), AGAIN, &c.store(), Some(&crate::perms::Rules::default())).unwrap();
        assert_eq!(noted.len(), 3);
        assert!(with_noted(noted, || has_note("ledger/l02.py", &c.proj()) && !has_note("ledger/l04.py", &c.proj())));
        assert!(!has_note("ledger/l02.py", &c.proj()));
        // a changed file has no note: it is named, to be read
        fs::write(c.proj().join("ledger/l02.py"), "RATE = 661\n").unwrap();
        let got = c.given("second", AGAIN).unwrap();
        assert!(got.contains("- ledger/l01.py: RATE 245") && got.contains("- ledger/l03.py: RATE 17") && !got.contains("- ledger/l02.py:"), "{got}");
        assert!(got.contains("Changed since those notes, so read as the job says: ledger/l02.py.\n"), "{got}");
        // a job that names none of those files: nothing
        assert_eq!(c.given("second", "Say hello to docs/guide.md."), None);
        // any other message: no note, only the ask, under another key
        c.says("third", "Use one helper: review ledger/l01.py to ledger/l03.py and report each OWNER.".into());
        let other = c.given("third", AGAIN).unwrap();
        assert!(other.starts_with(ASK) && !other.contains(MARK) && other != asked, "{other}");
    }

    #[test]
    fn a_helpers_chat_split_by_a_clear_gives_its_job_from_the_first_part_and_its_reads_from_all() {
        let c = Case::new("split");
        c.says("first", MESSAGE.into());
        let job = format!("{JOB}\n\n{ASK} ({KEY_HEAD}{})", job_key(MESSAGE));
        // the helper's own chat as `helper` writes it (its job, then a Read of each file), then a
        // /clear of the main chat after its first read: its job and that read stay under the chat
        // it started in, the rest goes under the fresh chat, whose first line names the last line
        // of the part before (hook::helper_parts), and the reply passes in the fresh chat
        c.helper("first", "sp", &job, &ALL, &[], REPLY);
        let whole = c.chat("first").with_extension("").join("subagents").join("agent-sp.jsonl");
        let line = |i: usize, l: &str| {
            let parent = if i == 0 { "null".to_string() } else { format!("\"u{i}\"") };
            format!(r#"{{"parentUuid":{parent},"uuid":"u{}",{}"#, i + 1, &l[1..])
        };
        let lines: Vec<String> = fs::read_to_string(&whole).unwrap().lines().enumerate().map(|(i, l)| line(i, l)).collect();
        assert_eq!(lines.len(), 4);
        let fresh = c.chat("fresh").with_extension("").join("subagents");
        fs::create_dir_all(&fresh).unwrap();
        fs::write(&whole, lines[..2].join("\n") + "\n").unwrap();
        fs::write(fresh.join("agent-sp.jsonl"), lines[2..].join("\n") + "\n").unwrap();
        // its key from the job in the first part, a note for each file it read in either part
        assert_eq!(kept(&c.input("fresh", &job, Some(("sp", REPLY))), &c.store(), &[], 1_000), Some(3));
        // the first part gone: no job, so no key, nothing kept
        fs::remove_file(&whole).unwrap();
        assert_eq!(kept(&c.input("fresh", &job, Some(("sp", REPLY))), &c.store(), &[], 1_000), None);
    }

    #[test]
    fn a_note_is_kept_only_for_a_file_its_helper_read_and_did_not_change() {
        let c = Case::new("own-reads");
        c.says("first", MESSAGE.into());
        let job = format!("{JOB}\n\n{}", c.given("first", JOB).unwrap());
        // l03 not read, l02 read and then changed by the helper itself: l01's note only
        assert_eq!(c.keeps("first", "a1", &job, &ALL[..2], &ALL[1..2]), 1);
        let got = c.given("first", AGAIN).unwrap();
        assert!(got.contains("- ledger/l01.py: RATE 245") && !got.contains("ledger/l02.py") && !got.contains("ledger/l03.py"), "{got}");
        // a helper that was not asked (no key in its job), a helper whose chat is not found, a
        // tool that is no helper, a reply without the notes' form: nothing
        assert_eq!(c.keeps("first", "a2", JOB, &ALL, &[]), 0);
        assert_eq!(kept(&c.input("first", &job, Some(("zz", REPLY))), &c.store(), &[], 1_000), None);
        let mut bash = c.helper("first", "a3", &job, &ALL, &[], REPLY);
        if let Json::Obj(fields) = &mut bash {
            fields[0].1 = "Bash".into();
        }
        assert_eq!(kept(&bash, &c.store(), &[], 1_000), None);
        assert_eq!(kept(&c.helper("first", "a4", &job, &ALL, &[], "l01: RATE 245. l02: RATE 660. l03: RATE 17."), &c.store(), &[], 1_000), None);
        assert_eq!(c.given("first", AGAIN).unwrap(), got);
    }

    #[test]
    fn a_file_a_read_rule_denies_gets_no_note() {
        let c = Case::new("read-rule");
        c.says("first", MESSAGE.into());
        let job = format!("{JOB}\n\n{}", c.given("first", JOB).unwrap());
        assert_eq!(c.keeps("first", "a1", &job, &ALL, &[]), 3);
        fs::create_dir_all(c.proj().join(".claude")).unwrap();
        fs::write(c.proj().join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(./ledger/l02.py)"]}}"#).unwrap();
        let rules = crate::perms::Rules::load_session(&c.proj());
        let got = given(&c.input("first", AGAIN, None), AGAIN, &c.store(), Some(&rules)).unwrap().0;
        assert!(got.contains("- ledger/l01.py:") && got.contains("- ledger/l03.py:") && !got.contains("ledger/l02.py"), "{got}");
    }

    #[test]
    fn with_the_switch_off_or_a_message_that_cannot_be_told_nothing_is_given_and_nothing_kept() {
        let c = Case::new("off");
        c.says("first", MESSAGE.into());
        let job = format!("{JOB}\n\n{}", c.given("first", JOB).unwrap());
        let done = c.helper("first", "a1", &job, &ALL, &[], REPLY);
        // the switch not set, off, or anything but on: no ask, no note, no store
        for off in ["", "remember = off\n", "remember = yes\n", "ahead = on\n"] {
            c.config(off);
            assert!(!on(&c.store()), "{off:?}");
            assert_eq!((c.given("first", JOB), keep_reply(&done, &c.store(), 1_000)), (None, 0), "{off:?}");
        }
        assert!(!c.store().join(DIR).exists());
        c.config("remember = ON  # the bench's\n");
        assert!(on(&c.store()));
        // no transcript, no message of the person's in it, a message with a picture: nothing
        assert_eq!(c.given("none", JOB), None);
        c.says("tool", Json::Arr(vec![Json::o(vec![("tool_use_id", "t1".into()), ("type", "tool_result".into()), ("content", "ok".into())])]));
        assert_eq!(c.given("tool", JOB), None);
        c.says("picture", Json::Arr(vec![Json::o(vec![("type", "text".into()), ("text", MESSAGE.into())]), Json::o(vec![("type", "image".into())])]));
        assert_eq!(c.given("picture", JOB), None);
        // a job that names one file is left as it is
        assert_eq!(c.given("first", "Read ledger/l01.py and report its RATE."), None);
    }

    // ---- REPORT SMALL (`short_report = on`)

    /// What `fewer notes KEY [FILE...]` prints in the case's project (no Read rule set).
    fn printed(c: &Case, key: &str, only: &[&str]) -> Option<String> {
        let (home, root) = (c.store(), c.proj());
        let pid = crate::store::pid_for(&home, &root).0;
        let only: Vec<PathBuf> = only.iter().map(|f| canonical(&root.join(f))).collect();
        notes_text(&Place { home: &home, pid: &pid, root: &root, cwd: &root }, key, &only, &crate::perms::Rules::default())
    }

    /// The text of the helper's reply in `input` (Case::input: its one text).
    fn reply_of(input: &Json) -> String {
        crate::hook::result_text(input.get("tool_response").unwrap())
    }

    /// The reply the main chat gets for `input` (no Read rule set, no secret shape of the person's).
    fn short(c: &Case, input: &Json) -> Option<String> {
        shortened(input, &reply_of(input), &c.store(), &[], Some(&crate::perms::Rules::default()), 1_000)
    }

    #[test]
    fn a_short_report_keeps_the_notes_and_gives_the_main_chat_the_rest() {
        let c = Case::new("short");
        c.config("short_report = on\n");
        c.says("first", MESSAGE.into());
        let key = job_key(MESSAGE);
        // the helper is asked for its notes, as with REMEMBER, and then for a short report
        let asked = format!("{ASK} ({KEY_HEAD}{key}) {SHORT_ASK}");
        assert_eq!(c.given("first", JOB).as_deref(), Some(asked.as_str()));
        let done = c.helper("first", "a1", &format!("{JOB}\n\n{asked}"), &ALL, &[], REPLY);
        // the main chat gets what is above the notes, and one line with the command for them
        let line = format!("{SHORT_MARK} 3 files are in fewer's store, not shown here: `fewer notes {key}` prints them (with FILE... after it: those files' only).");
        assert_eq!(short_reply(&done, REPLY, &c.store(), 1_000).unwrap(), format!("All three are reviewed.\n\nNotes per file:\n{line}\n"));
        // nothing lost: every line taken out is printed by that command, word for word
        let all = printed(&c, &key, &[]).unwrap();
        let cut: Vec<&str> = REPLY.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(all.lines().collect::<Vec<_>>(), cut);
        assert_eq!(printed(&c, &key, &["ledger/l02.py"]).unwrap(), "- ledger/l02.py: RATE 660. Unguarded: share_l02, line 9.\n");
        assert_eq!(printed(&c, &key, &["ledger/l04.py"]), None);
        assert_eq!(printed(&c, &job_key("another message"), &[]), None);
        // the short report passing again (another hook, the same reply twice) is left as it is
        let again = c.input("first", JOB, Some(("a1", &short(&c, &done).unwrap())));
        assert_eq!(short(&c, &again), None);
        assert_eq!(short(&c, &done).unwrap(), short_reply(&done, REPLY, &c.store(), 2_000).unwrap());
        // a text of the reply with no notes in it (Claude Code's own note of the tools used): as it is
        assert_eq!(short_reply(&done, "<tools-used-before-summary>Read</tools-used-before-summary>\n", &c.store(), 2_000), None);
        assert_eq!(printed(&c, &key, &[]).unwrap(), all);
        // REMEMBER off: the notes are kept, and none is given to a later helper
        assert_eq!(c.given("first", AGAIN).as_deref(), Some(asked.as_str()));
        // with REMEMBER on too, the next helper gets them, and the same ask
        c.config("short_report = on\nremember = on\n");
        let got = c.given("first", AGAIN).unwrap();
        assert!(got.starts_with(MARK) && got.ends_with(&asked) && cut.iter().all(|l| got.contains(&format!("{l}\n"))), "{got}");
        // a file changed since: its note is still printed, and the file is named
        fs::write(c.proj().join("ledger/l02.py"), "RATE = 661\n").unwrap();
        assert_eq!(printed(&c, &key, &[]).unwrap(), format!("{all}Changed since its note was written (a note is of its file as it was then): ledger/l02.py.\n"));
    }

    #[test]
    fn a_line_stays_in_a_short_report_unless_its_note_is_in_the_store_as_written() {
        let c = Case::new("short-stays");
        c.config("short_report = on\n");
        c.says("first", MESSAGE.into());
        let key = job_key(MESSAGE);
        let job = format!("{JOB}\n\n{}", c.given("first", JOB).unwrap());
        // l03 not read, l02 read and then changed by the helper itself: only l01's line goes,
        // the other two stay as the helper wrote them, text after the notes too
        let reply = format!("{REPLY}\nThat is all.");
        let got = short(&c, &c.helper("first", "a1", &job, &ALL[..2], &ALL[1..2], &reply)).unwrap();
        let line = format!("{SHORT_MARK} 1 file are in fewer's store, not shown here: `fewer notes {key}` prints them (with FILE... after it: those files' only).");
        assert_eq!(got, format!("All three are reviewed.\n\nNotes per file:\n{line}\n- ledger/l02.py: RATE 660. Unguarded: share_l02, line 9.\n- ledger/l03.py: RATE 17.\n\nThat is all."));
        assert_eq!(printed(&c, &key, &[]).unwrap(), "- ledger/l01.py: RATE 245, OWNER 'Dana Ruiz'. No unguarded division.\n");
        // a note with a secret is kept with the secret hidden: its line stays in the reply
        let shape = Extra::parse("acme_ alnum 20").unwrap();
        let secret = format!("acme_{}", "Zz09Yy18".repeat(3));
        let reply = format!("Done.\n\nNotes per file:\n- ledger/l02.py: the key is {secret}.\n- ledger/l03.py: RATE 17.\n");
        let got = shortened(&c.helper("first", "a2", &job, &ALL, &[], &reply), &reply, &c.store(), &[shape], Some(&crate::perms::Rules::default()), 2_000).unwrap();
        assert!(got.contains(&format!("- ledger/l02.py: the key is {secret}.\n")) && !got.contains("- ledger/l03.py") && got.contains(" 1 file are in fewer's store"), "{got}");
        assert!(!fs::read_to_string(file(&c.store(), &crate::store::pid_for(&c.store(), &c.proj()).0)).unwrap().contains(&secret));
        // a file a Read rule denies: `fewer notes` does not show its note, so its line stays
        fs::create_dir_all(c.proj().join(".claude")).unwrap();
        fs::write(c.proj().join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(./ledger/l03.py)"]}}"#).unwrap();
        let rules = crate::perms::Rules::load_session(&c.proj());
        let got = shortened(&c.helper("first", "a3", &job, &ALL, &[], REPLY), REPLY, &c.store(), &[], Some(&rules), 3_000).unwrap();
        assert!(got.contains("- ledger/l03.py: RATE 17.\n") && !got.contains("- ledger/l01.py") && !got.contains("- ledger/l02.py") && got.contains(" 2 files are in fewer's store"), "{got}");
        fs::remove_dir_all(c.proj().join(".claude")).unwrap();
        // two helpers' notes on one file, in other words: both are there (neither took the
        // other's place), each as written
        let other = "Checked.\n\nNotes per file:\n- ledger/l01.py: RATE 245 at line 1.\n";
        assert!(short(&c, &c.helper("first", "a4", &job, &ALL, &[], other)).unwrap().ends_with("those files' only).\n"));
        assert_eq!(printed(&c, &key, &["ledger/l01.py"]).unwrap(), "- ledger/l01.py: RATE 245, OWNER 'Dana Ruiz'. No unguarded division.\n- ledger/l01.py: RATE 245 at line 1.\n");
        // a helper that was not asked (no key in its job), a reply without the notes' form, a
        // reply whose files the helper did not read, a tool that is no helper: as it is
        assert_eq!(short(&c, &c.helper("first", "a5", JOB, &ALL, &[], REPLY)), None);
        assert_eq!(short(&c, &c.helper("first", "a6", &job, &ALL, &[], "l01: RATE 245. l02: RATE 660. l03: RATE 17.")), None);
        assert_eq!(short(&c, &c.helper("first", "a7", &job, &[], &[], REPLY)), None);
        let mut bash = c.helper("first", "a8", &job, &ALL, &[], REPLY);
        if let Json::Obj(fields) = &mut bash {
            fields[0].1 = "Bash".into();
        }
        assert_eq!(short(&c, &bash), None);
    }

    #[test]
    fn with_short_report_off_a_job_a_reply_and_the_store_are_as_without_it() {
        let c = Case::new("short-off");
        c.says("first", MESSAGE.into());
        let asked = format!("{ASK} ({KEY_HEAD}{})", job_key(MESSAGE));
        let done = c.helper("first", "a1", &format!("{JOB}\n\n{asked}"), &ALL, &[], REPLY);
        // not set, off, or anything but on: no reply is changed and nothing is kept for it
        for off in ["", "short_report = off\n", "short_report = yes\n", "ahead = on\n"] {
            c.config(off);
            assert!(!short_on(&c.store()), "{off:?}");
            assert_eq!((c.given("first", JOB), short_reply(&done, REPLY, &c.store(), 1_000)), (None, None), "{off:?}");
        }
        assert!(!c.store().join(DIR).exists());
        // REMEMBER alone: its ask byte for byte, its notes kept, a later note in a file's place
        for remember in ["remember = on\n", "remember = on\nshort_report = off\n"] {
            c.config(remember);
            assert_eq!(c.given("first", JOB).as_deref(), Some(asked.as_str()), "{remember:?}");
            assert_eq!(short_reply(&done, REPLY, &c.store(), 1_000), None, "{remember:?}");
        }
        assert!(!c.store().join(DIR).exists());
        assert_eq!(keep_reply(&done, &c.store(), 1_000), 3);
        let notes = file(&c.store(), &crate::store::pid_for(&c.store(), &c.proj()).0);
        let before = fs::read(&notes).unwrap();
        assert_eq!(before.iter().filter(|&&b| b == b'\n').count(), 3);
        let other = "Checked.\n\nNotes per file:\n- ledger/l01.py: RATE 245 at line 1.\n";
        assert_eq!(keep_reply(&c.helper("first", "a2", &format!("{JOB}\n\n{asked}"), &ALL, &[], other), &c.store(), 2_000), 1);
        assert_eq!(fs::read(&notes).unwrap().iter().filter(|&&b| b == b'\n').count(), 3);
        c.config("short_report = ON  # the bench's\n");
        assert!(short_on(&c.store()));
    }

    #[test]
    fn the_check_with_a_real_claude_code_and_the_bench_setup_use_fewers_own_words() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        // the check run by hand with a real Claude Code against a made-up API: what it looks for
        // in a helper's job and in the result the main chat gets is what fewer writes
        let check = fs::read_to_string(repo.join("search/checks/short_report_check.py")).unwrap();
        let asks = "end your reply with the line `Notes per file:`";
        let short = SHORT_ASK.split_once(" (").unwrap().0;
        let line = format!("{SHORT_MARK} 2 files are in fewer's store, not shown here: `fewer notes ");
        assert!(ASK.contains(asks) && short.ends_with("above that line"));
        for words in [asks, KEY_HEAD, short, line.as_str(), "chat(\"short_report = on\\n\", \"on\")"] {
            assert!(check.contains(words), "{words}");
        }
        // bench.py's setup fewer-report turns the switch on with the line short_on reads
        let bench = fs::read_to_string(repo.join("bench/bench.py")).unwrap();
        assert!(bench.contains("\nREPORT_SETUPS = (\"fewer-report\",)\n") && bench.contains("if s in REPORT_SETUPS:") && bench.contains("f.write(\"short_report = on\\n\")"));
        let c = Case::new("short-words");
        c.config("short_report = on\n");
        assert!(short_on(&c.store()));
    }

    #[test]
    fn the_bench_scores_a_review_without_the_notes_a_helper_wrote_for_the_store() {
        // bench.py reads the line the notes stand under as fewer does (HEAD, is_head)
        let bench = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("bench/bench.py");
        assert!(fs::read_to_string(&bench).unwrap().contains(&format!("\nNOTES_HEAD = \"{}\"\n", HEAD.trim_end_matches(':').to_lowercase())));
        let Some(python) = ["/usr/bin/python3", "/bin/python3"].into_iter().find(|p| Path::new(p).exists()) else {
            eprintln!("no python3 in /usr/bin or /bin: bench.py's score not run");
            return;
        };
        // its score of A2, A3M, A3 and A3's first pass (the system's python3, made-up answers),
        // the notes under fewer's own HEAD: a guarded function named in a note is no wrong fact;
        // one named above the notes is; a report under the notes is read; one named after the
        // notes' list is a wrong fact; what only a note has is not the report's. L1 reads all of
        // an answer, as before
        let program = r#"import importlib.util, sys
spec = importlib.util.spec_from_file_location("bench", sys.argv[1])
b = importlib.util.module_from_spec(spec)
spec.loader.exec_module(b)
facts = dict(L1=[["share_l03"], ["245"]], L1_not=["share_l01"])
report = "Modules that divide without a check: ledger/l03.py.\n(a) The RATE of ledger/l04.py is 245.\n"
items = "- ledger/l01.py: RATE 245. share_l01 checks for zero.\n- ledger/l03.py: RATE 31, OWNER 'Eli Novak'. Unguarded: share_l03, line 9.\n"
notes = sys.argv[2] + "\n" + items
wrong = "share_l01 divides without a check too.\n"
def five(notes):
    return [report + "\n" + notes, report + wrong + "\n" + notes, notes + "\n" + report, report + "\n" + notes + "\n" + wrong, notes]
for t in ("A2", "A3M", "A3", b.A3_FIRST, "L1"):
    print(t + ": " + " | ".join(b.score(t, dict(result=a), facts) for a in five(notes)))
# the same notes under three other headings, in bold, numbered or unnamed, score the same as under
# fewer's own (the form is the list's, not the heading's), and so does a path written another way
for head in ("**1. One-line notes**", "Remarks, file by file:", "", "Notes per file"):
    print('heading "' + head + '": ' + " | ".join(b.score("A2", dict(result=a), facts) for a in five(head + "\n" + items)))
print("path: " + " | ".join(b.score("A2", dict(result=a), facts) for a in five("Notes:\n- `l01.py` - RATE 245. share_l01 checks for zero.\n- /tmp/w/ledger/l03.py: RATE 31, OWNER 'Eli Novak'. Unguarded: share_l03, line 9.\n")))
# the report's own list of the modules (no note's word, fewer than 12 files) is read, under any heading;
# a long list of files with no note's word is a per-file list, left out whatever its heading
two = "Modules with a division:\n- ledger/l03.py: share_l03\n- ledger/l09.py: share_l09\n"
long = "Remarks:\n" + "".join("- ledger/l%02d.py: share_l%02d checks\n" % (i, i) for i in range(1, 14))
f2 = dict(L1=[["share_l03"], ["share_l09"]], L1_not=["share_l01"])
print("list: " + " | ".join(b.score("A2", dict(result=a), f2) for a in (two, two + long, long + two, long)))
"#;
        let out = std::process::Command::new(python).args(["-I", "-B", "-c", program]).arg(&bench).arg(HEAD).env_clear().env("PATH", "/usr/bin:/bin").stdin(std::process::Stdio::null()).output().unwrap();
        let four = "right | 2 of 2 facts, 1 wrong | right | 2 of 2 facts, 1 wrong | 0 of 2 facts";
        let want = ["A2", "A3M", "A3", "A3P1"].map(|t| format!("{t}: {four}\n")).concat() + &format!("L1: {}\n", ["2 of 2 facts, 1 wrong"; 5].join(" | "));
        let same = ["**1. One-line notes**", "Remarks, file by file:", "", "Notes per file"].map(|h| format!("heading {h:?}: {four}\n")).concat() + &format!("path: {four}\n") + "list: right | right | right | 0 of 2 facts\n";
        let want = want + &same;
        assert_eq!(String::from_utf8_lossy(&out.stdout), want, "{}", String::from_utf8_lossy(&out.stderr));
    }

    #[cfg(unix)]
    #[test]
    fn the_bench_says_which_fewer_each_run_measured() {
        use std::os::unix::fs::PermissionsExt;
        let Some(python) = ["/usr/bin/python3", "/bin/python3"].into_iter().find(|p| Path::new(p).exists()) else {
            eprintln!("no python3 in /usr/bin or /bin: bench.py's setup.json not run");
            return;
        };
        let bench = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("bench/bench.py");
        let d = crate::capture::tests::tmpdir("bench-which");
        for (name, text) in [("fewer", "#!/bin/sh\necho 'fewer 9.9.9'\n"), ("claude", "#!/bin/sh\necho '2.1.332 (Claude Code)'\n")] {
            fs::write(d.join(name), text).unwrap();
            fs::set_permissions(d.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        // made-up folders and stand-ins for fewer and claude; the commit comes from GITHUB_SHA where
        // set, else from the checkout (40 hex digits) or "unknown" outside one
        let program = r#"import importlib.util, json, os, sys
spec = importlib.util.spec_from_file_location("bench", sys.argv[1])
b = importlib.util.module_from_spec(spec)
spec.loader.exec_module(b)
root, fewer, claude = sys.argv[2], sys.argv[3], sys.argv[4]
w = b.which_fewer(fewer)
print("version " + w["fewer"], "commit ok", w["commit"] == "unknown" or len(w["commit"]) == 40, "clean", w["tree_clean"] in (True, False, None))
os.environ["GITHUB_SHA"] = "aaaaaaaaaaaa1111"
print("github " + b.which_fewer(fewer)["commit"], "no fewer " + b.which_fewer(root + "/none")["fewer"])
one, two, old, nothing = [os.path.join(root, x) for x in ("one", "two", "old", "nothing")]
for x in (one, two, old, nothing):
    os.makedirs(x)
b.setup_of(one, claude, "m", False, fewer)
b.setup_of(two, claude, "m", False, fewer)
saved = json.load(open(one + "/setup.json"))
print("keys " + " ".join(sorted(saved)), "commit " + saved["commit"], "fewer " + saved["fewer"])
b.setup_of(one, claude, "m", False, fewer)
print("same again: also", len(json.load(open(one + "/setup.json")).get("also") or []))
os.environ["GITHUB_SHA"] = "bbbbbbbbbbbb2222"
b.setup_of(one, claude, "m", False, fewer)
b.setup_of(one, claude, "m", False, fewer)
print("another commit: also", len(json.load(open(one + "/setup.json"))["also"]), "commit stays " + json.load(open(one + "/setup.json"))["commit"])
with open(old + "/setup.json", "w") as f:
    json.dump(dict(claude_code="2.1.332", model="m", clean=False, system="Linux"), f)
for ws in ([two], [one], [one, two], [old], [nothing], [two, old]):
    for line in b.fewer_lines(ws):
        print(line)
    print("--")
"#;
        let out = std::process::Command::new(python).args(["-I", "-B", "-c", program]).arg(&bench).arg(&d).arg(d.join("fewer")).arg(d.join("claude")).env_clear().env("PATH", "/usr/bin:/bin").stdin(std::process::Stdio::null()).output().unwrap();
        let said = String::from_utf8_lossy(&out.stdout).to_string();
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines[0], "version fewer 9.9.9 commit ok True clean True", "{said}{err}");
        assert_eq!(lines[1], "github aaaaaaaaaaaa1111 no fewer unknown");
        // (`login`: the login's name, key, token or own, since the benchmark's runs can log in with a key)
        assert_eq!(lines[2], "keys claude_code claude_md clean commit fewer login model system tree_clean commit aaaaaaaaaaaa1111 fewer fewer 9.9.9");
        assert_eq!(lines[3], "same again: also 0");
        // (another commit of the same folder: saved once, said, not stopped; the first stays)
        let at = lines.iter().position(|l| l.starts_with("another commit")).unwrap();
        assert_eq!(lines[at], "another commit: also 1 commit stays aaaaaaaaaaaa1111", "{said}{err}");
        let rest = lines[at + 1..].join("\n");
        let parts: Vec<&str> = rest.split("\n--").map(|x| x.trim_matches('\n')).collect();
        // (one commit: one line, no word of a mix; the same folder with a later commit: a line each, and the mix said;
        // a folder from before the fields, or with no setup.json: not recorded)
        assert!(parts[0].starts_with("Fewer: fewer 9.9.9, benchmark files from commit aaaaaaaaaaaa ("), "{said}{err}");
        assert_eq!(parts[0].lines().count(), 1);
        assert_eq!(parts[1].lines().count(), 3, "{parts:?}");
        assert!(parts[1].contains("commit bbbbbbbbbbbb (") && parts[1].lines().last().unwrap().starts_with("These folders were not all made with one Fewer and commit (") && parts[1].contains("reported together all the same"));
        assert_eq!(parts[2].lines().count(), 3, "{parts:?}");
        assert_eq!(parts[3], "Fewer: not recorded (made before runs said which Fewer they measured), in old.");
        assert_eq!(parts[4], "Fewer: not recorded (made before runs said which Fewer they measured), in nothing.");
        assert_eq!(parts[5].lines().count(), 2);
        assert!(!parts[5].contains("not all made") && parts[5].contains("in two.") && parts[5].contains("in old."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(name: &str) -> (PathBuf, PathBuf) {
        let d = crate::capture::tests::tmpdir(name);
        let (home, root) = (d.join("store"), d.join("work"));
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(root.join("ledger")).unwrap();
        (home, root)
    }

    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn a_job_is_its_words_and_a_file_its_bytes() {
        let words = "Review ledger/l01.py to ledger/l40.py: note each one's RATE, and whether a value < 0 is checked.";
        let job = job_key(words);
        assert_eq!(job, job_key("  Review ledger/l01.py to ledger/l40.py:\n\tnote each one's RATE,   and whether a value < 0 is checked.\n"));
        for (a, b) in [("Review", "review"), ("RATE", "OWNER"), ("RATE", "rate"), ("< 0", "> 0"), ("l40", "l41"), ("checked.", "checked")] {
            assert!(words.contains(a));
            assert_ne!(job, job_key(&words.replace(a, b)), "{a} -> {b}");
        }
        assert_eq!(fingerprint(b"RATE = 1\n"), fingerprint(b"RATE = 1\n"));
        assert_ne!(fingerprint(b"RATE = 1\n"), fingerprint(b"RATE = 2\n"));
        assert!(fingerprint(b"RATE = 1\n").ends_with("-9") && fingerprint(b"").ends_with("-0"));
        assert_eq!(fingerprint(b"RATE = 1\n").len(), 34);
    }

    #[test]
    fn notes_only_in_the_form_asked_for() {
        assert!(ASK.contains(HEAD) && ASK.contains("- PATH: NOTE"));
        let reply = "I read the three files.\n- ledger/l00.py: above the line, so not a note\n\n## Notes per file:\n\n- ledger/l01.py: RATE 245, OWNER 'Dana Ruiz'. No unguarded division.\n- `ledger/l02.py`: RATE 660: unguarded in share_l02, line 9.\n* **ledger/l03.py**: RATE 7.\n\nThe report:\n- ledger/l09.py: under the notes' end, so not a note\n";
        let want = pairs(&[
            ("ledger/l01.py", "RATE 245, OWNER 'Dana Ruiz'. No unguarded division."),
            ("ledger/l02.py", "RATE 660: unguarded in share_l02, line 9."),
            ("ledger/l03.py", "RATE 7."),
        ]);
        assert_eq!(notes_in(reply), want);
        // the lines set in alike
        assert_eq!(notes_in("Notes per file:\n  - a.py: x\n  - b.py: y\n"), pairs(&[("a.py", "x"), ("b.py", "y")]));
        // no line `Notes per file:`, or its words inside a sentence: no notes
        assert!(notes_in("- a.py: x\n- b.py: y\n").is_empty());
        assert!(notes_in("My notes per file: see below\n- a.py: x\n").is_empty());
        assert!(notes_in(ASK).is_empty());
        // a note too long is not kept (never cut); the lines after it are
        let long = "x".repeat(NOTE_CHARS + 1);
        assert_eq!(notes_in(&format!("Notes per file:\n- a.py: {long}\n- b.py: y\n")), pairs(&[("b.py", "y")]));
        // a note that goes on in a second line is not whole, and the notes end there
        assert_eq!(notes_in("Notes per file:\n- a.py: first\n- b.py: starts here\n  and goes on\n- c.py: after it\n"), pairs(&[("a.py", "first")]));
        // a line that is not `- PATH: NOTE` ends them
        assert_eq!(notes_in("Notes per file:\n- a.py: x\n- b.py has nothing\n- c.py: y\n"), pairs(&[("a.py", "x")]));
        // one file with two notes: neither; the same note twice: once
        assert_eq!(notes_in("Notes per file:\n- a.py: x\n- a.py: y\n- b.py: z\n- b.py: z\n"), pairs(&[("b.py", "z")]));
        // a code fence under the line is passed over, and ends the notes after them
        assert_eq!(notes_in("**Notes per file**:\n```\n- a.py: x\n```\n- b.py: y\n"), pairs(&[("a.py", "x")]));
    }

    /// The A3 shape: the 40-file review, 2 files changed, the same review again.
    #[test]
    fn the_same_review_again_reads_only_what_changed() {
        let (home, root) = project("remember-a3");
        let at = Place { home: &home, pid: "work-1a2b", root: &root, cwd: &root };
        let mut reply = String::from("All 40 read.\n\nNotes per file:\n");
        for i in 1..=40 {
            fs::write(root.join(format!("ledger/l{i:02}.py")), format!("RATE = {}\n", 100 + i)).unwrap();
            reply.push_str(&format!("- ledger/l{i:02}.py: RATE {}. No unguarded division.\n", 100 + i));
        }
        // (a file that is not there gets no note)
        reply.push_str("- ledger/l41.py: RATE 141.\n\nThe report: no module divides unguarded.\n");
        let job = job_key("review ledger/l01.py to ledger/l40.py: note each one's RATE");
        assert_eq!(keep(&at, &job, &notes_in(&reply), &[], 1_000).unwrap(), 40);
        // the same job again, nothing changed: every note, nothing to read
        let r = recall(&at, &job);
        assert_eq!((r.notes.len(), r.changed.len()), (40, 0));
        assert_eq!(r.notes[3], ("ledger/l04.py".to_string(), "RATE 104. No unguarded division.".to_string()));
        // two files changed: their notes are not given, they are named
        fs::write(root.join("ledger/l03.py"), "RATE = 903\n").unwrap();
        fs::write(root.join("ledger/l33.py"), "RATE = 933\n").unwrap();
        let r = recall(&at, &job);
        assert_eq!(r.notes.len(), 38);
        assert_eq!(r.changed, ["ledger/l03.py", "ledger/l33.py"]);
        assert!(!r.notes.iter().any(|(p, _)| p == "ledger/l03.py" || p == "ledger/l33.py"));
        let text = for_job(&r).unwrap();
        assert!(text.starts_with(MARK) && text.contains("its notes on 38 files") && text.contains("`fewer read FILE`"));
        assert_eq!(text.lines().filter(|l| l.starts_with("- ledger/l")).count(), 38);
        assert!(text.ends_with("- ledger/l40.py: RATE 140. No unguarded division.\nChanged since those notes, so read as the job says: ledger/l03.py, ledger/l33.py.\n"));
        // the same bytes when asked again, and what goes into a job is not a reply's notes
        assert_eq!(for_job(&recall(&at, &job)).unwrap(), text);
        assert!(notes_in(&text).is_empty());
        // another question about the same files: no notes
        let other = job_key("review ledger/l01.py to ledger/l40.py: note each one's OWNER");
        assert_eq!(recall(&at, &other), Recall::default());
        assert_eq!(for_job(&recall(&at, &other)), None);
        // the helper's notes on the two it read now
        let now = "Notes per file:\n- ledger/l03.py: RATE 903.\n- ledger/l33.py: RATE 933.\n";
        assert_eq!(keep(&at, &job, &notes_in(now), &[], 2_000).unwrap(), 2);
        let r = recall(&at, &job);
        assert_eq!((r.notes.len(), r.changed.len()), (40, 0));
        assert_eq!(r.notes[2].1, "RATE 903.");
        // the old bytes back (another branch): the note of those bytes
        fs::write(root.join("ledger/l03.py"), "RATE = 103\n").unwrap();
        assert_eq!(recall(&at, &job).notes[2].1, "RATE 103. No unguarded division.");
        // a file that is gone: no note, and not a changed file
        fs::remove_file(root.join("ledger/l40.py")).unwrap();
        let r = recall(&at, &job);
        assert_eq!((r.notes.len(), r.changed.len()), (39, 0));
    }

    #[test]
    fn kept_from_any_folder_bounded_and_deleted_by_memory_clear() {
        let (home, root) = project("remember-store");
        for n in ["a.py", "b.py", "c.py"] {
            fs::write(root.join("ledger").join(n), n).unwrap();
        }
        let sub = root.join("ledger");
        let at = Place { home: &home, pid: "work-1a2b", root: &root, cwd: &root };
        let inside = Place { cwd: &sub, ..at };
        let job = job_key("the job");
        let one = |p: &str, n: &str| pairs(&[(p, n)]);
        // a path as the helper wrote it, from its own folder or whole: one file, its newest note
        assert_eq!(keep(&at, &job, &one("ledger/a.py", "first"), &[], 1).unwrap(), 1);
        assert_eq!(keep(&inside, &job, &one("a.py", "second"), &[], 2).unwrap(), 1);
        assert_eq!(keep(&at, &job, &one(root.join("ledger").join("a.py").to_str().unwrap(), "third"), &[], 3).unwrap(), 1);
        assert_eq!(recall(&at, &job).notes, pairs(&[("ledger/a.py", "third")]));
        assert_eq!(recall(&inside, &job).notes, pairs(&[("a.py", "third")]));
        assert_eq!(read(&file(&home, "work-1a2b")).len(), 1);
        // another project's notes are its own
        assert_eq!(recall(&Place { pid: "other-9f9f", ..at }, &job), Recall::default());
        // one file by two paths with two notes, a folder, a file that is not there: no note
        let not = pairs(&[("ledger/b.py", "x"), ("./ledger/b.py", "y"), ("ledger", "a folder"), ("ledger/none.py", "z")]);
        assert_eq!(keep(&at, &job, &not, &[], 4).unwrap(), 0);
        // a note longer than NOTE_CHARS is not kept
        assert_eq!(keep(&at, &job, &one("ledger/b.py", &"x".repeat(NOTE_CHARS + 1)), &[], 4).unwrap(), 0);
        // the store keeps the newest notes: the oldest go
        assert_eq!(keep_at_most(&at, &job, &one("ledger/b.py", "b"), &[], 5, 2, false).unwrap(), 1);
        assert_eq!(keep_at_most(&at, &job, &one("ledger/c.py", "c"), &[], 6, 2, false).unwrap(), 1);
        let kept: Vec<String> = read(&file(&home, "work-1a2b")).into_iter().map(|r| r.path).collect();
        assert_eq!(kept, ["ledger/b.py", "ledger/c.py"]);
        assert_eq!(recall(&at, &job).notes, pairs(&[("ledger/b.py", "b"), ("ledger/c.py", "c")]));
        // `fewer memory clear` deletes them
        assert_eq!(crate::memory::clear_all(&home), 0);
        assert!(!home.join(DIR).exists());
        assert_eq!(recall(&at, &job), Recall::default());
        // a secret in a note is hidden before the note is kept (here a shape of the person's own)
        let shape = Extra::parse("acme_ alnum 20").unwrap();
        let secret = format!("acme_{}", "Zz09Yy18".repeat(3));
        assert_eq!(keep(&at, &job, &one("ledger/a.py", &format!("the key is {secret} at line 3")), &[shape], 7).unwrap(), 1);
        assert_eq!(recall(&at, &job).notes, pairs(&[("ledger/a.py", "the key is [hidden: acme_] at line 3")]));
        assert!(!fs::read_to_string(file(&home, "work-1a2b")).unwrap().contains(&secret));
    }

    #[test]
    fn what_goes_into_a_job() {
        let r = Recall { notes: pairs(&[("ledger/l01.py", "RATE 245."), ("ledger/l02.py", "RATE 660.")]), changed: vec!["ledger/l03.py".to_string()] };
        let text = for_job(&r).unwrap();
        assert_eq!(text, format!("{MARK}: a helper did it before, in the same words, and these are its notes on 2 files whose bytes are as they were then (checked just now). Take a note as your own reading of its file and do not read that file again; if a note lacks what you need, `fewer read FILE` reads the file after all. A file not named here: as the job says.\n- ledger/l01.py: RATE 245.\n- ledger/l02.py: RATE 660.\nChanged since those notes, so read as the job says: ledger/l03.py.\n"));
        assert_eq!(for_job(&r.clone()).unwrap(), text);
        // no note: nothing goes in, changed files or not
        assert_eq!(for_job(&Recall { notes: Vec::new(), changed: r.changed.clone() }), None);
        // nothing changed: no line about it; one file is "1 file"
        let one = for_job(&Recall { notes: pairs(&[("a.py", "x")]), changed: Vec::new() }).unwrap();
        assert!(one.contains("its notes on 1 file whose") && one.ends_with("as the job says.\n- a.py: x\n"));
        // within JOB_CHARS: the first notes in order that fit, and the changed files named while they fit
        let note = "n".repeat(300);
        let many = Recall { notes: (0..100).map(|i| (format!("f{i:03}.py"), note.clone())).collect(), changed: (0..400).map(|i| format!("changed/c{i:03}.py")).collect() };
        let text = for_job(&many).unwrap();
        let given = text.lines().filter(|l| l.starts_with("- f")).count();
        assert!(given > 30 && given < 100 && text.contains("- f000.py: ") && !text.contains("- f099.py: "));
        assert!(text.chars().count() < JOB_CHARS + CHANGED_CHARS + 600 && text.contains("changed/c000.py, ") && text.ends_with(" more.\n"));
    }
}
