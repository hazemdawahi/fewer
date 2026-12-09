//! `fewer tokens [--here] [--split TIME]`: how many tokens Claude Code spent before fewer and
//! with it; numbers only, never a chat's words.
//!
//! What is counted (1.2.7): per message the person sends, as the benchmark counts per task. A
//! message is a main-thread user line in their own words, a picture or a document (not a tool's
//! result, a command's output, an interruption mark, a compaction's summary or one of Claude
//! Code's notices: ahead.rs own_words), and it costs every reply until their next message: the
//! main thread's, its helpers' and fewer's own runs' (those two by their time). Each message is on
//! the side of how it ran (Mode: Claude Code names the agent a session starts with, and fewer's
//! is fewer's; a session that names none, by when it started, as fewer's periods in the store's
//! config say: `savers.on`, which install sets), or of its time with --split (UTC); a reply on
//! the other side of a switch starts a message of its own. The card compares messages at the
//! same point in a chat (message n since the chat began or was last compacted: every reply
//! re-reads the chat so far, so a long chat costs more with or without fewer); the table shows
//! chats, messages, replies and a chat's first reply. When the chats ran
//! mostly on one model before fewer and another since (their own replies' `message.model`: not
//! their helpers', which run on models of their own), the card names each side's model and its
//! share of those replies' tokens, so that a change of model is not read as fewer's doing.
//! When one chat of two or more holds half or more of the tokens with fewer, the card says its
//! share (1.3), and why it never moved to a fresh chat when its own counts say it for sure: after
//! it started work in the background (a command run in the background or a monitor: up to 1.2.20
//! Fewer's plugin then never moved it) its main thread went on for LONG_CHAT replies or more of
//! HEAVY tokens or more each, and Fewer's fresh chats are on now (fresh_chats_on).
//! Tokens: input + cache writes + cache reads; each reply once, by its message id.
//!
//! Where the counts come from (1.2.7): each chat from Claude Code's own files (its transcript,
//! then its helpers': sessions::claude_chats) while its chats are being saved (`sessions = on`),
//! so every message has its true place in its chat however much of it fewer saved or forgot;
//! a chat Claude Code no longer has, from its counts kept when it had it; a chat only fewer's
//! store holds, from the store's saved pieces. Each chat's counts are kept in the store
//! (tokens-chats.jsonl from Claude Code's files, tokens-cache.jsonl from the store's pieces) and
//! counted again only when its files, its pieces, its runs or fewer's periods changed; --split
//! counts in full. fewer's own runs (helper, workflow, look, web) come from the store's
//! helpers.jsonl, each with the chat that started it; a run's own session that Claude Code saved
//! too (2.1.333 saves the `claude -p` of a helper or a workflow) is that run, not a chat
//! (runs_of).
//!
//! The card for all projects also writes the line Claude Code shows above the prompt with
//! Fewer's plugin (line.json in the store, LINE): the card's own numbers in one short line.
//! `--line` writes only that and prints nothing: the start hook runs it in the background, when
//! the plugin is installed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::answer::group;
use crate::config;
use crate::json::{self, Json};
use crate::store::{self, Project, RunRec};

const USAGE: &str = "usage: fewer tokens [--here] [--split YYYY-MM-DD[THH:MM]]";

/// One side of the report.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals {
    pub sessions: u64,
    /// the messages the person sent that something answered
    pub messages: u64,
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
    /// messages by how far into their chat they are (message n since the chat began or was last
    /// compacted, at spot floor(4 log2 n): spots a quarter of a doubling wide, AT_SPOTS of them):
    /// (messages, tokens, main-thread replies) at each spot
    pub at: Vec<(u64, u64, u64)>,
    /// the most tokens per reply of one of these chats' main threads with LONG_CHAT replies or
    /// more on this side (0: none that long)
    pub heaviest: u64,
    /// the first message's time ("": none): the card's day for fewer's side
    pub since: String,
    /// the tokens of the chats' own replies (their main threads') by the model that answered
    /// (`message.model`; a reply naming none not in it): the card names each side's main model
    /// when they differ. Not their helpers': Claude Code's own run on models of their own (its
    /// Explore on Haiku), fewer's runs name none, and neither is the model the person chose.
    pub models: BTreeMap<String, u64>,
    /// the one of these chats with the most tokens on this side (of two alike, the one held
    /// longer: the same whatever the order they are added in). The card says its share when it
    /// is half of the side's tokens or more (one_chat_line)
    pub top: Top,
}

/// One chat's part of a side, as the card's line about one chat needs it: numbers only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Top {
    /// its tokens on this side: its own replies', its helpers' and those of fewer's runs it started
    pub tokens: u64,
    /// its main thread's replies on this side after the one that first started work in the
    /// background there (starts_background), and their tokens; (0, 0): none, or not known (counts
    /// kept before 1.3: Kept::held)
    pub held: (u64, u64),
}

/// How many spots `Totals::at` has (the last holds every message from about 55,000 on).
const AT_SPOTS: usize = 64;

/// The spot of a chat's message number `n` (1 on): floor(4 log2 n), as the top bit of n^4 (whole
/// numbers: the same spot on every computer).
fn spot(n: u64) -> usize {
    let n = n.clamp(1, 1 << 16) as u128;
    (127 - (n * n * n * n).leading_zeros() as usize).min(AT_SPOTS - 1)
}

/// The card compares before and after only when each side has this many chats.
const MIN_CHATS: u64 = 10;

/// A spot's messages before fewer count for the card's comparison when there are this many.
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

    /// Another's counts added to these.
    fn add(&mut self, o: &Totals) {
        self.sessions += o.sessions;
        self.messages += o.messages;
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
            self.at.resize(o.at.len(), (0, 0, 0));
        }
        for (k, &(n, t, r)) in o.at.iter().enumerate() {
            self.at[k].0 += n;
            self.at[k].1 += t;
            self.at[k].2 += r;
        }
        self.heaviest = self.heaviest.max(o.heaviest);
        if !o.since.is_empty() && (self.since.is_empty() || o.since < self.since) {
            self.since = o.since.clone();
        }
        for (m, n) in &o.models {
            *self.models.entry(m.clone()).or_default() += n;
        }
        self.top = self.top.max(o.top);
    }

    /// A message at spot `k`, of `tokens` tokens and `replies` main-thread replies.
    fn add_at(&mut self, k: usize, tokens: u64, replies: u64) {
        if self.at.len() <= k {
            self.at.resize(k + 1, (0, 0, 0));
        }
        self.at[k].0 += 1;
        self.at[k].1 += tokens;
        self.at[k].2 += replies;
    }

    /// One of fewer's own runs: its turns as helpers' replies, its tokens.
    fn add_run(&mut self, r: &Run) {
        self.input += r.input;
        self.cache_write += r.cache_write;
        self.cache_read += r.cache_read;
        self.output += r.output;
        self.replies += r.turns;
        self.helper_replies += r.turns;
        self.helper_tokens += r.tokens();
        self.workflows += u64::from(r.workflow);
    }
}

/// `before` or `after`, by `late`.
fn side<'a>(late: bool, before: &'a mut Totals, after: &'a mut Totals) -> &'a mut Totals {
    if late { after } else { before }
}

/// The card's comparison: tokens and main-thread replies per message before fewer and with it,
/// at the same spots in a chat, and the messages compared.
#[derive(Debug)]
struct Same {
    b: f64,
    a: f64,
    br: f64,
    ar: f64,
    m: u64,
}

/// With fewer's messages at each spot where there are MIN_AT before, against before's per message
/// at that spot. None when those are under half of with fewer's messages.
fn same_spots(before: &Totals, after: &Totals) -> Option<Same> {
    let (mut m, mut a, mut b, mut ar, mut br) = (0u64, 0f64, 0f64, 0f64, 0f64);
    for (k, &(na, ta, ra)) in after.at.iter().enumerate() {
        let Some(&(nb, tb, rb)) = before.at.get(k) else { continue };
        if na > 0 && nb >= MIN_AT {
            m += na;
            a += ta as f64;
            ar += ra as f64;
            b += na as f64 * tb as f64 / nb as f64;
            br += na as f64 * rb as f64 / nb as f64;
        }
    }
    let all: u64 = after.at.iter().map(|x| x.0).sum();
    (m > 0 && m * 2 >= all).then(|| Same { b: b / m as f64, a: a / m as f64, br: br / m as f64, ar: ar / m as f64, m })
}

impl Same {
    /// About how many tokens fewer saved: the messages compared, times what each costs less.
    fn saved(&self) -> u64 {
        ((self.b - self.a).max(0.0) * self.m as f64).round() as u64
    }
}

/// The card's comparison (and the line's): only when each side has MIN_CHATS chats.
fn comparison(before: &Totals, after: &Totals) -> Option<Same> {
    if before.sessions >= MIN_CHATS && after.sessions >= MIN_CHATS { same_spots(before, after) } else { None }
}

/// The card's day (and the line's): when fewer first went on (`when`), or fewer's first message
/// when it came before that (an earlier install's).
fn first_day(when: &str, after: &Totals) -> String {
    day_words(if !after.since.is_empty() && after.since.as_str() < when { after.since.get(..19).unwrap_or(&after.since) } else { when })
}

/// fewer's periods: (from, until; None while it is on), as UTC times.
pub type Periods = Vec<(String, Option<String>)>;

/// Whether a UTC time (a transcript's, with its Z, or helpers.jsonl's) falls in one of fewer's
/// periods: from its start until it was turned off again (compared as text).
fn in_periods(t: &str, periods: &[(String, Option<String>)]) -> bool {
    periods.iter().any(|(s, e)| t >= s.as_str() && e.as_deref().is_none_or(|e| t < e))
}

/// One of fewer's own runs (helpers.jsonl): when, its turns and tokens, whether a workflow's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    time: String,
    turns: u64,
    input: u64,
    cache_write: u64,
    cache_read: u64,
    output: u64,
    workflow: bool,
}

impl Run {
    fn tokens(&self) -> u64 {
        self.input + self.cache_write + self.cache_read
    }
}

/// fewer's own runs by the chat that started them, the runs without a parent with their folders,
/// and the own sessions of the runs started from a session (none of them a chat: runs_of).
#[derive(Default)]
struct Runs {
    by_chat: HashMap<String, Vec<Run>>,
    loose: Vec<(Run, String)>,
    sessions: HashSet<String>,
}

/// fewer's own runs (helpers.jsonl, one line a run): each with the chat that started it (its
/// `parent`; a run started from a run's session: that run's parent, up to a chat); a line without
/// a parent (before 2026-11-26, or started outside any session) apart, with its folder. A run
/// without a parent that Claude Code saved as a session of its own (one of `chats`: started outside
/// it) is that chat, not a run here. A run with one is its chat's run even when Claude Code saved
/// its session too (2.1.333 saves a `claude -p` that a chat's command starts): that session (in
/// `sessions`) is no chat, its job no message the person sent and its model not the chat's. A
/// line without its input split counts all of it as input. (A workflow run's agents count in its
/// tokens, not in its turns: its result counts its own steps only.)
fn runs_of(text: &[u8], chats: &HashSet<String>) -> Runs {
    let lines: Vec<Json> = text.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty()).filter_map(|l| json::parse(l).ok()).collect();
    let s = |o: &Json, k: &str| o.get(k).and_then(Json::str).unwrap_or("").to_string();
    // (each run's own session, and the session that started it)
    let up: HashMap<String, String> = lines.iter().map(|o| (s(o, "session"), s(o, "parent"))).filter(|(own, _)| !own.is_empty()).collect();
    let mut out = Runs::default();
    for o in &lines {
        let Some(time) = o.get("time").and_then(Json::str) else { continue };
        let own = s(o, "session");
        if !own.is_empty() {
            let from = s(o, "parent");
            if !from.is_empty() && from != own {
                out.sessions.insert(own);
            } else if chats.contains(&own) {
                continue;
            }
        }
        let n = |k: &str| o.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
        let (tokens, i, w, r) = (n("tokens"), n("input"), n("cache_write"), n("cache_read"));
        let (input, cache_write, cache_read) = if i + w + r == tokens { (i, w, r) } else { (tokens, 0, 0) };
        let run = Run { time: time.to_string(), turns: n("turns"), input, cache_write, cache_read, output: n("output"), workflow: o.get("kind").and_then(Json::str) == Some("workflow") };
        let mut parent = s(o, "parent");
        for _ in 0..16 {
            match up.get(&parent) {
                Some(p) if !p.is_empty() && *p != parent => parent = p.clone(),
                _ => break,
            }
        }
        if parent.is_empty() {
            out.loose.push((run, s(o, "cwd")));
        } else {
            out.by_chat.entry(parent).or_default().push(run);
        }
    }
    out
}

/// A chat's runs, as its kept counts' signature says them: their number, the last one's time and
/// their tokens (helpers.jsonl only grows).
fn runs_sig(runs: &[Run]) -> String {
    format!("{}:{}:{}", runs.len(), runs.last().map_or("", |r| r.time.as_str()), runs.iter().map(Run::tokens).sum::<u64>())
}

/// The runs without a parent added by their own time: with every project, and with --here
/// (`root`) when their folder's git root is the project's root.
fn add_loose(runs: &Runs, periods: &[(String, Option<String>)], root: Option<&Path>, before: &mut Totals, after: &mut Totals) {
    let mut roots: HashMap<&str, bool> = HashMap::new();
    for (r, cwd) in &runs.loose {
        if let Some(root) = root
            && !*roots.entry(cwd.as_str()).or_insert_with(|| !cwd.is_empty() && crate::sessions::git_root(cwd) == root)
        {
            continue;
        }
        side(in_periods(&r.time, periods), before, after).add_run(r);
    }
}

/// Whether an agent Claude Code names in a session's `agent-setting` line is one of fewer's (its
/// lean agent, or a helper's or workflow agent's): the session runs with fewer on from there.
fn fewers_agent(agent: &str) -> bool {
    agent.starts_with("fewer-")
}

/// How a saved session's messages (and the runs it started) are sided.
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

/// How Claude Code begins a user line that is a command's output or an interruption's mark, not
/// a message.
const NOT_SENT: [&str; 4] = ["<local-command-stdout>", "<local-command-stderr>", "<local-command-caveat>", "[Request interrupted"];

/// Whether a transcript line is a message the person sent: a main-thread user line that is not
/// Claude Code's own (isMeta, a compaction's summary, a tool's result, a command's output, an
/// interruption) and has their own words (past Claude Code's notices and reminders), a picture or
/// a document.
pub(crate) fn sent(o: &Json) -> bool {
    if o.get("type").and_then(Json::str) != Some("user") || ["isMeta", "isCompactSummary", "isSidechain"].iter().any(|k| o.get(k).and_then(Json::bool) == Some(true)) {
        return false;
    }
    let words = |t: &str| {
        let t = t.trim_start();
        !NOT_SENT.iter().any(|h| t.starts_with(h)) && !crate::ahead::own_words(t).trim().is_empty()
    };
    match o.get("message").and_then(|m| m.get("content")) {
        Some(Json::Str(t)) => words(t),
        Some(Json::Arr(parts)) => {
            fn kind(p: &Json) -> Option<&str> {
                p.get("type").and_then(Json::str)
            }
            let texts: Vec<&str> = parts.iter().filter(|p| kind(p) == Some("text")).filter_map(|p| p.get("text").and_then(Json::str)).collect();
            if parts.iter().any(|p| kind(p) == Some("tool_result")) || texts.first().is_some_and(|t| NOT_SENT.iter().any(|h| t.trim_start().starts_with(h))) {
                return false;
            }
            parts.iter().any(|p| matches!(kind(p), Some("image" | "document"))) || texts.iter().any(|t| words(t))
        }
        _ => false,
    }
}

/// What one chat's lines say, as read (its own transcript, then its helpers'; each line in its
/// file's order), kept short: the counts need only these.
#[derive(Default)]
struct Chat {
    /// its first time, and the folder it began in
    start: Option<String>,
    cwd: Option<String>,
    switches: Vec<(String, bool)>,
    pending: Option<bool>,
    main: Vec<Ev>,
    /// helpers' replies: time, message id, (input, cache writes, cache reads, output)
    helpers: Vec<(String, String, [u64; 4])>,
}

/// What happened in a chat's main thread, at a time.
enum Ev {
    Sent(String),
    Compaction(String),
    Workflows(String, u64),
    /// a reply: its time, message id, (input, cache writes, cache reads, output) and model
    Reply(String, String, [u64; 4], Option<String>),
    /// work started in the background (starts_background), after the reply that started it
    Background(String),
}

/// Whether a part of a main-thread reply started work in the background, as Fewer's plugin saw it
/// up to 1.2.20 and then never moved that chat to a fresh one: a command run in the background
/// (Bash with `run_in_background` true) or a monitor. (Not a helper, which held its chat back only
/// while it ran, nor a workflow, which did not: the card says why a chat never moved only where
/// that is sure. Read from the call's name and that one switch: never a chat's words.)
fn starts_background(p: &Json) -> bool {
    if p.get("type").and_then(Json::str) != Some("tool_use") {
        return false;
    }
    match p.get("name").and_then(Json::str) {
        Some("Monitor") => true,
        Some("Bash") => p.get("input").and_then(|i| i.get("run_in_background")).and_then(Json::bool) == Some(true),
        _ => false,
    }
}

impl Chat {
    /// One line (its '\n' or not). Only a line that can matter is parsed: a reply (with usage),
    /// a user line that is no tool's result, an agent's setting, the first with a time or a
    /// folder.
    fn line(&mut self, l: &[u8]) {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let reply = s.contains("\"usage\"");
        let user = s.contains("\"type\":\"user\"") && !s.contains("\"type\":\"tool_result\"");
        let setting = s.contains("agent-setting");
        let first = self.start.is_none() && s.contains("\"timestamp\"");
        let folder = self.cwd.is_none() && s.contains("\"cwd\"");
        if !(reply || user || setting || first || folder) {
            return;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { return };
        let kind = o.get("type").and_then(Json::str);
        if kind == Some("agent-setting") {
            self.pending = Some(o.get("agentSetting").and_then(Json::str).is_some_and(fewers_agent));
            return;
        }
        if self.cwd.is_none()
            && let Some(c) = o.get("cwd").and_then(Json::str)
        {
            self.cwd = Some(c.to_string());
        }
        let ts = o.get("timestamp").and_then(Json::str).unwrap_or("").to_string();
        if !ts.is_empty() {
            if self.start.as_deref().is_none_or(|s| ts.as_str() < s) {
                self.start = Some(ts.clone());
            }
            if let Some(lean) = self.pending.take() {
                self.switches.push((ts.clone(), lean));
            }
        }
        match kind {
            Some("user") if o.get("isCompactSummary").and_then(Json::bool) == Some(true) => self.main.push(Ev::Compaction(ts)),
            Some("user") if sent(&o) => self.main.push(Ev::Sent(ts)),
            Some("assistant") => {
                let helper = o.get("isSidechain").and_then(Json::bool) == Some(true);
                let Some(m) = o.get("message") else { return };
                let mut background = false;
                if !helper && let Some(Json::Arr(content)) = m.get("content") {
                    let n = content.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use") && p.get("name").and_then(Json::str) == Some("Workflow")).count() as u64;
                    if n > 0 {
                        self.main.push(Ev::Workflows(ts.clone(), n));
                    }
                    background = content.iter().any(starts_background);
                }
                let (Some(id), Some(u)) = (m.get("id").and_then(Json::str), m.get("usage")) else {
                    if background {
                        self.main.push(Ev::Background(ts));
                    }
                    return;
                };
                let n = |k: &str| u.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
                let c = [n("input_tokens"), n("cache_creation_input_tokens"), n("cache_read_input_tokens"), n("output_tokens")];
                if helper {
                    self.helpers.push((ts, id.to_string(), c));
                } else {
                    // (the model that answered; "<synthetic>": Claude Code's own row)
                    let model = m.get("model").and_then(Json::str).filter(|x| !x.is_empty() && !x.starts_with('<')).map(str::to_string);
                    self.main.push(Ev::Reply(ts.clone(), id.to_string(), c, model));
                    if background {
                        self.main.push(Ev::Background(ts));
                    }
                }
            }
            _ => {}
        }
    }

    /// The chat's counts added to `before` (without fewer) or `after` (with it), `by_mode` (by
    /// how it ran: its Mode) or else each by its time; `runs`: fewer's own runs it started. Its
    /// Mode, returned.
    fn count(self, periods: &[(String, Option<String>)], by_mode: bool, runs: &[Run], before: &mut Totals, after: &mut Totals) -> Mode {
        let mut switches = self.switches;
        switches.sort();
        let mode = if !by_mode {
            Mode::Time
        } else if !switches.is_empty() {
            Mode::Switches(switches)
        } else {
            Mode::Start(self.start.as_deref().is_some_and(|t| in_periods(t, periods)))
        };
        // (the messages: their time, side and spot; their tokens and main-thread replies)
        struct Msg {
            at: String,
            late: bool,
            spot: usize,
            tokens: u64,
            replies: u64,
        }
        let mut msgs: Vec<Msg> = Vec::new();
        let mut seen = HashSet::new();
        // (the message number since the chat began or was last compacted; each side's main-thread
        // replies and tokens, for `heaviest`; the sides it has something on)
        let (mut n, mut started) = (0u64, false);
        let mut main = [(0u64, 0u64); 2];
        let mut used = [false; 2];
        // (each side's tokens as they were, for this chat's own (Top); whether its main thread
        // started work in the background on a side, and its replies and their tokens since)
        let was = [before.tokens(), after.tokens()];
        let mut began = [false; 2];
        let mut held = [(0u64, 0u64); 2];
        for ev in self.main {
            match ev {
                Ev::Sent(ts) => {
                    n += 1;
                    let late = mode.with_at(&ts, periods);
                    msgs.push(Msg { at: ts, late, spot: spot(n), tokens: 0, replies: 0 });
                }
                Ev::Compaction(ts) => {
                    side(mode.with_at(&ts, periods), before, after).compactions += 1;
                    n = 0;
                }
                Ev::Workflows(ts, k) => side(mode.with_at(&ts, periods), before, after).workflows += k,
                Ev::Background(ts) => began[usize::from(mode.with_at(&ts, periods))] = true,
                Ev::Reply(ts, id, c, model) => {
                    // (each reply once by its message id: one line a content block)
                    if !seen.insert(id) {
                        continue;
                    }
                    let late = mode.with_at(&ts, periods);
                    // (a reply with no message before it, or on the other side of a switch: a
                    // message of its own)
                    if msgs.last().is_none_or(|m| m.late != late) {
                        n += 1;
                        msgs.push(Msg { at: ts.clone(), late, spot: spot(n), tokens: 0, replies: 0 });
                    }
                    let tok = c[0] + c[1] + c[2];
                    if let Some(m) = msgs.last_mut() {
                        m.tokens += tok;
                        m.replies += 1;
                    }
                    let t = side(late, before, after);
                    t.replies += 1;
                    t.input += c[0];
                    t.cache_write += c[1];
                    t.cache_read += c[2];
                    t.output += c[3];
                    if let Some(m) = model {
                        *t.models.entry(m).or_default() += tok;
                    }
                    if !started {
                        started = true;
                        t.starts.push(tok);
                    }
                    main[usize::from(late)].0 += 1;
                    main[usize::from(late)].1 += tok;
                    if began[usize::from(late)] {
                        held[usize::from(late)].0 += 1;
                        held[usize::from(late)].1 += tok;
                    }
                    used[usize::from(late)] = true;
                }
            }
        }
        // (helpers' replies and fewer's runs: with the message they ran in, the last one sent at
        // or before their time (the first one for one before it), on its side; in a chat with no
        // message, on the side of their time)
        let place = |t: &str| (!msgs.is_empty()).then(|| msgs.partition_point(|m| m.at.as_str() <= t).saturating_sub(1));
        let mut extra: Vec<(usize, u64)> = Vec::new();
        for (ts, id, c) in self.helpers {
            if !seen.insert(id) {
                continue;
            }
            let tok = c[0] + c[1] + c[2];
            let late = match place(&ts) {
                Some(k) => {
                    extra.push((k, tok));
                    msgs[k].late
                }
                None => mode.with_at(&ts, periods),
            };
            let t = side(late, before, after);
            t.replies += 1;
            t.helper_replies += 1;
            t.input += c[0];
            t.cache_write += c[1];
            t.cache_read += c[2];
            t.output += c[3];
            t.helper_tokens += tok;
            used[usize::from(late)] = true;
        }
        for r in runs {
            let late = match place(&r.time) {
                Some(k) => {
                    extra.push((k, r.tokens()));
                    msgs[k].late
                }
                None => mode.with_at(&r.time, periods),
            };
            side(late, before, after).add_run(r);
        }
        for (k, tok) in extra {
            msgs[k].tokens += tok;
        }
        // (a message nothing answered, a local command's: no request)
        for m in msgs.iter().filter(|m| m.tokens > 0 || m.replies > 0) {
            let t = side(m.late, before, after);
            t.messages += 1;
            t.add_at(m.spot, m.tokens, m.replies);
            if !m.at.is_empty() && (t.since.is_empty() || m.at < t.since) {
                t.since = m.at.clone();
            }
            used[usize::from(m.late)] = true;
        }
        before.sessions += u64::from(used[0]);
        after.sessions += u64::from(used[1]);
        for (late, (k, tok)) in [false, true].into_iter().zip(main) {
            if k >= LONG_CHAT {
                let t = side(late, before, after);
                t.heaviest = t.heaviest.max(tok / k);
            }
        }
        // (this chat as the one with the most tokens of a side, where it has some)
        for (late, (was, held)) in [false, true].into_iter().zip(was.into_iter().zip(held)) {
            let t = side(late, before, after);
            let tokens = t.tokens() - was;
            if tokens > 0 {
                t.top = t.top.max(Top { tokens, held });
            }
        }
        mode
    }
}

/// Add one saved session (Claude Code's transcript lines, its helpers' pieces included) to
/// `before` (without fewer) or `after` (with it): Chat::count. Its Mode. (The card feeds Chat
/// line by line from Claude Code's files or the store's pieces.)
#[cfg(test)]
fn add_session(text: &[u8], periods: &[(String, Option<String>)], by_mode: bool, runs: &[Run], before: &mut Totals, after: &mut Totals) -> Mode {
    let mut c = Chat::default();
    for l in text.split(|&b| b == b'\n') {
        c.line(l);
    }
    c.count(periods, by_mode, runs, before, after)
}

/// One chat read from its files (its own transcript first: without it, none), each line once.
fn read_chat(files: &[PathBuf]) -> Option<Chat> {
    let mut c = Chat::default();
    for (k, p) in files.iter().enumerate() {
        let Ok(mut f) = std::fs::File::open(p) else {
            if k == 0 {
                return None;
            }
            continue;
        };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        match crate::sessions::each_line(&mut f, len, &mut |l| {
            c.line(l);
            Ok(())
        }) {
            // (a last line without its '\n' yet)
            Ok(rest) => c.line(&rest),
            Err(_) if k == 0 => return None,
            Err(_) => {}
        }
    }
    Some(c)
}

/// A chat's files as its kept counts' signature says them: each one's path, length and time.
fn files_sig(files: &[PathBuf]) -> String {
    files
        .iter()
        .map(|p| {
            let m = std::fs::metadata(p).ok();
            let len = m.as_ref().map_or(0, std::fs::Metadata::len);
            let t = m.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
            format!("{}:{len}:{t}", p.display())
        })
        .collect::<Vec<_>>()
        .join(",")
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

/// A model's name as people read it: "claude-opus-5-5" is "Opus 5.5", "claude-sonnet-4-5-20250929"
/// "Sonnet 4.5", "claude-3-5-haiku-20241022" "Haiku 3.5" (a provider's or gateway's parts around
/// it left out: "us.anthropic.claude-sonnet-4-5-20250929-v1:0" and Vertex AI's
/// "claude-sonnet-4-5@20250929" are "Sonnet 4.5"); any other name as it is.
fn model_words(id: &str) -> String {
    let low = id.to_ascii_lowercase();
    let Some(k) = low.find("claude-") else { return id.to_string() };
    // (its parts past "claude-", but a date and a provider's version: 20250929, v1:0)
    let digits = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = low[k + "claude-".len()..].split(['-', '@']).filter(|p| !(p.len() == 8 && digits(p)) && !(p.starts_with('v') && p[1..].starts_with(|c: char| c.is_ascii_digit()))).collect();
    let (names, numbers): (Vec<&str>, Vec<&str>) = parts.iter().partition(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphabetic()));
    match names.as_slice() {
        [name] if !numbers.is_empty() && numbers.iter().all(|n| n.len() <= 2 && digits(n)) => format!("{}{} {}", name[..1].to_uppercase(), &name[1..], numbers.join(".")),
        _ => id.to_string(),
    }
}

/// A side's main model as people read it (model_words: the names that read the same are one):
/// the one most of its chats' own replies' tokens ran on (Totals::models), and its share of them
/// in whole percent (never 100 while another has some); None when no reply named its model.
fn main_model(t: &Totals) -> Option<(String, u64)> {
    let mut by: BTreeMap<String, u64> = BTreeMap::new();
    for (m, n) in &t.models {
        *by.entry(model_words(m)).or_default() += n;
    }
    let total: u64 = by.values().sum();
    // (the most tokens; of two alike, the first by name)
    let (name, top) = by.into_iter().fold(None, |best: Option<(String, u64)>, (m, n)| if best.as_ref().is_some_and(|(_, b)| *b >= n) { best } else { Some((m, n)) })?;
    (total > 0).then(|| (name, top * 100 / total))
}

/// The card's line when the chats ran mostly on one model before fewer and another since (Opus
/// before, Sonnet since): each side's main model and its share of the chats' own replies' tokens,
/// so that the model's change is never read as fewer's doing (each model reads, answers and counts
/// tokens its own way). (Their helpers are left out: a helper's model is not the one the person
/// chose, and fewer's helpers run on the chat's.)
fn models_line(before: &Totals, after: &Totals) -> Option<String> {
    let ((b, bp), (a, ap)) = (main_model(before)?, main_model(after)?);
    (a != b).then(|| format!("  your chats' model changed too: {a} now ({ap}% of their own replies' tokens), {b} before ({bp}%); some of the difference is the model's, not fewer's\n"))
}

/// Why a long chat that had started work in the background never moved to a fresh one (1.3: Fewer's
/// plugin moves it once that work has ended; up to 1.2.20 it never did).
const HELD_WHY: &str = "it never moved to a fresh chat because it had started work in the background; from Fewer 1.3 such a chat moves once that work has ended";

/// Whether a chat was held back long: after it first started work in the background, its main
/// thread went on for LONG_CHAT replies or more that re-read HEAVY tokens each or more, far past
/// where Fewer starts a fresh chat.
fn held_long(top: &Top) -> bool {
    let (replies, tokens) = top.held;
    replies >= LONG_CHAT && tokens / replies >= HEAVY
}

/// Whether a chat with these counts on a side can have been held back long there (held_long): it
/// has the replies and the tokens for it. (One that cannot needs no count of them.)
fn may_be_held(t: &Totals) -> bool {
    t.replies >= LONG_CHAT && t.tokens() / LONG_CHAT >= HEAVY
}

/// The card's line when one chat holds half or more of the tokens with fewer, of two chats or
/// more: its share in whole percent (never 100 while another has some), and why when its own
/// counts say it for sure: it was held back long (held_long). Else its share alone; with one chat,
/// or none past half, no line.
fn one_chat_line(after: &Totals) -> Option<String> {
    let (all, top) = (after.tokens(), &after.top);
    if after.sessions < 2 || top.tokens == 0 || (top.tokens as u128) * 2 < all as u128 {
        return None;
    }
    let share = (top.tokens as u128) * 100 / all as u128;
    let why = if held_long(top) { format!(": {HELD_WHY}") } else { String::new() };
    Some(format!("  one chat is {share}% of your tokens with fewer{why}\n"))
}

/// The token card: a few lines on top of the table, for people (and for a screenshot): how many
/// fewer tokens a message costs since fewer went on, at the same point in a chat, how many replies
/// Claude takes to answer one, and about how many tokens that saved (the messages compared, times
/// what each costs less); only when each side has MIN_CHATS chats and those spots hold most
/// messages since. Else why not yet, what is known so far and the benchmark's result. When the two
/// sides ran mostly different models, each one's (models_line). One chat with half or more of the
/// tokens with fewer: its share, and why it never moved to a fresh chat when that is sure
/// (one_chat_line). A chat with fewer that re-reads
/// HEAVY tokens a reply is named. `saving`: whether Claude Code's chats are being saved now (when
/// not, the card says so: it does not grow).
#[cfg(test)]
pub fn card(scope: &str, periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool) -> String {
    card_with(scope, periods, before, after, saving, None)
}

/// What the map says of the last `days` days (analyze::Map::card_saved): the tokens Claude read
/// and wrote, about how many Fewer saved, and what more could save (by name, tokens); and the
/// helpers' and workflows' part of the first two.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved {
    pub days: u64,
    pub used: u64,
    pub saved: u64,
    pub more: Vec<(String, u64)>,
    pub agents_used: u64,
    pub agents_saved: u64,
}

/// How many agents run for the price of one: what the tokens would have been without Fewer for
/// each token used ("4.5"; a whole number from 10 on, and "1" when nothing was saved).
pub fn per_price(used: u64, saved: u64) -> String {
    let x = (used + saved) as f64 / used.max(1) as f64;
    let s = if x >= 9.95 { format!("{x:.0}") } else { format!("{x:.1}") };
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

impl Saved {
    /// A part of what the tokens would have been without Fewer (used and saved), in whole percent.
    pub fn pct(&self, part: u64) -> u64 {
        let all = (self.used + self.saved).max(1);
        (part.saturating_mul(100) + all / 2) / all
    }

    /// "the last 7 days".
    fn days_words(&self) -> String {
        if self.days == 1 { "the last day".to_string() } else { format!("the last {} days", self.days) }
    }

    /// What more could save, all of it.
    fn more_total(&self) -> u64 {
        self.more.iter().map(|m| m.1).sum()
    }
}

/// "a, b and c".
fn and_words(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The card, with what the map says Fewer saved (`saved`) when it saved some: then that leads, as
/// a part of what the tokens would have been without Fewer, what more could save, and the
/// benchmark's result (the per-message comparison is left out: a chat's length moves it more
/// than Fewer does).
pub fn card_with(scope: &str, periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool, saved: Option<&Saved>) -> String {
    let mut out = format!("fewer: your Claude Code tokens, {scope}\n");
    match periods.first().map(|(s, _)| s.as_str()) {
        Some(when) => {
            // (since fewer's first message when it came before this period: an earlier install's)
            let day = first_day(when, after);
            if let Some(m) = saved.filter(|m| m.saved > 0) {
                out.push_str(&format!("  Fewer saved about {}% of your tokens in {}: about {} of {}\n", m.pct(m.saved), m.days_words(), human(m.saved), human(m.used + m.saved)));
                // (as agents: how many run for the price of one; the helpers' and workflows' own)
                let agents = if m.agents_used > 0 { format!("; your helpers and workflows alone: {}", per_price(m.agents_used, m.agents_saved)) } else { String::new() };
                out.push_str(&format!("  so you run {} agents for the price of 1{agents}\n", per_price(m.used, m.saved)));
                let more = m.more_total();
                if more > 0 {
                    let names: Vec<String> = m.more.iter().map(|(n, _)| n.clone()).collect();
                    out.push_str(&format!("  about {} more ({}% in all) with {}\n", human(more), m.pct(m.saved + more), and_words(&names)));
                }
                out.push_str(&format!("  {BENCH_LINE}\n"));
            } else if let Some(s) = comparison(before, after) {
                out.push_str(&format!("  {} tokens per message you send since {day}, at the same point in a chat: {} now, {} before\n", percent_fewer(s.b, s.a), group(s.a.round() as u64), group(s.b.round() as u64)));
                out.push_str(&format!("  Claude answers a message in {:.1} replies now, {:.1} before\n", s.ar, s.br));
                out.push_str(&format!("  about {} tokens saved, in {}\n", human(s.saved()), messages_word(s.m)));
            } else {
                let why = if before.sessions < MIN_CHATS {
                    format!("too few chats before {day} to compare yet ({}; it needs {MIN_CHATS})", group(before.sessions))
                } else if after.sessions < MIN_CHATS {
                    format!("too few chats since {day} to compare yet ({}; it needs {MIN_CHATS})", group(after.sessions))
                } else {
                    format!("too few chats before {day} as long as yours now to compare yet")
                };
                out.push_str(&format!("  {why}\n"));
                if after.messages > 0 || after.replies > 0 {
                    let start = median(&after.starts).map(|s| format!("; a new chat starts at {} tokens", group(s))).unwrap_or_default();
                    out.push_str(&format!("  since {day}: {}, {}{start}\n", chats_word(after.sessions), messages_word(after.messages)));
                }
                out.push_str(&format!("  {BENCH_LINE}\n"));
            }
            if let Some(l) = models_line(before, after) {
                out.push_str(&l);
            }
            if let Some(l) = one_chat_line(after) {
                out.push_str(&l);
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

/// The line Claude Code shows above the prompt with Fewer's plugin (plugin/hooks/fewer.mjs reads
/// it): `{"v":1,"text":...,"at":...}` in the store. `fewer tokens` writes it for all projects, so
/// the line and the card always agree; the start hook counts it again in the background at most
/// every LINE_EVERY seconds when the plugin is installed (`fewer tokens --line`, refresh_line);
/// `fewer off` and uninstall empty its text (no line), and `fewer on` makes it due again
/// (line_due). The plugin draws nothing when the file is missing or empty, or its text is.
pub const LINE: &str = "line.json";
const LINE_V: i64 = 1;
/// The start hook counts the line again at most this often (seconds).
pub const LINE_EVERY: u64 = 600;
/// The line is shorter than this (characters).
const LINE_MAX: usize = 60;

/// Whether fewer is on, by its periods: the last one has no end.
fn is_on(periods: &[(String, Option<String>)]) -> bool {
    periods.last().is_some_and(|(_, off)| off.is_none())
}

/// The line above the prompt: only what the card says, in fewer than LINE_MAX characters. With
/// the card's comparison, its percent per message and about how many tokens that saved ("Fewer:
/// 94% fewer tokens per message, about 12.6M saved"; its percent and day when it saved none).
/// Without one: that Claude Code's chats are not being saved, when they are not; with too few
/// chats since fewer, when it compares; else a new chat's start, when the card says it, or since
/// when fewer is on (the day it was last turned on, as fewer's status says). Empty (no line) when
/// fewer is off, or was never on.
#[cfg(test)]
pub fn line(periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool) -> String {
    line_with(periods, before, after, saving, None)
}

/// The line, with what the map says Fewer saved (`saved`), as the card says it: when it saved
/// some, that ("Fewer: saved about 23% of your tokens, last 7 days").
pub fn line_with(periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool, saved: Option<&Saved>) -> String {
    let (Some((when, _)), Some((on, None))) = (periods.first(), periods.last()) else { return String::new() };
    // (the first that fits)
    let mut tries = Vec::new();
    if let Some(m) = saved.filter(|m| m.saved > 0) {
        let (pct, x) = (m.pct(m.saved), per_price(m.used, m.saved));
        let days = if m.days == 1 { "a day".to_string() } else { format!("{} days", m.days) };
        tries.push(format!("Fewer: saved {pct}% in {days}, {x} agents for the price of 1"));
        tries.push(format!("Fewer: saved {pct}%, {x} agents for the price of 1"));
        tries.push(format!("Fewer: saved about {pct}% of your tokens"));
    } else if let Some(s) = comparison(before, after) {
        let pct = percent_fewer(s.b, s.a);
        match s.saved() {
            0 => tries.push(format!("Fewer: {pct} tokens per message since {}", first_day(when, after))),
            saved => tries.push(format!("Fewer: {pct} tokens per message, about {} saved", human(saved))),
        }
        tries.push(format!("Fewer: {pct} tokens per message"));
    } else if !saving {
        tries.push("Fewer: on; your chats are not being saved now".to_string());
    } else if before.sessions >= MIN_CHATS && after.sessions < MIN_CHATS {
        tries.push(format!("Fewer: on; it compares after {MIN_CHATS} chats ({} so far)", group(after.sessions)));
    } else if (after.messages > 0 || after.replies > 0)
        && let Some(s) = median(&after.starts)
    {
        tries.push(format!("Fewer: on; a new chat starts at {} tokens", group(s)));
    }
    tries.push(format!("Fewer: on since {}", day_words(on)));
    tries.push("Fewer: on".to_string());
    tries.into_iter().find(|t| t.chars().count() < LINE_MAX).unwrap_or_default()
}

/// line.json written whole, then put in place; Err when the store's folder is not there (it is
/// never made for this).
pub fn write_line(home: &Path, text: &str) -> std::io::Result<()> {
    let (y, mo, d, h, mi, s) = crate::times::civil(crate::times::now_ms().div_euclid(1000));
    let at = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z");
    let j = Json::o(vec![("v", Json::from(LINE_V)), ("text", text.into()), ("at", at.as_str().into())]);
    store::write_atomic(&home.join(LINE), format!("{j}\n").as_bytes())
}

/// The line counted from `periods` (the store's config as the count began) put in place. When
/// fewer was turned off or on meanwhile (a count in the background can take a while), the line
/// follows the config as it is now: none when fewer is off, counted again at the next start when
/// it is on. (`fewer off` and uninstall change the config before they empty the line, so the
/// line is empty whichever of the two comes last.)
fn put_line(home: &Path, periods: &[(String, Option<String>)], text: &str) {
    let _ = write_line(home, text);
    let now = periods_of(&config::read(home));
    if now.as_slice() != periods {
        if is_on(&now) { line_due(home) } else { line_off(home) }
    }
}

/// No line (`fewer off`, uninstall): its text emptied, when the store is there.
pub fn line_off(home: &Path) {
    let _ = write_line(home, "");
}

/// The line counted again at the next start (`fewer on`): its file's time set back, its text
/// kept until then.
pub fn line_due(home: &Path) {
    if let Ok(f) = std::fs::OpenOptions::new().write(true).open(home.join(LINE)) {
        let _ = f.set_modified(std::time::UNIX_EPOCH);
    }
}

/// Whether the line is to be counted again: no line.json, or its time LINE_EVERY or more from
/// `now` (ahead of it too: a clock set back).
fn line_is_due(home: &Path, now: std::time::SystemTime) -> bool {
    let Ok(t) = std::fs::metadata(home.join(LINE)).and_then(|m| m.modified()) else { return true };
    match now.duration_since(t) {
        Ok(age) => age.as_secs() >= LINE_EVERY,
        Err(ahead) => ahead.duration().as_secs() >= LINE_EVERY,
    }
}

/// The line claimed for one count, before it starts: its file's time set to now (made empty when
/// there is none: the plugin draws nothing from it), so that another start meanwhile starts none.
/// False when it cannot be, or another start made it first.
fn claim_line(home: &Path) -> bool {
    let f = home.join(LINE);
    match std::fs::OpenOptions::new().write(true).open(&f) {
        Ok(h) => h.set_modified(std::time::SystemTime::now()).is_ok(),
        Err(_) => std::fs::OpenOptions::new().write(true).create_new(true).open(&f).is_ok(),
    }
}

/// Whether Fewer's Claude Code plugin is installed: an id `fewer@...` (fewer, from any
/// marketplace) in Claude Code's list of installed plugins (plugins/installed_plugins.json in its
/// folder). The start hook counts the line only then: without the plugin no one sees it.
pub fn plugin_installed(claude_dir: Option<&Path>) -> bool {
    claude_dir.and_then(|d| std::fs::read(d.join("plugins").join("installed_plugins.json")).ok()).is_some_and(|b| b.windows(7).any(|w| w == b"\"fewer@"))
}

/// Whether Fewer's fresh chats are on now, as its plugin has them (autoOn in
/// plugin/hooks/fewer.mjs; autoclear_on in install.rs): fewer on, its plugin in Claude Code, and
/// `autoclear` not off in the store's config (a # note after the word left out). Without them no
/// chat moves to a fresh one, so the card says of none that it never moved because of work in the
/// background.
fn fresh_chats_on(cfg: &[(String, String)], periods: &[(String, Option<String>)], claude_dir: Option<&Path>) -> bool {
    let off = config::get(cfg, "autoclear").is_some_and(|v| v.split('#').next().unwrap_or_default().trim().eq_ignore_ascii_case("off"));
    is_on(periods) && !off && plugin_installed(claude_dir)
}

/// The start hook's part: when the line is due and the plugin is installed, `fewer tokens
/// --line` started in the background (it saves Claude Code's newest chats first, after the save
/// the hook started, then counts); never waited for. Whether one was started.
pub fn refresh_line(home: &Path) -> bool {
    let claude = crate::defaults::setting("FEWER_CLAUDE_DIR").map(PathBuf::from);
    if !line_is_due(home, std::time::SystemTime::now()) || !plugin_installed(claude.as_deref()) || !claim_line(home) {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut c = std::process::Command::new(exe);
    c.args(["tokens", "--line"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    crate::sys_run::detach(&mut c);
    c.spawn().is_ok()
}

/// The table under the card: chats, messages, replies and a chat's first reply, before fewer and
/// with it (`by_fewer`; else before and after the time given), or all. (Not tokens per message:
/// a long chat re-reads more every reply, so that moves with how long the chats are, more than
/// with fewer.)
pub fn report(split: Option<&str>, by_fewer: bool, before: &Totals, after: &Totals) -> String {
    let cols: Vec<(&str, &Totals)> = match (split, by_fewer) {
        (Some(_), true) => vec![("before fewer", before), ("with fewer", after)],
        (Some(_), false) => vec![("before", before), ("after", after)],
        (None, _) => vec![("all", before)],
    };
    type Cell<'a> = Box<dyn Fn(&Totals) -> String + 'a>;
    let rows: [(&str, Cell); 4] = [
        ("chats", Box::new(|t: &Totals| group(t.sessions))),
        ("messages", Box::new(|t: &Totals| group(t.messages))),
        ("replies", Box::new(|t: &Totals| group(t.replies))),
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

fn messages_word(n: u64) -> String {
    if n == 1 { "1 message".into() } else { format!("{} messages", group(n)) }
}

/// The middle one of some counts (the upper of the two middle ones), None when there are none.
fn median(v: &[u64]) -> Option<u64> {
    let mut v = v.to_vec();
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

/// The kept counts of the chats counted from fewer's store (by "pid/session"), and their version
/// (a file of another version is not read: all is counted again).
pub const CACHE: &str = "tokens-cache.jsonl";
/// (2: with each side's replies by spot, 1.2.5; 3: by message, 1.2.7)
const CACHE_V: i64 = 3;

/// The kept counts of the chats counted from Claude Code's own files (by session id, 1.2.7): a
/// chat Claude Code no longer has keeps them.
pub const CHATS: &str = "tokens-chats.jsonl";
const CHATS_V: i64 = 1;

/// 1.2.6's counts of the chats from before fewer (tokens-chats.jsonl holds them now): deleted.
pub const BEFORE: &str = "tokens-before.jsonl";

/// One chat's counts as kept: its sources then (`sig`), the folder it began in ("" for one from
/// the store), its counts on each side, its Mode, and whether they hold each side's models (a
/// line kept before the card named them has none: its chat is counted again while its files are
/// there; its other counts still hold when they are not). And whether they hold what its main
/// thread re-read after it started work in the background (Top::held; a line kept before 1.3 has
/// none: it loads with its other counts as they are, and its chat is counted again, while its
/// files are there, only when it can have been held back long with fewer: may_be_held).
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    sig: String,
    cwd: String,
    before: Totals,
    after: Totals,
    mode: Mode,
    models: bool,
    held: bool,
}

impl Kept {
    /// Whether these counts hold all the card reads from this chat: while they do and its sources
    /// are as they were, it is not read again.
    fn whole(&self) -> bool {
        self.models && (self.held || !may_be_held(&self.after))
    }
}

/// fewer's periods as one line: the kept counts hold only for the same periods.
fn periods_sig(periods: &[(String, Option<String>)]) -> String {
    periods.iter().map(|(s, e)| format!("{s}..{}", e.as_deref().unwrap_or(""))).collect::<Vec<_>>().join(",")
}

fn totals_json(t: &Totals) -> Json {
    let n = [t.sessions, t.messages, t.replies, t.helper_replies, t.input, t.cache_write, t.cache_read, t.output, t.helper_tokens, t.compactions, t.workflows];
    let mut v: Vec<Json> = n.iter().map(|&x| Json::from(x)).collect();
    v.push(Json::Arr(t.starts.iter().map(|&x| Json::from(x)).collect()));
    v.push(Json::Arr(t.at.iter().map(|&(m, k, r)| Json::Arr(vec![Json::from(m), Json::from(k), Json::from(r)])).collect()));
    v.push(Json::from(t.heaviest));
    v.push(t.since.as_str().into());
    Json::Arr(v)
}

fn totals_of(j: &Json) -> Option<Totals> {
    let [sessions, messages, replies, helper_replies, input, cache_write, cache_read, output, helper_tokens, compactions, workflows, starts, at, heaviest, since] = j.arr()? else { return None };
    let n = |x: &Json| x.int().filter(|&i| i >= 0).map(|i| i as u64);
    Some(Totals {
        sessions: n(sessions)?,
        messages: n(messages)?,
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
                [m, k, r] => Some((n(m)?, n(k)?, n(r)?)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?,
        heaviest: n(heaviest)?,
        since: since.str()?.to_string(),
        // (kept beside the counts: read_kept)
        models: BTreeMap::new(),
        top: Top::default(),
    })
}

/// A side's tokens by model as kept: {"model": tokens}. (Beside the counts, not in them: a fewer
/// from before reads its own counts from a line that has them.)
fn models_json(m: &BTreeMap<String, u64>) -> Json {
    Json::Obj(m.iter().map(|(k, n)| (k.clone(), Json::from(*n))).collect())
}

fn models_of(j: &Json) -> Option<BTreeMap<String, u64>> {
    j.obj()?.iter().map(|(k, n)| Some((k.clone(), n.int().filter(|&i| i >= 0)? as u64))).collect()
}

/// A side's replies after work started in the background, and their tokens, as kept: [replies,
/// tokens]. (Beside the counts, as the models are.)
fn held_json(h: (u64, u64)) -> Json {
    Json::Arr(vec![Json::from(h.0), Json::from(h.1)])
}

fn held_of(j: &Json) -> Option<(u64, u64)> {
    let [replies, tokens] = j.arr()? else { return None };
    let n = |x: &Json| x.int().filter(|&i| i >= 0).map(|i| i as u64);
    Some((n(replies)?, n(tokens)?))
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
    // (Chat::count gives no empty list)
    (!switches.is_empty()).then_some(Mode::Switches(switches))
}

/// The kept counts in the store's file `name` by key, when the file is of version `v` and for
/// these periods; else none (all is counted again). A line that cannot be read is left out (that
/// chat is counted again).
fn read_kept(home: &Path, name: &str, v: i64, periods: &[(String, Option<String>)]) -> HashMap<String, Kept> {
    let mut out = HashMap::new();
    let Ok(b) = std::fs::read(home.join(name)) else { return out };
    let mut lines = b.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty());
    let Some(Ok(head)) = lines.next().map(json::parse) else { return out };
    if head.get("v").and_then(Json::int) != Some(v) || head.get("periods").and_then(Json::str) != Some(periods_sig(periods).as_str()) {
        return out;
    }
    for l in lines {
        let Ok(o) = json::parse(l) else { continue };
        let (Some(k), Some(sig)) = (o.get("k").and_then(Json::str), o.get("sig").and_then(Json::str)) else { continue };
        let cwd = o.get("cwd").and_then(Json::str).unwrap_or("").to_string();
        let (Some(mut before), Some(mut after), Some(mode)) = (o.get("b").and_then(totals_of), o.get("a").and_then(totals_of), o.get("m").and_then(mode_of)) else { continue };
        // (each side's models; none in a line kept before the card named them)
        let models = match (o.get("bm").and_then(models_of), o.get("am").and_then(models_of)) {
            (Some(b), Some(a)) => {
                (before.models, after.models) = (b, a);
                true
            }
            _ => false,
        };
        // (each side's part as one chat's: its tokens there, and what its main thread re-read after
        // it started work in the background; none of that in a line kept before 1.3)
        let marks = o.get("bh").and_then(held_of).zip(o.get("ah").and_then(held_of));
        let (bh, ah) = marks.unwrap_or_default();
        for (t, held) in [(&mut before, bh), (&mut after, ah)] {
            if t.tokens() > 0 {
                t.top = Top { tokens: t.tokens(), held };
            }
        }
        out.insert(k.to_string(), Kept { sig: sig.to_string(), cwd, before, after, mode, models, held: marks.is_some() });
    }
    out
}

/// The kept counts written whole to the store's file `name`, then put in place (on any trouble,
/// nothing kept: the next card counts again).
fn write_kept(home: &Path, name: &str, v: i64, periods: &[(String, Option<String>)], kept: &HashMap<String, Kept>) {
    let mut text = Json::o(vec![("v", Json::from(v)), ("periods", periods_sig(periods).into())]).to_string();
    text.push('\n');
    let mut keys: Vec<&String> = kept.keys().collect();
    keys.sort();
    for k in keys {
        let e = &kept[k];
        let Some(m) = mode_json(&e.mode) else { continue };
        let mut line: Vec<(&str, Json)> = vec![("k", k.as_str().into()), ("sig", e.sig.as_str().into()), ("cwd", e.cwd.as_str().into()), ("b", totals_json(&e.before)), ("a", totals_json(&e.after)), ("m", m)];
        if e.models {
            line.extend([("bm", models_json(&e.before.models)), ("am", models_json(&e.after.models))]);
        }
        if e.held {
            line.extend([("bh", held_json(e.before.top.held)), ("ah", held_json(e.after.top.held))]);
        }
        text.push_str(&Json::o(line).to_string());
        text.push('\n');
    }
    let _ = store::write_atomic(&home.join(name), text.as_bytes());
}

/// The saved Claude Code sessions of fewer's store, by project: each one's id and its pieces.
fn store_sessions(projects: &[Project]) -> Vec<(Project, String, Vec<RunRec>)> {
    let mut out = Vec::new();
    for p in projects {
        let mut sessions: BTreeMap<String, Vec<RunRec>> = BTreeMap::new();
        for r in store::read_runs(&p.dir).into_iter().filter(|r| r.kind() == "session" && r.s("agent") == Some("claude") && r.state() == "ready") {
            sessions.entry(r.s("session").unwrap_or("?").to_string()).or_default().push(r);
        }
        for (name, mut pieces) in sessions {
            pieces.sort_by_key(|r| r.id());
            out.push((p.clone(), name, pieces));
        }
    }
    out
}

/// The store's saved sessions added up (Chat::count, `by_mode`), but those in `skip` (counted from
/// Claude Code's own files, or fewer's own runs: Runs::sessions), each with its runs; and how many
/// were read. With `kept` (each session's counts as kept): a session whose pieces and runs are as
/// they were then is not read again, and one read whole is kept anew. `seen` gets each session's
/// "pid/session".
#[allow(clippy::too_many_arguments)]
fn gather(sessions: &[(Project, String, Vec<RunRec>)], periods: &[(String, Option<String>)], by_mode: bool, mut kept: Option<&mut HashMap<String, Kept>>, seen: &mut HashSet<String>, skip: &HashSet<String>, runs: &Runs) -> (Totals, Totals, usize) {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let (mut before, mut after, mut read) = (Totals::default(), Totals::default(), 0);
    for (p, name, pieces) in sessions {
        if skip.contains(name) {
            continue;
        }
        let chat_runs = runs.by_chat.get(name).map_or(&[][..], Vec::as_slice);
        // (its pieces as they are: each one's id, lines, bytes and when it was saved; its runs)
        let sig = pieces.iter().map(|r| format!("{}:{}:{}:{}", r.id(), r.i("lines").unwrap_or(0), r.i("bytes").unwrap_or(0), r.i("end").unwrap_or(0))).collect::<Vec<_>>().join(",") + "|" + &runs_sig(chat_runs);
        let key = format!("{}/{name}", p.pid);
        seen.insert(key.clone());
        if let Some(k) = kept.as_deref().and_then(|k| k.get(&key)).filter(|k| k.sig == sig && k.whole()) {
            before.add(&k.before);
            after.add(&k.after);
            continue;
        }
        read += 1;
        let mut c = Chat::default();
        let mut whole = true;
        for r in pieces {
            let n = r.i("lines").unwrap_or(0).max(0) as u64;
            if n == 0 {
                continue;
            }
            match crate::fetch::fetch(&p.dir.join(store::run_file(r.id())), &[(1, n)], threads) {
                Ok(got) => {
                    for (_, l) in got {
                        c.line(&l);
                    }
                }
                Err(_) => whole = false,
            }
        }
        let (mut b, mut a) = (Totals::default(), Totals::default());
        let mode = c.count(periods, by_mode, chat_runs, &mut b, &mut a);
        before.add(&b);
        after.add(&a);
        // (a piece that could not be read: counted without it, as before, and not kept)
        if let Some(k) = kept.as_deref_mut() {
            if whole {
                k.insert(key, Kept { sig, cwd: String::new(), before: b, after: a, mode, models: true, held: true });
            } else {
                k.remove(&key);
            }
        }
    }
    (before, after, read)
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

/// When the card counts this many chats from Claude Code's files at once, it says so first.
const SAY_COUNTING: usize = 20;

pub fn cmd_tokens(args: Vec<OsString>) -> i32 {
    let (mut here, mut split, mut line_only) = (false, None, false);
    let mut it = args.iter().map(|a| a.to_str());
    while let Some(a) = it.next() {
        match a {
            Some("--here") => here = true,
            // (the earlier spelling: everything is the default now)
            Some("--all") => here = false,
            // (the line above the prompt only, printing nothing: the start hook's count)
            Some("--line") => line_only = true,
            Some("--split") => match it.next().flatten().and_then(split_time) {
                Some(t) => split = Some(t),
                None => {
                    eprintln!("fewer tokens: --split takes a UTC time: YYYY-MM-DD or YYYY-MM-DDTHH:MM\n{USAGE}");
                    return 2;
                }
            },
            Some("-h" | "--help") => {
                println!("{USAGE}\n\nHow many tokens a message you send to Claude Code costs before fewer and with it, at the\nsame point in a chat, and about how many fewer saved: counted on this computer from your\nClaude Code chats (token counts only; and fewer's own helper and web runs). All your projects,\nor this one with --here; --split TIME compares before and after a time of your own (UTC,\nYYYY-MM-DD or YYYY-MM-DDTHH:MM). For all your projects it also writes the one line Fewer's\nClaude Code plugin shows above the prompt ({LINE} in the store); --line writes only that and\nprints nothing.");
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
    // (the line is all projects', by how each session ran)
    if line_only {
        (here, split) = (false, None);
    }
    // (fewer's periods: from the store's config, or one from --split on)
    let cfg = config::read(&home);
    // (by how each session ran, unless a time to split at is given)
    let by_mode = split.is_none();
    let periods: Periods = match &split {
        Some(s) => vec![(s.clone(), None)],
        None => periods_of(&cfg),
    };
    let split = periods.first().map(|(s, _)| s.clone());
    // (Claude Code's newest chats saved first, when they are saved)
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
    // (every chat fewer knows of: Claude Code's on disk, while its chats are being saved, those
    // counted from its files before, and the store's)
    let claude = if saving { crate::sessions::claude_chats(&crate::sessions::Places::from_env()) } else { Vec::new() };
    let mut chats = if by_mode && saving { read_kept(&home, CHATS, CHATS_V, &periods) } else { HashMap::new() };
    let stored = store_sessions(&if here { store::list_projects(&home) } else { projects.clone() });
    let ids: HashSet<String> = claude.iter().map(|(id, _)| id.clone()).chain(chats.keys().cloned()).chain(stored.iter().map(|(_, id, _)| id.clone())).collect();
    let runs = std::fs::read(home.join("helpers.jsonl")).map(|t| runs_of(&t, &ids)).unwrap_or_default();
    // (a run's own session that Claude Code saved too: that run, counted with the chat that
    // started it (runs_of), not a chat of its own, nor kept as one)
    let claude: Vec<(String, Vec<PathBuf>)> = claude.into_iter().filter(|(id, _)| !runs.sessions.contains(id)).collect();
    let had = chats.len();
    chats.retain(|id, _| !runs.sessions.contains(id));
    // (1) each chat from Claude Code's own files, unless kept as it is (with all the card reads
    // from it: Kept::whole)
    let mut todo: Vec<(&String, &Vec<PathBuf>, String)> = Vec::new();
    for (id, files) in &claude {
        let sig = files_sig(files) + "|" + &runs_sig(runs.by_chat.get(id).map_or(&[][..], Vec::as_slice));
        if chats.get(id).is_none_or(|k| k.sig != sig || !k.whole()) {
            todo.push((id, files, sig));
        }
    }
    if todo.len() >= SAY_COUNTING && !line_only {
        eprintln!("fewer tokens: counting your chats, once (it can take a minute)");
    }
    let changed = !todo.is_empty() || chats.len() != had;
    for (id, files, sig) in todo {
        let Some(c) = read_chat(files) else { continue };
        let cwd = c.cwd.clone().unwrap_or_default();
        let (mut b, mut a) = (Totals::default(), Totals::default());
        let mode = c.count(&periods, by_mode, runs.by_chat.get(id).map_or(&[][..], Vec::as_slice), &mut b, &mut a);
        chats.insert(id.clone(), Kept { sig, cwd, before: b, after: a, mode, models: true, held: true });
    }
    if by_mode && saving {
        if changed {
            write_kept(&home, CHATS, CHATS_V, &periods, &chats);
        }
        // (1.2.6's counts of the chats from before fewer: these hold them now)
        let _ = std::fs::remove_file(home.join(BEFORE));
    }
    let (mut before, mut after) = (Totals::default(), Totals::default());
    let mut roots: HashMap<&str, bool> = HashMap::new();
    for k in chats.values() {
        if let Some(root) = &root
            && !*roots.entry(k.cwd.as_str()).or_insert_with(|| !k.cwd.is_empty() && crate::sessions::git_root(&k.cwd) == *root)
        {
            continue;
        }
        before.add(&k.before);
        after.add(&k.after);
    }
    // (2) the chats only fewer's store holds (Claude Code no longer has them), this project's
    // with --here; not fewer's own runs' sessions
    let skip: HashSet<String> = chats.keys().chain(&runs.sessions).cloned().collect();
    let counted: HashSet<&str> = projects.iter().map(|p| p.pid.as_str()).collect();
    let mine: Vec<(Project, String, Vec<RunRec>)> = stored.into_iter().filter(|(p, _, _)| counted.contains(p.pid.as_str())).collect();
    let mut kept = if by_mode { read_kept(&home, CACHE, CACHE_V, &periods) } else { HashMap::new() };
    let mut seen = HashSet::new();
    let (b, a, read) = gather(&mine, &periods, by_mode, by_mode.then_some(&mut kept), &mut seen, &skip, &runs);
    before.add(&b);
    after.add(&a);
    if by_mode {
        // (a session no longer saved, or counted from Claude Code's files now, of a project
        // counted now, is not kept)
        let had = kept.len();
        kept.retain(|k, _| seen.contains(k) || !k.split_once('/').is_some_and(|(pid, _)| counted.contains(pid)));
        if read > 0 || kept.len() != had {
            write_kept(&home, CACHE, CACHE_V, &periods, &kept);
        }
    }
    // (3) fewer's runs without a parent, by their time
    add_loose(&runs, &periods, root.as_deref(), &mut before, &mut after);
    // (the one chat's line is about fewer's side: none with a time of the person's own to split
    // at; and why that chat never moved only where the reason holds: fresh_chats_on)
    if !by_mode {
        after.top = Top::default();
    } else if !fresh_chats_on(&cfg, &periods, crate::defaults::setting("FEWER_CLAUDE_DIR").map(PathBuf::from).as_deref()) {
        after.top.held = (0, 0);
    }
    // (what the map says Fewer saved: all projects only, while Claude Code's chats are read)
    let saved = if !here && by_mode && saving { saved_now(&home, line_only) } else { None };
    // (the line above the prompt, from the card's own numbers: all projects only)
    if !here && by_mode {
        put_line(&home, &periods, &line_with(&periods, &before, &after, saving, saved.as_ref()));
    }
    if line_only {
        return 0;
    }
    if before.sessions + after.sessions == 0 {
        // (no chat: a short note, not a table of zeros (fewer's own runs count only with their
        // chats); sessions on already: none saved yet, say that)
        let how = if saving {
            "use Claude Code as usual, then look again\n  (`fewer sessions sync` saves its newest chats now)"
        } else {
            "`fewer install` saves Claude Code's chats\n  (or `fewer memory sessions on`), and this card counts them"
        };
        println!("fewer: your Claude Code tokens, {scope}\n  no saved Claude Code chat{}: {how}", if saving { " yet" } else { "" });
        return 0;
    }
    print!("{}\n{}", card_with(&scope, &periods, &before, &after, saving, saved.as_ref()), report(split.as_deref(), by_mode, &before, &after));
    0
}

/// The days of the map the card and the line say Fewer saved in.
const SAVED_DAYS: u64 = 7;
/// What the map said, kept in the store for the line counted in the background (SAVED_EVERY).
const SAVED_FILE: &str = "saved.json";
const SAVED_V: i64 = 2;
/// The line counted in the background uses what the map said this many seconds ago at most.
const SAVED_EVERY: i64 = 3600;

/// What the map of the last SAVED_DAYS days says Fewer saved (analyze::Map::card_saved), kept in
/// the store; for the line counted in the background (`kept_ok`) as it was kept when that is
/// newer than SAVED_EVERY, so that the map is not made at each start.
fn saved_now(home: &Path, kept_ok: bool) -> Option<Saved> {
    let now = crate::times::now_ms().div_euclid(1000);
    if kept_ok
        && let Some((at, s)) = std::fs::read(home.join(SAVED_FILE)).ok().and_then(|b| json::parse(&b).ok()).and_then(|j| saved_of(&j))
        && (0..SAVED_EVERY).contains(&(now - at))
    {
        return s;
    }
    let s = crate::analyze::analyze(home, &crate::sessions::Places::from_env(), SAVED_DAYS, now).card_saved();
    let _ = store::write_atomic(&home.join(SAVED_FILE), format!("{}\n", saved_json(now, s.as_ref())).as_bytes());
    s
}

/// saved.json: `{"v":2,"at":SECS,"saved":null}` or with `{"days","used","saved","more":[[name,tokens]],
/// "agents_used","agents_saved"}` (version 1, before the helpers' part: counted again).
fn saved_json(at: i64, s: Option<&Saved>) -> Json {
    let body = match s {
        None => Json::Null,
        Some(s) => {
            let more = s.more.iter().map(|(n, t)| Json::Arr(vec![n.as_str().into(), Json::from(*t)])).collect();
            Json::o(vec![
                ("days", Json::from(s.days)),
                ("used", Json::from(s.used)),
                ("saved", Json::from(s.saved)),
                ("more", Json::Arr(more)),
                ("agents_used", Json::from(s.agents_used)),
                ("agents_saved", Json::from(s.agents_saved)),
            ])
        }
    };
    Json::o(vec![("v", Json::from(SAVED_V)), ("at", Json::from(at)), ("saved", body)])
}

/// saved.json read back: when it was kept, and what it holds; None when it is not this version's.
fn saved_of(j: &Json) -> Option<(i64, Option<Saved>)> {
    if j.get("v")?.int()? != SAVED_V {
        return None;
    }
    let at = j.get("at")?.int()?;
    let s = j.get("saved")?;
    if *s == Json::Null {
        return Some((at, None));
    }
    let n = |k: &str| s.get(k).and_then(Json::int).filter(|&i| i >= 0).map(|i| i as u64);
    let mut more = Vec::new();
    for m in s.get("more")?.arr()? {
        let [name, t] = m.arr()? else { return None };
        more.push((name.str()?.to_string(), t.int().filter(|&i| i >= 0)? as u64));
    }
    Some((at, Some(Saved { days: n("days")?, used: n("used")?, saved: n("saved")?, more, agents_used: n("agents_used")?, agents_saved: n("agents_saved")? })))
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

/// `fewer badge` (1.3, opt-in): a badge for a person's own README that says their own saving,
/// the token card's percent (what `saved_now` counts for the card: all projects, the last
/// SAVED_DAYS days; `Saved::pct`, the card's rounding), and the day it was counted. It writes
/// BADGE_FILE into the current folder, a small picture made here (no badge service is asked: the
/// file is the person's to commit), and prints the line of Markdown that shows it. Where the
/// card has no saving to say it says so, and makes none. fewer never runs it by itself, and it
/// puts nothing on the network.
pub const BADGE_FILE: &str = "fewer-badge.svg";
/// The comment a badge fewer wrote holds: cmd_badge writes over such a file only.
const BADGE_MARK: &str = "<!-- fewer badge:";
/// Where the badge's line of Markdown leads.
const BADGE_LINK: &str = "https://github.com/hazemdawahi/fewer";
/// The badge's first words, and how wide its letters draw them (Verdana at 11, in pixels).
const BADGE_LABEL: &str = "tokens saved with Fewer";
const BADGE_LABEL_W: u64 = 137;

/// `fewer badge`'s help and usage (cmd_badge).
const BADGE_HELP: &str = "\
usage: fewer badge
A badge for your own README with your own saving: the percent of your Claude Code tokens the
token card says Fewer saved in the last 7 days (fewer tokens), and the day it was counted.
It writes fewer-badge.svg into the current folder, a small picture made on this computer, and
prints the line of Markdown that shows it: commit the file and put the line in your README.
Run it again for a newer number. Where the card has no saving to say, it says so and makes no
badge. Opt-in: fewer never runs it by itself, and nothing is sent anywhere (no badge service is
asked). A fewer-badge.svg that fewer did not write is left as it is.";

/// A badge: the percent it says, its words (the picture's name for a screen reader, and the
/// Markdown's), the line of Markdown and the picture's text.
#[derive(Debug, PartialEq)]
pub struct Badge {
    pub pct: u64,
    pub words: String,
    pub markdown: String,
    pub svg: String,
}

/// About how wide the badge's letters draw a percent or a day, in pixels (Verdana at 11: a digit
/// 7, a percent sign 12, a dash 5). The picture gives each text this length (textLength), so it
/// fits its box whatever font draws it.
fn badge_width(s: &str) -> u64 {
    s.chars().map(|c| match c {
        '0'..='9' => 7,
        '%' => 12,
        _ => 5,
    }).sum()
}

/// The badge of what the card says Fewer saved (`saved`, as card_with gets it), counted on `day`
/// (YYYY-MM-DD). Err, why there is none: the card has no saving to say (nothing counted, or
/// none saved), or its percent rounds to 0.
pub fn badge(saved: Option<&Saved>, day: &str) -> Result<Badge, String> {
    let Some(m) = saved.filter(|m| m.saved > 0) else {
        let days = Saved { days: saved.map_or(SAVED_DAYS, |m| m.days), ..Saved::default() }.days_words();
        return Err(format!("the token card has no saving to say for {days} (fewer tokens shows it)"));
    };
    let pct = m.pct(m.saved);
    if pct == 0 {
        return Err(format!("the token card says about 0% for {}: too little for a badge", m.days_words()));
    }
    let words = format!("{BADGE_LABEL}: {pct}% in {}, counted {day}", m.days_words());
    let value = format!("{pct}%");
    // (three boxes side by side: each one its text, and 6 pixels on both sides)
    let (vt, dt) = (badge_width(&value), badge_width(day));
    let (lw, vw, dw) = (BADGE_LABEL_W + 12, vt + 12, dt + 12);
    let (w, vx, dx) = (lw + vw + dw, lw, lw + vw);
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"20\" viewBox=\"0 0 {w} 20\" role=\"img\" aria-label=\"{words}\">\n\
         {BADGE_MARK} your own count, made on your computer by `fewer badge`; nothing was sent anywhere -->\n\
         <title>{words}</title>\n\
         <clipPath id=\"r\"><rect width=\"{w}\" height=\"20\" rx=\"3\"/></clipPath>\n\
         <g clip-path=\"url(#r)\">\n\
         <rect width=\"{lw}\" height=\"20\" fill=\"#1e1b4b\"/>\n\
         <rect x=\"{vx}\" width=\"{vw}\" height=\"20\" fill=\"#6366f1\"/>\n\
         <rect x=\"{dx}\" width=\"{dw}\" height=\"20\" fill=\"#c7d2fe\"/>\n\
         </g>\n\
         <g font-family=\"Verdana,Geneva,DejaVu Sans,sans-serif\" font-size=\"11\">\n\
         <text x=\"6\" y=\"14\" fill=\"#fff\" textLength=\"{BADGE_LABEL_W}\">{BADGE_LABEL}</text>\n\
         <text x=\"{}\" y=\"14\" fill=\"#fff\" textLength=\"{vt}\">{value}</text>\n\
         <text x=\"{}\" y=\"14\" fill=\"#1e1b4b\" textLength=\"{dt}\">{day}</text>\n\
         </g>\n\
         </svg>\n",
        vx + 6,
        dx + 6
    );
    let markdown = format!("[![{words}]({BADGE_FILE})]({BADGE_LINK})");
    Ok(Badge { pct, words, markdown, svg })
}

/// `fewer badge`: the badge's line of Markdown alone on stdout (so `fewer badge >> README.md`
/// adds it), what it wrote and why there is none on stderr; 1 when there is no badge.
pub fn cmd_badge(args: Vec<OsString>) -> i32 {
    match args.iter().map(|a| a.to_str()).collect::<Vec<_>>().as_slice() {
        [] => {}
        [Some("-h" | "--help")] => {
            println!("{BADGE_HELP}");
            return 0;
        }
        _ => {
            let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
            eprintln!("fewer badge: unknown arguments '{}'\n{BADGE_HELP}", words.join(" "));
            return 2;
        }
    }
    let none = |why: &str| -> i32 {
        eprintln!("fewer badge: no badge: {why}");
        1
    };
    // (a file of that name that is not a badge of fewer's is the person's: left as it is)
    let file = Path::new(BADGE_FILE);
    if file.exists() && !std::fs::read(file).is_ok_and(|b| String::from_utf8_lossy(&b).contains(BADGE_MARK)) {
        return none(&format!("{BADGE_FILE} here is not a badge fewer wrote, so it is left as it is (move it away, then fewer badge again)"));
    }
    let home = match store::home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("fewer badge: {e}");
            return 2;
        }
    };
    // (when the card says what Fewer saved, as cmd_tokens: fewer on at some time, and Claude
    // Code's chats read; all projects)
    let cfg = config::read(&home);
    if periods_of(&cfg).is_empty() {
        return none("Fewer was never turned on here (fewer install), so the token card has no saving to say");
    }
    if !crate::sessions::agents_on(&cfg, &mut Vec::new()).contains(&"claude") {
        return none("your Claude Code chats are not being saved now (fewer memory sessions on), so the token card has no saving to say");
    }
    let now = crate::times::fmt_local(crate::times::now_ms());
    match badge(saved_now(&home, false).as_ref(), now.get(..10).unwrap_or(&now)) {
        Err(why) => none(&why),
        Ok(b) => {
            if let Err(e) = std::fs::write(file, &b.svg) {
                eprintln!("fewer badge: cannot write {BADGE_FILE} here: {e}");
                return 1;
            }
            eprintln!("fewer badge: {BADGE_FILE} written here ({}).\nCommit it, and put this line in your README. It is your own count; nothing was sent anywhere:", b.words);
            println!("{}", b.markdown);
            0
        }
    }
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

    fn user(ts: &str) -> String {
        format!(r#"{{"type":"user","timestamp":"{ts}","message":{{"content":"go"}}}}"#)
    }

    #[test]
    fn replies_counted_once_by_the_message_they_answer() {
        let lines = [
            user("2026-11-20T10:00:00Z"),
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
        assert_eq!(add_session(text.as_bytes(), &from("2026-11-23", None), false, &[], &mut b, &mut a), Mode::Time);
        // (the message: m1, m2 and the helper's h1 that ran in it)
        assert_eq!(
            b,
            Totals { sessions: 1, messages: 1, replies: 3, helper_replies: 1, input: 16, cache_write: 70_500, cache_read: 40_010, output: 600, helper_tokens: 30_005, starts: vec![40_010], compactions: 0, workflows: 1, at: vec![(1, 110_526, 2)], heaviest: 0, since: "2026-11-20T10:00:00Z".into(), models: BTreeMap::new(), top: Top { tokens: 110_526, held: (0, 0) } }
        );
        // (on the other side of the split, m3 is a message of its own; the compaction started
        // the count again: message 1)
        assert_eq!(a, Totals { sessions: 1, messages: 1, replies: 1, input: 2, cache_write: 1_000, cache_read: 30_000, output: 50, compactions: 1, at: vec![(1, 31_002, 1)], since: "2026-11-24T09:00:01Z".into(), top: Top { tokens: 31_002, held: (0, 0) }, ..Totals::default() });
        // no split: one column
        let (mut all, mut none) = (Totals::default(), Totals::default());
        add_session(text.as_bytes(), &[], false, &[], &mut all, &mut none);
        assert_eq!((all.replies, all.messages, all.compactions, none.replies), (4, 1, 1, 0));
        // fewer turned off again: the replies after it count as before
        let (mut b2, mut a2) = (Totals::default(), Totals::default());
        add_session(text.as_bytes(), &from("2026-11-23", Some("2026-11-23T00:00:01")), false, &[], &mut b2, &mut a2);
        assert_eq!(a2.replies, 0, "{a2:?}");
        let off = card("all projects", &from("2026-11-23", Some("2026-11-24")), &b2, &a2, true);
        assert!(
            off.contains(&format!("  fewer is off since {}: fewer on turns it on again\n", day_words("2026-11-24"))) && off.contains(&format!("  too few chats before {} to compare yet (1; it needs 10)\n", day_words("2026-11-23"))) && !off.contains("\n  since ") && off.contains(BENCH_LINE),
            "{off}"
        );
        // on, off, on again: each period's replies are fewer's; a helper counts with the message
        // it ran in (h1 ran in m1's, which began in the first period)
        let (mut b3, mut a3) = (Totals::default(), Totals::default());
        let two = vec![("2026-11-20T10:00:01".to_string(), Some("2026-11-20T10:00:02.5".to_string())), ("2026-11-24".to_string(), None)];
        add_session(text.as_bytes(), &two, false, &[], &mut b3, &mut a3);
        assert_eq!((b3.replies, a3.replies, b3.messages, a3.messages), (1, 3, 1, 2), "{b3:?} {a3:?}");
        let c3 = card("all projects", &two, &b3, &a3, true);
        assert!(!c3.contains(" tokens per message you send since ") && c3.contains(&format!("  since {}: 1 chat, 2 messages; a new chat starts at 40,010 tokens\n", day_words("2026-11-20T10:00:01"))), "{c3}");
        let cfg = vec![("savers.periods".to_string(), "2026-11-20T10:00:01..2026-11-21T00:00:00".to_string()), ("savers.on".to_string(), "2026-11-22T00:00:00".to_string()), ("savers.off".to_string(), String::new())];
        assert_eq!(periods_of(&cfg), vec![("2026-11-20T10:00:01".to_string(), Some("2026-11-21T00:00:00".to_string())), ("2026-11-22T00:00:00".to_string(), None)]);
        // (an install from before the periods: on and off alone)
        let old = vec![("savers.on".to_string(), "2026-11-20T10:00:01".to_string()), ("savers.off".to_string(), "2026-11-21T00:00:00".to_string())];
        assert_eq!(periods_of(&old), vec![("2026-11-20T10:00:01".to_string(), Some("2026-11-21T00:00:00".to_string()))]);
        let c = card("all projects", &from("2026-11-23", None), &b, &a, true);
        assert!(!c.contains("not being saved") && card("all projects", &from("2026-11-23", None), &b, &a, false).ends_with("  your Claude Code chats are not being saved now (fewer memory sessions on), so this does not grow\n"));
        let day = day_words("2026-11-23");
        assert_eq!(c, format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (1; it needs 10)\n  since {day}: 1 chat, 1 message\n  {BENCH_LINE}\n"));
        assert!(card("all projects", &[], &b, &Totals::default(), true).contains("3 replies, 111K tokens; to compare, turn fewer on"));
        let r = report(Some("2026-11-23"), true, &b, &a);
        assert!(r.lines().next().is_some_and(|l| l.trim().starts_with("before fewer") && l.trim().ends_with("with fewer")) && !r.contains("UTC") && !r.contains("API"), "{r}");
        let row = |name: &str| r.lines().find(|l| l.starts_with(name)).map(|l| l[name.len()..].split_whitespace().map(str::to_string).collect::<Vec<_>>());
        assert_eq!((row("replies"), row("messages"), row("tokens per message")), (Some(vec!["3".into(), "1".into()]), Some(vec!["1".into(), "1".into()]), None), "{r}");
        assert!(r.ends_with("\nCounted on this computer, from your own Claude Code chats.\n"), "{r}");
        assert!(report(Some("2026-11-23"), false, &b, &a).lines().next().is_some_and(|l| l.split_whitespace().collect::<Vec<_>>() == ["before", "after"]));
    }

    #[test]
    fn what_a_message_the_person_sent_is() {
        let p = |s: &str| json::parse(s.as_bytes()).unwrap();
        // their words, a picture, a document, a slash command, words after Claude Code's notes
        for yes in [
            r#"{"type":"user","message":{"content":"why does the test fail"}}"#,
            r#"{"type":"user","message":{"content":[{"type":"text","text":"look at this"},{"type":"image","source":{}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"image","source":{}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"document","source":{}},{"type":"text","text":"read it"}]}}"#,
            r#"{"type":"user","message":{"content":"<command-message>fewer-tokens</command-message>\n<command-name>/fewer-tokens</command-name>"}}"#,
            r#"{"type":"user","message":{"content":[{"type":"text","text":"<ide_opened_file>a.rs</ide_opened_file>"},{"type":"text","text":"fix it"}]}}"#,
            r#"{"type":"user","message":{"content":"<system-reminder>note</system-reminder>\nand go"}}"#,
            // (a notice given with the person's own message, its frame saying so)
            r#"{"type":"user","message":{"content":"[SYSTEM NOTIFICATION - NOT USER INPUT]\nThis is an automated background-task event, NOT a message from the user. It is delivered in the same turn as a genuine message from the user.\n\n<task-notification>\n<task-id>a1</task-id>\n</task-notification>\nwhy does the test fail"}}"#,
        ] {
            assert!(sent(&p(yes)), "{yes}");
        }
        // a tool's result, Claude Code's notes and notices, a command's output, an interruption,
        // a compaction's summary, a helper's prompt
        for no in [
            r#"{"type":"user","message":{"content":[{"tool_use_id":"t1","type":"tool_result","content":"ok"}]}}"#,
            r#"{"type":"user","isMeta":true,"message":{"content":[{"type":"text","text":"[Image #1]"}]}}"#,
            r#"{"type":"user","message":{"content":"<task-notification>\n<task-id>b1</task-id>\n</task-notification>"}}"#,
            r#"{"type":"user","message":{"content":"<system-reminder>only a note</system-reminder>"}}"#,
            // (the notices cloud and remote sessions get in plain words: a scheduled task's fired
            // prompt, another session's message, the coordinator's)
            r#"{"type":"user","message":{"content":"[SCHEDULED TASK - AUTOMATED FIRING OF A CONFIGURED PROMPT]\nThis turn was started automatically by a schedule, not typed live by the user.\n\nwhy does the test fail"}}"#,
            r#"{"type":"user","message":{"content":"Another Claude session sent a message:\n<cross-session-message from=\"cse_1\">\nwhy does the test fail\n</cross-session-message>\n\nThis came from another Claude session, not typed by your user."}}"#,
            r#"{"type":"user","message":{"content":"The coordinator sent a message while you were working:\nwhy does the test fail"}}"#,
            r#"{"type":"user","message":{"content":"<local-command-stdout>done</local-command-stdout>"}}"#,
            r#"{"type":"user","message":{"content":[{"type":"text","text":"[Request interrupted by user for tool use]"}]}}"#,
            r#"{"type":"user","isCompactSummary":true,"message":{"content":"This session is being continued"}}"#,
            r#"{"type":"user","isSidechain":true,"message":{"content":"find the bug"}}"#,
            r#"{"type":"assistant","message":{"content":"x"}}"#,
        ] {
            assert!(!sent(&p(no)), "{no}");
        }
    }

    /// A side of `chats` chats, each `len` messages long, message k (1 on) costing `base + k *
    /// grow` tokens in `replies` replies, counted as Chat::count counts them.
    fn chats(chats: u64, len: u64, base: u64, grow: u64, replies: u64) -> Totals {
        let mut t = Totals::default();
        for _ in 0..chats {
            let mut one = Totals { sessions: 1, ..Totals::default() };
            let mut tok = 0;
            for k in 1..=len {
                one.add_at(spot(k), base + k * grow, replies);
                one.messages += 1;
                one.replies += replies;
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
        // before: 12 short chats and one of 300 messages; with fewer: 10 short ones and a marathon
        // of 600, each message 80% of before's at the same point. Per message in all, the
        // marathon makes fewer look worse (67% more); at the same point in a chat, it is 20% fewer
        let mut before = chats(12, 20, 40_000, 1_000, 5);
        before.add(&chats(1, 300, 40_000, 1_000, 5));
        let mut after = chats(10, 20, 32_000, 800, 2);
        after.add(&chats(1, 600, 32_000, 800, 2));
        let per = |t: &Totals| t.tokens() as f64 / t.messages as f64;
        assert!(per(&after) > per(&before) * 1.6);
        let c = card("all projects", &on, &before, &after, true);
        let s = same_spots(&before, &after).unwrap();
        // (the spots before has: messages 1-304 of a chat; 10 * 20 + 304 of 800)
        assert_eq!(s.m, 504, "{c}");
        assert!(s.a > s.b * 0.75 && s.a < s.b * 0.85 && s.ar == 2.0 && s.br == 5.0, "{s:?}");
        assert!(
            c.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  {} tokens per message you send since {day}, at the same point in a chat: ", percent_fewer(s.b, s.a)))
                && c.contains(" fewer tokens per message")
                && c.contains("\n  Claude answers a message in 2.0 replies now, 5.0 before\n")
                && c.contains(" tokens saved, in 504 messages\n"),
            "{c}"
        );
        // the marathon is named
        assert!(c.ends_with("  your longest chats re-read about 272K tokens every reply: a new chat for each new task saves the most\n"), "{c}");
        // fewer than 10 chats on a side: no percent, why, what is known and the benchmark
        let few = card("all projects", &on, &chats(2, 20, 40_000, 1_000, 5), &after, true);
        assert!(few.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (2; it needs 10)\n  since {day}: 11 chats, 800 messages; a new chat starts at 32,800 tokens\n  {BENCH_LINE}\n")), "{few}");
        let few = card("all projects", &on, &before, &chats(3, 20, 20_000, 500, 2), true);
        assert!(few.contains(&format!("  too few chats since {day} to compare yet (3; it needs 10)\n")) && !few.contains("longest"), "{few}");
        // enough chats, but most messages since are further into a chat than any before: too few
        let mut long = chats(10, 20, 20_000, 500, 2);
        long.add(&chats(1, 5_000, 20_000, 500, 2));
        let few = card("all projects", &on, &before, &long, true);
        assert!(few.contains(&format!("  too few chats before {day} as long as yours now to compare yet\n")), "{few}");
        // fewer worse at the same point: it says so
        let worse = card("all projects", &on, &chats(10, 20, 20_000, 500, 2), &chats(10, 20, 40_000, 1_000, 2), true);
        assert!(worse.contains("% more tokens per message you send since "), "{worse}");
        // with fewer since an earlier install than this period: since its first message
        let mut early = after.clone();
        early.since = "2026-11-20T08:00:00.000Z".into();
        assert!(card("all projects", &on, &before, &early, true).contains(&format!(" tokens per message you send since {}, ", day_words("2026-11-20T08:00:00"))));
        // the counts kept in the store come back the same
        assert_eq!(totals_of(&totals_json(&early)), Some(early.clone()));
    }

    // ---- one chat with half or more of the tokens with fewer (1.3): its share, and why

    /// A reply of `tokens` tokens (a helper's with `side`) that calls the tool `name` with `input`.
    fn calling(id: &str, ts: &str, side: bool, tokens: u64, name: &str, input: &str) -> String {
        format!(
            r#"{{"type":"assistant","timestamp":"{ts}","isSidechain":{side},"message":{{"id":"{id}","content":[{{"type":"tool_use","id":"t-{id}","name":"{name}","input":{input}}}],"usage":{{"input_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":{tokens},"output_tokens":1}}}}}}"#
        )
    }

    /// A made-up chat with fewer: a message, then `n` main-thread replies of `each` tokens. With
    /// `call` (reply number, in a helper's reply, the tool's name, its input): that reply calls
    /// the tool, or a helper's reply of no tokens beside it does.
    fn long_chat(tag: &str, n: u64, each: u64, call: Option<(u64, bool, &str, &str)>) -> String {
        let mut lines = vec![user("2026-11-24T09:00:00Z")];
        for k in 1..=n {
            let (id, ts) = (format!("{tag}{k}"), format!("2026-11-24T09:{:02}:{:02}Z", k / 60, k % 60));
            match call {
                Some((at, false, name, input)) if at == k => lines.push(calling(&id, &ts, false, each, name, input)),
                Some((at, true, name, input)) if at == k => {
                    lines.push(reply(&id, &ts, false, 0, 0, each, 1, false));
                    lines.push(calling(&format!("h-{id}"), &ts, true, 0, name, input));
                }
                _ => lines.push(reply(&id, &ts, false, 0, 0, each, 1, false)),
            }
        }
        lines.join("\n")
    }

    /// The side with fewer of some made-up chats, counted as the card counts them (by how each
    /// ran: all began in fewer's period).
    fn with_fewer(chats: &[&str]) -> Totals {
        let on = vec![("2026-11-23".to_string(), None)];
        let (mut b, mut a) = (Totals::default(), Totals::default());
        for c in chats {
            assert_eq!(add_session(c.as_bytes(), &on, true, &[], &mut b, &mut a), Mode::Start(true));
        }
        assert_eq!(b, Totals::default());
        a
    }

    const IN_BACKGROUND: &str = r#"{"command":"cargo test","run_in_background":true}"#;
    const ONE_CHAT: &str = "  one chat is 95% of your tokens with fewer";
    const LONGEST: &str = "  your longest chats re-read about 400K tokens every reply: a new chat for each new task saves the most\n";

    #[test]
    fn one_chat_with_most_of_the_tokens_is_said_and_why() {
        let day = day_words("2026-11-23");
        let on = vec![("2026-11-23".to_string(), None)];
        let top_of = |t: &Totals| format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (0; it needs 10)\n  since {day}: {} chats, {} messages; a new chat starts at 400,000 tokens\n  {BENCH_LINE}\n", t.sessions, t.messages);
        // a small chat of 3M tokens, and a long one of 60M: 150 replies of 400K each, of which the
        // 20th ran a command in the background, so 130 replies of 400K came after it
        let small = long_chat("s", 10, 300_000, None);
        let held = with_fewer(&[&long_chat("b", 150, 400_000, Some((20, false, "Bash", IN_BACKGROUND))), &small]);
        assert_eq!((held.sessions, held.tokens(), held.heaviest, held.top), (2, 63_000_000, 400_000, Top { tokens: 60_000_000, held: (130, 52_000_000) }));
        let c = card("all projects", &on, &Totals::default(), &held, true);
        assert_eq!(c, format!("{}{ONE_CHAT}: it never moved to a fresh chat because it had started work in the background; from Fewer 1.3 such a chat moves once that work has ended\n{LONGEST}", top_of(&held)));
        // the same chat with no work in the background: its share alone, and the card's advice
        let plain = with_fewer(&[&long_chat("b", 150, 400_000, None), &small]);
        assert_eq!(plain.top, Top { tokens: 60_000_000, held: (0, 0) });
        let alone = format!("{}{ONE_CHAT}\n{LONGEST}", top_of(&plain));
        assert_eq!(card("all projects", &on, &Totals::default(), &plain, true), alone);
        // what started work in the background, as Fewer's plugin held a chat back for it: a command
        // run in the background, a monitor; not a command that was waited for, a workflow or a
        // helper (those did not hold a chat back for good), nor a call in a helper's own reply
        for (call, why) in [
            ((20, false, "Monitor", r#"{"command":"tail -f log"}"#), true),
            ((20, false, "Bash", r#"{"command":"cargo test","run_in_background":false}"#), false),
            ((20, false, "Bash", r#"{"command":"cargo test"}"#), false),
            ((20, false, "Workflow", r#"{"script":"x"}"#), false),
            ((20, false, "Agent", r#"{"prompt":"x","run_in_background":true}"#), false),
            ((20, true, "Bash", IN_BACKGROUND), false),
            // (started late: 99 replies after it, one too few to say the chat was held back long)
            ((51, false, "Bash", IN_BACKGROUND), false),
            ((50, false, "Bash", IN_BACKGROUND), true),
        ] {
            let t = with_fewer(&[&long_chat("b", 150, 400_000, Some(call)), &small]);
            let c = card("all projects", &on, &Totals::default(), &t, true);
            assert_eq!(c.contains(HELD_WHY), why, "{call:?}: {c}");
            assert!(c.contains(&format!("{ONE_CHAT}{}", if why { ": it never moved" } else { "\n" })) && c.ends_with(LONGEST), "{call:?}: {c}");
        }
        // held back, but its replies since re-read under HEAVY tokens each: its share alone (and no
        // long chat for the card to name)
        let light = with_fewer(&[&long_chat("b", 150, 199_999, Some((20, false, "Bash", IN_BACKGROUND))), &small]);
        assert_eq!(light.top, Top { tokens: 150 * 199_999, held: (130, 130 * 199_999) });
        assert!(card("all projects", &on, &Totals::default(), &light, true).ends_with(&format!("  {BENCH_LINE}\n  one chat is 90% of your tokens with fewer\n")));
        // the call on a later line of its reply (one line a content block): the replies after it
        let two_lines = [user("2026-11-24T09:00:00Z"), reply("m1", "2026-11-24T09:00:01Z", false, 0, 0, 7, 1, false), calling("m1", "2026-11-24T09:00:01Z", false, 7, "Bash", IN_BACKGROUND), reply("m2", "2026-11-24T09:00:02Z", false, 0, 0, 9, 1, false)].join("\n");
        assert_eq!(with_fewer(&[&two_lines]).top, Top { tokens: 16, held: (1, 9) });
        // before fewer: that side's own
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(two_lines.as_bytes(), &[("2026-12-01".to_string(), None)], true, &[], &mut b, &mut a);
        assert_eq!((b.top, a), (Top { tokens: 16, held: (1, 9) }, Totals::default()));
    }

    #[test]
    fn one_chat_is_said_only_past_half_and_the_same_each_time() {
        let on = vec![("2026-11-23".to_string(), None)];
        let said = |t: &Totals| card("all projects", &on, &Totals::default(), t, true);
        let line = |t: &Totals| said(t).lines().find(|l| l.contains("one chat is")).map(str::to_string);
        let big = long_chat("b", 150, 400_000, Some((20, false, "Bash", IN_BACKGROUND)));
        // no chat with half of the tokens: no line (40M, 30M and 30M; then 49 against 51 in three)
        let even = with_fewer(&[&long_chat("x", 100, 400_000, None), &long_chat("y", 100, 300_000, None), &long_chat("z", 100, 300_000, None)]);
        assert_eq!((even.top.tokens, even.tokens(), line(&even)), (40_000_000, 100_000_000, None));
        let under = with_fewer(&[&long_chat("x", 49, 1_000, None), &long_chat("y", 26, 1_000, None), &long_chat("z", 25, 1_000, None)]);
        assert_eq!((under.top.tokens, under.tokens(), line(&under)), (49_000, 100_000, None));
        // half, to the token: said; its share in whole percent, rounded down, never 100 while
        // another chat has some
        let half = with_fewer(&[&long_chat("x", 50, 1_000, None), &long_chat("y", 26, 1_000, None), &long_chat("z", 24, 1_000, None)]);
        assert_eq!(line(&half).as_deref(), Some("  one chat is 50% of your tokens with fewer"));
        let nearly = with_fewer(&[&long_chat("x", 1_999, 1_000, None), &long_chat("y", 1, 1_000, None)]);
        assert_eq!(line(&nearly).as_deref(), Some("  one chat is 99% of your tokens with fewer"));
        // one chat alone: all of the tokens are its own, which says nothing
        assert_eq!(line(&with_fewer(&[&big])), None);
        // never on the card of someone fewer was never on for, nor in the line above the prompt
        let t = with_fewer(&[&big, &long_chat("s", 10, 300_000, None)]);
        assert!(!card("all projects", &[], &t, &Totals::default(), true).contains("one chat") && !line_with(&on, &Totals::default(), &t, true, None).contains("one chat"));
        // the same chats give the same card: each time, and in whatever order they are counted
        let chats = [big.clone(), long_chat("s", 10, 300_000, None), long_chat("r", 40, 50_000, None)];
        let first = said(&with_fewer(&[&chats[0], &chats[1], &chats[2]]));
        assert!(first.contains(HELD_WHY), "{first}");
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            assert_eq!(said(&with_fewer(&[&chats[order[0]], &chats[order[1]], &chats[order[2]]])), first, "{order:?}");
        }
        // (sides added up one by one, as the card adds each chat's kept counts)
        let (mut ab, mut ba) = (Totals::default(), Totals::default());
        let each: Vec<Totals> = chats.iter().map(|c| with_fewer(&[c])).collect();
        each.iter().for_each(|t| ab.add(t));
        each.iter().rev().for_each(|t| ba.add(t));
        assert_eq!((said(&ab), said(&ba)), (first.clone(), first.clone()));
        // two chats alike to the token, one of them held back: that one is told of, either way
        let twin = long_chat("t", 150, 400_000, None);
        let (one, two) = (said(&with_fewer(&[&big, &twin])), said(&with_fewer(&[&twin, &big])));
        assert!(one == two && one.contains(&format!("  one chat is 50% of your tokens with fewer: {HELD_WHY}\n")), "{one}\n{two}");
    }

    #[test]
    fn why_a_chat_never_moved_only_with_fresh_chats_on() {
        let d = std::env::temp_dir().join(format!("fewer-fresh-{}-{}", std::process::id(), crate::times::now_ms()));
        let claude = d.join("claude");
        std::fs::create_dir_all(claude.join("plugins")).unwrap();
        let (on, off) = (vec![("2026-11-23".to_string(), None)], vec![("2026-11-23".to_string(), Some("2026-11-25".to_string()))]);
        let cfg = |word: &str| vec![("autoclear".to_string(), word.to_string())];
        // without Fewer's plugin in Claude Code no chat moves to a fresh one
        assert!(!fresh_chats_on(&[], &on, Some(&claude)) && !fresh_chats_on(&[], &on, None));
        std::fs::write(claude.join("plugins").join("installed_plugins.json"), r#"{"version":2,"plugins":{"fewer@fewer":[{"scope":"user"}]}}"#).unwrap();
        assert!(fresh_chats_on(&[], &on, Some(&claude)) && fresh_chats_on(&cfg("on"), &on, Some(&claude)));
        // nor with `autoclear = off` (a # note after the word left out), nor while fewer is off, or
        // was never on
        assert!(!fresh_chats_on(&cfg("off"), &on, Some(&claude)) && !fresh_chats_on(&cfg("OFF # for now"), &on, Some(&claude)));
        assert!(!fresh_chats_on(&[], &off, Some(&claude)) && !fresh_chats_on(&[], &[], Some(&claude)));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_card_names_each_sides_model_when_they_differ() {
        // the names as people read them (a provider's or gateway's parts left out), others as
        // they are
        for (id, words) in [
            ("claude-opus-5-5", "Opus 5.5"),
            ("claude-sonnet-4-5-20250929", "Sonnet 4.5"),
            ("claude-3-5-haiku-20241022", "Haiku 3.5"),
            ("us.anthropic.claude-sonnet-4-5-20250929-v1:0", "Sonnet 4.5"),
            ("claude-sonnet-4-5@20250929", "Sonnet 4.5"),
            ("gw-served-claude-fable-5-2", "Fable 5.2"),
            ("claude-opus-4", "Opus 4"),
            ("gpt-5", "gpt-5"),
            ("claude-opus-4-5[1m]", "claude-opus-4-5[1m]"),
            ("claude-2.1", "claude-2.1"),
        ] {
            assert_eq!(model_words(id), words, "{id}");
        }
        // the tokens of the chat's own replies by the model that answered (`message.model`), on
        // the side of the message they answer; Claude Code's own "<synthetic>" and a reply that
        // names none left out, and so are its helpers' replies (Claude Code's own helper on Haiku
        // here, most of the tokens before): a helper's model is not the chat's
        let m = |id: &str, ts: &str, side: bool, model: &str, w: u64| reply(id, ts, side, 0, w, 0, 1, false).replacen(r#""message":{"#, &format!(r#""message":{{"model":"{model}","#), 1);
        let lines = [
            user("2026-11-20T10:00:00Z"),
            m("o1", "2026-11-20T10:00:01Z", false, "claude-opus-5-5", 90_000),
            m("h1", "2026-11-20T10:00:02Z", true, "claude-haiku-5-5", 200_000),
            m("x1", "2026-11-20T10:00:03Z", false, "<synthetic>", 5),
            reply("n1", "2026-11-20T10:00:04Z", false, 0, 7, 0, 1, false),
            m("q1", "2026-11-20T10:00:05Z", false, "claude-haiku-5-5", 10_000),
            user("2026-11-24T10:00:00Z"),
            m("s1", "2026-11-24T10:00:01Z", false, "claude-sonnet-5-5", 60_000),
            m("s2", "2026-11-24T10:00:02Z", false, "claude-sonnet-5-5-20261101", 20_000),
            m("o2", "2026-11-24T10:00:03Z", false, "claude-opus-5-5", 20_000),
        ]
        .join("\n");
        let on = vec![("2026-11-23".to_string(), None)];
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(lines.as_bytes(), &on, false, &[], &mut b, &mut a);
        assert_eq!(b.models, BTreeMap::from([("claude-haiku-5-5".to_string(), 10_000), ("claude-opus-5-5".to_string(), 90_000)]));
        assert_eq!((b.tokens(), b.helper_tokens, a.models.values().sum::<u64>()), (300_012, 200_000, 100_000));
        // (a dated name and the plain one are one model: Sonnet 5.5, 80% of the tokens since)
        assert_eq!((main_model(&b), main_model(&a)), (Some(("Opus 5.5".to_string(), 90)), Some(("Sonnet 5.5".to_string(), 80))));
        let day = day_words("2026-11-23");
        let said = "  your chats' model changed too: Sonnet 5.5 now (80% of their own replies' tokens), Opus 5.5 before (90%); some of the difference is the model's, not fewer's\n";
        assert_eq!(card("all projects", &on, &b, &a, true), format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (1; it needs 10)\n  since {day}: 1 chat, 1 message\n  {BENCH_LINE}\n{said}"));
        // with the comparison: under its lines, its numbers as they were
        let mut before = chats(12, 20, 40_000, 1_000, 5);
        before.models = BTreeMap::from([("claude-opus-5-5".to_string(), before.tokens() - 100), ("claude-haiku-5-5".to_string(), 100)]);
        let mut after = chats(10, 20, 32_000, 800, 2);
        after.models = BTreeMap::from([("claude-sonnet-5-5".to_string(), after.tokens())]);
        let c = card("all projects", &on, &before, &after, true);
        let plain = card("all projects", &on, &chats(12, 20, 40_000, 1_000, 5), &chats(10, 20, 32_000, 800, 2), true);
        assert_eq!(c, format!("{plain}  your chats' model changed too: Sonnet 5.5 now (100% of their own replies' tokens), Opus 5.5 before (99%); some of the difference is the model's, not fewer's\n"), "{c}");
        assert!(plain.lines().nth(1).is_some_and(|l| l.contains(" tokens per message you send since ")) && plain.lines().count() == 4, "{plain}");
        // the line above the prompt stays as it was
        assert_eq!(line(&on, &before, &after, true), line(&on, &chats(12, 20, 40_000, 1_000, 5), &chats(10, 20, 32_000, 800, 2), true));
        // the same model on both sides (a dated name of it too), or a side whose replies name none
        // (an older Claude Code's): no line
        after.models = BTreeMap::from([("claude-opus-5-5-20261101".to_string(), 5)]);
        assert!(!card("all projects", &on, &before, &after, true).contains("model changed"));
        after.models.clear();
        assert!(!card("all projects", &on, &before, &after, true).contains("model changed"));
        // never on: one side, no line
        assert!(!card("all projects", &[], &before, &Totals::default(), true).contains("model changed"));
        // the chat on Opus on both sides, Claude Code's own helper on Haiku before (most of that
        // side's tokens): the chat's model did not change, no line
        let same = [
            user("2026-11-20T10:00:00Z"),
            m("o1", "2026-11-20T10:00:01Z", false, "claude-opus-5-5", 30_000),
            m("h1", "2026-11-20T10:00:02Z", true, "claude-haiku-5-5", 70_000),
            user("2026-11-24T10:00:00Z"),
            m("o2", "2026-11-24T10:00:01Z", false, "claude-opus-5-5", 30_000),
        ]
        .join("\n");
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(same.as_bytes(), &on, false, &[], &mut b, &mut a);
        assert_eq!((models_line(&b, &a), b.helper_tokens), (None, 70_000), "{b:?}");
        assert!(!card("all projects", &on, &b, &a, true).contains("model changed"));
    }

    #[test]
    fn the_card_leads_with_what_fewer_saved() {
        let on = vec![("2026-11-23".to_string(), None)];
        // (a comparison that reads worse: a chat's length moves it, so it is not said)
        let (before, after) = (chats(10, 20, 20_000, 500, 2), chats(10, 20, 40_000, 1_000, 2));
        let m = Saved {
            days: 7,
            used: 6_500_000_000,
            saved: 1_900_000_000,
            more: vec![("a reminder to /clear a long chat (Fewer's plugin)".into(), 1_500_000_000)],
            agents_used: 4_300_000_000,
            agents_saved: 500_000_000,
        };
        let c = card_with("all projects", &on, &before, &after, true, Some(&m));
        assert_eq!(
            c.lines().take(5).collect::<Vec<_>>(),
            [
                "fewer: your Claude Code tokens, all projects",
                "  Fewer saved about 23% of your tokens in the last 7 days: about 1.9B of 8.4B",
                "  so you run 1.3 agents for the price of 1; your helpers and workflows alone: 1.1",
                "  about 1.5B more (40% in all) with a reminder to /clear a long chat (Fewer's plugin)",
                &format!("  {BENCH_LINE}"),
            ],
            "{c}"
        );
        assert!(!c.contains("more tokens per message") && !c.contains("replies now"), "{c}");
        assert_eq!(line_with(&on, &before, &after, true, Some(&m)), "Fewer: saved 23% in 7 days, 1.3 agents for the price of 1");
        // (agents for the price of one: a whole number from 10 on; none saved: 1; no helpers: no part of theirs)
        assert_eq!((per_price(100, 350), per_price(100, 900), per_price(100, 0), per_price(100, 300)), ("4.5".into(), "10".into(), "1".into(), "4".into()));
        let solo = Saved { agents_used: 0, agents_saved: 0, ..m.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&solo)).contains("  so you run 1.3 agents for the price of 1\n"));
        // (nothing more to save: no such line; two more: both named)
        let none = Saved { more: Vec::new(), ..m.clone() };
        assert!(!card_with("all projects", &on, &before, &after, true, Some(&none)).contains(" more ("));
        let two = Saved { more: vec![("a".into(), 1), ("b".into(), 2), ("c".into(), 3)], ..m.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&two)).contains(" with a, b and c\n"));
        // (it saved none, or the map has nothing: the card as before)
        let zero = Saved { saved: 0, ..m.clone() };
        assert_eq!(card_with("all projects", &on, &before, &after, true, Some(&zero)), card("all projects", &on, &before, &after, true));
        assert_eq!(line_with(&on, &before, &after, true, Some(&zero)), line(&on, &before, &after, true));
        // (fewer off: no line)
        assert_eq!(line_with(&[("2026-11-23".to_string(), Some("2026-11-24".to_string()))], &before, &after, true, Some(&m)), "");
        // (what the map said, kept for the line in the background, read back as written)
        for s in [Some(m.clone()), Some(none), None] {
            let j = json::parse(saved_json(1_796_000_000, s.as_ref()).to_string().as_bytes()).unwrap();
            assert_eq!(saved_of(&j), Some((1_796_000_000, s)));
        }
        // (version 1, before the helpers' part: counted again)
        assert_eq!(saved_of(&json::parse(br#"{"v":1,"at":1,"saved":null}"#).unwrap()), None);
    }

    #[test]
    fn the_line_says_what_the_card_says() {
        let day = day_words("2026-11-23");
        let on = vec![("2026-11-23".to_string(), None)];
        let short = |l: &str| l.chars().count() < LINE_MAX && !l.contains('\n');
        // the card's comparison: its percent per message and the tokens it saved, as the card says
        let mut before = chats(12, 20, 40_000, 1_000, 5);
        before.add(&chats(1, 300, 40_000, 1_000, 5));
        let mut after = chats(10, 20, 32_000, 800, 2);
        after.add(&chats(1, 600, 32_000, 800, 2));
        let s = same_spots(&before, &after).unwrap();
        let (pct, saved) = (percent_fewer(s.b, s.a), human(s.saved()));
        let l = line(&on, &before, &after, true);
        assert_eq!(l, format!("Fewer: {pct} tokens per message, about {saved} saved"));
        let c = card("all projects", &on, &before, &after, true);
        assert!(c.contains(&format!("  {pct} tokens per message you send since {day}, ")) && c.contains(&format!("  about {saved} tokens saved, in ")), "{c}\n{l}");
        assert!(short(&l), "{l}");
        // fewer worse at the same point: said so, with no saving, since the card's day (fewer's
        // first message when an earlier install's came before this period)
        let worse = line(&on, &chats(10, 20, 20_000, 500, 2), &chats(10, 20, 40_000, 1_000, 2), true);
        assert!(worse.starts_with("Fewer: ") && worse.ends_with(&format!("% more tokens per message since {day}")) && short(&worse), "{worse}");
        let mut early = chats(10, 20, 40_000, 1_000, 2);
        early.since = "2026-11-20T08:00:00.000Z".into();
        assert!(line(&on, &chats(10, 20, 20_000, 500, 2), &early, true).ends_with(&format!(" since {}", day_words("2026-11-20T08:00:00"))));
        // too few chats since fewer: when it compares; the card says the same
        let few = chats(3, 20, 20_000, 500, 2);
        assert_eq!(line(&on, &before, &few, true), "Fewer: on; it compares after 10 chats (3 so far)");
        assert!(card("all projects", &on, &before, &few, true).contains("to compare yet (3; it needs 10)"));
        assert_eq!(line(&on, &before, &Totals::default(), true), "Fewer: on; it compares after 10 chats (0 so far)");
        // too few chats before fewer: no comparison; what the card says is known
        let start = line(&on, &chats(2, 20, 40_000, 1_000, 5), &after, true);
        assert_eq!(start, "Fewer: on; a new chat starts at 32,800 tokens");
        assert!(card("all projects", &on, &chats(2, 20, 40_000, 1_000, 5), &after, true).contains("; a new chat starts at 32,800 tokens\n"));
        assert_eq!(line(&on, &Totals::default(), &Totals::default(), true), format!("Fewer: on since {day}"));
        // enough chats, but most since are further into a chat than any before
        let mut long = chats(10, 20, 20_000, 500, 2);
        long.add(&chats(1, 5_000, 20_000, 500, 2));
        assert_eq!(line(&on, &before, &long, true), "Fewer: on; a new chat starts at 20,500 tokens");
        // the chats not being saved: the card's words (with the card's comparison, that)
        assert_eq!(line(&on, &before, &few, false), "Fewer: on; your chats are not being saved now");
        assert!(card("all projects", &on, &before, &few, false).contains("  your Claude Code chats are not being saved now "));
        assert_eq!(line(&on, &before, &after, false), l);
        // off, or never on: no line
        let off = vec![("2026-11-23".to_string(), Some("2026-11-24".to_string()))];
        assert_eq!(line(&off, &before, &after, true), "");
        assert_eq!(line(&[], &before, &after, true), "");
        // on again after a period off: on since it was turned on again, as fewer's status says
        let again = vec![("2026-11-20".to_string(), Some("2026-11-21".to_string())), ("2026-11-23".to_string(), None)];
        assert_eq!(line(&again, &Totals::default(), &Totals::default(), true), format!("Fewer: on since {day}"));
        assert!(line(&again, &before, &after, true).starts_with("Fewer: "));
        // never 60 characters or more: a day with its year, the longest percent and saving
        let old = vec![("2025-12-30".to_string(), None)];
        for l in [line(&old, &chats(10, 20, 20_000, 500, 2), &chats(10, 20, 40_000, 1_000, 2), true), line(&old, &chats(2, 2, 1, 1, 1), &chats(2, 2, 1, 1, 1), true)] {
            assert!(short(&l) && l.starts_with("Fewer: "), "{l}");
        }
        let l = line(&on, &chats(10, 20, 900_000_000, 1, 1), &chats(10, 20, 1_000, 1, 1), true);
        assert!(short(&l) && l.contains("99.9% fewer") && l.contains("B saved"), "{l}");
    }

    #[test]
    fn the_line_file_is_written_emptied_and_counted_again_when_due() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-line", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let text = || json::parse(&std::fs::read(d.join(LINE)).unwrap()).ok().and_then(|j| j.get("text").and_then(Json::str).map(str::to_string));
        let now = || std::time::SystemTime::now();
        // no line yet: due; claimed, it is made empty (the plugin draws nothing from it), and not
        // due again for LINE_EVERY
        let t = now();
        assert!(line_is_due(&d, t));
        assert!(claim_line(&d));
        assert_eq!(std::fs::read(d.join(LINE)).unwrap(), b"");
        assert!(!line_is_due(&d, now()));
        assert!(line_is_due(&d, t + std::time::Duration::from_secs(LINE_EVERY + 1)));
        // (a clock set back: its time ahead of now)
        assert!(line_is_due(&d, t - std::time::Duration::from_secs(LINE_EVERY + 5)));
        // written: the text, its version and time
        write_line(&d, "Fewer: 94% fewer tokens per message, about 12.6M saved").unwrap();
        let j = json::parse(&std::fs::read(d.join(LINE)).unwrap()).unwrap();
        assert_eq!((j.get("v").and_then(Json::int), j.get("text").and_then(Json::str)), (Some(1), Some("Fewer: 94% fewer tokens per message, about 12.6M saved")));
        assert!(j.get("at").and_then(Json::str).is_some_and(|t| t.len() == 20 && t.ends_with('Z')));
        // fewer on: due at the next start, its text kept until then; a claim keeps the text too
        line_due(&d);
        assert!(line_is_due(&d, now()));
        assert!(claim_line(&d) && !line_is_due(&d, now()));
        assert_eq!(text().as_deref(), Some("Fewer: 94% fewer tokens per message, about 12.6M saved"));
        // fewer off: no line
        line_off(&d);
        assert_eq!(text().as_deref(), Some(""));
        // no store: nothing made
        let gone = d.join("no-store");
        line_off(&gone);
        assert!(!claim_line(&gone) && !gone.exists());
        // a count that began with fewer on puts its line; with fewer turned off meanwhile (fewer
        // off while the start hook's count runs): none; turned on meanwhile: due at the next start
        config::set(&d, "savers.on", "2026-11-23T10:00:00").unwrap();
        let on = periods_of(&config::read(&d));
        put_line(&d, &on, "Fewer: on since Nov 23");
        assert!(text().as_deref() == Some("Fewer: on since Nov 23") && !line_is_due(&d, now()));
        config::set(&d, "savers.off", "2026-11-24T10:00:00").unwrap();
        put_line(&d, &on, "Fewer: on since Nov 23");
        assert_eq!(text().as_deref(), Some(""));
        let off = periods_of(&config::read(&d));
        config::set(&d, "savers.on", "2026-11-25T10:00:00").unwrap();
        config::set(&d, "savers.off", "").unwrap();
        put_line(&d, &off, "");
        assert!(text().as_deref() == Some("") && line_is_due(&d, now()));
        // the plugin installed: an id fewer@ (any marketplace's) in Claude Code's list
        let claude = d.join("claude");
        std::fs::create_dir_all(claude.join("plugins")).unwrap();
        assert!(!plugin_installed(Some(&claude)) && !plugin_installed(None));
        std::fs::write(claude.join("plugins").join("installed_plugins.json"), r#"{"version":2,"plugins":{"other@fewer":[]}}"#).unwrap();
        assert!(!plugin_installed(Some(&claude)));
        std::fs::write(claude.join("plugins").join("installed_plugins.json"), r#"{"version":2,"plugins":{"fewer@fewer":[{"scope":"user"}]}}"#).unwrap();
        assert!(plugin_installed(Some(&claude)));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_plugin_comes_with_the_fewer_that_writes_its_line() {
        // (plugin/.claude-plugin/plugin.json: its users stay on its version until it changes, so it
        // is Fewer's, raised with each release; while CHANGELOG.md's newest part is "Unreleased",
        // a later one: the release the plugin comes with)
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let Ok(manifest) = std::fs::read(repo.join("plugin").join(".claude-plugin").join("plugin.json")) else { return };
        let v = json::parse(&manifest).unwrap().get("version").and_then(Json::str).unwrap_or("").to_string();
        let n = |s: &str| s.split('.').map(|p| p.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
        let unreleased = std::fs::read_to_string(repo.join("CHANGELOG.md")).is_ok_and(|c| c.lines().find(|l| l.starts_with("## ")) == Some("## Unreleased"));
        let fewer = env!("CARGO_PKG_VERSION");
        assert!(v == fewer || (unreleased && n(&v) > n(fewer)), "plugin.json's version {v}, Fewer's {fewer}");
    }

    #[test]
    fn fewers_own_runs_count_with_the_message_they_ran_in() {
        let lines = [
            r#"{"time":"2026-11-22T11:00:00","kind":"web","ok":true,"turns":2,"tokens":9000,"output":300,"cwd":"/p","input":1000,"cache_write":3000,"cache_read":5000,"session":"w-1","parent":"main"}"#,
            r#"{"time":"2026-11-24T09:40:00","kind":"helper","turns":3,"tokens":12000,"output":500,"cwd":"/p","session":"h-outer","parent":"main"}"#,
            // (a helper started from a helper: up to the session that started the first one)
            r#"{"time":"2026-11-24T09:42:00","kind":"helper","turns":1,"tokens":4000,"output":50,"cwd":"/p","session":"h-inner","parent":"h-outer"}"#,
            // (a line from before parents and the input split: by its folder; all of it as input)
            r#"{"time":"2026-11-24T09:45:00","kind":"workflow","ok":true,"turns":1,"tokens":20000,"output":800,"cwd":"/p"}"#,
            r#"{"time":"2026-11-24T09:50:00","kind":"look","turns":2,"tokens":7000,"output":200,"cwd":"/elsewhere"}"#,
            // (started from a session that is not a chat fewer knows: never counted)
            r#"{"time":"2026-11-24T09:52:00","kind":"helper","turns":4,"tokens":8000,"output":90,"cwd":"/p","session":"h-2","parent":"gone"}"#,
            // (started outside Claude Code, which saved it as a session of its own: that chat, not
            // a run)
            r#"{"time":"2026-11-24T09:55:00","kind":"helper","turns":5,"tokens":99999,"output":1,"cwd":"/p","session":"own"}"#,
            "not json",
            "",
        ]
        .join("\n");
        let runs = runs_of(lines.as_bytes(), &["main".to_string(), "own".to_string()].into());
        let main = &runs.by_chat["main"];
        assert_eq!(main.iter().map(|r| (r.time.as_str(), r.turns, r.tokens())).collect::<Vec<_>>(), [("2026-11-22T11:00:00", 2, 9_000), ("2026-11-24T09:40:00", 3, 12_000), ("2026-11-24T09:42:00", 1, 4_000)]);
        assert_eq!((main[0].cache_read, main[2].input), (5_000, 4_000));
        assert_eq!(runs.loose.iter().map(|(r, cwd)| (r.time.as_str(), cwd.as_str(), r.workflow)).collect::<Vec<_>>(), [("2026-11-24T09:45:00", "/p", true), ("2026-11-24T09:50:00", "/elsewhere", false)]);
        // (the own sessions of the runs started from a session: no chats; "own" is one)
        assert_eq!(runs.sessions, ["w-1", "h-outer", "h-inner", "h-2"].map(String::from).into());
        // a helper started from the chat that Claude Code saved as a session of its own too
        // (2.1.333 saves a `claude -p` that a chat's command starts): still the chat's run, its
        // session no chat
        let saved = runs_of(br#"{"time":"2026-11-24T09:43:00","kind":"helper","turns":2,"tokens":5000,"cwd":"/p","session":"h-saved","parent":"main"}"#, &["main".to_string(), "h-saved".to_string()].into());
        assert_eq!((saved.by_chat["main"].len(), saved.loose.len(), saved.sessions.contains("h-saved")), (1, 0, true));
        // a chat that ran without fewer until 2026-11-24T09:41, then with it: each run with the
        // message it ran in (web and h-outer in the first, h-inner in the second), on its side
        let since = vec![("2026-11-23T18:00:00".to_string(), None)];
        let chat = [
            user("2026-11-22T10:00:00Z"),
            reply("m1", "2026-11-22T10:00:05Z", false, 1, 1_000, 0, 1, false),
            r#"{"type":"agent-setting","agentSetting":"fewer-lean"}"#.to_string(),
            user("2026-11-24T09:41:00Z"),
            reply("m2", "2026-11-24T09:41:05Z", false, 1, 500, 1_001, 1, false),
        ]
        .join("\n");
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(chat.as_bytes(), &since, true, main, &mut b, &mut a);
        assert_eq!((b.replies, a.replies, b.helper_tokens, a.helper_tokens, b.messages, a.messages), (1 + 2 + 3, 1 + 1, 21_000, 4_000, 1, 1));
        assert_eq!((b.at.clone(), a.at.clone()), (vec![(1, 1_001 + 21_000, 1)], vec![(0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (1, 1_502 + 4_000, 1)]));
        // the runs without a parent: by their time, and with --here by their folder
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_loose(&runs, &since, None, &mut b, &mut a);
        assert_eq!((b.replies, a.replies, a.workflows, a.tokens(), a.messages), (0, 3, 1, 27_000, 0));
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_loose(&runs, &since, Some(Path::new("/elsewhere")), &mut b, &mut a);
        assert_eq!((b.replies, a.replies, a.tokens()), (0, 2, 7_000));
    }

    #[test]
    fn a_session_counts_by_how_it_ran() {
        let lean = r#"{"type":"agent-setting","agentSetting":"fewer-lean","sessionId":"s"}"#.to_string();
        let other = r#"{"type":"agent-setting","agentSetting":"reviewer","sessionId":"s"}"#.to_string();
        let since = vec![("2026-11-23T18:00:00".to_string(), None)];
        let count = |lines: &[String]| {
            let (mut b, mut a) = (Totals::default(), Totals::default());
            let mode = add_session(lines.join("\n").as_bytes(), &since, true, &[], &mut b, &mut a);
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
        // resumed with fewer on, then again with another agent: each part on its own side; a
        // helper's piece saved after the main one goes with the message it ran in, by its time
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
    fn the_badge_says_the_cards_percent_or_why_there_is_none() {
        // `fewer badge` (1.3), on made-up counts. A saving: the card's own percent and days, the
        // day it was counted, the line of Markdown and the picture it shows
        let m = Saved { days: 7, used: 6_500_000_000, saved: 1_900_000_000, more: Vec::new(), agents_used: 0, agents_saved: 0 };
        let b = badge(Some(&m), "2026-12-09").unwrap();
        let words = "tokens saved with Fewer: 23% in the last 7 days, counted 2026-12-09";
        assert_eq!((b.pct, b.words.as_str()), (23, words));
        assert_eq!(b.markdown, format!("[![{words}](fewer-badge.svg)](https://github.com/hazemdawahi/fewer)"));
        // (the picture: three boxes as wide as their texts, fewer's mark, its words for a screen
        // reader; one file that fetches nothing: no link, script, picture or font from elsewhere)
        assert!(b.svg.starts_with(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"265\" height=\"20\" viewBox=\"0 0 265 20\" role=\"img\" aria-label=\"{words}\">\n{BADGE_MARK} ")), "{}", b.svg);
        for part in [format!("<title>{words}</title>"), " textLength=\"137\">tokens saved with Fewer</text>".into(), "<text x=\"155\" y=\"14\" fill=\"#fff\" textLength=\"26\">23%</text>".into(), "<text x=\"193\" y=\"14\" fill=\"#1e1b4b\" textLength=\"66\">2026-12-09</text>".into()] {
            assert!(b.svg.contains(&part), "{part}: {}", b.svg);
        }
        assert!(b.svg.ends_with("</g>\n</svg>\n") && b.svg.matches("http").count() == 1, "{}", b.svg);
        for no in ["href", "<script", "<image", "<style", "@import", "url(http", "shields"] {
            assert!(!b.svg.contains(no), "{no}: {}", b.svg);
        }
        // the card's rounding: the badge's percent is the one the card's first line says of the
        // same counts (half a percent goes up, as on the card)
        let on = vec![("2026-11-23".to_string(), None)];
        let (before, after) = (chats(10, 20, 20_000, 500, 2), chats(10, 20, 40_000, 1_000, 2));
        for (used, saved, pct) in [(775, 225, 23), (776, 224, 22), (995, 5, 1), (9_949, 51, 1), (1, 999, 100), (500, 500, 50), (3, 1, 25), (2, 1, 33), (1, 2, 67), (93, 7, 7)] {
            let m = Saved { used, saved, ..m.clone() };
            let b = badge(Some(&m), "2026-12-09").unwrap();
            let card = card_with("all projects", &on, &before, &after, true, Some(&m));
            assert!(card.contains(&format!("\n  Fewer saved about {pct}% of your tokens in the last 7 days: ")), "{used} {saved}: {card}");
            assert!(b.pct == pct && b.markdown.starts_with(&format!("[![tokens saved with Fewer: {pct}% in the last 7 days, counted 2026-12-09](")) && b.svg.contains(&format!(">{pct}%</text>")), "{used} {saved}: {b:?}");
        }
        // (the map of one day: the card's words for it)
        assert_eq!(badge(Some(&Saved { days: 1, ..m.clone() }), "2026-12-09").unwrap().words, "tokens saved with Fewer: 23% in the last day, counted 2026-12-09");
        // none: the card has no saving to say (nothing counted, or none saved), or its percent
        // rounds to 0: why, and no badge
        let no_saving = Err("the token card has no saving to say for the last 7 days (fewer tokens shows it)".to_string());
        assert_eq!(badge(None, "2026-12-09"), no_saving);
        assert_eq!(badge(Some(&Saved { saved: 0, ..m.clone() }), "2026-12-09"), no_saving);
        assert_eq!(card_with("all projects", &on, &before, &after, true, Some(&Saved { saved: 0, ..m.clone() })), card("all projects", &on, &before, &after, true));
        assert_eq!(badge(Some(&Saved { used: 9_951, saved: 49, ..m.clone() }), "2026-12-09"), Err("the token card says about 0% for the last 7 days: too little for a badge".to_string()));
        // (the help names the card's days)
        assert!(BADGE_HELP.starts_with("usage: fewer badge\n") && BADGE_HELP.contains(&format!("in the last {SAVED_DAYS} days")));
    }

    #[test]
    fn kept_counts_read_back_as_written() {
        let d = std::env::temp_dir().join(format!("fewer-kept-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let periods = vec![("2026-11-23T18:00:00".to_string(), None)];
        let models = BTreeMap::from([("claude-opus-5-5".to_string(), 80_521), ("claude-haiku-5-5".to_string(), 30_005)]);
        let t = Totals { sessions: 1, messages: 2, replies: 3, helper_replies: 1, input: 16, cache_write: 70_500, cache_read: 40_010, output: 600, helper_tokens: 30_005, starts: vec![40_010], compactions: 2, workflows: 1, at: vec![(1, 40_010, 1), (0, 0, 0), (1, 40_511, 2)], heaviest: 250_000, since: "2026-11-23T19:00:00Z".into(), models, top: Top { tokens: 110_526, held: (2, 80_521) } };
        let mut kept = HashMap::new();
        kept.insert("proj-1a2b/s1".to_string(), Kept { sig: "1:10:900:5".into(), cwd: String::new(), before: t.clone(), after: Totals::default(), mode: Mode::Switches(vec![("2026-11-23T19:00:00Z".into(), true), ("2026-11-24T08:00:00Z".into(), false)]), models: true, held: true });
        kept.insert("proj-1a2b/s2".to_string(), Kept { sig: "2:4:100:6,7:1:20:9|0::0".into(), cwd: "/p".into(), before: Totals::default(), after: t.clone(), mode: Mode::Start(true), models: true, held: true });
        kept.insert("other-9f9f/?".to_string(), Kept { sig: "3:0:0:0".into(), cwd: String::new(), before: Totals::default(), after: Totals::default(), mode: Mode::Start(false), models: true, held: true });
        // (a chat kept before the card named models, Claude Code's files gone since: kept as it was)
        kept.insert("proj-1a2b/s0".to_string(), Kept { sig: "0:1:2:3".into(), cwd: String::new(), before: Totals { messages: 4, ..Totals::default() }, after: Totals::default(), mode: Mode::Start(false), models: false, held: false });
        // (a chat kept before 1.3: nothing of what it re-read after work started in the background)
        let unheld = Totals { top: Top { tokens: 110_526, held: (0, 0) }, ..t.clone() };
        kept.insert("proj-1a2b/s4".to_string(), Kept { sig: "4:1:2:3".into(), cwd: String::new(), before: unheld.clone(), after: unheld, mode: Mode::Start(true), models: true, held: false });
        for (name, v) in [(CACHE, CACHE_V), (CHATS, CHATS_V)] {
            write_kept(&d, name, v, &periods, &kept);
            assert_eq!(read_kept(&d, name, v, &periods), kept);
            // (what each side re-read after work started in the background, beside the counts as the
            // models are; none where none was kept)
            let text = std::fs::read_to_string(d.join(name)).unwrap();
            let of = |k: &str| text.lines().skip(1).map(|l| json::parse(l.as_bytes()).unwrap()).find(|o| o.get("k").and_then(Json::str) == Some(k)).unwrap();
            assert_eq!((of("proj-1a2b/s1").get("bh").map(Json::to_string), of("proj-1a2b/s1").get("ah").map(Json::to_string)), (Some("[2,80521]".to_string()), Some("[0,0]".to_string())), "{text}");
            assert!(["proj-1a2b/s0", "proj-1a2b/s4"].iter().all(|k| of(k).get("bh").is_none() && of(k).get("ah").is_none()), "{text}");
            // (each side's counts as a fewer from before reads them, 15 of them, the models beside
            // them: it reads this file as its own)
            for l in std::fs::read_to_string(d.join(name)).unwrap().lines().skip(1) {
                let o = json::parse(l.as_bytes()).unwrap();
                assert!(["b", "a"].iter().all(|k| o.get(k).and_then(Json::arr).is_some_and(|x| x.len() == 15) && o.get(k).and_then(totals_of).is_some()), "{l}");
            }
            // other periods (fewer turned off since), another version, a broken file: nothing kept
            assert!(read_kept(&d, name, v, &[("2026-11-23T18:00:00".to_string(), Some("2026-11-24T00:00:00".to_string()))]).is_empty());
            let text = std::fs::read_to_string(d.join(name)).unwrap();
            let head2 = Json::o(vec![("v", Json::from(v + 1)), ("periods", periods_sig(&periods).into())]).to_string();
            let rest: String = text.lines().skip(1).map(|l| format!("{l}\n")).collect();
            std::fs::write(d.join(name), format!("{head2}\n{rest}")).unwrap();
            assert!(read_kept(&d, name, v, &periods).is_empty());
            std::fs::write(d.join(name), "not json\n{\"k\":1}\n").unwrap();
            assert!(read_kept(&d, name, v, &periods).is_empty());
            // a line cut short: that chat is counted again, the others are kept
            let cut = format!("{}{}", text.trim_end(), "\n{\"k\":\"proj-1a2b/s3\",\"sig\":\"4:1");
            std::fs::write(d.join(name), cut).unwrap();
            assert_eq!(read_kept(&d, name, v, &periods), kept);
        }
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn counts_kept_before_1_3_still_load() {
        let d = std::env::temp_dir().join(format!("fewer-kept-old-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let periods = vec![("2026-11-23".to_string(), None)];
        // two made-up chats with fewer, counted and kept as the card keeps them: a long one held
        // back by a command in the background (60M tokens), a small one (3M)
        let chats = [("big", long_chat("b", 150, 400_000, Some((20, false, "Bash", IN_BACKGROUND)))), ("small", long_chat("s", 10, 300_000, None))];
        let mut kept = HashMap::new();
        for (id, chat) in &chats {
            let (mut b, mut a) = (Totals::default(), Totals::default());
            let mode = add_session(chat.as_bytes(), &periods, true, &[], &mut b, &mut a);
            kept.insert(id.to_string(), Kept { sig: "1:2:3".into(), cwd: "/p".into(), before: b, after: a, mode, models: true, held: true });
        }
        let said = |kept: &HashMap<String, Kept>| {
            let (mut b, mut a) = (Totals::default(), Totals::default());
            for k in kept.values() {
                b.add(&k.before);
                a.add(&k.after);
            }
            card("all projects", &periods, &b, &a, true)
        };
        let why = format!("  one chat is 95% of your tokens with fewer: {HELD_WHY}\n");
        for (name, v) in [(CACHE, CACHE_V), (CHATS, CHATS_V)] {
            // kept and read back: the same counts, the same card
            write_kept(&d, name, v, &periods, &kept);
            let back = read_kept(&d, name, v, &periods);
            assert!(back == kept && said(&back) == said(&kept) && said(&back).contains(&why), "{}", said(&back));
            // the same file as a fewer from before 1.3 wrote it: its version, no "bh" and "ah"
            let text = std::fs::read_to_string(d.join(name)).unwrap();
            let old: String = text
                .lines()
                .map(|l| {
                    let mut o = json::parse(l.as_bytes()).unwrap();
                    if let Json::Obj(f) = &mut o {
                        f.retain(|(k, _)| k != "bh" && k != "ah");
                    }
                    format!("{o}\n")
                })
                .collect();
            assert!(old.len() < text.len() && !old.contains("\"bh\"") && old.lines().next() == text.lines().next(), "{old}");
            std::fs::write(d.join(name), &old).unwrap();
            // every chat loads, with all its other counts as they were; the card from them says the
            // one chat's share, and not why: that is not known of these counts
            let loaded = read_kept(&d, name, v, &periods);
            assert_eq!(loaded.len(), 2);
            for (id, k) in &loaded {
                let now = &kept[id];
                assert!(!k.held && k.after.top == Top { tokens: now.after.tokens(), held: (0, 0) }, "{id}: {k:?}");
                assert_eq!(Totals { top: now.after.top, ..k.after.clone() }, now.after, "{id}");
                assert_eq!((&k.before, &k.mode, &k.sig, &k.cwd, k.models), (&now.before, &now.mode, &now.sig, &now.cwd, true), "{id}");
            }
            assert!(said(&loaded).contains("  one chat is 95% of your tokens with fewer\n") && said(&loaded).replace(&format!(": {HELD_WHY}"), "") == said(&kept).replace(&format!(": {HELD_WHY}"), "") && !said(&loaded).contains(HELD_WHY), "{}", said(&loaded));
            // only the long chat is read again while its files are there (it can have been held
            // back long); the small one's counts hold as they are
            assert!(!loaded["big"].whole() && loaded["small"].whole() && kept["big"].whole() && kept["small"].whole());
        }
        // a chat kept before 1.3 is read again only with LONG_CHAT replies and LONG_CHAT times HEAVY
        // tokens with fewer, or more; one kept before the card named models, as before
        let old = |replies: u64, tokens: u64, held: bool| Kept { sig: String::new(), cwd: String::new(), before: Totals::default(), after: Totals { replies, cache_read: tokens, ..Totals::default() }, mode: Mode::Start(true), models: true, held };
        assert!(old(99, 1 << 40, false).whole() && old(100, 19_999_999, false).whole() && !old(100, 20_000_000, false).whole() && old(100, 20_000_000, true).whole());
        assert!(!Kept { models: false, ..old(1, 1, true) }.whole());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn chats_counted_from_claude_codes_own_files() {
        let d = std::env::temp_dir().join(format!("fewer-chats-{}-{}", std::process::id(), crate::times::now_ms()));
        let proj = d.join("claude").join("projects").join("-p");
        let put = |rel: &str, lines: &[String]| {
            let p = proj.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, lines.join("\n") + "\n").unwrap();
        };
        let said = |ts: &str, cwd: &str| format!(r#"{{"type":"user","timestamp":"{ts}","cwd":"{cwd}","message":{{"content":"go"}}}}"#);
        let (s1, s2, s3, s4) = ("11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222", "33333333-3333-4333-8333-333333333333", "44444444-4444-4444-8444-444444444444");
        // a chat from before fewer: a first line with no time of its own, a message, a tool's
        // result, a compaction (the reply after it still answers the same message), a reply cut
        // at the end of the file (no '\n'), and a helper
        put(
            &format!("{s1}.jsonl"),
            &[
                r#"{"type":"file-history-snapshot","snapshot":{"timestamp":"2026-11-25T00:00:00Z"}}"#.to_string(),
                said("2026-11-20T10:00:00Z", "/p"),
                reply("m1", "2026-11-20T10:00:05Z", false, 10, 40_000, 0, 100, true),
                r#"{"type":"user","timestamp":"2026-11-20T10:00:30Z","message":{"content":[{"tool_use_id":"t","type":"tool_result","content":"ok"}]}}"#.to_string(),
                reply("m2", "2026-11-20T10:01:00Z", false, 1, 500, 40_010, 100, false),
                r#"{"type":"user","timestamp":"2026-11-20T11:00:00Z","isCompactSummary":true,"message":{"content":"summary"}}"#.to_string(),
            ],
        );
        let mut f = std::fs::OpenOptions::new().append(true).open(proj.join(format!("{s1}.jsonl"))).unwrap();
        std::io::Write::write_all(&mut f, reply("m3", "2026-11-20T11:00:05Z", false, 2, 1_000, 30_000, 100, false).as_bytes()).unwrap();
        put(&format!("{s1}/subagents/agent-a1.jsonl"), &[reply("h1", "2026-11-20T10:00:30Z", true, 5, 30_000, 0, 100, false)]);
        put(&format!("{s1}/subagents/notes.jsonl"), &[reply("n1", "2026-11-20T10:00:40Z", true, 1, 99_000, 0, 1, false)]);
        // begun after fewer went on; begun with fewer's agent; begun before, then reopened with it
        put(&format!("{s2}.jsonl"), &[said("2026-11-24T09:00:00Z", "/p"), reply("m21", "2026-11-24T09:00:05Z", false, 1, 9_000, 0, 1, false)]);
        put(&format!("{s3}.jsonl"), &[r#"{"type":"agent-setting","agentSetting":"fewer-lean"}"#.to_string(), said("2026-11-20T09:00:00Z", "/p"), reply("m31", "2026-11-20T09:00:05Z", false, 1, 9_000, 0, 1, false)]);
        put(
            &format!("{s4}.jsonl"),
            &[
                said("2026-11-21T09:00:00Z", "/q"),
                reply("m41", "2026-11-21T09:00:05Z", false, 1, 2_000, 0, 1, false),
                r#"{"type":"agent-setting","agentSetting":"fewer-lean"}"#.to_string(),
                said("2026-11-21T10:00:00Z", "/q"),
                reply("m42", "2026-11-21T10:00:05Z", false, 1, 500, 2_001, 1, false),
            ],
        );
        let claude = d.join("claude");
        let places = crate::sessions::Places::with(&|k: &str| (k == "FEWER_CLAUDE_DIR").then(|| claude.clone().into_os_string()));
        let found = crate::sessions::claude_chats(&places);
        assert_eq!(found.iter().map(|(id, files)| (id.as_str(), files.len())).collect::<Vec<_>>(), [(s1, 2), (s2, 1), (s3, 1), (s4, 1)]);
        let since = vec![("2026-11-23".to_string(), None)];
        let count = |k: usize| {
            let c = read_chat(&found[k].1).unwrap();
            let cwd = c.cwd.clone();
            let (mut b, mut a) = (Totals::default(), Totals::default());
            let mode = c.count(&since, true, &[], &mut b, &mut a);
            (cwd, b, a, mode)
        };
        let (cwd, b, a, _) = count(0);
        assert_eq!((cwd.as_deref(), a), (Some("/p"), Totals::default()));
        assert_eq!((b.sessions, b.messages, b.replies, b.helper_replies, b.compactions, b.workflows, b.tokens()), (1, 1, 4, 1, 1, 1, 18 + 71_500 + 70_010), "{b:?}");
        assert_eq!((b.starts.clone(), b.at.clone(), b.since.as_str()), (vec![40_010], vec![(1, 40_010 + 40_511 + 31_002 + 30_005, 3)], "2026-11-20T10:00:00Z"), "{b:?}");
        let (_, b, a, mode) = count(1);
        assert_eq!((b.messages, a.messages, a.tokens(), mode), (0, 1, 9_001, Mode::Start(true)));
        let (_, b, a, _) = count(2);
        assert_eq!((b.messages, a.messages), (0, 1));
        let (cwd, b, a, _) = count(3);
        assert_eq!((cwd.as_deref(), b.at.clone(), a.at.clone()), (Some("/q"), vec![(1, 2_001, 1)], vec![(0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (1, 2_502, 1)]));
        // the signature changes with the files
        let sig = files_sig(&found[1].1);
        put(&format!("{s2}.jsonl"), &[said("2026-11-24T09:00:00Z", "/p"), reply("m21", "2026-11-24T09:00:05Z", false, 1, 9_000, 0, 1, false), reply("m22", "2026-11-24T09:00:09Z", false, 1, 9_000, 0, 1, false)]);
        assert_ne!(files_sig(&found[1].1), sig);
        let _ = std::fs::remove_dir_all(d);
    }
}
