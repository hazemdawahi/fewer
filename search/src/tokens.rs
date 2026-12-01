//! `fewer tokens [--here] [--split TIME]`: how many tokens Claude Code spent, read from fewer's
//! own saved sessions (`sessions = on`), never from Claude Code's folder; numbers only. Each
//! reply is counted once (by its message id): without fewer or with it, by how its session
//! ran (Mode: Claude Code names the agent a session starts with, and fewer's is fewer's; a
//! session that names none, by when it started, as fewer's periods in the store's config say:
//! `savers.on`, which install sets); or each reply by its own time, before and after a time given
//! with --split (UTC); with neither, all in one column. Per side: sessions, replies
//! (and the share in helpers), tokens (input + cache writes + cache reads) and per reply, output
//! (thinking included), a session's first reply (its fixed start, the median), compactions,
//! workflow runs; the table shows chats, replies, tokens per reply and the first reply.
//! A session's helpers are pieces of it (sessions.rs), told apart by isSidechain. fewer's own runs
//! (helper, workflow, look, web: Claude Code saves no session of them) come from the store's
//! helpers.jsonl, each counted as a helper with the session that started it, on its side at the
//! run's time: its turns as replies, its tokens.
//!
//! Each saved session's counts are kept in the store (tokens-cache.jsonl, 1.2.2), so a session is
//! read again only when its pieces changed: the card no longer reads every saved chat each time
//! (about 30 s on 4,450 pieces, 2026-11-26). --split counts in full, as before.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;

use crate::answer::group;
use crate::config;
use crate::json::{self, Json};
use crate::store::{self, Project, RunRec};

const USAGE: &str = "usage: fewer tokens [--here] [--split YYYY-MM-DD[THH:MM]]";

/// One side of the report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals {
    pub sessions: u64,
    pub replies: u64,
    pub helper_replies: u64,
    pub input: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub output: u64,
    pub helper_tokens: u64,
    /// each session's first reply in its main thread (the start it re-reads every reply)
    pub starts: Vec<u64>,
    pub compactions: u64,
    pub workflows: u64,
    /// main-thread replies by how far into their chat they are (reply n since it started or was
    /// last compacted, at spot floor(4 log2 n): spots a quarter of a doubling wide, AT_SPOTS of
    /// them): (replies, tokens) at each spot.
    /// Every reply re-reads the chat so far, so a long chat's replies cost more with or without
    /// fewer: the card compares replies at the same spot.
    pub at: Vec<(u64, u64)>,
    /// the most tokens per reply of one of these chats' main threads with LONG_CHAT replies or
    /// more (0: none that long)
    pub heaviest: u64,
}

/// How many spots `Totals::at` has (the last holds every reply from about 55,000 on).
const AT_SPOTS: usize = 64;

/// The spot of a chat's reply number `n` (1 on): floor(4 log2 n), as the top bit of n^4 (whole
/// numbers: the same spot on every computer).
fn spot(n: u64) -> usize {
    let n = n.clamp(1, 1 << 16) as u128;
    (127 - (n * n * n * n).leading_zeros() as usize).min(AT_SPOTS - 1)
}

/// The card compares before and after only when each side has this many chats.
const MIN_CHATS: u64 = 10;

/// A spot's replies before fewer count for the card's comparison when there are this many.
const MIN_AT: u64 = 3;

/// A chat this long (main-thread replies on one side) counts for `heaviest`.
const LONG_CHAT: u64 = 100;

/// The card names the heaviest chat with fewer when it re-reads this many tokens a reply or more.
const HEAVY: u64 = 200_000;

/// The benchmark's result (README.md, bench/): the same tasks with and without fewer.
const BENCH_LINE: &str = "same tasks with and without fewer, on clean machines: 86% fewer (github.com/hazemdawahi/fewer#benchmark)";

impl Totals {
    pub fn tokens(&self) -> u64 {
        self.input + self.cache_write + self.cache_read
    }

    fn per_reply(&self, n: f64) -> f64 {
        n / self.replies.max(1) as f64
    }

    /// Another's counts added to these.
    fn add(&mut self, o: &Totals) {
        self.sessions += o.sessions;
        self.replies += o.replies;
        self.helper_replies += o.helper_replies;
        self.input += o.input;
        self.cache_write += o.cache_write;
        self.cache_read += o.cache_read;
        self.output += o.output;
        self.helper_tokens += o.helper_tokens;
        self.starts.extend_from_slice(&o.starts);
        self.compactions += o.compactions;
        self.workflows += o.workflows;
        if self.at.len() < o.at.len() {
            self.at.resize(o.at.len(), (0, 0));
        }
        for (k, &(n, t)) in o.at.iter().enumerate() {
            self.at[k].0 += n;
            self.at[k].1 += t;
        }
        self.heaviest = self.heaviest.max(o.heaviest);
    }

    /// A main-thread reply at reply number `n` of its chat, of `t` tokens.
    fn add_at(&mut self, n: u64, t: u64) {
        let k = spot(n);
        if self.at.len() <= k {
            self.at.resize(k + 1, (0, 0));
        }
        self.at[k].0 += 1;
        self.at[k].1 += t;
    }
}

/// Tokens per reply before and with fewer at the same spots in a chat, and the replies compared:
/// with fewer's replies at each spot where there are MIN_AT before, against before's tokens per
/// reply at that spot. None when those are under half of with fewer's main-thread replies.
fn same_spots(before: &Totals, after: &Totals) -> Option<(f64, f64, u64)> {
    let (mut m, mut a, mut b) = (0u64, 0f64, 0f64);
    for (k, &(na, ta)) in after.at.iter().enumerate() {
        let Some(&(nb, tb)) = before.at.get(k) else { continue };
        if na > 0 && nb >= MIN_AT {
            m += na;
            a += ta as f64;
            b += na as f64 * tb as f64 / nb as f64;
        }
    }
    let all: u64 = after.at.iter().map(|x| x.0).sum();
    (m > 0 && m * 2 >= all).then(|| (b / m as f64, a / m as f64, m))
}

/// fewer's periods: (from, until; None while it is on), as UTC times.
pub type Periods = Vec<(String, Option<String>)>;

/// Whether a UTC time (a transcript's, with its Z, or helpers.jsonl's) falls in one of fewer's
/// periods: from its start until it was turned off again (compared as text).
fn in_periods(t: &str, periods: &[(String, Option<String>)]) -> bool {
    periods.iter().any(|(s, e)| t >= s.as_str() && e.as_deref().is_none_or(|e| t < e))
}

/// fewer's own runs (helpers.jsonl, one line a run) added to `before` or `after`, as helpers'
/// replies (their turns) and tokens, as the Agent tool's helpers count in a session; a workflow
/// run is a workflow run. A run counts together with the session that started it: its `parent` (a
/// run started from a run's session: that run's parent, up to a session), only when that session
/// is among `counted` (the sessions counted already, this project's with --here: runs come and go
/// with their sessions), and on that session's side at the run's time (its Mode). A run Claude
/// Code saved as a session of its own (started outside it) is counted as that session, not again
/// here. A line without a parent (before 2026-11-26, or started outside any session) counts by
/// its own time, with every project, and with --here (`root`) when its folder's git root is the
/// project's root. A line without its input split counts all of it as input. (A workflow run's
/// agents count in its tokens, not in its replies: its result counts its own steps only.)
pub fn add_runs(text: &[u8], periods: &[(String, Option<String>)], root: Option<&std::path::Path>, counted: &HashMap<String, Mode>, before: &mut Totals, after: &mut Totals) {
    let lines: Vec<Json> = text.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty()).filter_map(|l| json::parse(l).ok()).collect();
    let s = |o: &Json, k: &str| o.get(k).and_then(Json::str).unwrap_or("").to_string();
    // (each run's own session, and the session that started it)
    let up: std::collections::HashMap<String, String> = lines.iter().map(|o| (s(o, "session"), s(o, "parent"))).filter(|(own, _)| !own.is_empty()).collect();
    let mut roots: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    for o in &lines {
        let Some(t) = o.get("time").and_then(Json::str) else { continue };
        let own = s(o, "session");
        if !own.is_empty() && counted.contains_key(&own) {
            continue;
        }
        let mut parent = s(o, "parent");
        for _ in 0..16 {
            match up.get(&parent) {
                Some(p) if !p.is_empty() && *p != parent => parent = p.clone(),
                _ => break,
            }
        }
        let late = if !parent.is_empty() {
            match counted.get(&parent) {
                Some(mode) => mode.with_at(t, periods),
                None => continue,
            }
        } else {
            let here = match root {
                None => true,
                Some(root) => {
                    let cwd = s(o, "cwd");
                    *roots.entry(cwd.clone()).or_insert_with(|| !cwd.is_empty() && crate::sessions::git_root(&cwd) == root)
                }
            };
            if !here {
                continue;
            }
            in_periods(t, periods)
        };
        let side = if late { &mut *after } else { &mut *before };
        let n = |k: &str| o.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
        let (tokens, turns) = (n("tokens"), n("turns"));
        let (i, w, r) = (n("input"), n("cache_write"), n("cache_read"));
        if i + w + r == tokens {
            side.input += i;
            side.cache_write += w;
            side.cache_read += r;
        } else {
            side.input += tokens;
        }
        side.output += n("output");
        side.replies += turns;
        side.helper_replies += turns;
        side.helper_tokens += tokens;
        if o.get("kind").and_then(Json::str) == Some("workflow") {
            side.workflows += 1;
        }
    }
}

/// Whether an agent Claude Code names in a session's `agent-setting` line is one of fewer's (its
/// lean agent, or a helper's or workflow agent's): the session runs with fewer on from there.
fn fewers_agent(agent: &str) -> bool {
    agent.starts_with("fewer-")
}

/// How a saved session's replies (and the runs it started) are sided.
#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    /// each by its own time (--split TIME)
    Time,
    /// by how the session ran: from each switch's time on, with fewer or not. Claude Code writes
    /// an `agent-setting` line when a session starts with an agent (2.1.287); a switch's time is
    /// the time of the first line after it.
    Switches(Vec<(String, bool)>),
    /// a session with no `agent-setting` line (none set, or an older Claude Code): all of it on
    /// the side of when it started (fewer applies when a session starts)
    Start(bool),
}

impl Mode {
    /// Whether something of this session at time `t` counts with fewer.
    pub fn with_at(&self, t: &str, periods: &[(String, Option<String>)]) -> bool {
        match self {
            Mode::Time => in_periods(t, periods),
            Mode::Switches(v) => v.iter().rev().find(|(at, _)| at.as_str() <= t).is_some_and(|(_, lean)| *lean),
            Mode::Start(with) => *with,
        }
    }
}

/// Add one saved session (Claude Code's transcript lines, its helpers' pieces included) to
/// `before` (without fewer) or `after` (with it). `by_mode`: by how the session ran (Mode),
/// else each reply by its own time (--split). Its Mode, for the runs it started.
pub fn add_session(text: &[u8], periods: &[(String, Option<String>)], by_mode: bool, before: &mut Totals, after: &mut Totals) -> Mode {
    enum Ev {
        Compaction,
        Workflows(u64),
        Reply { id: String, side: bool, i: u64, w: u64, r: u64, out: u64 },
    }
    // (one pass: the events with their times; the switches and the session's start)
    let mut events: Vec<(String, Ev)> = Vec::new();
    let (mut switches, mut pending, mut start): (Vec<(String, bool)>, Option<bool>, Option<String>) = (Vec::new(), None, None);
    for line in text.split(|&c| c == b'\n') {
        if line.trim_ascii().is_empty() {
            continue;
        }
        let Ok(o) = json::parse(line) else { continue };
        let kind = o.get("type").and_then(Json::str);
        if kind == Some("agent-setting") {
            pending = Some(o.get("agentSetting").and_then(Json::str).is_some_and(fewers_agent));
            continue;
        }
        let ts = o.get("timestamp").and_then(Json::str).unwrap_or("").to_string();
        if !ts.is_empty() {
            if start.as_deref().is_none_or(|s| ts.as_str() < s) {
                start = Some(ts.clone());
            }
            if let Some(lean) = pending.take() {
                switches.push((ts.clone(), lean));
            }
        }
        match kind {
            Some("user") if o.get("isCompactSummary").and_then(Json::bool) == Some(true) => events.push((ts, Ev::Compaction)),
            Some("assistant") => {
                let side = o.get("isSidechain").and_then(Json::bool) == Some(true);
                let Some(m) = o.get("message") else { continue };
                if !side && let Some(Json::Arr(content)) = m.get("content") {
                    let n = content.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use") && p.get("name").and_then(Json::str) == Some("Workflow")).count() as u64;
                    if n > 0 {
                        events.push((ts.clone(), Ev::Workflows(n)));
                    }
                }
                let (Some(id), Some(u)) = (m.get("id").and_then(Json::str), m.get("usage")) else { continue };
                let n = |k: &str| u.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
                events.push((ts, Ev::Reply { id: id.to_string(), side, i: n("input_tokens"), w: n("cache_creation_input_tokens"), r: n("cache_read_input_tokens"), out: n("output_tokens") }));
            }
            _ => {}
        }
    }
    switches.sort();
    let mode = if !by_mode {
        Mode::Time
    } else if !switches.is_empty() {
        Mode::Switches(switches)
    } else {
        Mode::Start(start.as_deref().is_some_and(|t| in_periods(t, periods)))
    };
    let mut seen = HashSet::new();
    let (mut in_before, mut in_after, mut started) = (false, false, false);
    // (the main thread's reply number since the chat started or was last compacted, and its
    // replies and tokens on each side, for `heaviest`)
    let (mut n, mut main) = (0u64, [(0u64, 0u64); 2]);
    for (ts, ev) in events {
        let late = mode.with_at(&ts, periods);
        let t = if late { &mut *after } else { &mut *before };
        match ev {
            Ev::Compaction => {
                t.compactions += 1;
                n = 0;
            }
            Ev::Workflows(n) => t.workflows += n,
            Ev::Reply { id, side, i, w, r, out } => {
                // (each reply once by its message id: one line a content block)
                if !seen.insert(id) {
                    continue;
                }
                t.replies += 1;
                t.input += i;
                t.cache_write += w;
                t.cache_read += r;
                t.output += out;
                if side {
                    t.helper_replies += 1;
                    t.helper_tokens += i + w + r;
                } else {
                    if !started {
                        started = true;
                        t.starts.push(i + w + r);
                    }
                    n += 1;
                    t.add_at(n, i + w + r);
                    main[usize::from(late)].0 += 1;
                    main[usize::from(late)].1 += i + w + r;
                }
                if late {
                    in_after = true;
                } else {
                    in_before = true;
                }
            }
        }
    }
    before.sessions += u64::from(in_before);
    after.sessions += u64::from(in_after);
    for (t, (k, tok)) in [&mut *before, &mut *after].into_iter().zip(main) {
        if k >= LONG_CHAT {
            t.heaviest = t.heaviest.max(tok / k);
        }
    }
    mode
}

/// A time given as YYYY-MM-DD, YYYY-MM-DDTHH:MM or with seconds (a space for the T too), as
/// the text transcripts' UTC times compare with; None when it is not one.
pub fn split_time(s: &str) -> Option<String> {
    let t = s.trim().replacen(' ', "T", 1);
    let b = t.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r.clone()).is_some_and(|x| x.iter().all(u8::is_ascii_digit));
    let date = b.len() >= 10 && digits(0..4) && b[4] == b'-' && digits(5..7) && b[7] == b'-' && digits(8..10);
    let rest_ok = match b.len() {
        10 => true,
        16 => b[10] == b'T' && digits(11..13) && b[13] == b':' && digits(14..16),
        19 => b[10] == b'T' && digits(11..13) && b[13] == b':' && digits(14..16) && b[16] == b':' && digits(17..19),
        _ => false,
    };
    (date && rest_ok).then_some(t)
}

/// The token card: a few lines on top of the table, for people (and for a screenshot): how much
/// smaller a reply is since fewer went on, at the same point in a chat (every reply re-reads the
/// chat so far: a long chat costs more per reply with or without fewer), and about how many
/// tokens that saved (the replies compared, times what each reads less); only when each side has
/// MIN_CHATS chats and those spots hold most replies since. Else why not yet, what is known so
/// far and the benchmark's result. A chat with fewer that re-reads HEAVY tokens a reply is named.
/// `saving`: whether Claude Code's chats are being saved now (when not, the card says so: it
/// does not grow).
pub fn card(scope: &str, periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool) -> String {
    let mut out = format!("fewer: your Claude Code tokens, {scope}\n");
    match periods.first().map(|(s, _)| s.as_str()) {
        Some(when) => {
            let day = day_words(when);
            let fair = if before.sessions >= MIN_CHATS && after.sessions >= MIN_CHATS { same_spots(before, after) } else { None };
            if let Some((b, a, m)) = fair {
                out.push_str(&format!("  {} tokens per reply since {day}, at the same point in a chat: {} now, {} before\n", percent_fewer(b, a), group(a.round() as u64), group(b.round() as u64)));
                let saved = ((b - a).max(0.0) * m as f64).round() as u64;
                out.push_str(&format!("  about {} tokens saved, in {}\n", human(saved), replies_word(m)));
            } else {
                let why = if before.sessions < MIN_CHATS {
                    format!("too few chats before {day} to compare yet ({}; it needs {MIN_CHATS})", group(before.sessions))
                } else if after.sessions < MIN_CHATS {
                    format!("too few chats since {day} to compare yet ({}; it needs {MIN_CHATS})", group(after.sessions))
                } else {
                    format!("too few chats before {day} as long as yours now to compare yet")
                };
                out.push_str(&format!("  {why}\n"));
                if after.replies > 0 {
                    let start = median(&after.starts).map(|s| format!("; a new chat starts at {} tokens", group(s))).unwrap_or_default();
                    out.push_str(&format!("  since {day}: {}, {}{start}\n", chats_word(after.sessions), replies_word(after.replies)));
                }
                out.push_str(&format!("  {BENCH_LINE}\n"));
            }
            if after.heaviest >= HEAVY {
                out.push_str(&format!("  your longest chats re-read about {} tokens every reply: a new chat for each new task saves the most\n", human(after.heaviest)));
            }
        }
        None => {
            out.push_str(&format!("  {}, {} tokens; to compare, turn fewer on: fewer install\n", replies_word(before.replies), human(before.tokens())));
        }
    }
    if let Some((_, Some(off))) = periods.last() {
        out.push_str(&format!("  fewer is off since {}: fewer on turns it on again\n", day_words(off)));
    }
    if !saving {
        out.push_str("  your Claude Code chats are not being saved now (fewer memory sessions on), so this does not grow\n");
    }
    out
}

/// The table under the card: chats, replies, tokens per reply and a chat's first reply, before
/// fewer and with it (`by_fewer`; else before and after the time given), or all of them.
pub fn report(split: Option<&str>, by_fewer: bool, before: &Totals, after: &Totals) -> String {
    let cols: Vec<(&str, &Totals)> = match (split, by_fewer) {
        (Some(_), true) => vec![("before fewer", before), ("with fewer", after)],
        (Some(_), false) => vec![("before", before), ("after", after)],
        (None, _) => vec![("all", before)],
    };
    type Cell<'a> = Box<dyn Fn(&Totals) -> String + 'a>;
    let rows: [(&str, Cell); 4] = [
        ("chats", Box::new(|t: &Totals| group(t.sessions))),
        ("replies", Box::new(|t: &Totals| group(t.replies))),
        ("tokens per reply", Box::new(|t: &Totals| group(t.per_reply(t.tokens() as f64).round() as u64))),
        ("a chat's first reply", Box::new(|t: &Totals| median(&t.starts).map_or_else(|| "-".into(), group))),
    ];
    let w = rows.iter().map(|(n, _)| n.len()).max().unwrap_or(0);
    let mut out = format!("{:w$}", "");
    for (name, _) in &cols {
        out.push_str(&format!("  {name:>14}"));
    }
    out.push('\n');
    for (name, f) in &rows {
        out.push_str(&format!("{name:w$}"));
        for (_, t) in &cols {
            out.push_str(&format!("  {:>14}", f(t)));
        }
        out.push('\n');
    }
    out.push_str("\nCounted on this computer, from your own Claude Code chats.\n");
    out
}

/// A UTC time as the store's config writes it, as a local day people read: "Nov 26", with its
/// year when it is not this year's ("Dec 30, 2025").
pub fn day_words(utc: &str) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let local = crate::times::local_of_utc(utc);
    let (y, mo, d, h, mi, sec) = crate::times::civil(crate::times::now_ms().div_euclid(1000));
    let this_year = crate::times::local_of_utc(&format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}")).get(..4).unwrap_or("").to_string();
    let p: Vec<u32> = local.get(..10).unwrap_or("").split('-').filter_map(|x| x.parse().ok()).collect();
    match p.as_slice() {
        [y, m @ 1..=12, d] if y.to_string() == this_year => format!("{} {d}", MONTHS[*m as usize - 1]),
        [y, m @ 1..=12, d] => format!("{} {d}, {y}", MONTHS[*m as usize - 1]),
        _ => local,
    }
}

/// A count of tokens in short: 9,870, 870K, 3.1M, 1.2B.
pub fn human(n: u64) -> String {
    let one = |v: f64, unit: &str| {
        let s = format!("{v:.1}");
        format!("{}{unit}", s.strip_suffix(".0").unwrap_or(&s))
    };
    match n {
        0..=9_999 => group(n),
        10_000..=999_499 => format!("{}K", (n as f64 / 1e3).round() as u64),
        999_500..=999_949_999 => one(n as f64 / 1e6, "M"),
        _ => one(n as f64 / 1e9, "B"),
    }
}

fn replies_word(n: u64) -> String {
    if n == 1 { "1 reply".into() } else { format!("{} replies", group(n)) }
}

fn chats_word(n: u64) -> String {
    if n == 1 { "1 chat".into() } else { format!("{} chats", group(n)) }
}

/// The middle one of some counts (the upper of the two middle ones), None when there are none.
fn median(v: &[u64]) -> Option<u64> {
    let mut v = v.to_vec();
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

/// The kept counts' file in the store, and its version (a file of another version is not read:
/// all is counted again).
pub const CACHE: &str = "tokens-cache.jsonl";
/// (2: with each side's replies by spot and its heaviest chat, 1.2.5)
const CACHE_V: i64 = 2;

/// One saved session's counts as kept: its pieces then (`sig`), its counts on each side, its Mode.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    sig: String,
    before: Totals,
    after: Totals,
    mode: Mode,
}

/// fewer's periods as one line: the kept counts hold only for the same periods.
fn periods_sig(periods: &[(String, Option<String>)]) -> String {
    periods.iter().map(|(s, e)| format!("{s}..{}", e.as_deref().unwrap_or(""))).collect::<Vec<_>>().join(",")
}

fn totals_json(t: &Totals) -> Json {
    let n = [t.sessions, t.replies, t.helper_replies, t.input, t.cache_write, t.cache_read, t.output, t.helper_tokens, t.compactions, t.workflows];
    let mut v: Vec<Json> = n.iter().map(|&x| Json::from(x)).collect();
    v.push(Json::Arr(t.starts.iter().map(|&x| Json::from(x)).collect()));
    v.push(Json::Arr(t.at.iter().map(|&(n, k)| Json::Arr(vec![Json::from(n), Json::from(k)])).collect()));
    v.push(Json::from(t.heaviest));
    Json::Arr(v)
}

fn totals_of(j: &Json) -> Option<Totals> {
    let [sessions, replies, helper_replies, input, cache_write, cache_read, output, helper_tokens, compactions, workflows, starts, at, heaviest] = j.arr()? else { return None };
    let n = |x: &Json| x.int().filter(|&i| i >= 0).map(|i| i as u64);
    Some(Totals {
        sessions: n(sessions)?,
        replies: n(replies)?,
        helper_replies: n(helper_replies)?,
        input: n(input)?,
        cache_write: n(cache_write)?,
        cache_read: n(cache_read)?,
        output: n(output)?,
        helper_tokens: n(helper_tokens)?,
        starts: starts.arr()?.iter().map(n).collect::<Option<Vec<u64>>>()?,
        compactions: n(compactions)?,
        workflows: n(workflows)?,
        at: at
            .arr()?
            .iter()
            .map(|p| match p.arr()? {
                [k, t] => Some((n(k)?, n(t)?)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?,
        heaviest: n(heaviest)?,
    })
}

fn mode_json(m: &Mode) -> Option<Json> {
    match m {
        Mode::Start(with) => Some(Json::from(*with)),
        Mode::Switches(v) => Some(Json::Arr(v.iter().map(|(t, lean)| Json::Arr(vec![t.as_str().into(), Json::from(*lean)])).collect())),
        Mode::Time => None,
    }
}

fn mode_of(j: &Json) -> Option<Mode> {
    if let Some(with) = j.bool() {
        return Some(Mode::Start(with));
    }
    let switches = j
        .arr()?
        .iter()
        .map(|s| match s.arr()? {
            [t, lean] => Some((t.str()?.to_string(), lean.bool()?)),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    // (add_session gives no empty list)
    (!switches.is_empty()).then_some(Mode::Switches(switches))
}

/// The kept counts by "pid/session", when the file is of this version and for these periods;
/// else none (all is counted again).
fn read_kept(home: &std::path::Path, periods: &[(String, Option<String>)]) -> HashMap<String, Kept> {
    let mut out = HashMap::new();
    let Ok(b) = std::fs::read(home.join(CACHE)) else { return out };
    let mut lines = b.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty());
    let Some(Ok(head)) = lines.next().map(json::parse) else { return out };
    if head.get("v").and_then(Json::int) != Some(CACHE_V) || head.get("periods").and_then(Json::str) != Some(periods_sig(periods).as_str()) {
        return out;
    }
    for l in lines {
        let Ok(o) = json::parse(l) else { continue };
        let (Some(k), Some(sig)) = (o.get("k").and_then(Json::str), o.get("sig").and_then(Json::str)) else { continue };
        let (Some(before), Some(after), Some(mode)) = (o.get("b").and_then(totals_of), o.get("a").and_then(totals_of), o.get("m").and_then(mode_of)) else { continue };
        out.insert(k.to_string(), Kept { sig: sig.to_string(), before, after, mode });
    }
    out
}

/// The kept counts written whole, then put in place (on any trouble, nothing kept: the next card
/// counts again).
fn write_kept(home: &std::path::Path, periods: &[(String, Option<String>)], kept: &HashMap<String, Kept>) {
    let mut text = Json::o(vec![("v", Json::from(CACHE_V)), ("periods", periods_sig(periods).into())]).to_string();
    text.push('\n');
    let mut keys: Vec<&String> = kept.keys().collect();
    keys.sort();
    for k in keys {
        let e = &kept[k];
        let Some(m) = mode_json(&e.mode) else { continue };
        text.push_str(&Json::o(vec![("k", k.as_str().into()), ("sig", e.sig.as_str().into()), ("b", totals_json(&e.before)), ("a", totals_json(&e.after)), ("m", m)]).to_string());
        text.push('\n');
    }
    let _ = store::write_atomic(&home.join(CACHE), text.as_bytes());
}

/// The chats from before fewer (1.2.6), counted once from Claude Code's own chat files (token
/// counts only, never their text) and kept in the store: fewer's saved copies can be forgotten
/// (`memory forget`, an uninstall that deletes what fewer saved) and the store made again, so the
/// card's "before" does not rest on them. Each chat that began before `until` (fewer's first
/// period's start), not with fewer's agent: its counts before fewer and the folder it began in
/// (for --here). The card adds those its store does not hold.
pub const BEFORE: &str = "tokens-before.jsonl";
const BEFORE_V: i64 = 1;

/// One chat from before fewer: its session id, the folder it began in, its counts before fewer.
#[derive(Clone, Debug, PartialEq)]
struct Old {
    session: String,
    cwd: String,
    before: Totals,
}

/// The chats from before `until` as kept; None when none are kept for that time (none yet,
/// another version, another `until`, or a broken file: they are counted again).
fn read_before(home: &std::path::Path, until: &str) -> Option<Vec<Old>> {
    let b = std::fs::read(home.join(BEFORE)).ok()?;
    let mut lines = b.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty());
    let head = json::parse(lines.next()?).ok()?;
    if head.get("v").and_then(Json::int) != Some(BEFORE_V) || head.get("until").and_then(Json::str) != Some(until) {
        return None;
    }
    lines
        .map(|l| {
            let o = json::parse(l).ok()?;
            Some(Old { session: o.get("s")?.str()?.to_string(), cwd: o.get("cwd")?.str()?.to_string(), before: totals_of(o.get("b")?)? })
        })
        .collect()
}

/// The chats from before `until` written whole, then put in place.
fn write_before(home: &std::path::Path, until: &str, olds: &[Old]) {
    let mut text = Json::o(vec![("v", Json::from(BEFORE_V)), ("until", until.into())]).to_string();
    text.push('\n');
    for o in olds {
        text.push_str(&Json::o(vec![("s", o.session.as_str().into()), ("cwd", o.cwd.as_str().into()), ("b", totals_json(&o.before))]).to_string());
        text.push('\n');
    }
    let _ = store::write_atomic(&home.join(BEFORE), text.as_bytes());
}

/// The chats in Claude Code's folder that began before `until`, not with fewer's agent, each
/// read from its own files (its transcript, then its helpers') and counted as add_session counts
/// a saved one, by how it ran; one with no reply before fewer is left out. Of each line only what
/// add_session reads is kept (an assistant reply's time, side, id, usage and Workflow calls;
/// agent and compaction lines; the chat's first time), so a long chat is read in one pass
/// without holding it.
fn count_before(places: &crate::sessions::Places, until: &str) -> Vec<Old> {
    let periods = vec![(until.to_string(), None)];
    let mut out = Vec::new();
    for (session, files) in crate::sessions::claude_chats(places) {
        let (mut text, mut cwd, mut start): (Vec<u8>, String, Option<String>) = (Vec::new(), String::new(), None);
        let mut skip = false;
        for (k, path) in files.iter().enumerate() {
            let Ok(mut f) = std::fs::File::open(path) else {
                skip |= k == 0;
                continue;
            };
            let len = f.metadata().map(|m| m.len()).unwrap_or(0);
            let mut line = |l: &[u8]| -> std::io::Result<()> {
                let Ok(s) = std::str::from_utf8(l) else { return Ok(()) };
                let mut push = |b: &[u8]| {
                    text.extend_from_slice(b.trim_ascii_end());
                    text.push(b'\n');
                };
                if k == 0 && start.is_none() {
                    // (how the chat began: at or after `until`, or with fewer's agent, it is no
                    // chat from before fewer)
                    if s.contains("agent-setting")
                        && let Ok(o) = json::parse(l)
                        && o.get("type").and_then(Json::str) == Some("agent-setting")
                    {
                        if o.get("agentSetting").and_then(Json::str).is_some_and(fewers_agent) {
                            return Err(std::io::Error::other("began with fewer"));
                        }
                        push(l);
                        return Ok(());
                    }
                    if (s.contains("\"timestamp\"") || s.contains("\"cwd\""))
                        && let Ok(o) = json::parse(l)
                    {
                        if cwd.is_empty()
                            && let Some(c) = o.get("cwd").and_then(Json::str)
                        {
                            cwd = c.to_string();
                        }
                        if let Some(t) = o.get("timestamp").and_then(Json::str) {
                            if t >= until {
                                return Err(std::io::Error::other("began after"));
                            }
                            start = Some(t.to_string());
                            push(Json::o(vec![("type", "start".into()), ("timestamp", t.into())]).to_string().as_bytes());
                        }
                    }
                }
                if s.contains("\"usage\"") {
                    let Ok(o) = json::parse(l) else { return Ok(()) };
                    let Some(m) = o.get("message") else { return Ok(()) };
                    let (Some(id), Some(u)) = (m.get("id").and_then(Json::str), m.get("usage")) else { return Ok(()) };
                    if o.get("type").and_then(Json::str) != Some("assistant") {
                        return Ok(());
                    }
                    let flows: Vec<Json> = match m.get("content") {
                        Some(Json::Arr(c)) => c
                            .iter()
                            .filter(|p| p.get("type").and_then(Json::str) == Some("tool_use") && p.get("name").and_then(Json::str) == Some("Workflow"))
                            .map(|_| Json::o(vec![("type", "tool_use".into()), ("name", "Workflow".into())]))
                            .collect(),
                        _ => Vec::new(),
                    };
                    let ts = o.get("timestamp").and_then(Json::str).unwrap_or("");
                    let side = o.get("isSidechain").and_then(Json::bool) == Some(true);
                    let msg = Json::o(vec![("id", id.into()), ("content", Json::Arr(flows)), ("usage", u.clone())]);
                    push(Json::o(vec![("type", "assistant".into()), ("timestamp", ts.into()), ("isSidechain", Json::from(side)), ("message", msg)]).to_string().as_bytes());
                } else if s.contains("isCompactSummary") || s.contains("agent-setting") {
                    push(l);
                }
                Ok(())
            };
            match crate::sessions::each_line(&mut f, len, &mut line) {
                // (a last line without its '\n' yet)
                Ok(rest) => {
                    if !rest.is_empty() && line(&rest).is_err() && k == 0 {
                        skip = true;
                    }
                }
                Err(_) if k == 0 => skip = true,
                Err(_) => {}
            }
            if skip {
                break;
            }
        }
        if skip || start.is_none() {
            continue;
        }
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(&text, &periods, true, &mut b, &mut a);
        if b.replies > 0 {
            out.push(Old { session, cwd, before: b });
        }
    }
    out
}

/// The saved Claude Code sessions of these projects, added up (`by_mode`: as add_session); each
/// session's Mode by its id; and how many sessions were read. With `kept` (each session's counts
/// as kept): a session whose pieces are as they were then is not read again, and one read whole
/// is kept anew. `seen` gets each session's "pid/session".
fn gather(projects: &[Project], periods: &[(String, Option<String>)], by_mode: bool, mut kept: Option<&mut HashMap<String, Kept>>, seen: &mut HashSet<String>) -> (Totals, Totals, HashMap<String, Mode>, usize) {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let (mut before, mut after, mut modes, mut read) = (Totals::default(), Totals::default(), HashMap::new(), 0);
    for p in projects {
        let runs = store::read_runs(&p.dir);
        let mut sessions: BTreeMap<&str, Vec<&RunRec>> = BTreeMap::new();
        for r in runs.iter().filter(|r| r.kind() == "session" && r.s("agent") == Some("claude") && r.state() == "ready") {
            sessions.entry(r.s("session").unwrap_or("?")).or_default().push(r);
        }
        for (name, pieces) in sessions.iter_mut() {
            pieces.sort_by_key(|r| r.id());
            let id = pieces.first().and_then(|r| r.s("session"));
            // (its pieces as they are: each one's id, lines, bytes and when it was saved)
            let sig = pieces.iter().map(|r| format!("{}:{}:{}:{}", r.id(), r.i("lines").unwrap_or(0), r.i("bytes").unwrap_or(0), r.i("end").unwrap_or(0))).collect::<Vec<_>>().join(",");
            let key = format!("{}/{name}", p.pid);
            seen.insert(key.clone());
            if let Some(k) = kept.as_deref().and_then(|k| k.get(&key)).filter(|k| k.sig == sig) {
                before.add(&k.before);
                after.add(&k.after);
                if let Some(id) = id {
                    modes.insert(id.to_string(), k.mode.clone());
                }
                continue;
            }
            read += 1;
            let mut text = Vec::new();
            let mut whole = true;
            for r in pieces.iter() {
                let n = r.i("lines").unwrap_or(0).max(0) as u64;
                if n == 0 {
                    continue;
                }
                match crate::fetch::fetch(&p.dir.join(store::run_file(r.id())), &[(1, n)], threads) {
                    Ok(got) => {
                        for (_, l) in got {
                            text.extend_from_slice(&l);
                            if !l.ends_with(b"\n") {
                                text.push(b'\n');
                            }
                        }
                    }
                    Err(_) => whole = false,
                }
            }
            let (mut b, mut a) = (Totals::default(), Totals::default());
            let mode = add_session(&text, periods, by_mode, &mut b, &mut a);
            before.add(&b);
            after.add(&a);
            if let Some(id) = id {
                modes.insert(id.to_string(), mode.clone());
            }
            // (a piece that could not be read: counted without it, as before, and not kept)
            if let Some(k) = kept.as_deref_mut() {
                if whole {
                    k.insert(key, Kept { sig, before: b, after: a, mode });
                } else {
                    k.remove(&key);
                }
            }
        }
    }
    (before, after, modes, read)
}

/// fewer's periods from the store's config: each one it was turned off after
/// (`savers.periods`: FROM..UNTIL,...), and the last one (`savers.on`, until `savers.off` when it
/// is off: from a version that kept no periods), in time order.
pub fn periods_of(cfg: &[(String, String)]) -> Periods {
    let mut out: Periods = config::get(cfg, "savers.periods")
        .unwrap_or("")
        .split(',')
        .filter_map(|p| {
            let (a, b) = p.split_once("..")?;
            Some((split_time(a)?, Some(split_time(b)?)))
        })
        .collect();
    if let Some(on) = config::get(cfg, "savers.on").and_then(split_time) {
        let off = config::get(cfg, "savers.off").filter(|v| !v.is_empty()).and_then(split_time).filter(|e| e.as_str() > on.as_str());
        // (off now: that period is among the recorded ones already, unless an earlier version
        // turned it off)
        if off.is_none() || !out.iter().any(|(s, _)| *s == on) {
            out.push((on, off));
        }
    }
    out.sort();
    out
}

pub fn cmd_tokens(args: Vec<OsString>) -> i32 {
    let (mut here, mut split) = (false, None);
    let mut it = args.iter().map(|a| a.to_str());
    while let Some(a) = it.next() {
        match a {
            Some("--here") => here = true,
            // (the earlier spelling: everything is the default now)
            Some("--all") => here = false,
            Some("--split") => match it.next().flatten().and_then(split_time) {
                Some(t) => split = Some(t),
                None => {
                    eprintln!("fewer tokens: --split takes a UTC time: YYYY-MM-DD or YYYY-MM-DDTHH:MM\n{USAGE}");
                    return 2;
                }
            },
            Some("-h" | "--help") => {
                println!("{USAGE}\n\nHow many tokens Claude Code used per reply before fewer and with it, and about how\nmany fewer saved: counted on this computer from your saved Claude Code chats (and fewer's\nown helper and web runs; only their token counts are read). All your projects, or this one with --here; --split\nTIME compares before and after a time of your own (UTC, YYYY-MM-DD or YYYY-MM-DDTHH:MM).");
                return 0;
            }
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        }
    }
    let home = match store::home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("fewer tokens: {e}");
            return 2;
        }
    };
    // (fewer's periods: from the store's config, or one from --split on)
    let cfg = config::read(&home);
    // (by how each session ran, unless a time to split at is given)
    let by_mode = split.is_none();
    let periods: Periods = match &split {
        Some(s) => vec![(s.clone(), None)],
        None => periods_of(&cfg),
    };
    let split = periods.first().map(|(s, _)| s.clone());
    // (Claude Code's newest chats saved first, when they are saved: the card counts them too)
    let saving = crate::sessions::agents_on(&cfg, &mut Vec::new()).contains(&"claude");
    if saving {
        crate::sessions::sweep(&home, &crate::sessions::Places::from_env(), true, &std::sync::atomic::AtomicBool::new(false));
    }
    let (projects, scope, root) = if !here {
        (store::list_projects(&home), "all projects".to_string(), None)
    } else {
        let ctx = crate::tools::Ctx::new();
        let pid = store::pid_for(&home, &ctx.root).0;
        let p = store::read_project(&home.join("projects").join(&pid));
        (p.into_iter().collect(), format!("this project ({pid})"), Some(ctx.root))
    };
    // (each session's counts as kept, for the card by how each session ran; --split counts in full)
    let mut kept = if by_mode { read_kept(&home, &periods) } else { HashMap::new() };
    let mut seen = HashSet::new();
    let (mut before, mut after, modes, read) = gather(&projects, &periods, by_mode, by_mode.then_some(&mut kept), &mut seen);
    if by_mode {
        // (a session no longer saved, of a project counted now, is not kept)
        let counted: HashSet<&str> = projects.iter().map(|p| p.pid.as_str()).collect();
        let had = kept.len();
        kept.retain(|k, _| seen.contains(k) || !k.split_once('/').is_some_and(|(pid, _)| counted.contains(pid)));
        if read > 0 || kept.len() != had {
            write_kept(&home, &periods, &kept);
        }
    }
    // (the chats from before fewer that its store does not hold, forgotten ones too: counted once
    // from Claude Code's own files and kept; only while Claude Code's chats are being saved)
    if by_mode
        && saving
        && let Some((until, _)) = periods.first()
    {
        let olds = match read_before(&home, until) {
            Some(o) => o,
            None => {
                eprintln!("fewer tokens: counting your chats from before fewer, once (it can take a minute)");
                let o = count_before(&crate::sessions::Places::from_env(), until);
                write_before(&home, until, &o);
                o
            }
        };
        let mut roots: HashMap<String, bool> = HashMap::new();
        for o in olds.iter().filter(|o| !modes.contains_key(&o.session)) {
            if let Some(root) = &root
                && !*roots.entry(o.cwd.clone()).or_insert_with(|| !o.cwd.is_empty() && crate::sessions::git_root(&o.cwd) == *root)
            {
                continue;
            }
            before.add(&o.before);
        }
    }
    // (fewer's own runs: helpers, workflows, look and web, whose sessions Claude Code does not save)
    if let Ok(text) = std::fs::read(home.join("helpers.jsonl")) {
        add_runs(&text, &periods, root.as_deref(), &modes, &mut before, &mut after);
    }
    if before.sessions + after.sessions == 0 {
        // (no saved session: a short note, not a table of zeros (fewer's own runs count only with
        // their sessions); sessions on already: none saved yet, say that)
        let on = saving;
        let how = if on {
            "use Claude Code as usual, then look again\n  (`fewer sessions sync` saves its newest chats now)"
        } else {
            "`fewer install` saves Claude Code's chats\n  (or `fewer memory sessions on`), and this card counts them"
        };
        println!("fewer: your Claude Code tokens, {scope}\n  no saved Claude Code chat{}: {how}", if on { " yet" } else { "" });
        return 0;
    }
    print!("{}\n{}", card(&scope, &periods, &before, &after, saving), report(split.as_deref(), by_mode, &before, &after));
    0
}

/// How much smaller `now` is than `before`, as people read it (the card, the post): "97% fewer"
/// in whole percent, one decimal near 100 (never "100%" while something is left), "12% more"
/// when it grew.
pub fn percent_fewer(before: f64, now: f64) -> String {
    format!("{}%{}", percent_number(before, now), if now > before && before > 0.0 { " more" } else { " fewer" })
}

/// The number alone of `percent_fewer` (the card's big number): "97", "99.6", "12" (for 12% more).
pub fn percent_number(before: f64, now: f64) -> String {
    if before <= 0.0 {
        return "0".to_string();
    }
    let p = 100.0 * (1.0 - now / before);
    if p < 0.0 {
        return format!("{:.0}", -p);
    }
    if p.round() >= 100.0 && now > 0.0 { format!("{:.1}", p.min(99.9)) } else { format!("{:.0}", p.round()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn reply(id: &str, ts: &str, side: bool, i: u64, w: u64, r: u64, out: u64, workflow: bool) -> String {
        let tool = if workflow { r#",{"type":"tool_use","id":"t","name":"Workflow","input":{}}"# } else { "" };
        format!(
            r#"{{"type":"assistant","timestamp":"{ts}","isSidechain":{side},"message":{{"id":"{id}","content":[{{"type":"text","text":"x"}}{tool}],"usage":{{"input_tokens":{i},"cache_creation_input_tokens":{w},"cache_read_input_tokens":{r},"output_tokens":{out}}}}}}}"#
        )
    }

    #[test]
    fn replies_counted_once_at_their_own_time() {
        let lines = [
            r#"{"type":"user","timestamp":"2026-11-20T10:00:00Z","message":{"content":"go"}}"#.to_string(),
            reply("m1", "2026-11-20T10:00:01.5Z", false, 10, 40_000, 0, 300, false),
            // the same message again (one line per content block): counted once
            reply("m1", "2026-11-20T10:00:01.5Z", false, 10, 40_000, 0, 300, true),
            reply("h1", "2026-11-20T10:00:02Z", true, 5, 30_000, 0, 100, false),
            reply("m2", "2026-11-20T10:00:03Z", false, 1, 500, 40_010, 200, false),
            r#"{"type":"user","timestamp":"2026-11-24T09:00:00Z","isCompactSummary":true,"message":{"content":"summary"}}"#.to_string(),
            reply("m3", "2026-11-24T09:00:01Z", false, 2, 1_000, 30_000, 50, false),
            "not json".to_string(),
            String::new(),
        ];
        let text = lines.join("\n");
        let (mut b, mut a) = (Totals::default(), Totals::default());
        let from = |s: &str, e: Option<&str>| vec![(s.to_string(), e.map(str::to_string))];
        assert_eq!(add_session(text.as_bytes(), &from("2026-11-23", None), false, &mut b, &mut a), Mode::Time);
        assert_eq!(b, Totals { sessions: 1, replies: 3, helper_replies: 1, input: 16, cache_write: 70_500, cache_read: 40_010, output: 600, helper_tokens: 30_005, starts: vec![40_010], compactions: 0, workflows: 1, at: vec![(1, 40_010), (0, 0), (0, 0), (0, 0), (1, 40_511)], heaviest: 0 });
        // (the compaction starts the count again: m3 is reply 1 again)
        assert_eq!(a, Totals { sessions: 1, replies: 1, input: 2, cache_write: 1_000, cache_read: 30_000, output: 50, compactions: 1, at: vec![(1, 31_002)], ..Totals::default() });
        // no split: one column
        let (mut all, mut none) = (Totals::default(), Totals::default());
        add_session(text.as_bytes(), &[], false, &mut all, &mut none);
        // fewer turned off again: the replies after it count as before
        let (mut b2, mut a2) = (Totals::default(), Totals::default());
        add_session(text.as_bytes(), &from("2026-11-23", Some("2026-11-23T00:00:01")), false, &mut b2, &mut a2);
        assert_eq!(a2.replies, 0, "{a2:?}");
        let off = card("all projects", &from("2026-11-23", Some("2026-11-24")), &b2, &a2, true);
        assert!(off.contains(&format!("  fewer is off since {}: fewer on turns it on again\n", day_words("2026-11-24"))) && off.contains(&format!("  too few chats before {}: ", day_words("2026-11-23")).replace(": ", " to compare yet (1; it needs 10)\n")) && !off.contains("\n  since ") && off.contains(BENCH_LINE), "{off}");
        // on, off, on again: each period's replies are fewer's
        let (mut b3, mut a3) = (Totals::default(), Totals::default());
        let two = vec![("2026-11-20T10:00:01".to_string(), Some("2026-11-20T10:00:02.5".to_string())), ("2026-11-24".to_string(), None)];
        add_session(text.as_bytes(), &two, false, &mut b3, &mut a3);
        assert_eq!((b3.replies, a3.replies), (2, 2), "{b3:?} {a3:?}");
        // (one chat a side: too few to compare, so no percent)
        let c3 = card("all projects", &two, &b3, &a3, true);
        assert!(!c3.contains(" tokens per reply since ") && c3.contains(&format!("  since {}: 1 chat, 2 replies; a new chat starts at 40,010 tokens\n", day_words("2026-11-20T10:00:01"))), "{c3}");
        let cfg = vec![("savers.periods".to_string(), "2026-11-20T10:00:01..2026-11-21T00:00:00".to_string()), ("savers.on".to_string(), "2026-11-22T00:00:00".to_string()), ("savers.off".to_string(), String::new())];
        assert_eq!(periods_of(&cfg), vec![("2026-11-20T10:00:01".to_string(), Some("2026-11-21T00:00:00".to_string())), ("2026-11-22T00:00:00".to_string(), None)]);
        // (an install from before the periods: on and off alone)
        let old = vec![("savers.on".to_string(), "2026-11-20T10:00:01".to_string()), ("savers.off".to_string(), "2026-11-21T00:00:00".to_string())];
        assert_eq!(periods_of(&old), vec![("2026-11-20T10:00:01".to_string(), Some("2026-11-21T00:00:00".to_string()))]);
        assert_eq!((all.replies, all.compactions, none.replies), (4, 1, 0));
        let c = card("all projects", &from("2026-11-23", None), &b, &a, true);
        assert!(!c.contains("not being saved") && card("all projects", &from("2026-11-23", None), &b, &a, false).ends_with("  your Claude Code chats are not being saved now (fewer memory sessions on), so this does not grow\n"));
        let day = day_words("2026-11-23");
        assert_eq!(c, format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (1; it needs 10)\n  since {day}: 1 chat, 1 reply\n  {BENCH_LINE}\n"));
        assert!(card("all projects", &[], &b, &Totals::default(), true).contains("3 replies, 111K tokens; to compare, turn fewer on"));
        let r = report(Some("2026-11-23"), true, &b, &a);
        assert!(r.lines().next().is_some_and(|l| l.trim().starts_with("before fewer") && l.trim().ends_with("with fewer")) && !r.contains("UTC") && !r.contains("API"), "{r}");
        assert!(r.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["replies", "3", "1"]), "{r}");
        assert!(r.ends_with("\nCounted on this computer, from your own Claude Code chats.\n"), "{r}");
        assert!(report(Some("2026-11-23"), false, &b, &a).lines().next().is_some_and(|l| l.split_whitespace().collect::<Vec<_>>() == ["before", "after"]));
    }

    /// A side of `chats` chats, each `len` main-thread replies long, reply k (1 on) re-reading
    /// `base + k * grow` tokens, counted as add_session counts them.
    fn chats(chats: u64, len: u64, base: u64, grow: u64) -> Totals {
        let mut t = Totals::default();
        for _ in 0..chats {
            let mut one = Totals { sessions: 1, ..Totals::default() };
            let mut tok = 0;
            for k in 1..=len {
                one.add_at(k, base + k * grow);
                one.replies += 1;
                one.cache_read += base + k * grow;
                tok += base + k * grow;
            }
            one.starts.push(base + grow);
            if len >= LONG_CHAT {
                one.heaviest = tok / len;
            }
            t.add(&one);
        }
        t
    }

    #[test]
    fn card_compares_the_same_point_in_a_chat() {
        let day = day_words("2026-11-23");
        let on = vec![("2026-11-23".to_string(), None)];
        // before: 12 short chats and one of 300 replies; with fewer: 10 short ones and a marathon
        // of 600, each reply 80% of before's at the same point. Per reply in all, the marathon
        // makes fewer look worse (67% more); at the same point in a chat, it is 20% fewer
        let mut before = chats(12, 20, 40_000, 1_000);
        before.add(&chats(1, 300, 40_000, 1_000));
        let mut after = chats(10, 20, 32_000, 800);
        after.add(&chats(1, 600, 32_000, 800));
        assert!(after.per_reply(after.tokens() as f64) > before.per_reply(before.tokens() as f64) * 1.6);
        let c = card("all projects", &on, &before, &after, true);
        let (b, a, m) = same_spots(&before, &after).unwrap();
        // (the spots before has: replies 1-304 of a chat; 10 * 20 + 304 of 800)
        assert_eq!(m, 504, "{c}");
        assert!(a > b * 0.75 && a < b * 0.85, "{a} {b}");
        assert!(c.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  {} tokens per reply since {day}, at the same point in a chat: ", percent_fewer(b, a))) && c.contains(" fewer tokens per reply") && c.contains(" tokens saved, in 504 replies\n"), "{c}");
        // the marathon is named: it re-reads 272,400 tokens a reply
        assert!(c.ends_with("  your longest chats re-read about 272K tokens every reply: a new chat for each new task saves the most\n"), "{c}");
        // fewer than 10 chats on a side: no percent, why, what is known and the benchmark
        let few = card("all projects", &on, &chats(2, 20, 40_000, 1_000), &after, true);
        assert!(few.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (2; it needs 10)\n  since {day}: 11 chats, 800 replies; a new chat starts at 32,800 tokens\n  {BENCH_LINE}\n")), "{few}");
        let few = card("all projects", &on, &before, &chats(3, 20, 20_000, 500), true);
        assert!(few.contains(&format!("  too few chats since {day} to compare yet (3; it needs 10)\n")) && !few.contains("longest"), "{few}");
        // enough chats, but most replies since are further into a chat than any before: too few
        let mut long = chats(10, 20, 20_000, 500);
        long.add(&chats(1, 5_000, 20_000, 500));
        let few = card("all projects", &on, &before, &long, true);
        assert!(few.contains(&format!("  too few chats before {day} as long as yours now to compare yet\n")), "{few}");
        // fewer worse at the same point: it says so
        let worse = card("all projects", &on, &chats(10, 20, 20_000, 500), &chats(10, 20, 40_000, 1_000), true);
        assert!(worse.contains("% more tokens per reply since "), "{worse}");
        // the counts kept in the store come back the same
        assert_eq!(totals_of(&totals_json(&after)), Some(after.clone()));
    }

    #[test]
    fn fewers_own_runs_count_with_the_sessions_that_started_them() {
        let lines = [
            r#"{"time":"2026-11-22T11:00:00","kind":"web","ok":true,"turns":2,"tokens":9000,"output":300,"cwd":"/p","input":1000,"cache_write":3000,"cache_read":5000,"session":"w-1","parent":"main"}"#,
            r#"{"time":"2026-11-24T09:40:00","kind":"helper","turns":3,"tokens":12000,"output":500,"cwd":"/p","session":"h-outer","parent":"main"}"#,
            // (a helper started from a helper: up to the session that started the first one)
            r#"{"time":"2026-11-24T09:42:00","kind":"helper","turns":1,"tokens":4000,"output":50,"cwd":"/p","session":"h-inner","parent":"h-outer"}"#,
            // (a line from before parents and the input split: by its folder; all of it as input)
            r#"{"time":"2026-11-24T09:45:00","kind":"workflow","ok":true,"turns":1,"tokens":20000,"output":800,"cwd":"/p"}"#,
            r#"{"time":"2026-11-24T09:50:00","kind":"look","turns":2,"tokens":7000,"output":200,"cwd":"/elsewhere"}"#,
            // (started from a session that is not saved, or forgotten: not counted)
            r#"{"time":"2026-11-24T09:52:00","kind":"helper","turns":4,"tokens":8000,"output":90,"cwd":"/p","session":"h-2","parent":"gone"}"#,
            // (saved by Claude Code as a session of its own: counted as that session)
            r#"{"time":"2026-11-24T09:55:00","kind":"helper","turns":5,"tokens":99999,"output":1,"cwd":"/p","session":"own"}"#,
            "not json",
            "",
        ]
        .join("\n");
        let periods = vec![("2026-11-23T18:00:00".to_string(), None)];
        let counted: HashMap<String, Mode> = [("main".to_string(), Mode::Time), ("own".to_string(), Mode::Time)].into();
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_runs(lines.as_bytes(), &periods, None, &counted, &mut b, &mut a);
        assert_eq!(b, Totals { replies: 2, helper_replies: 2, input: 1_000, cache_write: 3_000, cache_read: 5_000, output: 300, helper_tokens: 9_000, ..Totals::default() });
        assert_eq!(a, Totals { replies: 7, helper_replies: 7, input: 43_000, output: 1_550, helper_tokens: 43_000, workflows: 1, ..Totals::default() });
        // --here: the runs of this project's sessions; a line without a parent when its folder's
        // git root is the project's (made-up folders: their own roots)
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_runs(lines.as_bytes(), &periods, Some(std::path::Path::new("/p")), &counted, &mut b, &mut a);
        assert_eq!((b.replies, a.replies, a.helper_tokens), (2, 5, 36_000));
        // another project's sessions: none of these runs but the one without a parent in its folder
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_runs(lines.as_bytes(), &periods, Some(std::path::Path::new("/elsewhere")), &HashMap::new(), &mut b, &mut a);
        assert_eq!((b.replies, a.replies, a.helper_tokens), (0, 2, 7_000));
        // no session saved at all: only lines without a parent count (every project)
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_runs(lines.as_bytes(), &periods, None, &HashMap::new(), &mut b, &mut a);
        assert_eq!((b.replies, a.replies), (0, 3 + 5));
        // a run goes on its session's side at the run's time: the session ran without fewer
        // until 2026-11-24T09:41, then with it (all the runs of "main" are after fewer's start)
        let switched: HashMap<String, Mode> = [("main".to_string(), Mode::Switches(vec![("2026-11-24T09:41:00".to_string(), true)]))].into();
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_runs(lines.as_bytes(), &periods, Some(std::path::Path::new("/nowhere")), &switched, &mut b, &mut a);
        // (web 2 and h-outer 3 before the switch; h-inner 1, started from h-outer, after it)
        assert_eq!((b.replies, a.replies), (2 + 3, 1));
    }

    #[test]
    fn a_session_counts_by_how_it_ran() {
        let user = |ts: &str| format!(r#"{{"type":"user","timestamp":"{ts}","message":{{"content":"go"}}}}"#);
        let lean = r#"{"type":"agent-setting","agentSetting":"fewer-lean","sessionId":"s"}"#.to_string();
        let other = r#"{"type":"agent-setting","agentSetting":"reviewer","sessionId":"s"}"#.to_string();
        let since = vec![("2026-11-23T18:00:00".to_string(), None)];
        let count = |lines: &[String]| {
            let (mut b, mut a) = (Totals::default(), Totals::default());
            let mode = add_session(lines.join("\n").as_bytes(), &since, true, &mut b, &mut a);
            (mode, b.replies, a.replies, b.sessions, a.sessions)
        };
        // started before fewer was turned on, still going after: without it, all of it (an
        // agent applies when a session starts; this one names none)
        let spans = [user("2026-11-23T17:00:00Z"), reply("m1", "2026-11-23T17:00:01Z", false, 1, 100, 0, 1, false), reply("m2", "2026-11-23T19:00:00Z", false, 1, 100, 100, 1, false)];
        assert_eq!(count(&spans), (Mode::Start(false), 2, 0, 1, 0));
        // started after it, naming no agent (none set, or an older Claude Code): by its start
        let later = [user("2026-11-24T09:00:00Z"), reply("m3", "2026-11-24T09:00:01Z", false, 1, 100, 0, 1, false)];
        assert_eq!(count(&later), (Mode::Start(true), 0, 1, 0, 1));
        // started with fewer's agent: with fewer from its first line, whatever the clock says
        let leanly = [lean.clone(), user("2026-11-22T09:00:00Z"), reply("m4", "2026-11-22T09:00:01Z", false, 1, 100, 0, 1, false)];
        assert_eq!(count(&leanly).1..=count(&leanly).2, 0..=1);
        assert_eq!(count(&leanly).0, Mode::Switches(vec![("2026-11-22T09:00:00Z".to_string(), true)]));
        // resumed with fewer on, then again with another agent: each part on its own side; a helper's
        // piece saved after the main one goes by its time, not by where it was saved
        let resumed = [
            user("2026-11-23T17:00:00Z"),
            reply("m5", "2026-11-23T17:00:01Z", false, 1, 100, 0, 1, false),
            lean.clone(),
            user("2026-11-24T09:00:00Z"),
            reply("m6", "2026-11-24T09:00:01Z", false, 1, 100, 0, 1, false),
            other,
            user("2026-11-25T09:00:00Z"),
            reply("m7", "2026-11-25T09:00:01Z", false, 1, 100, 0, 1, false),
            reply("h1", "2026-11-23T17:30:00Z", true, 1, 100, 0, 1, false),
            reply("h2", "2026-11-24T10:00:00Z", true, 1, 100, 0, 1, false),
        ];
        let (mode, b, a, bs, as_) = count(&resumed);
        assert_eq!((b, a, bs, as_), (3, 2, 1, 1), "{mode:?}");
        assert!(!mode.with_at("2026-11-23T23:00:00Z", &since) && mode.with_at("2026-11-24T09:30:00", &since) && !mode.with_at("2026-11-25T10:00:00", &since));
    }

    #[test]
    fn split_times() {
        assert_eq!(split_time("2026-11-23").as_deref(), Some("2026-11-23"));
        assert_eq!(split_time("2026-11-23 18:02").as_deref(), Some("2026-11-23T18:02"));
        assert_eq!(split_time("2026-11-23T18:02:09").as_deref(), Some("2026-11-23T18:02:09"));
        for bad in ["", "yesterday", "2026-1-23", "2026-11-23T18", "2026-11-23T18:02:09Z"] {
            assert_eq!(split_time(bad), None, "{bad}");
        }
        // a transcript's time compares as text with the split
        assert!("2026-11-23T00:00:00.000Z" >= "2026-11-23" && "2026-11-22T23:59:59Z" < "2026-11-23");
    }

    #[test]
    fn savings_said_in_percent() {
        // (percentages, as people read them)
        assert_eq!(percent_fewer(288_891.0, 9_289.0), "97% fewer");
        assert_eq!(percent_number(41_200.0, 3_320.0), "92");
        // near 100: one decimal, never 100% while something is left
        assert_eq!(percent_fewer(100_000.0, 400.0), "99.6% fewer");
        assert_eq!(percent_fewer(1_000_000.0, 1.0), "99.9% fewer");
        assert_eq!(percent_fewer(100.0, 0.0), "100% fewer");
        // more, said as more; nothing before: 0
        assert_eq!(percent_fewer(100.0, 112.0), "12% more");
        assert_eq!(percent_number(0.0, 5.0), "0");
    }

    #[test]
    fn kept_counts_read_back_as_written() {
        let d = std::env::temp_dir().join(format!("fewer-kept-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let periods = vec![("2026-11-23T18:00:00".to_string(), None)];
        let t = Totals { sessions: 1, replies: 3, helper_replies: 1, input: 16, cache_write: 70_500, cache_read: 40_010, output: 600, helper_tokens: 30_005, starts: vec![40_010], compactions: 2, workflows: 1, at: vec![(1, 40_010), (1, 40_511)], heaviest: 250_000 };
        let mut kept = HashMap::new();
        kept.insert("proj-1a2b/s1".to_string(), Kept { sig: "1:10:900:5".into(), before: t.clone(), after: Totals::default(), mode: Mode::Switches(vec![("2026-11-23T19:00:00Z".into(), true), ("2026-11-24T08:00:00Z".into(), false)]) });
        kept.insert("proj-1a2b/s2".to_string(), Kept { sig: "2:4:100:6,7:1:20:9".into(), before: Totals::default(), after: t.clone(), mode: Mode::Start(true) });
        kept.insert("other-9f9f/?".to_string(), Kept { sig: "3:0:0:0".into(), before: Totals::default(), after: Totals::default(), mode: Mode::Start(false) });
        write_kept(&d, &periods, &kept);
        assert_eq!(read_kept(&d, &periods), kept);
        // other periods (fewer turned off since), another version, a broken file: nothing kept
        assert!(read_kept(&d, &[("2026-11-23T18:00:00".to_string(), Some("2026-11-24T00:00:00".to_string()))]).is_empty());
        let text = std::fs::read_to_string(d.join(CACHE)).unwrap();
        // (another version: 1.2.2's, before the spots, is counted again)
        let head2 = Json::o(vec![("v", Json::from(1i64)), ("periods", periods_sig(&periods).into())]).to_string();
        let rest: String = text.lines().skip(1).map(|l| format!("{l}\n")).collect();
        std::fs::write(d.join(CACHE), format!("{head2}\n{rest}")).unwrap();
        assert!(read_kept(&d, &periods).is_empty());
        std::fs::write(d.join(CACHE), "not json\n{\"k\":1}\n").unwrap();
        assert!(read_kept(&d, &periods).is_empty());
        // a line cut short: that session is counted again, the others are kept
        let cut = format!("{}{}", text.trim_end(), "\n{\"k\":\"proj-1a2b/s3\",\"sig\":\"4:1");
        std::fs::write(d.join(CACHE), cut).unwrap();
        assert_eq!(read_kept(&d, &periods), kept);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn chats_from_before_fewer_counted_from_claude_codes_own_files() {
        let d = std::env::temp_dir().join(format!("fewer-before-{}-{}", std::process::id(), crate::times::now_ms()));
        let proj = d.join("claude").join("projects").join("-p");
        let put = |rel: &str, lines: &[String]| {
            let p = proj.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, lines.join("\n") + "\n").unwrap();
        };
        let user = |ts: &str, cwd: &str| format!(r#"{{"type":"user","timestamp":"{ts}","cwd":"{cwd}","message":{{"content":"go"}}}}"#);
        let (s1, s2, s3, s4) = ("11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222", "33333333-3333-4333-8333-333333333333", "44444444-4444-4444-8444-444444444444");
        // a chat from before fewer: a first line with no time of its own, replies, a compaction
        // (the count starts again), a reply cut at the end of the file (no '\n'), and a helper
        put(
            &format!("{s1}.jsonl"),
            &[
                r#"{"type":"file-history-snapshot","snapshot":{"timestamp":"2026-11-25T00:00:00Z"}}"#.to_string(),
                user("2026-11-20T10:00:00Z", "/p"),
                reply("m1", "2026-11-20T10:00:05Z", false, 10, 40_000, 0, 100, true),
                reply("m2", "2026-11-20T10:01:00Z", false, 1, 500, 40_010, 100, false),
                r#"{"type":"user","timestamp":"2026-11-20T11:00:00Z","isCompactSummary":true,"message":{"content":"summary"}}"#.to_string(),
            ],
        );
        let mut f = std::fs::OpenOptions::new().append(true).open(proj.join(format!("{s1}.jsonl"))).unwrap();
        std::io::Write::write_all(&mut f, reply("m3", "2026-11-20T11:00:05Z", false, 2, 1_000, 30_000, 100, false).as_bytes()).unwrap();
        put(&format!("{s1}/subagents/agent-a1.jsonl"), &[reply("h1", "2026-11-20T10:00:30Z", true, 5, 30_000, 0, 100, false)]);
        put(&format!("{s1}/subagents/notes.jsonl"), &[reply("n1", "2026-11-20T10:00:40Z", true, 1, 99_000, 0, 1, false)]);
        // begun after fewer went on; begun with fewer's agent: no chat from before fewer
        put(&format!("{s2}.jsonl"), &[user("2026-11-24T09:00:00Z", "/p"), reply("m21", "2026-11-24T09:00:05Z", false, 1, 9_000, 0, 1, false)]);
        put(
            &format!("{s3}.jsonl"),
            &[r#"{"type":"agent-setting","agentSetting":"fewer-lean"}"#.to_string(), user("2026-11-20T09:00:00Z", "/p"), reply("m31", "2026-11-20T09:00:05Z", false, 1, 9_000, 0, 1, false)],
        );
        // begun before, then reopened with fewer's agent: only its replies before that
        put(
            &format!("{s4}.jsonl"),
            &[
                user("2026-11-21T09:00:00Z", "/q"),
                reply("m41", "2026-11-21T09:00:05Z", false, 1, 2_000, 0, 1, false),
                r#"{"type":"agent-setting","agentSetting":"fewer-lean"}"#.to_string(),
                user("2026-11-21T10:00:00Z", "/q"),
                reply("m42", "2026-11-21T10:00:05Z", false, 1, 500, 2_001, 1, false),
            ],
        );
        let claude = d.join("claude");
        let places = crate::sessions::Places::with(&|k: &str| (k == "FEWER_CLAUDE_DIR").then(|| claude.clone().into_os_string()));
        let olds = count_before(&places, "2026-11-23");
        assert_eq!(olds.iter().map(|o| (o.session.as_str(), o.cwd.as_str())).collect::<Vec<_>>(), [(s1, "/p"), (s4, "/q")], "{olds:?}");
        let b = &olds[0].before;
        assert_eq!((b.sessions, b.replies, b.helper_replies, b.compactions, b.workflows, b.tokens()), (1, 4, 1, 1, 1, 18 + 71_500 + 70_010), "{b:?}");
        assert_eq!((b.starts.clone(), b.at.clone()), (vec![40_010], vec![(2, 40_010 + 31_002), (0, 0), (0, 0), (0, 0), (1, 40_511)]), "{b:?}");
        assert_eq!((olds[1].before.replies, olds[1].before.tokens()), (1, 2_001));
        // kept: read back for the same time only; a broken file is counted again
        write_before(&d, "2026-11-23", &olds);
        assert_eq!(read_before(&d, "2026-11-23"), Some(olds.clone()));
        assert_eq!(read_before(&d, "2026-11-24"), None);
        std::fs::write(d.join(BEFORE), format!("{}\nnot json\n", std::fs::read_to_string(d.join(BEFORE)).unwrap().lines().next().unwrap())).unwrap();
        assert_eq!(read_before(&d, "2026-11-23"), None);
        let _ = std::fs::remove_dir_all(d);
    }
}
