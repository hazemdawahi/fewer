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
//! Not wired into a helper's job yet: part two (hook.rs agent_job and agent_done).

#![allow(dead_code)] // (until part two wires it into a helper's job)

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
    let mut found: Vec<(String, String)> = Vec::new();
    // under a head: how far in its lines are set (once the first is seen), and whether the line
    // before gave a note
    let mut open: Option<(Option<usize>, bool)> = None;
    for line in reply.lines() {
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
                found.extend(note);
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
    let mut notes: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (p, n) in &found {
        notes.entry(p).or_default().insert(n);
    }
    let mut seen = BTreeSet::new();
    found.iter().filter(|(p, _)| notes[p.as_str()].len() == 1 && seen.insert(p.as_str())).cloned().collect()
}

fn canonical(p: &Path) -> PathBuf {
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
    keep_at_most(at, job, notes, extra, now, KEPT)
}

fn keep_at_most(at: &Place, job: &str, notes: &[(String, String)], extra: &[Extra], now: i64, cap: usize) -> io::Result<usize> {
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
    all.retain(|r| !new.iter().any(|n| n.job == r.job && n.fp == r.fp && n.path == r.path));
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
        assert_eq!(keep_at_most(&at, &job, &one("ledger/b.py", "b"), &[], 5, 2).unwrap(), 1);
        assert_eq!(keep_at_most(&at, &job, &one("ledger/c.py", "c"), &[], 6, 2).unwrap(), 1);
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
