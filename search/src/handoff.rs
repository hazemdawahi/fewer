//! The handoff (1.2.8): when a chat is compacted or cleared (`/clear`), the start card carries
//! over where the person was, from the chat before: their last messages (their own words, as
//! tokens.rs counts a message they sent), the end of Claude's last reply, the files changed and
//! the last commands. So the chat goes on as if nothing happened, while fewer's memory holds the
//! whole chat word for word. Read from the end of Claude Code's own transcript (its last
//! TAIL_BYTES), never the whole. Which chat a /clear ended is told by the SessionEnd hook
//! (`noted`): several chats can run in one folder at once, so the newest file there is not it.
//! And the hint: once a chat re-reads NUDGE's first size in tokens a reply, the person is told,
//! in a line Claude Code shows them, that /clear carries over; again only when it doubled, three
//! times a chat at most (`nudge`).
//! The person's standing rules (`rules_of`, the switch `carry_rules`): the rule-like sentences they
//! wrote anywhere in the chat, not only in its tail, and those a card they started with carried,
//! go in the card too, so a "never rename the public functions" from the first messages holds.
//! A helper's own chat is read the same way (`helper_tail`, 1.3) for the record the fresh helper
//! gets that goes on from its handoff note (`helper_record`; hook.rs earlier_helper tells whose).

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::json::{self, Json};

/// The most of a transcript's end read for the handoff, and for the hint.
const TAIL_BYTES: u64 = 8 << 20;
const HINT_BYTES: u64 = 1 << 20;
/// The person's last messages carried over, and each one's length at most (characters).
const SAID: usize = 3;
const SAID_CHARS: usize = 400;
/// The end of Claude's last reply carried over (characters).
const REPLY_CHARS: usize = 700;
const FILES: usize = 12;
const COMMANDS: usize = 5;
const COMMAND_CHARS: usize = 140;
/// A /clear is carried over when the chat it ended was noted this recently (seconds).
const CLEARED_SECS: i64 = 300;
/// The hint: given when a chat's last reply read the first of these many tokens, and again when
/// it doubled, at most once at each (three times a chat).
pub const NUDGE: [u64; 3] = [150_000, 300_000, 600_000];

/// What the end of a chat says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tail {
    pub said: Vec<String>,
    pub reply: String,
    pub files: Vec<String>,
    pub commands: Vec<String>,
    /// the context of the chat's last reply in its main thread (tokens it read)
    pub context: u64,
    /// the files read, the newest last (a helper's own chat only: helper_tail)
    pub reads: Vec<String>,
    /// the person's standing rules, the oldest first (`rules_of`; empty unless it was asked)
    pub rules: Vec<String>,
}

/// The words that make a sentence of the person's a standing rule (whole words, any letter case;
/// a sentence that starts with "rule:" is one too).
const RULE_WORDS: [&str; 11] = ["never", "always", "do not", "don't", "dont", "must", "make sure", "from now on", "remember to", "remember that", "at all times"];
/// The rules a card carries at most (the newest), each one's length at most (characters), and the
/// longest message of theirs read for them (characters: a longer one is pasted text).
const RULES: usize = 6;
const RULE_CHARS: usize = 240;
const RULE_MESSAGE_CHARS: usize = 2_000;
/// The most of a transcript's start read for the rules (its end, TAIL_BYTES, is read too), and the
/// longest line parsed (bytes: a longer user line holds a picture or pasted text).
const RULE_HEAD_BYTES: u64 = 64 << 20;
const RULE_LINE_BYTES: usize = 8 << 20;
/// The card's line before the rules.
const RULES_HEAD: &str = "  Rules they gave earlier, in their words (they hold unless they said otherwise):";

/// A helper's record (helper_record) at most, in characters: the fresh helper that gets it
/// re-reads it at every step.
pub const RECORD_CHARS: usize = 1_500;
/// Of it at most, the newest of each: the files changed, the files read and the commands (how
/// many, and their characters in all).
const RECORD_FILES: (usize, usize) = (10, 360);
const RECORD_READS: (usize, usize) = (12, 300);
const RECORD_COMMANDS: (usize, usize) = (4, 280);
/// A command in it at most, and a path (a longer one is shown by its end).
const RECORD_COMMAND_CHARS: usize = 100;
const RECORD_PATH_CHARS: usize = 90;
/// The files a helper read that its tail keeps (the newest).
const READS: usize = 40;
/// The first words of a helper's record.
pub const RECORD_MARK: &str = "fewer's record of the helper before you";

/// fewer's own record of the helper `id`, whose chat `chat` ended as `t` says (helper_tail), for
/// the fresh helper that goes on from its handoff note, in the folder `cwd`: the files it
/// changed, the files it read, its last commands and where its chat is kept, in RECORD_CHARS at
/// most (the lines that fit, its chat's place before the lists).
pub fn helper_record(id: &str, chat: &[PathBuf], t: &Tail, cwd: &Path) -> String {
    // (a chat a /clear split, hook::helper_parts: each part's place, the first to the last)
    let chat = chat.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" then ");
    // (the newest of a list that fit, "…" for the older ones left out)
    let list = |label: &str, items: Vec<String>, (n, chars): (usize, usize), sep: &str| {
        let (mut kept, mut used) = (Vec::new(), 0);
        for s in items.iter().rev().take(n) {
            used += s.chars().count() + sep.chars().count();
            if used > chars {
                break;
            }
            kept.push(s.as_str());
        }
        if kept.len() < items.len() {
            kept.push("…");
        }
        kept.reverse();
        (!items.is_empty()).then(|| format!("{label}: {}", kept.join(sep)))
    };
    let paths = |files: &[String]| files.iter().map(|f| cut(&shown(f, cwd), RECORD_PATH_CHARS, true)).collect::<Vec<_>>();
    let head = format!("{RECORD_MARK} (it handed off; agent {id}): go on from its note, and do not redo its work.");
    // (in the order they are shown, each with its turn to be fitted in)
    let lines = [
        (1, list("Files it changed", paths(&t.files), RECORD_FILES, ", ")),
        (3, list("Files it read", paths(&t.reads), RECORD_READS, ", ")),
        (2, list("Its last commands", t.commands.iter().map(|c| format!("`{}`", cut(c, RECORD_COMMAND_CHARS, false))).collect(), RECORD_COMMANDS, " · ")),
        (0, Some(format!("Its whole chat, word for word: {} (one JSON line a step: before you redo a step of it, look there with grep -o '.\\{{0,200\\}}WORDS.\\{{0,200\\}}')", chat))),
    ];
    let mut left = RECORD_CHARS.saturating_sub(head.chars().count());
    let mut fits = [false; 4];
    for turn in 0..lines.len() {
        for (i, (at, line)) in lines.iter().enumerate() {
            let n = line.as_ref().map_or(0, |l| l.chars().count() + 1);
            if *at == turn && n > 0 && n <= left {
                left -= n;
                fits[i] = true;
            }
        }
    }
    let mut out = head;
    for (i, (_, line)) in lines.iter().enumerate() {
        if let (true, Some(l)) = (fits[i], line) {
            out.push('\n');
            out.push_str(l);
        }
    }
    out
}

/// The files a command's `fewer read FILE...` names (a helper told to read through it).
fn fewer_reads(command: &str) -> Vec<String> {
    let mut files = Vec::new();
    for pipe in crate::hook::pipelines(command) {
        for stage in &pipe {
            if let Some((name, rest)) = crate::hook::program(stage)
                && name == "fewer"
                && rest.first().is_some_and(|w| w == "read")
            {
                files.extend(rest[1..].iter().filter(|w| !w.starts_with('-') && !w.contains(['<', '>'])).cloned());
            }
        }
    }
    files
}

/// The last `max` bytes of a file, from its first whole line.
pub(crate) fn end_of_file(path: &Path, max: u64) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let start = len.saturating_sub(max);
    f.seek(SeekFrom::Start(start)).ok()?;
    let mut b = Vec::new();
    f.take(max).read_to_end(&mut b).ok()?;
    if start > 0 {
        let i = b.iter().position(|&c| c == b'\n')?;
        b.drain(..=i);
    }
    Some(b)
}

/// The person's own words in a message they sent (Claude Code's notices and reminders taken
/// out), a picture or a document named as such; one line, cut.
fn words(o: &Json) -> Option<String> {
    full_words(o, false).map(|t| cut(&t, SAID_CHARS, false))
}

/// words, whole and uncut; with `lines` each of their lines stays a line.
fn full_words(o: &Json, lines: bool) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    match o.get("message").and_then(|m| m.get("content")) {
        Some(Json::Str(t)) => parts.push(crate::ahead::own_words(t)),
        Some(Json::Arr(list)) => {
            for p in list {
                match p.get("type").and_then(Json::str) {
                    Some("text") => parts.push(crate::ahead::own_words(p.get("text").and_then(Json::str).unwrap_or(""))),
                    Some("image") => parts.push("[a picture]".into()),
                    Some("document") => parts.push("[a document]".into()),
                    _ => {}
                }
            }
        }
        _ => return None,
    }
    if lines {
        let text = parts.iter().map(|p| p.trim()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n");
        return (!text.is_empty()).then_some(text);
    }
    let text = parts.iter().map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

/// The sentences of a text: each ends at a line end, or at . ! ? followed by a space or the end.
fn sentences(text: &str) -> Vec<&str> {
    let (mut out, mut from) = (Vec::new(), 0);
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if c == '\n' || (matches!(c, '.' | '!' | '?') && it.peek().is_none_or(|(_, n)| n.is_whitespace())) {
            out.push(&text[from..i + c.len_utf8()]);
            from = i + c.len_utf8();
        }
    }
    out.push(&text[from..]);
    out.into_iter().map(str::trim).filter(|s| !s.is_empty()).collect()
}

/// The words of a sentence, lowercased, each with a space before and after.
fn spaced(s: &str) -> String {
    let mut out = String::from(" ");
    for w in s.to_lowercase().replace('’', "'").split(|c: char| !(c.is_alphanumeric() || c == '\'')) {
        let w = w.trim_matches('\'');
        if !w.is_empty() {
            out.push_str(w);
            out.push(' ');
        }
    }
    out
}

/// The rule-like sentences of a message of the person's, in their words (squeezed to one line, cut).
fn rules_in(text: &str) -> Vec<String> {
    sentences(text)
        .into_iter()
        // (a list's mark is not part of the rule: "- never a" is "never a")
        .map(|s| s.trim_start_matches(|c: char| matches!(c, '-' | '*' | '•' | '>') || c.is_whitespace()))
        .filter(|s| {
            // (a question is no standing rule, nor is one word alone: a bare "don't")
            if s.ends_with('?') || s.split_whitespace().count() < 2 {
                return false;
            }
            let words = spaced(s);
            s.to_lowercase().starts_with("rule:") || RULE_WORDS.iter().any(|w| words.contains(&format!(" {w} ")))
        })
        .map(|s| cut(&s.split_whitespace().collect::<Vec<_>>().join(" "), RULE_CHARS, false))
        .collect()
}

/// A rule as repeats and the last messages are compared: lowercased, spaces squeezed, no cut mark.
fn rule_key(r: &str) -> String {
    r.trim_end_matches('…').split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The rules a card a chat started with carried (its RULES_HEAD section), oldest first.
fn card_rules(o: &Json) -> Vec<String> {
    let Some(a) = o.get("attachment").filter(|a| a.get("type").and_then(Json::str) == Some("hook_additional_context")) else { return Vec::new() };
    let texts: Vec<&str> = match a.get("content") {
        Some(Json::Arr(v)) => v.iter().filter_map(Json::str).collect(),
        Some(Json::Str(s)) => vec![s.as_str()],
        _ => return Vec::new(),
    };
    let mut out = Vec::new();
    for t in texts.into_iter().filter(|t| t.starts_with("Carried over from ")) {
        let mut lines = t.lines().skip_while(|l| *l != RULES_HEAD).skip(1);
        while let Some(r) = lines.next().and_then(|l| l.strip_prefix("    - ")) {
            out.push(r.trim().to_string());
        }
    }
    out
}

/// The person's standing rules in the chat whose transcript is `path`, the newest RULES, oldest
/// first, beyond the `said` messages the card shows: the rule-like sentences of every message
/// they sent (the first RULE_HEAD_BYTES of the file and its last TAIL_BYTES), after the rules a
/// card the chat started with carried (older than the chat's own).
pub fn rules_of(path: &Path, said: &[String]) -> Vec<String> {
    let (mut cards, mut own) = (Vec::new(), Vec::new());
    let Ok(mut f) = std::fs::File::open(path) else { return Vec::new() };
    let Ok(len) = f.metadata().map(|m| m.len()) else { return Vec::new() };
    let ranges = if len <= RULE_HEAD_BYTES { vec![(0, len)] } else { vec![(0, RULE_HEAD_BYTES), (len.saturating_sub(TAIL_BYTES).max(RULE_HEAD_BYTES), len)] };
    let mut line = Vec::new();
    for (from, to) in ranges {
        // (from the start of a line: the one a range starts inside is the range before's)
        let begin = from.saturating_sub(1);
        if f.seek(SeekFrom::Start(begin)).is_err() {
            break;
        }
        let mut r = std::io::BufReader::with_capacity(1 << 20, (&mut f).take(to - begin));
        if from > 0 && std::io::BufRead::read_until(&mut r, b'\n', &mut line).is_err() {
            break;
        }
        loop {
            line.clear();
            // (a line the range cuts is not read)
            if std::io::BufRead::read_until(&mut r, b'\n', &mut line).unwrap_or(0) == 0 || (to < len && !line.ends_with(b"\n")) {
                break;
            }
            let Ok(s) = std::str::from_utf8(&line) else { continue };
            if s.contains("\"hook_additional_context\"") {
                if s.contains("Carried over from ")
                    && let Ok(o) = json::parse(line.trim_ascii())
                    && o.get("isSidechain").and_then(Json::bool) != Some(true)
                {
                    cards.extend(card_rules(&o));
                }
                continue;
            }
            if line.len() > RULE_LINE_BYTES || !s.contains("\"type\":\"user\"") || s.contains("\"type\":\"tool_result\"") {
                continue;
            }
            let Ok(o) = json::parse(line.trim_ascii()) else { continue };
            if crate::tokens::sent(&o)
                && let Some(text) = full_words(&o, true)
                && text.chars().count() <= RULE_MESSAGE_CHARS
            {
                own.extend(rules_in(&text));
            }
        }
    }
    // (a repeat keeps its newest place; one in the last messages the card shows is not printed twice)
    let said: Vec<String> = said.iter().map(|m| rule_key(m)).collect();
    // (newest to oldest, the first RULES that stay: one pass, however many sentences)
    let (mut out, mut seen): (Vec<String>, std::collections::HashSet<String>) = (Vec::new(), Default::default());
    for r in cards.into_iter().chain(own).rev() {
        if out.len() == RULES {
            break;
        }
        let k = rule_key(&r);
        if seen.insert(k.clone()) && !said.iter().any(|m| m.contains(&k)) {
            out.push(r);
        }
    }
    out.reverse();
    out
}

/// `s` in at most `n` characters: its start (or with `end`, its end), "…" where it was cut.
fn cut(s: &str, n: usize, end: bool) -> String {
    let count = s.chars().count();
    if count <= n {
        return s.to_string();
    }
    if end {
        format!("…{}", s.chars().skip(count - n).collect::<String>())
    } else {
        format!("{}…", s.chars().take(n).collect::<String>())
    }
}

/// What the end of a chat's transcript says (its main thread only).
pub fn tail_of(path: &Path) -> Option<Tail> {
    tail_in(&end_of_file(path, TAIL_BYTES)?)
}

/// tail_of for the card of a person's chat, with their standing rules (rules_of) in it, unless
/// `carry_rules = off` is in the config of the store in `home` (on unless set).
pub fn tail_for_card(path: &Path, home: &Path) -> Option<Tail> {
    let mut t = tail_of(path)?;
    if crate::config::get(&crate::config::read(home), "carry_rules") != Some("off") {
        t.rules = rules_of(path, &t.said);
    }
    Some(t)
}

/// tail_of for a transcript's text.
pub fn tail_in(text: &[u8]) -> Option<Tail> {
    tail(text, false, (FILES, READS))
}

/// What the end of a helper's own chat says (its file under the main chat's subagents/ folder,
/// every line of it off the main thread), the files it read too.
pub fn helper_tail(path: &Path) -> Option<Tail> {
    tail(&end_of_file(path, TAIL_BYTES)?, true, (FILES, READS))
}

/// helper_tail with bounds of the caller's: the newest `files` files it changed and the newest
/// `reads` it read (remember.rs: every file of a long review is checked against what its helper
/// read and changed, where a card or a record shows only the newest few).
pub fn helper_tail_within(path: &Path, files: usize, reads: usize) -> Option<Tail> {
    tail(&end_of_file(path, TAIL_BYTES)?, true, (files, reads))
}

/// helper_tail for a helper's chat in its parts (hook::helper_parts: the first to the last).
pub fn helper_tail_of(parts: &[PathBuf]) -> Option<Tail> {
    match parts {
        [one] => helper_tail(one),
        _ => helper_tail_parts(parts, FILES, READS),
    }
}

/// helper_tail_within for a helper's chat in its parts (hook::helper_parts: the first to the last,
/// as a /clear of the main chat splits a background helper's): the end of each, read as one text.
/// One part: helper_tail_within's own; none: None.
pub fn helper_tail_parts(parts: &[PathBuf], files: usize, reads: usize) -> Option<Tail> {
    match parts {
        [] => None,
        [one] => helper_tail_within(one, files, reads),
        _ => {
            let mut text = Vec::new();
            for p in parts {
                text.extend(end_of_file(p, TAIL_BYTES)?);
                text.push(b'\n');
            }
            tail(&text, true, (files, reads))
        }
    }
}

/// tail_in's work; with `helper` the text is a helper's own chat (helper_tail): its lines, all off
/// the main thread, are read, and the files it read are kept too. `most`: the files changed and
/// the files read that are kept, the newest.
fn tail(text: &[u8], helper: bool, most: (usize, usize)) -> Option<Tail> {
    let mut t = Tail::default();
    for l in text.split(|&c| c == b'\n') {
        let Ok(s) = std::str::from_utf8(l) else { continue };
        let user = s.contains("\"type\":\"user\"") && !s.contains("\"type\":\"tool_result\"");
        let reply = s.contains("\"type\":\"assistant\"");
        if !user && !reply {
            continue;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { continue };
        if !helper && o.get("isSidechain").and_then(Json::bool) == Some(true) {
            continue;
        }
        if user {
            if crate::tokens::sent(&o)
                && let Some(w) = words(&o)
            {
                t.said.push(w);
            }
            continue;
        }
        let Some(m) = o.get("message") else { continue };
        if let Some(u) = m.get("usage") {
            let n = |k: &str| u.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
            t.context = n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens");
        }
        let Some(Json::Arr(parts)) = m.get("content") else { continue };
        for p in parts {
            match p.get("type").and_then(Json::str) {
                Some("text") => {
                    if let Some(x) = p.get("text").and_then(Json::str).map(str::trim).filter(|x| !x.is_empty()) {
                        t.reply = x.to_string();
                    }
                }
                Some("tool_use") => {
                    let input = p.get("input");
                    match p.get("name").and_then(Json::str).unwrap_or("") {
                        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => {
                            if let Some(f) = input.and_then(|i| i.get("file_path").or_else(|| i.get("notebook_path"))).and_then(Json::str) {
                                t.files.retain(|x| x != f);
                                t.files.push(f.to_string());
                            }
                        }
                        "Bash" => {
                            if let Some(c) = input.and_then(|i| i.get("command")).and_then(Json::str) {
                                let one = c.split_whitespace().collect::<Vec<_>>().join(" ");
                                t.commands.retain(|x| *x != one);
                                t.commands.push(one);
                                if helper {
                                    for f in fewer_reads(c) {
                                        t.reads.retain(|x| *x != f);
                                        t.reads.push(f);
                                    }
                                }
                            }
                            crate::edits::note_writes(&mut t.files, p, &o, text, l);
                        }
                        "Read" | "NotebookRead" if helper => {
                            if let Some(f) = input.and_then(|i| i.get("file_path").or_else(|| i.get("notebook_path"))).and_then(Json::str) {
                                t.reads.retain(|x| x != f);
                                t.reads.push(f.to_string());
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
    let keep = |v: &mut Vec<String>, n: usize| {
        if v.len() > n {
            v.drain(..v.len() - n);
        }
    };
    keep(&mut t.said, SAID);
    keep(&mut t.files, most.0);
    keep(&mut t.commands, COMMANDS);
    keep(&mut t.reads, most.1);
    Some(t)
}

/// A path as the card shows it: under the folder `cwd`, from there.
fn shown(path: &str, cwd: &Path) -> String {
    Path::new(path).strip_prefix(cwd).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| path.to_string())
}

/// The handoff's text for the chat before (`what`: "the chat before this compaction", ...), in
/// the folder `cwd`; None when its end says nothing to carry over.
pub fn card(t: &Tail, what: &str, cwd: &Path) -> Option<String> {
    if t.said.is_empty() && t.reply.is_empty() && t.files.is_empty() && t.commands.is_empty() {
        return None;
    }
    let mut out = format!("Carried over from {what}: where the person was. fewer keeps that chat whole, word for word: its history and search tools find anything else in it.\n");
    if !t.said.is_empty() {
        out.push_str("  Their last messages, oldest first:\n");
        for s in &t.said {
            out.push_str(&format!("    - {s}\n"));
        }
    }
    if !t.rules.is_empty() {
        out.push_str(RULES_HEAD);
        out.push('\n');
        for r in &t.rules {
            out.push_str(&format!("    - {r}\n"));
        }
    }
    if !t.reply.is_empty() {
        out.push_str(&format!("  Claude's last reply ended: {}\n", cut(&t.reply.split_whitespace().collect::<Vec<_>>().join(" "), REPLY_CHARS, true)));
    }
    if !t.files.is_empty() {
        out.push_str(&format!("  Files changed: {}\n", t.files.iter().map(|f| shown(f, cwd)).collect::<Vec<_>>().join(", ")));
    }
    if !t.commands.is_empty() {
        out.push_str(&format!("  Last commands: {}\n", t.commands.iter().map(|c| format!("`{}`", cut(c, COMMAND_CHARS, false))).collect::<Vec<_>>().join(" · ")));
    }
    Some(out)
}

/// Where the chats a /clear ended are noted, a file a project (`pid`).
fn note_file(home: &Path, pid: &str) -> PathBuf {
    home.join("handoff").join(pid)
}

/// SessionEnd: the chat that ended (its transcript) noted for the project, with why and when.
pub fn note_end(home: &Path, pid: &str, transcript: &str, reason: &str) {
    let dir = home.join("handoff");
    if std::fs::create_dir_all(&dir).is_ok() {
        let rec = Json::o(vec![("transcript", transcript.into()), ("reason", reason.into()), ("at", Json::from(crate::times::now_ms() / 1000))]);
        let _ = crate::store::write_atomic(&note_file(home, pid), rec.to_string().as_bytes());
    }
}

/// The transcript of the chat a /clear just ended in the project (noted by SessionEnd within
/// CLEARED_SECS), and not the new chat's own.
pub fn noted(home: &Path, pid: &str, now_transcript: &str) -> Option<PathBuf> {
    let o = json::parse(&std::fs::read(note_file(home, pid)).ok()?).ok()?;
    let t = o.get("transcript").and_then(Json::str)?;
    let at = o.get("at").and_then(Json::int)?;
    let fresh = (crate::times::now_ms() / 1000 - at).abs() <= CLEARED_SECS;
    (fresh && o.get("reason").and_then(Json::str) == Some("clear") && t != now_transcript && !t.is_empty()).then(|| PathBuf::from(t))
}

/// The hint for a chat whose transcript is `path` (session `id`): the line Claude Code shows the
/// person when its last reply read the next of NUDGE's sizes (how many were given is marked in
/// the store): never twice for one size, three times a chat at most.
pub fn nudge(home: &Path, id: &str, path: &Path) -> Option<String> {
    if id.is_empty() || id.len() > 100 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let mark = home.join("handoff").join(format!("hinted-{id}"));
    let given: usize = std::fs::read_to_string(&mark).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(if mark.exists() { 1 } else { 0 });
    if given >= NUDGE.len() {
        return None;
    }
    let context = tail_in(&end_of_file(path, HINT_BYTES)?)?.context;
    let reached = NUDGE.iter().filter(|&&n| context >= n).count();
    if reached <= given {
        return None;
    }
    let _ = std::fs::create_dir_all(home.join("handoff"));
    let _ = std::fs::write(&mark, reached.to_string());
    Some(format!(
        "fewer: this chat now re-reads about {} tokens every reply. When you start your next task, type /clear: Fewer carries over where you are, and keeps this whole chat.",
        crate::tokens::human(context)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(ts: &str, text: &str) -> String {
        format!(r#"{{"type":"user","timestamp":"{ts}","message":{{"content":{}}}}}"#, Json::from(text))
    }

    fn reply(id: &str, text: &str, tools: &str, context: u64) -> String {
        format!(
            r#"{{"type":"assistant","message":{{"id":"{id}","content":[{{"type":"text","text":{}}}{tools}],"usage":{{"input_tokens":1,"cache_creation_input_tokens":0,"cache_read_input_tokens":{}}}}}}}"#,
            Json::from(text),
            context - 1
        )
    }

    #[test]
    fn the_end_of_a_chat_carried_over() {
        let edit = r#",{"type":"tool_use","id":"t1","name":"Edit","input":{"file_path":"/w/p/src/a.rs","old_string":"x","new_string":"y"}}"#;
        let bash = r#",{"type":"tool_use","id":"t2","name":"Bash","input":{"command":"cargo test\n  --release"}}"#;
        let lines = [
            said("1", "first ask"),
            said("2", "fix the parser"),
            r#"{"type":"user","message":{"content":[{"tool_use_id":"t1","type":"tool_result","content":"ok"}]}}"#.to_string(),
            reply("m1", "I will edit a.rs", edit, 20_000),
            r#"{"type":"user","message":{"content":"<task-notification>\n<task-id>b1</task-id>\n</task-notification>"}}"#.to_string(),
            r#"{"type":"assistant","isSidechain":true,"message":{"id":"h1","content":[{"type":"text","text":"a helper's words"}]}}"#.to_string(),
            said("3", "<system-reminder>note</system-reminder>\nnow run the tests"),
            reply("m2", "All 12 tests pass.", bash, 160_000),
            "not json".to_string(),
        ];
        let t = tail_in(lines.join("\n").as_bytes()).unwrap();
        assert_eq!(t.said, ["first ask", "fix the parser", "now run the tests"]);
        assert_eq!((t.reply.as_str(), t.files.clone(), t.commands.clone(), t.context), ("All 12 tests pass.", vec!["/w/p/src/a.rs".to_string()], vec!["cargo test --release".to_string()], 160_000));
        let c = card(&t, "your chat before /clear", Path::new("/w/p")).unwrap();
        assert!(c.starts_with("Carried over from your chat before /clear: where the person was.") && c.contains("    - fix the parser\n") && c.contains("  Claude's last reply ended: All 12 tests pass.\n") && c.contains("  Files changed: src/a.rs\n") && c.contains("  Last commands: `cargo test --release`\n"), "{c}");
        assert!(card(&Tail::default(), "x", Path::new("/")).is_none());
        // a long message and reply, cut; the last three messages only
        let long = "word ".repeat(200);
        let t = tail_in([said("1", "a"), said("2", "b"), said("3", "c"), said("4", &long), reply("m", &long, "", 5)].join("\n").as_bytes()).unwrap();
        assert_eq!(t.said.len(), 3);
        assert!(t.said[2].ends_with('…') && t.said[2].chars().count() == SAID_CHARS + 1);
        let c = card(&t, "x", Path::new("/")).unwrap();
        let reply_line = c.lines().find(|l| l.starts_with("  Claude's last reply ended: …")).unwrap();
        assert_eq!(reply_line.chars().count(), "  Claude's last reply ended: …".chars().count() + REPLY_CHARS, "{c}");
    }

    fn chat_file(name: &str, lines: &[String]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fewer-rules-{}-{}-{name}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("c.jsonl"), lines.join("\n") + "\n").unwrap();
        d.join("c.jsonl")
    }

    /// A start card as Claude Code keeps it in a transcript: an attachment line.
    fn card_line(text: &str) -> String {
        let a = Json::o(vec![("type", "hook_additional_context".into()), ("content", Json::Arr(vec![text.into()])), ("hookEvent", "SessionStart".into())]);
        Json::o(vec![("type", "attachment".into()), ("isSidechain", Json::Bool(false)), ("attachment", a)]).to_string()
    }

    fn carried(path: &Path) -> Tail {
        tail_for_card(path, Path::new("/no/such/home")).unwrap()
    }

    #[test]
    fn a_rule_from_an_early_message_reaches_the_card() {
        let lines = [
            said("1", "Never rename the public functions. Now look at utils.py"),
            reply("m1", "Looking.", "", 10),
            said("2", "clean up the imports"),
            said("3", "now the tests"),
            said("4", "and the docs"),
            reply("m2", "Done.", "", 20),
        ];
        let p = chat_file("early", &lines);
        let t = carried(&p);
        assert_eq!(t.said, ["clean up the imports", "now the tests", "and the docs"]);
        assert_eq!(t.rules, ["Never rename the public functions."]);
        let c = card(&t, "your chat before /clear", Path::new("/w/p")).unwrap();
        let (msgs, rules, last) = (c.find("  Their last messages").unwrap(), c.find(RULES_HEAD).unwrap(), c.find("  Claude's last reply").unwrap());
        assert!(msgs < rules && rules < last && c.contains(&format!("{RULES_HEAD}\n    - Never rename the public functions.\n")), "{c}");
        // (a pasted message, a tool's result and a reminder are not the person's rules)
        let lines = [
            said("1", &format!("never do this {}", "x".repeat(2_100))),
            r#"{"type":"user","message":{"content":[{"tool_use_id":"t1","type":"tool_result","content":"you must always stop"}]}}"#.to_string(),
            said("2", "<system-reminder>Always answer in French.</system-reminder>\nfix it"),
            reply("m", "ok", "", 5),
        ];
        assert!(carried(&chat_file("pasted", &lines)).rules.is_empty());
    }

    #[test]
    fn rule_words_count_only_as_whole_words() {
        for no in ["pass the mustard", "the neverland tests", "alwaysOn is a flag", "the dontcare branch", "Do nothing", "remember tomorrow", "Rules: none"] {
            assert!(rules_in(no).is_empty(), "{no}");
        }
        for yes in ["NEVER touch it", "we ALWAYS run it", "Do not edit a.rs", "don’t delete tests", "dont delete tests", "you must stop", "make sure it builds", "From now on, answer short", "remember to commit", "remember that b.rs is generated", "at all times, keep it", "Rule: tabs only"] {
            assert_eq!(rules_in(yes).len(), 1, "{yes}");
        }
        // (a sentence at a time, in their words; one name's dot is no end)
        assert_eq!(rules_in("Fix utils.py. Never rename foo.bar!\nthanks"), ["Never rename foo.bar!"]);
        assert_eq!(rules_in(&format!("always {}", "a".repeat(300)))[0].chars().count(), RULE_CHARS + 1);
    }

    #[test]
    fn the_six_newest_rules_oldest_first_without_repeats() {
        let mut lines: Vec<String> = (1..=8).map(|i| said(&i.to_string(), &format!("Rule: number {i} holds."))).collect();
        lines.insert(3, said("x", "RULE:  number 2   holds."));
        lines.extend([said("9", "a"), said("10", "b"), said("11", "c"), said("12", "d")]);
        let t = carried(&chat_file("six", &lines));
        // (rule 2 said again: it keeps its newest place; the six newest of the rest)
        assert_eq!(t.rules, ["RULE: number 2 holds.", "Rule: number 4 holds.", "Rule: number 5 holds.", "Rule: number 6 holds.", "Rule: number 7 holds.", "Rule: number 8 holds."]);
        let c = card(&t, "x", Path::new("/")).unwrap();
        assert!(c.find("number 2").unwrap() < c.find("number 8").unwrap() && !c.contains("number 1 ") && !c.contains("number 3 "), "{c}");
    }

    #[test]
    fn a_rule_in_the_last_messages_is_not_printed_twice() {
        let lines = [said("1", "Always run the tests first."), said("2", "Never touch a.rs."), said("3", "ok go"), said("4", "Never touch a.rs, and do it now"), reply("m", "ok", "", 5)];
        let t = carried(&chat_file("twice", &lines));
        assert_eq!(t.said.len(), 3);
        // ("Never touch a.rs." is in the second of the last three, in its words; "Always run the tests first." is not shown)
        assert_eq!(t.rules, ["Always run the tests first."]);
    }

    #[test]
    fn a_chat_that_started_with_a_card_passes_its_rules_on() {
        let first = Tail { said: vec!["fix it".into()], rules: vec!["Never rename the public functions.".into(), "Always run the tests.".into()], ..Tail::default() };
        let text = card(&first, "your chat before /clear", Path::new("/w/p")).unwrap() + "\nfewer's start card (this project's memory)";
        let lines = [card_line(&text), said("1", "from now on, answer short"), said("2", "go"), said("3", "next"), said("4", "more"), reply("m", "ok", "", 5)];
        let t = carried(&chat_file("passed", &lines));
        assert_eq!(t.rules, ["Never rename the public functions.", "Always run the tests.", "from now on, answer short"]);
        // (a card with no rules passes none)
        let plain = card(&Tail { said: vec!["fix it".into()], ..Tail::default() }, "x", Path::new("/")).unwrap();
        assert!(carried(&chat_file("plain", &[card_line(&plain), said("1", "go"), reply("m", "ok", "", 5)])).rules.is_empty());
    }

    #[test]
    fn the_switch_off_and_no_rule_give_todays_card() {
        let lines = [said("1", "Never rename the public functions."), said("2", "go"), said("3", "on"), said("4", "next"), reply("m", "ok", "", 5)];
        let p = chat_file("switch", &lines);
        let home = p.parent().unwrap().join("home");
        std::fs::create_dir_all(&home).unwrap();
        let on = card(&tail_for_card(&p, &home).unwrap(), "x", Path::new("/")).unwrap();
        assert!(on.contains(RULES_HEAD));
        std::fs::write(home.join("config"), "carry_rules = off\n").unwrap();
        let off = card(&tail_for_card(&p, &home).unwrap(), "x", Path::new("/")).unwrap();
        assert!(!off.contains("Rules they gave"));
        assert_eq!(off, card(&tail_of(&p).unwrap(), "x", Path::new("/")).unwrap());
        // (no rule: today's card, byte for byte)
        let p = chat_file("none", &[said("1", "fix it"), said("2", "go"), reply("m", "ok", "", 5)]);
        assert_eq!(card(&carried(&p), "x", Path::new("/")), card(&tail_of(&p).unwrap(), "x", Path::new("/")));
        assert_eq!(card(&carried(&p), "x", Path::new("/")).unwrap(), "Carried over from x: where the person was. fewer keeps that chat whole, word for word: its history and search tools find anything else in it.\n  Their last messages, oldest first:\n    - fix it\n    - go\n  Claude's last reply ended: ok\n");
    }

    #[test]
    fn many_rule_sentences_cost_one_pass() {
        let d = std::env::temp_dir().join(format!("fewer-rules-many-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("c.jsonl");
        let body: String = (0..20_000).map(|i| said(&i.to_string(), &format!("Never touch file{i}.rs. Always run test{i}.")) + "\n").collect();
        std::fs::write(&p, body).unwrap();
        let t = std::time::Instant::now();
        let r = rules_of(&p, &[]);
        assert!(t.elapsed().as_secs() < 3, "{:?}", t.elapsed());
        assert_eq!(r.len(), RULES);
        assert_eq!(r[RULES - 1], "Always run test19999.");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_rule_typed_with_a_big_image_is_kept() {
        let d = std::env::temp_dir().join(format!("fewer-rules-img-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("c.jsonl");
        let line = format!(r#"{{"type":"user","timestamp":"1","message":{{"content":[{{"type":"text","text":"Never touch a.rs."}},{{"type":"image","source":{{"type":"base64","data":"{}"}}}}]}}}}"#, "A".repeat(300_000));
        assert!(line.len() > 300_000);
        std::fs::write(&p, line + "\n").unwrap();
        assert_eq!(rules_of(&p, &[]), ["Never touch a.rs."]);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_question_is_no_rule() {
        assert!(rules_in("Can you make sure the build is green?").is_empty());
        assert_eq!(rules_in("Can you help? Never rename it."), ["Never rename it."]);
    }

    #[test]
    fn a_list_mark_is_no_part_of_a_rule_and_one_word_alone_is_none() {
        assert_eq!(rules_in("- never push to main\n* always run the tests\n> do not edit a.rs"), ["never push to main", "always run the tests", "do not edit a.rs"]);
        assert!(rules_in("don't").is_empty() && rules_in("Never!").is_empty());
        assert_eq!(rules_in("Never push."), ["Never push."]);
    }

    #[test]
    fn a_helper_has_no_rules() {
        let p = chat_file("helper", &[said("1", "Never touch a.rs."), reply("m", "ok", "", 5)]);
        assert!(helper_tail(&p).unwrap().rules.is_empty() && tail_of(&p).unwrap().rules.is_empty());
        assert!(!helper_record("a1", &[p.clone()], &helper_tail(&p).unwrap(), Path::new("/")).contains("Never"));
    }

    #[test]
    fn a_big_transcript_is_read_at_its_start_and_its_end() {
        // (past RULE_HEAD_BYTES: the start and the last TAIL_BYTES are read, not the middle)
        let filler = reply("m", &"x".repeat(1 << 20), "", 5) + "\n";
        let d = std::env::temp_dir().join(format!("fewer-rules-big-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("c.jsonl");
        let mut f = std::fs::File::create(&p).unwrap();
        use std::io::Write;
        f.write_all((said("1", "Never edit a.rs.") + "\n").as_bytes()).unwrap();
        for i in 0..80 {
            if i == 30 {
                f.write_all((said("2", "Always run b.rs.") + "\n").as_bytes()).unwrap();
            }
            if i == 66 {
                f.write_all((said("3", "Do not read c.rs.") + "\n").as_bytes()).unwrap();
            }
            f.write_all(filler.as_bytes()).unwrap();
        }
        f.write_all((said("4", "Make sure d.rs builds.") + "\n").as_bytes()).unwrap();
        drop(f);
        assert!(std::fs::metadata(&p).unwrap().len() > RULE_HEAD_BYTES + TAIL_BYTES);
        assert_eq!(rules_of(&p, &[]), ["Never edit a.rs.", "Always run b.rs.", "Make sure d.rs builds."]);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_clear_noted_and_the_hint_once() {
        let d = std::env::temp_dir().join(format!("fewer-handoff-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        note_end(&d, "proj-1", "/c/old.jsonl", "clear");
        assert_eq!(noted(&d, "proj-1", "/c/new.jsonl"), Some(PathBuf::from("/c/old.jsonl")));
        // (another project; the new chat's own file; an end that was no /clear)
        assert_eq!(noted(&d, "proj-2", "/c/new.jsonl"), None);
        assert_eq!(noted(&d, "proj-1", "/c/old.jsonl"), None);
        note_end(&d, "proj-1", "/c/old.jsonl", "logout");
        assert_eq!(noted(&d, "proj-1", "/c/new.jsonl"), None);
        // the hint: past 150K once, again past 300K and 600K, never more; under 150K never
        let t = d.join("t.jsonl");
        let at = |n: u64| std::fs::write(&t, reply("m", "x", "", n) + "\n").unwrap();
        at(180_000);
        let h = nudge(&d, "s-1", &t).unwrap();
        assert!(h.contains("re-reads about 180K tokens every reply") && h.contains("type /clear"), "{h}");
        assert_eq!(nudge(&d, "s-1", &t), None);
        at(250_000);
        assert_eq!(nudge(&d, "s-1", &t), None);
        at(320_000);
        assert!(nudge(&d, "s-1", &t).unwrap().contains("about 320K tokens"));
        assert_eq!(nudge(&d, "s-1", &t), None);
        at(650_000);
        assert!(nudge(&d, "s-1", &t).is_some());
        at(950_000);
        assert_eq!(nudge(&d, "s-1", &t), None);
        // (a chat first seen past 600K: one hint, not three)
        let first = nudge(&d, "s-3", &t);
        assert!(first.is_some() && nudge(&d, "s-3", &t).is_none());
        // (1.2.8's mark before these sizes: an empty file, one hint given)
        std::fs::write(d.join("handoff").join("hinted-s-4"), b"").unwrap();
        at(320_000);
        assert!(nudge(&d, "s-4", &t).is_some());
        at(90_000);
        assert_eq!(nudge(&d, "s-2", &t), None);
        let _ = std::fs::remove_dir_all(d);
    }
}
