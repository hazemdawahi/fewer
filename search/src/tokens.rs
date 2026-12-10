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
//! What the card stands behind (1.3, after the founder's own card said "10% more" from a chat
//! that never ran with Fewer). A session's `agent-setting` line that has no time takes its time
//! from the next timed line of its OWN file (Chat::file): one that ends a transcript switches
//! nothing. A session a program ran (`claude -p`: every line of its main thread that names an
//! entry point names `sdk-cli`; the VS Code extension's chats name `claude-vscode`, a terminal's
//! `cli`) is no chat of the person's: it is said in a line of its own and is in none of the
//! counts (Programs). The comparison is said only when it is fair (fair): no one chat holds
//! ONE_CHAT percent of a side's compared messages, the two sides' shares of replies that answer
//! one of Claude Code's notices (a background task's notification, another session's message),
//! not a message the person sent, are within TOLD_APART points, and the percent holds when the
//! compared messages are drawn again (redraw). Else the card says why in one line, and where the
//! tokens with fewer are, each a count (where_lines): the chats themselves and their helpers
//! (their share, and what a reply re-reads), and the share read while work the chat had started
//! in the background was running (from the tool's result that names the task until its
//! notification says how it ended). When the side with fewer is not lower, the card says that no
//! saving shows: never "about 0 tokens saved".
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

const USAGE: &str = "usage: fewer tokens [--here] [--split YYYY-MM-DD[THH:MM]] [--why] [--json]";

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
    /// what the chats' own threads did (1.3): the card says where the tokens with fewer are from
    /// it, and tests its comparison with it (fair)
    pub own: Own,
    /// each chat's messages on this side (1.3): the spot and the tokens of each, a list a chat;
    /// the card tests its comparison with them (fair). From counts kept before 1.3: each spot's
    /// messages at their mean there (spread)
    pub each: Vec<Vec<(u8, u64)>>,
    /// the sessions a program ran (1.3; Chat::program): no chats of the person's, so in none of
    /// the counts above
    pub programs: Programs,
}

/// What the chats' own threads (their main conversations) did on a side, of the chats whose counts
/// hold it (counted by 1.3 or later: counts kept before have none, and their chats are in none of
/// these): their replies and those replies' tokens; of them, those that answer one of Claude
/// Code's notices (a background task's notification, another session's message: Said::Notice),
/// not a message the person sent; and those made while work the chat had started in the
/// background was running (Ev::Task until Ev::Ended).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Own {
    pub replies: u64,
    pub tokens: u64,
    pub told: u64,
    pub told_tokens: u64,
    pub busy: u64,
    pub busy_tokens: u64,
}

impl Own {
    fn add(&mut self, o: &Own) {
        self.replies += o.replies;
        self.tokens += o.tokens;
        self.told += o.told;
        self.told_tokens += o.told_tokens;
        self.busy += o.busy;
        self.busy_tokens += o.busy_tokens;
    }
}

/// The sessions a program ran on a side: how many, their replies (their helpers' too) and tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Programs {
    pub sessions: u64,
    pub replies: u64,
    pub tokens: u64,
}

impl Programs {
    fn add(&mut self, o: &Programs) {
        self.sessions += o.sessions;
        self.replies += o.replies;
        self.tokens += o.tokens;
    }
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

/// The comparison is one chat's, not fewer's, when one chat holds this percent or more of a
/// side's compared messages (the founder's: one chat held 79% of them with fewer).
const ONE_CHAT: u64 = 50;

/// How far apart, in percentage points, the two sides' shares of replies that answer a notice
/// may be for a message to be the same work on both. The founder's sides were 26 points apart
/// (43% with fewer, 17% before); moving his one wrongly sided chat between them moved the shares
/// by 2 and 4 points: 10 is over twice what one chat moves and under half of what made his sides
/// different work.
const TOLD_APART: u64 = 10;

/// The redraw (fair): the compared messages drawn again DRAWS times (fewer when they are many:
/// SAMPLES draws of a message in all at most, never under DRAWS_LEAST), from SEED, the same on
/// every run. The percent holds when the middle nine tenths of the redrawn percents (the 5th to
/// the 95th of a hundred) lie on one side of zero and no more than SPREAD points apart: the card
/// says a whole percent, and one that moves by more than 10 points either way when the same
/// messages are drawn again says nothing (the founder's ran from 14% to 54% fewer: 40 points).
const DRAWS: usize = 2_000;
const DRAWS_LEAST: usize = 200;
const SAMPLES: usize = 40_000_000;
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const SPREAD: f64 = 20.0;

/// The entry point Claude Code names in the lines of a session a program ran (`claude -p`).
const PROGRAM_ENTRY: &str = "sdk-cli";

/// A background task's notification, as Claude Code names it in a line's `origin` and in a
/// queued command's `commandMode`; and how one says its task ended (any other word, or none: a
/// monitor's line, the task still runs).
const NOTIFICATION: &str = "task-notification";
const ENDED: [&str; 4] = ["completed", "failed", "killed", "stopped"];

/// The tools that stop a background task (their call names it: `task_id`, or `shell_id`).
const STOP_TOOLS: [&str; 3] = ["TaskStop", "KillShell", "KillBash"];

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
        self.own.add(&o.own);
        self.each.extend(o.each.iter().cloned());
        self.programs.add(&o.programs);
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

/// Why a comparison is not said though each side has the chats for one: it would not be fair.
#[derive(Clone, Debug, PartialEq)]
enum Unfair {
    /// one chat holds this percent of a side's compared messages (true: of the side with fewer)
    OneChat(bool, u64),
    /// the percent of the chats' own replies that answer a notice, with fewer and before
    Told(u64, u64),
    /// the percent drawn again: its 5th and its 95th of a hundred (percent fewer; negative: more)
    Unstable(f64, f64),
}

impl Unfair {
    /// Why, in plain words, each number a count.
    fn why(&self) -> String {
        let pct = |p: f64| if p < 0.0 { format!("{:.0}% more", -p) } else { format!("{p:.0}% fewer") };
        match self {
            Unfair::OneChat(with, p) => format!("one chat holds {p}% of the messages compared {}, so the percent would be that chat's, not fewer's", if *with { "with fewer" } else { "before fewer" }),
            Unfair::Told(now, was) => format!("{now}% of your chats' own replies with fewer answer a background task's notice or another session, not a message you sent ({was}% before), so a message is not the same work on both sides"),
            Unfair::Unstable(low, high) => format!("it does not hold when the same messages are drawn again: from {} to {}", pct(*low), pct(*high)),
        }
    }

    /// Why, in one plain sentence with its reason, for the plain card (plain_card): the same
    /// counts as `why`.
    fn short(&self) -> String {
        let pct = |p: f64| if p < 0.0 { format!("{:.0}% more", -p) } else { format!("{p:.0}% fewer") };
        match self {
            Unfair::OneChat(with, p) => format!("One chat has {p}% of your messages {}, so a number would show only that chat.", if *with { "with Fewer" } else { "before Fewer" }),
            Unfair::Told(now, was) => format!("With Fewer, {now}% of Claude's steps answer background work, not you ({was}% before)."),
            Unfair::Unstable(low, high) => format!("The number is not steady: from {} to {} when counted again.", pct(*low), pct(*high)),
        }
    }
}

/// What the card's comparison comes to: none (too few chats on a side, or too few of fewer's
/// messages where before has some), one that is fair and said, or one that is not said, and why.
#[derive(Debug)]
enum Compared {
    None,
    Fair(Same),
    Unfair(Unfair),
}

fn compared(before: &Totals, after: &Totals) -> Compared {
    match comparison(before, after) {
        None => Compared::None,
        Some(s) => fair(before, after).map_or(Compared::Fair(s), Compared::Unfair),
    }
}

/// Whether the two sides are comparable, message for message: None when they are, else the first
/// reason they are not. (1) One chat holds ONE_CHAT percent or more of a side's compared messages
/// (those at the spots same_spots compares): the percent would say what that chat did. (2) The
/// share of the chats' own replies that answer one of Claude Code's notices, not a message the
/// person sent, differs between the sides by more than TOLD_APART points (where both sides have
/// chats whose counts say it): a message is then not the same work on both. (3) The percent does
/// not hold when the compared messages are drawn again (redraw).
fn fair(before: &Totals, after: &Totals) -> Option<Unfair> {
    let spots: Vec<bool> = (0..AT_SPOTS).map(|k| after.at.get(k).is_some_and(|x| x.0 > 0) && before.at.get(k).is_some_and(|x| x.0 >= MIN_AT)).collect();
    for (with, t) in [(true, after), (false, before)] {
        let per: Vec<u64> = t.each.iter().map(|chat| chat.iter().filter(|m| spots[m.0 as usize % AT_SPOTS]).count() as u64).collect();
        let (all, most) = (per.iter().sum::<u64>(), per.iter().copied().max().unwrap_or(0));
        if all > 0 && most * 100 >= all * ONE_CHAT {
            return Some(Unfair::OneChat(with, most * 100 / all));
        }
    }
    let (a, b) = (&after.own, &before.own);
    if a.replies > 0 && b.replies > 0 {
        let (x, y) = (a.told as u128 * b.replies as u128, b.told as u128 * a.replies as u128);
        if x.abs_diff(y) * 100 > TOLD_APART as u128 * a.replies as u128 * b.replies as u128 {
            let pct = |o: &Own| (o.told * 100 + o.replies / 2) / o.replies;
            return Some(Unfair::Told(pct(a), pct(b)));
        }
    }
    // (on one side of zero: as the card would say them, in whole percent, so that two sides alike
    // to the token, whose redrawn percents fall a fraction of a point either way, hold)
    let (low, high) = redraw(before, after, &spots)?;
    ((low.round() < 0.0 && high.round() > 0.0) || high - low > SPREAD).then_some(Unfair::Unstable(low, high))
}

/// The comparison's percent when its messages are drawn again: fewer's compared messages drawn
/// anew from themselves, as many as they are (any of them may come twice or not at all), and at
/// each spot before's messages from themselves, as many as there are; the percent worked out as
/// same_spots does; and so DRAWS times, from SEED (whole numbers until the last division: the
/// same on every computer). Its 5th and 95th of a hundred, in percent fewer (negative: more).
/// None when the sides' messages are not known one by one (counts made by hand in a test).
fn redraw(before: &Totals, after: &Totals, spots: &[bool]) -> Option<(f64, f64)> {
    let at = |k: u8| spots.get(k as usize).copied().unwrap_or(false);
    let now: Vec<(u8, u64)> = after.each.iter().flatten().filter(|m| at(m.0)).copied().collect();
    let mut was: Vec<Vec<u64>> = vec![Vec::new(); AT_SPOTS];
    for m in before.each.iter().flatten().filter(|m| at(m.0)) {
        was[m.0 as usize].push(m.1);
    }
    if now.is_empty() || now.iter().any(|m| was[m.0 as usize].is_empty()) {
        return None;
    }
    let all = now.len() + was.iter().map(Vec::len).sum::<usize>();
    let draws = (SAMPLES / all).clamp(DRAWS_LEAST, DRAWS);
    // (xorshift64*: a number below `n`, by its high bits)
    let mut x = SEED;
    let mut below = move |n: usize| {
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        ((x.wrapping_mul(0x2545_F491_4F6C_DD1D) as u128 * n as u128) >> 64) as usize
    };
    let mut got = Vec::with_capacity(draws);
    for _ in 0..draws {
        let mut n = [0u64; AT_SPOTS];
        let mut a = 0u128;
        for _ in 0..now.len() {
            let (k, t) = now[below(now.len())];
            n[k as usize] += 1;
            a += t as u128;
        }
        let mut b = 0f64;
        for (k, list) in was.iter().enumerate().filter(|(k, _)| n[*k] > 0) {
            let sum: u128 = (0..list.len()).map(|_| list[below(list.len())] as u128).sum();
            b += n[k] as f64 * sum as f64 / list.len() as f64;
        }
        if b > 0.0 {
            got.push(100.0 * (1.0 - a as f64 / b));
        }
    }
    got.sort_by(f64::total_cmp);
    let of = |part: usize| got.get((got.len() * part / 100).min(got.len().saturating_sub(1))).copied();
    of(5).zip(of(95))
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
    said(o) == Said::Sent
}

/// What a main-thread user line is to the replies after it: a message the person sent (`sent`);
/// one of Claude Code's notices, which starts a turn the person did not (a background task's
/// notification, another session's message, a scheduled task: ahead::is_notice, or a line whose
/// `origin` names a task's notification); or neither (a tool's result, a command's output, an
/// interruption's mark, a compaction's summary, reminders alone, a helper's prompt).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    Sent,
    Notice,
    Other,
}

pub(crate) fn said(o: &Json) -> Said {
    if o.get("type").and_then(Json::str) != Some("user") || ["isMeta", "isCompactSummary", "isSidechain"].iter().any(|k| o.get(k).and_then(Json::bool) == Some(true)) {
        return Said::Other;
    }
    let of = |t: &str| {
        let t = t.trim_start();
        if NOT_SENT.iter().any(|h| t.starts_with(h)) {
            Said::Other
        } else if !crate::ahead::own_words(t).trim().is_empty() {
            Said::Sent
        } else if crate::ahead::is_notice(t) {
            Said::Notice
        } else {
            Said::Other
        }
    };
    let got = match o.get("message").and_then(|m| m.get("content")) {
        Some(Json::Str(t)) => of(t),
        Some(Json::Arr(parts)) => {
            fn kind(p: &Json) -> Option<&str> {
                p.get("type").and_then(Json::str)
            }
            let texts: Vec<&str> = parts.iter().filter(|p| kind(p) == Some("text")).filter_map(|p| p.get("text").and_then(Json::str)).collect();
            if parts.iter().any(|p| kind(p) == Some("tool_result")) || texts.first().is_some_and(|t| NOT_SENT.iter().any(|h| t.trim_start().starts_with(h))) {
                return Said::Other;
            }
            let each: Vec<Said> = texts.iter().map(|t| of(t)).collect();
            if parts.iter().any(|p| matches!(kind(p), Some("image" | "document"))) || each.contains(&Said::Sent) {
                Said::Sent
            } else if each.contains(&Said::Notice) {
                Said::Notice
            } else {
                Said::Other
            }
        }
        _ => Said::Other,
    };
    // (a line Claude Code itself marks as a task's notification, whatever its text)
    if got == Said::Other && o.get("origin").and_then(|x| x.get("kind")).and_then(Json::str) == Some(NOTIFICATION) { Said::Notice } else { got }
}

/// A user line's texts: its message's, when that is text, or its text parts.
fn texts(o: &Json) -> Vec<&str> {
    match o.get("message").and_then(|m| m.get("content")) {
        Some(Json::Str(t)) => vec![t.as_str()],
        Some(Json::Arr(parts)) => parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("text")).filter_map(|p| p.get("text").and_then(Json::str)).collect(),
        _ => Vec::new(),
    }
}

/// What one chat's lines say, as read (its own transcript, then its helpers'; each line in its
/// file's order), kept short: the counts need only these.
#[derive(Default)]
pub(crate) struct Chat {
    /// its first time, and the folder it began in
    pub(crate) start: Option<String>,
    pub(crate) cwd: Option<String>,
    switches: Vec<(String, bool)>,
    /// an `agent-setting` line of the file being read that has no time: it switches the session
    /// from the next line of that file that has one (none: it switches nothing)
    pending: Option<bool>,
    /// the file being read (Chat::file), and the other files' settings still waiting for a timed
    /// line of their own
    file: String,
    waiting: HashMap<String, bool>,
    pub(crate) main: Vec<Ev>,
    /// helpers' replies: time, message id, (input, cache writes, cache reads, output)
    pub(crate) helpers: Vec<(String, String, [u64; 4])>,
    /// whether a line of the main thread named the entry point of `claude -p` (PROGRAM_ENTRY),
    /// and whether one named another (a terminal's, the VS Code extension's, ...)
    entries: [bool; 2],
    /// the main thread's calls that stop a background task, not answered yet: the call's id, and
    /// the task it names
    stops: HashMap<String, Option<String>>,
}

/// What happened in a chat's main thread, at a time.
pub(crate) enum Ev {
    Sent(String),
    Compaction(String),
    Workflows(String, u64),
    /// a reply: its time, message id, (input, cache writes, cache reads, output) and model
    Reply(String, String, [u64; 4], Option<String>),
    /// work started in the background (starts_background), after the reply that started it
    Background(String),
    /// one of Claude Code's notices came (Said::Notice; or given to Claude while it worked, as a
    /// queued command): the replies after it answer it, until the person's next message
    Notice,
    /// a message the person sent while Claude worked, given to it as a queued command (no line of
    /// its own, so no message of the card's): the replies after it answer the person again
    Typed,
    /// work started in the background, as its tool's result names it: the task's id, and when it
    /// is over at the latest (a monitor's own time limit; seconds since 1970)
    Task(String, Option<i64>),
    /// a background task ended, as its notification says (ENDED), or a call that stopped it
    Ended(String),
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
    /// The lines that follow are of the file `name` (a chat's own transcript, a helper's; a saved
    /// piece's source). A setting that waits for a timed line waits in its own file only: it is
    /// put aside with the file it is of, and taken up again when more of that file follows (the
    /// store's pieces of a chat's files come mixed).
    pub(crate) fn file(&mut self, name: &str) {
        if self.file == name {
            return;
        }
        if let Some(lean) = self.pending.take() {
            self.waiting.insert(std::mem::take(&mut self.file), lean);
        }
        self.pending = self.waiting.remove(name);
        self.file = name.to_string();
    }

    /// Whether a program ran this session (`claude -p`): every line of its main thread that names
    /// an entry point names PROGRAM_ENTRY. (The VS Code extension runs Claude Code as a program
    /// too, and its lines name `claude-vscode`; a terminal's name `cli`; a session whose lines
    /// name none, an older Claude Code's, is a chat. One begun with `-p` and gone on in a
    /// terminal is a chat too.)
    pub(crate) fn program(&self) -> bool {
        self.entries[0] && !self.entries[1]
    }

    /// The tasks a text's notifications say have ended, each an Ev::Ended: one envelope a task
    /// (several may come in one message), its <task-id> with a <status> of ENDED.
    fn ended(&mut self, text: &str) {
        for part in text.split("<task-notification>").skip(1) {
            let part = part.split("</task-notification>").next().unwrap_or(part);
            let field = |tag: &str| {
                let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
                let a = part.find(&open)? + open.len();
                Some(part[a..a + part[a..].find(&close)?].trim())
            };
            if let (Some(id), Some(how)) = (field("task-id"), field("status"))
                && !id.is_empty()
                && ENDED.iter().any(|e| how.eq_ignore_ascii_case(e))
            {
                self.main.push(Ev::Ended(id.to_string()));
            }
        }
    }

    /// A tool's result in the main thread (at `ts`) that names work started in the background, as
    /// Claude Code 2.1.332 writes it in the line's `toolUseResult`: a command's `backgroundTaskId`
    /// (asked to run in the background, or moved there), a monitor's or a workflow's `taskId` (a
    /// monitor's with its time limit, `timeoutMs`, unless `persistent`), a helper's `agentId`
    /// with the status `async_launched`. Or that answers a call to stop a task (STOP_TOOLS)
    /// without an error: that task is over, as the result names it (`task_id`), else as the call did.
    fn task(&mut self, o: &Json, ts: &str) {
        let r = o.get("toolUseResult");
        let named = |k: &str| r.and_then(|r| r.get(k)).and_then(Json::str).filter(|v| !v.is_empty());
        if let Some(Json::Arr(parts)) = o.get("message").and_then(|m| m.get("content")) {
            for p in parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_result")) {
                if let Some(asked) = p.get("tool_use_id").and_then(Json::str).and_then(|call| self.stops.remove(call)) {
                    if p.get("is_error").and_then(Json::bool) != Some(true)
                        && let Some(id) = named("task_id").map(str::to_string).or(asked)
                    {
                        self.main.push(Ev::Ended(id));
                    }
                    return;
                }
            }
        }
        if let Some(id) = named("backgroundTaskId") {
            self.main.push(Ev::Task(id.to_string(), None));
        } else if let Some(id) = named("taskId") {
            let persistent = r.and_then(|r| r.get("persistent")).and_then(Json::bool) == Some(true);
            let limit = r.and_then(|r| r.get("timeoutMs")).and_then(Json::int).filter(|&ms| ms > 0 && !persistent);
            let over = limit.and_then(|ms| Some(crate::analyze::seconds(ts)? + (ms + 999) / 1000));
            self.main.push(Ev::Task(id.to_string(), over));
        } else if named("status") == Some("async_launched")
            && let Some(id) = named("agentId")
        {
            self.main.push(Ev::Task(id.to_string(), None));
        }
    }

    /// One line (its '\n' or not). Only a line that can matter is parsed: a reply (with usage),
    /// a user line that is no tool's result, a tool's result that names a background task, a
    /// queued command or a queued notification, an agent's setting, the first with a time or a
    /// folder.
    pub(crate) fn line(&mut self, l: &[u8]) {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let reply = s.contains("\"usage\"");
        let user_line = s.contains("\"type\":\"user\"");
        let result = user_line && s.contains("\"type\":\"tool_result\"");
        let user = user_line && !result;
        // (a tool's result that names work started in the background, or answers a call to stop
        // some; a notice or a message given to Claude while it worked, and a notification as it
        // was queued)
        let task = result && (s.contains("askId\"") || s.contains("\"async_launched\"") || self.stops.keys().any(|id| s.contains(id.as_str())));
        let queued = s.contains("\"queue") && (s.contains("\"queued_command\"") || (s.contains("\"queue-operation\"") && s.contains("<task-notification>")));
        let setting = s.contains("agent-setting");
        let first = self.start.is_none() && s.contains("\"timestamp\"");
        let folder = self.cwd.is_none() && s.contains("\"cwd\"");
        if !(reply || user || task || queued || setting || first || folder) {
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
        let helper = o.get("isSidechain").and_then(Json::bool) == Some(true);
        // (how the session was started, as the lines of its main thread name it)
        if !helper
            && matches!(kind, Some("user" | "assistant"))
            && let Some(e) = o.get("entrypoint").and_then(Json::str)
        {
            self.entries[usize::from(e != PROGRAM_ENTRY)] = true;
        }
        match kind {
            // (a notification as Claude Code queued it, at the time its task ended)
            Some("queue-operation") => {
                if o.get("operation").and_then(Json::str) == Some("enqueue")
                    && let Some(c) = o.get("content").and_then(Json::str)
                {
                    self.ended(c);
                }
            }
            // (given to Claude while it worked: a notice, or a message the person sent)
            Some("attachment") if !helper => {
                let Some(a) = o.get("attachment").filter(|a| a.get("type").and_then(Json::str) == Some("queued_command")) else { return };
                let text = match a.get("prompt") {
                    Some(Json::Str(t)) => t.as_str(),
                    Some(Json::Arr(parts)) => parts.iter().find_map(|p| p.get("text").and_then(Json::str)).unwrap_or(""),
                    _ => "",
                };
                let notice = a.get("commandMode").and_then(Json::str) == Some(NOTIFICATION) || a.get("origin").and_then(|x| x.get("kind")).and_then(Json::str) == Some(NOTIFICATION) || crate::ahead::is_notice(text);
                self.ended(text);
                self.main.push(if notice { Ev::Notice } else { Ev::Typed });
            }
            Some("user") if o.get("isCompactSummary").and_then(Json::bool) == Some(true) => self.main.push(Ev::Compaction(ts)),
            Some("user") if result => {
                if !helper {
                    self.task(&o, &ts);
                }
            }
            Some("user") => {
                let what = said(&o);
                if what != Said::Other {
                    for t in texts(&o) {
                        self.ended(t);
                    }
                    self.main.push(if what == Said::Sent { Ev::Sent(ts) } else { Ev::Notice });
                }
            }
            Some("assistant") => {
                let Some(m) = o.get("message") else { return };
                let mut background = false;
                if !helper && let Some(Json::Arr(content)) = m.get("content") {
                    let n = content.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use") && p.get("name").and_then(Json::str) == Some("Workflow")).count() as u64;
                    if n > 0 {
                        self.main.push(Ev::Workflows(ts.clone(), n));
                    }
                    background = content.iter().any(starts_background);
                    // (a call to stop a background task, and the task it names)
                    for p in content.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use") && p.get("name").and_then(Json::str).is_some_and(|n| STOP_TOOLS.contains(&n))) {
                        if let Some(call) = p.get("id").and_then(Json::str) {
                            let names = p.get("input").and_then(|i| i.get("task_id").or_else(|| i.get("shell_id"))).and_then(Json::str).map(str::to_string);
                            self.stops.insert(call.to_string(), names);
                        }
                    }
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
    /// A session a program ran (Chat::program) is no chat of the person's: its sessions, replies
    /// and tokens go to each side's `programs`, and to none of its other counts.
    fn count(self, periods: &[(String, Option<String>)], by_mode: bool, runs: &[Run], before: &mut Totals, after: &mut Totals) -> Mode {
        if !self.program() {
            return self.count_chat(periods, by_mode, runs, before, after);
        }
        let (mut b, mut a) = (Totals::default(), Totals::default());
        let mode = self.count_chat(periods, by_mode, runs, &mut b, &mut a);
        for (t, own) in [(before, b), (after, a)] {
            t.programs.add(&Programs { sessions: own.sessions, replies: own.replies, tokens: own.tokens() });
        }
        mode
    }

    fn count_chat(self, periods: &[(String, Option<String>)], by_mode: bool, runs: &[Run], before: &mut Totals, after: &mut Totals) -> Mode {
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
        // (whether the replies answer one of Claude Code's notices, not a message the person
        // sent; the tasks started in the background that have not ended, each with when it is
        // over at the latest. Only a task whose end the chat's records show, by a notification
        // or a stop, or that has a time limit of its own: of one with neither, nothing says it
        // still ran at a later reply (a command Claude Code stopped when the session closed
        // leaves no line), so it counts as running at none)
        let mut told = false;
        let mut running: HashMap<String, Option<i64>> = HashMap::new();
        let ends: HashSet<String> = self.main.iter().filter_map(|e| if let Ev::Ended(id) = e { Some(id.clone()) } else { None }).collect();
        for ev in self.main {
            match ev {
                Ev::Notice => told = true,
                Ev::Typed => told = false,
                Ev::Task(id, over) => {
                    if over.is_some() || ends.contains(&id) {
                        running.insert(id, over);
                    }
                }
                Ev::Ended(id) => {
                    running.remove(&id);
                }
                Ev::Sent(ts) => {
                    told = false;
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
                    // (what this reply of the chat's own thread answers, and whether work it
                    // started in the background was running: until its end, or its time limit)
                    let at = crate::analyze::seconds(&ts);
                    let busy = running.values().any(|over| over.zip(at).is_none_or(|(end, now)| now < end));
                    t.own.add(&Own { replies: 1, tokens: tok, told: u64::from(told), told_tokens: if told { tok } else { 0 }, busy: u64::from(busy), busy_tokens: if busy { tok } else { 0 } });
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
        let mut each: [Vec<(u8, u64)>; 2] = [Vec::new(), Vec::new()];
        for m in msgs.iter().filter(|m| m.tokens > 0 || m.replies > 0) {
            let t = side(m.late, before, after);
            t.messages += 1;
            t.add_at(m.spot, m.tokens, m.replies);
            each[usize::from(m.late)].push((m.spot as u8, m.tokens));
            if !m.at.is_empty() && (t.since.is_empty() || m.at < t.since) {
                t.since = m.at.clone();
            }
            used[usize::from(m.late)] = true;
        }
        for (late, list) in [false, true].into_iter().zip(each) {
            if !list.is_empty() {
                side(late, before, after).each.push(list);
            }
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
        // (what waits for a line of one file never takes one of the next: Chat::file)
        c.file(&p.to_string_lossy());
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

/// Why a long chat that had started work in the background never moved to a fresh one (up to
/// 1.2.20 Fewer's plugin never moved such a chat). The card promises no more: 1.3's plugin moves
/// it once it has heard the end of every task the chat started, and as built it does not hear the
/// end of a monitor's, a workflow's or a stopped task's (CARD_FIX.md part E), so for chats like
/// the founder's it would not move either.
const HELD_WHY: &str = "it never moved to a fresh chat because it had started work in the background";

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

/// Where the tokens with fewer are, said in place of a comparison that would not be fair, each
/// line a count: all of them since `day`, in how many chats and messages; the chats themselves
/// (their main threads' replies) and their helpers and workflow agents (fewer's own runs among
/// them), each with its share and what a reply of it re-reads; the share of the chats' own tokens
/// read while work they had started in the background was running (of the chats whose counts say
/// it: Own); and what would save the most in the chats themselves: a fresh chat once that work
/// has ended, with what the longest chats re-read every reply when that is HEAVY or more. (Advice
/// to the person, and no word on what Fewer's plugin does then: its fresh chats start only when
/// it has heard every task's end, which the founder's records show it often does not. Nor on the
/// helpers' part: what keeps a helper's chat small is off unless set.)
fn where_lines(day: &str, after: &Totals, busy_said: bool) -> String {
    let all = after.tokens();
    if all == 0 {
        return String::new();
    }
    let mut out = format!("  with fewer since {day}: {} tokens in {}, {}\n", human(all), chats_word(after.sessions), messages_word(after.messages));
    let helpers = after.helper_tokens.min(all);
    let (main, main_replies) = (all - helpers, after.replies.saturating_sub(after.helper_replies));
    let share = ((main as u128 * 100 + all as u128 / 2) / all as u128) as u64;
    if let Some(each) = main.checked_div(main_replies) {
        out.push_str(&format!("  your chats themselves: {share}% of them, about {} re-read every reply\n", human(each)));
    }
    if let Some(each) = helpers.checked_div(after.helper_replies) {
        out.push_str(&format!("  their helpers and workflow agents: {}%, about {} every reply\n", 100 - share, human(each)));
    }
    // (not said twice: the saving's "why so little" says it when it is there)
    if after.own.busy_tokens > 0 && !busy_said {
        let busy = (after.own.busy_tokens as u128 * 100 + after.own.tokens as u128 / 2) / after.own.tokens.max(1) as u128;
        out.push_str(&format!("  {busy}% of your chats' own tokens were read while work ran in the background\n"));
    }
    let longest = if after.heaviest >= HEAVY { format!(" (your longest chats re-read about {} tokens every reply)", human(after.heaviest)) } else { String::new() };
    out.push_str(&format!("  what would save the most in your chats themselves: a fresh chat once background work has ended{longest}\n"));
    out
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
    /// (1.3: saved.rs) what the chats re-read more than without Fewer, when its count is below
    /// zero (then `saved` is 0); what it is counted from: fresh chats, chats made small, fresh
    /// helpers, outputs given short; and the chats in those days
    pub lost: u64,
    pub fresh: u64,
    pub compact: u64,
    pub handoff: u64,
    pub short: u64,
    pub chats: u64,
    /// (1.3) what each way of making chats small would have saved on the person's own records
    /// (saved.rs `would`, WAYS' order), in `would_days` days (the card's, WOULD_DAYS where those
    /// hold under WOULD_MIN replies); and, from the store's config at the card's time (not kept in
    /// saved.json), what the person has set: `autoclear = off`, `busy` on, and the config's path
    /// as fewer prints it
    pub would: Vec<(crate::saved::Way, crate::saved::Would)>,
    pub would_days: u64,
    pub autoclear_off: bool,
    pub busy_on: bool,
    pub config: String,
    /// (1.3) the compaction point the config gives a Workflow script's agents (`helper_window = N`,
    /// savers::Window::flow); None: no line, a refused value or off, Fewer's default (none)
    pub window: Option<u64>,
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

    /// What was saved (or lost) as a part of what the chats would have re-read without Fewer:
    /// "23%" from one percent on, "0.4%" under it, "less than 0.1%" under that (never "0%" while
    /// something was saved).
    pub fn pct_text(&self) -> String {
        let part = self.saved.max(self.lost);
        let all = (self.used + self.saved).max(1) as f64;
        let p = part as f64 * 100.0 / all;
        if p >= 1.0 || part == 0 {
            format!("{}%", self.pct(part))
        } else if p >= 0.1 {
            format!("{:.1}%", (p * 10.0).floor() / 10.0)
        } else {
            "less than 0.1%".to_string()
        }
    }

    /// True when what was saved, or lost, is more than none but under 0.1% of what the chats would
    /// have re-read without Fewer (pct_text's "less than 0.1%"): no difference a count can tell
    /// from the timing of one compaction (as 407K re-read more of 5.4 billion, on real records).
    pub fn unmeasured(&self) -> bool {
        let part = self.saved.max(self.lost);
        let all = (self.used + self.saved).max(1) as f64;
        part > 0 && part as f64 * 100.0 / all < 0.1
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

/// The card's first lines: what Fewer saved in the last days, counted (saved.rs), as a number and
/// a part of what the chats would have re-read without it, always (under one percent, as the
/// number it is: never "about 0"); what it is counted from; and under one percent, why, in counts
/// of the person's own records (`after`: the card's own, since fewer). With no chat in those
/// days, that.
fn saved_lines(m: &Saved, after: &Totals) -> String {
    let days = m.days_words();
    if m.chats == 0 || m.used == 0 {
        return format!("  fewer has no chat of yours to count in {days} yet: use Claude Code as usual, then look again\n");
    }
    // (under 0.1% either way: no difference that can be told, said plainly; a real loss or saving
    // as it is)
    let mut out = if m.unmeasured() {
        format!("  fewer made no difference you can measure in {days}: your chats re-read about the same with it as without it (within 0.1%)\n")
    } else if m.lost > 0 {
        format!("  fewer saved you no tokens in {days}: your chats re-read {} more than they would have without it ({})\n", human(m.lost), m.pct_text())
    } else {
        format!("  fewer saved you {} tokens in {days}: {} of what your chats would have re-read without it\n", human(m.saved), m.pct_text())
    };
    out.push_str(&format!(
        "  counted from your chats' own records: {}, {}, {}, {}\n",
        count_words(m.fresh, "fresh chat"),
        count_words(m.compact, "chat made small"),
        count_words(m.handoff, "fresh helper"),
        count_words(m.short, "output given short")
    ));
    if m.lost > 0 || m.saved.saturating_mul(100) < m.used + m.saved {
        let mut why = Vec::new();
        if m.fresh == 0 && m.handoff == 0 {
            why.push("no chat was moved to a fresh one and no agent started afresh in those days".to_string());
        }
        // (a loss's reason, for a real loss only: under 0.1% the first line says no difference can
        // be told, and this would read as a cost)
        if m.lost > 0 && !m.unmeasured() {
            why.push("a chat Fewer kept smaller reached Claude Code's own compaction later, and re-read more until then".to_string());
        }
        if after.own.busy_tokens > 0 {
            let busy = (after.own.busy_tokens as u128 * 100 + after.own.tokens as u128 / 2) / after.own.tokens.max(1) as u128;
            why.push(format!("{busy}% of your chats' own tokens with fewer were read while work ran in the background"));
        }
        if !why.is_empty() {
            out.push_str(&format!("  why so little: {}\n", why.join("; ")));
        }
    } else {
        // (as agents: how many run for the price of one; the helpers' and workflows' own)
        let x = per_price(m.used, m.saved);
        let agents = if m.agents_used > 0 { format!("; your helpers and workflows alone: {}", per_price(m.agents_used, m.agents_saved)) } else { String::new() };
        out.push_str(&format!("  so you run {x} agents for the price of 1{agents}\n"));
    }
    // (what would change it, on their own records)
    for line in would_lines(m) {
        out.push_str(&line);
    }
    let more = m.more_total();
    if more > 0 {
        let names: Vec<String> = m.more.iter().map(|(n, _)| n.clone()).collect();
        out.push_str(&format!("  about {} more by the map's estimate with {} (fewer analyze)\n", human(more), and_words(&names)));
    }
    out
}

/// From this part of what the chats would have re-read without Fewer (percent), its saving is
/// large already: the card says no more of what would save more.
const LARGE: u64 = 50;

/// What would change the card's saving: each way of making chats small (saved.rs WAYS) that is
/// not in the person's chats in those days (a fresh chat of Fewer's; a compaction of Fewer's, or
/// `busy` set; a fresh helper), with what it would have saved on their own records when that is
/// 1% of all their tokens or more, as a part of the tokens it touches and of all, and the one
/// thing to do; the largest first. None where the saving is LARGE already. Never a promise: what
/// it would have saved in those days, about.
fn would_lines(m: &Saved) -> Vec<String> {
    use crate::saved::{AGENT_AT, COMPACT_AT, FRESH_AT, Way};
    if m.saved.saturating_mul(100) >= LARGE * (m.used + m.saved) {
        return Vec::new();
    }
    let config = if m.config.is_empty() { "Fewer's config" } else { m.config.as_str() };
    let mut lines: Vec<(i64, String)> = Vec::new();
    for (way, w) in &m.would {
        let saved = w.saved();
        if saved <= 0 || (saved as u64).saturating_mul(100) < w.all {
            continue;
        }
        let (what, whose, todo) = match way {
            Way::Fresh if m.fresh > 0 => continue,
            Way::Compact if m.busy_on || m.compact > 0 => continue,
            Way::Agents if m.handoff > 0 => continue,
            Way::Fresh => (
                format!("a fresh chat at your next message once a chat re-reads {} and no work runs in the background", human(FRESH_AT)),
                "your main chats'",
                if m.autoclear_off { "turn it on: fewer autoclear on".to_string() } else { "it comes with this version".to_string() },
            ),
            Way::Compact => (format!("Claude Code's own compaction once a chat re-reads {}, also while work runs,", human(COMPACT_AT)), "your main chats'", format!("add the line busy = compact to {config}")),
            // (1.3: a Workflow script's agents can get Claude Code's own compaction, savers::FLOW_AGENT,
            // off unless set: the person's own number, or how to set one;
            // the Agent tool's helpers have Fewer's handoff, and then no line)
            Way::Agents => (
                format!("a fresh helper or workflow agent once its own chat re-reads {}", human(AGENT_AT)),
                "your helpers' and workflow agents'",
                match m.window {
                    Some(n) => format!("for a workflow's agents your config turns on a smaller form of it: Claude Code's own compaction at {} (helper_window in {config}, from your next fewer on)", human(n)),
                    None => format!("for a workflow's agents this version brings a smaller form of it, Claude Code's own compaction, off unless set: to try it, add the line helper_window = {} to {config}, then fewer on", crate::savers::FLOW_WINDOW),
                },
            ),
        };
        let pct = |of: u64| (saved as u64 * 100 + of / 2) / of.max(1);
        lines.push((saved, format!("  {what} would have saved about {}% of {whose} tokens ({}% of all your tokens) on your own last {} days: {todo}\n", pct(w.touched), pct(w.all), m.would_days)));
    }
    lines.sort_by(|a, b| b.0.cmp(&a.0));
    lines.into_iter().take(3).map(|(_, l)| l).collect()
}

/// "1 fresh chat", "2 fresh chats", "3 chats made small", "4 outputs given short".
fn count_words(n: u64, one: &str) -> String {
    if n == 1 {
        return format!("1 {one}");
    }
    let many = match one.split_once(' ') {
        Some((first, rest)) if !one.starts_with("fresh") => format!("{first}s {rest}"),
        _ => format!("{one}s"),
    };
    format!("{} {many}", group(n))
}

/// The card, with what the map says Fewer saved (`saved`) when it saved some: then that leads, as
/// a part of what the tokens would have been without Fewer, what more could save, and the
/// benchmark's result (the per-message comparison is left out: a chat's length moves it more
/// than Fewer does).
///
/// What the map counts is what Fewer's own records show (the outputs it shortened), so it leads
/// only when that is a whole percent or more (led); under it, the card goes on to its comparison.
/// The comparison is said only when it is fair (compared): else one line says why it is not, and
/// where_lines say where the tokens with fewer are. When the side with fewer is not lower, the
/// card says that no saving shows in the comparison: never "about 0 tokens saved".
pub fn card_with(scope: &str, periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool, saved: Option<&Saved>) -> String {
    let mut out = format!("fewer: your Claude Code tokens, {scope}\n");
    match periods.first().map(|(s, _)| s.as_str()) {
        Some(when) => {
            // (since fewer's first message when it came before this period: an earlier install's)
            let day = first_day(when, after);
            // (said in place of the comparison: what the longest chats re-read is in its lines)
            let mut placed = false;
            // (first, always: what Fewer saved, counted; saved.rs)
            if let Some(m) = saved {
                out.push_str(&saved_lines(m, after));
            }
            {
                match compared(before, after) {
                    Compared::Fair(s) => {
                        out.push_str(&format!("  {} tokens per message you send since {day}, at the same point in a chat: {} now, {} before\n", percent_fewer(s.b, s.a), group(s.a.round() as u64), group(s.b.round() as u64)));
                        out.push_str(&format!("  Claude answers a message in {:.1} replies now, {:.1} before\n", s.ar, s.br));
                        match s.saved() {
                            saved if s.a < s.b && saved > 0 => out.push_str(&format!("  about {} tokens saved, in {}\n", human(saved), messages_word(s.m))),
                            _ => out.push_str(&format!("  no saving shows in this comparison, of {}\n", messages_word(s.m))),
                        }
                    }
                    Compared::Unfair(why) => {
                        out.push_str(&format!("  no before-and-after percent: {}\n", why.why()));
                        let busy_said = saved.is_some_and(|m| m.chats > 0 && m.used > 0 && (m.lost > 0 || m.saved.saturating_mul(100) < m.used + m.saved));
                        out.push_str(&where_lines(&day, after, busy_said));
                        out.push_str(&format!("  {BENCH_LINE}\n"));
                        placed = true;
                    }
                    Compared::None => {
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
                }
            }
            if let Some(l) = models_line(before, after) {
                out.push_str(&l);
            }
            if let Some(l) = one_chat_line(after) {
                out.push_str(&l);
            }
            if after.heaviest >= HEAVY && !placed {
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

/// The plain card's row names are this wide (the longest of them).
const ROW_W: usize = 41;
/// The plain card's To save more says this many ways at most.
const MORE_WAYS: usize = 2;

/// A count as the plain card says it, human's short forms in words: "3.8 billion", "2 million",
/// "534,000", "9,870".
fn plain_human(n: u64) -> String {
    let h = human(n);
    match h.strip_suffix('B').map(|v| (v, " billion")).or_else(|| h.strip_suffix('M').map(|v| (v, " million"))).or_else(|| h.strip_suffix('K').map(|v| (v, ",000"))) {
        Some((v, unit)) => format!("{v}{unit}"),
        None => h,
    }
}

/// The plain card's line of what Fewer saved in the last days (saved.rs), counted as saved_lines
/// counts it, those days named first (so that it is not read as the per-message saving or the
/// table's): the saving and its part of what the chats would have re-read without Fewer; a real
/// loss as it is; under 0.1% either way no difference, with why in a few words where the counts
/// say it; no chat in those days, that.
fn saved_plain(m: &Saved) -> String {
    let days = m.days_words();
    if m.chats == 0 || m.used == 0 {
        format!("Saved in {days}: not counted yet, no chat of yours in them")
    } else if m.unmeasured() {
        if m.fresh == 0 && m.handoff == 0 { format!("Saved in {days}: no difference you can measure (Fewer started no new chat or helper)") } else { format!("Saved in {days}: no difference you can measure (within 0.1%)") }
    } else if m.lost > 0 {
        format!("Saved in {days}: none; your chats re-read {} more than without Fewer ({})", plain_human(m.lost), m.pct_text())
    } else if m.saved == 0 {
        format!("Saved in {days}: none; your chats re-read the same as without Fewer")
    } else {
        format!("Saved in {days}: {} fewer tokens than without Fewer ({} tokens)", m.pct_text(), plain_human(m.saved))
    }
}

/// The plain card's To save more: of would_lines' ways (the same ones left out, the same numbers),
/// those the person can do something for, each with what it would have saved of all their tokens
/// and, on a line of its own, its one command or config line; the largest first, MORE_WAYS at
/// most. A fresh chat only where the person turned fresh chats off (else this version makes it by
/// itself). None where the last days hold no chat (as saved_lines). Never a fresh helper: this
/// version has no setting that brings that saving (helper_window brings a smaller form of it to a
/// workflow's agents only, not measured), so its percent is said with --why only, with its words.
fn would_plain(m: &Saved) -> Vec<String> {
    use crate::saved::{COMPACT_AT, FRESH_AT, Way};
    if m.chats == 0 || m.used == 0 || m.saved.saturating_mul(100) >= LARGE * (m.used + m.saved) {
        return Vec::new();
    }
    let config = if m.config.is_empty() { "Fewer's config" } else { m.config.as_str() };
    let mut ways: Vec<(i64, String)> = Vec::new();
    for (way, w) in &m.would {
        let saved = w.saved();
        if saved <= 0 || (saved as u64).saturating_mul(100) < w.all {
            continue;
        }
        let (what, todo) = match way {
            Way::Agents => continue,
            Way::Fresh if m.fresh > 0 || !m.autoclear_off => continue,
            Way::Compact if m.busy_on || m.compact > 0 => continue,
            Way::Fresh => (format!("a new chat at your next message once a chat reaches {} tokens.", plain_human(FRESH_AT)), "To do it, run: fewer autoclear on".to_string()),
            Way::Compact => (format!("let Claude Code shorten a chat at {} tokens, even while work runs.", plain_human(COMPACT_AT)), format!("To do it, add the line busy = compact to {config}")),
        };
        ways.push((saved, format!("  - {}% of your tokens: {what}\n    {todo}\n", (saved as u64 * 100 + w.all / 2) / w.all.max(1))));
    }
    ways.sort_by(|a, b| b.0.cmp(&a.0));
    ways.into_iter().take(MORE_WAYS).map(|(_, l)| l).collect()
}

/// `fewer tokens` (1.3): the plain card, read at a glance. What Fewer saved first, each on its
/// line and each naming what it is of ("Saved in the last 7 days:", "Saved: ... for each
/// message", "Saved per message: not known yet." with why in one sentence of its own), so that
/// none reads as the table's. Then a table of what one thing costs before Fewer and with it, each
/// with its change in words ("30% fewer", "12% more", "same"): the tokens Claude reads and the
/// steps it takes for a message at the same point in a chat (only where that is fair), and the
/// tokens a new chat starts with (where each side has MIN_CHATS chats). What the comparison is
/// counted from, in one sentence; what would save more (would_plain, or what the longest chats
/// re-read and the full card's advice for the same counts), else what to do next; and `fewer
/// tokens --why` named, for a terminal (the slash command passes no words on). With `why`, in its
/// place, under one head line, every line the card said before (card_with and the table of
/// counts, report), word for word. Every number as card_with, report and card_json count it.
/// `by_fewer`: the sides are before Fewer and with it (else before and after a time of the
/// person's own).
#[allow(clippy::too_many_arguments)]
pub fn plain_card(scope: &str, periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saving: bool, saved: Option<&Saved>, by_fewer: bool, why: bool) -> String {
    let mut out = format!("fewer: your Claude Code tokens, {scope}\n\n");
    let first = periods.first().map(|(s, _)| s.as_str());
    let day = first.map(|w| first_day(w, after)).unwrap_or_default();
    let cmp = if first.is_some() { compared(before, after) } else { Compared::None };
    // (1) the saving first, each line naming what it is of: the last days', then per message;
    // where the per-message one is not known, why, in one sentence of its own
    if let (Some(m), Some(_)) = (saved, first) {
        out.push_str(&format!("  {}\n", saved_plain(m)));
    }
    match &cmp {
        _ if first.is_none() => out.push_str("  Saved: nothing yet: fewer is not on; to turn it on: fewer install\n"),
        Compared::Fair(s) => out.push_str(&match s.saved() {
            n if s.a < s.b && n > 0 => format!("  Saved: {} tokens for each message since {day} (about {} tokens)\n", percent_fewer(s.b, s.a), plain_human(n)),
            _ => format!("  Saved: nothing per message since {day}: {} tokens for each message\n", percent_fewer(s.b, s.a)),
        }),
        Compared::Unfair(u) => out.push_str(&format!("  Saved per message: not known yet.\n  {}\n", u.short())),
        Compared::None => {
            let why = if before.sessions < MIN_CHATS {
                format!("Fewer needs {MIN_CHATS} chats before {day} to compare; you have {}.", group(before.sessions))
            } else if after.sessions < MIN_CHATS {
                format!("Fewer needs {MIN_CHATS} chats since {day} to compare; you have {}.", group(after.sessions))
            } else {
                format!("Too few of your chats before {day} were as long as yours are now.")
            };
            out.push_str(&format!("  Saved per message: not known yet.\n  {why}\n"));
        }
    }
    // (2) the table: one thing a row, before and with, and its change in words (a cost said as
    // one, never under the word saving)
    let change = |b: f64, a: f64| {
        let p = percent_fewer(b, a);
        if p.starts_with("0% ") { "same".to_string() } else { p }
    };
    let mut rows: Vec<(&str, String, String, String)> = Vec::new();
    if let Compared::Fair(s) = &cmp {
        rows.push(("tokens Claude reads to answer one message", group(s.b.round() as u64), group(s.a.round() as u64), change(s.b, s.a)));
        rows.push(("steps Claude takes for one message", format!("{:.1}", s.br), format!("{:.1}", s.ar), change(s.br, s.ar)));
    }
    if first.is_some()
        && before.sessions >= MIN_CHATS
        && after.sessions >= MIN_CHATS
        && let (Some(b), Some(a)) = (median(&before.starts), median(&after.starts))
    {
        rows.push(("tokens a new chat starts with", group(b), group(a), change(b as f64, a as f64)));
    }
    if !rows.is_empty() {
        let (hb, ha) = if by_fewer { ("before Fewer", "with Fewer") } else { ("before", "after") };
        out.push_str(&format!("\n  {:ROW_W$}{hb:>17}{ha:>13}   change\n", ""));
        for (name, b, a, change) in &rows {
            out.push_str(&format!("  {name:ROW_W$}{b:>17}{a:>13}   {change}\n"));
        }
    }
    // (3) what it is counted from, in one sentence (the counts, not a result); the chats programs
    // started on their own line
    out.push('\n');
    if first.is_some() {
        let (was, since) = if by_fewer { ("before Fewer".to_string(), format!("since {day}")) } else { (format!("before {day}"), "since".to_string()) };
        out.push_str(&format!(
            "  Counted from {} of your chats {was} and {} {since} ({} and {} messages).\n",
            group(before.sessions),
            group(after.sessions),
            group(before.messages),
            group(after.messages)
        ));
    } else {
        out.push_str(&format!("  So far: {} ({}, {}, {} tokens).\n", chats_word(before.sessions), messages_word(before.messages), replies_word(before.replies), human(before.tokens())));
    }
    let mut programs = before.programs;
    programs.add(&after.programs);
    if programs.sessions > 0 {
        let steps = if programs.replies == 1 { "1 step".to_string() } else { format!("{} steps", group(programs.replies)) };
        out.push_str(&format!("  Not in these counts: {} that programs started, not you ({steps}, {} tokens).\n", chats_word(programs.sessions), plain_human(programs.tokens)));
    }
    // (4) what would save more: the ways the person can turn on, else the longest chats with the
    // full card's advice for the same counts (where the comparison is not fair, where_lines'),
    // else what to do next
    let ways = saved.filter(|_| first.is_some()).map(would_plain).unwrap_or_default();
    if let Some(m) = saved.filter(|_| !ways.is_empty()) {
        out.push_str(&format!("  To save more (what each one alone would have saved in your last {} days):\n", m.would_days));
        ways.iter().for_each(|l| out.push_str(l));
    } else if first.is_some() && after.heaviest >= HEAVY {
        let best = if matches!(cmp, Compared::Unfair(_)) { "A new chat once background work has ended saves the most." } else { "A new chat for each new task saves the most." };
        out.push_str(&format!("  To save more: your longest chats re-read about {} tokens at every step.\n  {best}\n", plain_human(after.heaviest)));
    } else if first.is_some() && is_on(periods) && saving {
        out.push_str("  Next: use Claude Code as usual, then run fewer tokens again.\n");
    }
    if let Some((_, Some(off))) = periods.last() {
        out.push_str(&format!("  fewer is off since {}: fewer on turns it on again\n", day_words(off)));
    }
    if !saving {
        out.push_str("  your Claude Code chats are not being saved now (fewer memory sessions on), so this does not grow\n");
    }
    // (5) the rest, word for word, with --why
    if why {
        let full = card_with(scope, periods, before, after, saving, saved);
        out.push_str("\nAll the details:\n");
        out.push_str(full.split_once('\n').map_or("", |(_, rest)| rest));
        out.push('\n');
        out.push_str(&report(first, by_fewer, before, after));
    } else {
        out.push_str("  More: run fewer tokens --why in a terminal\n\nCounted on this computer, from your own Claude Code chats.\n");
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
    // (the card's comparison, when it says one: a fair one only)
    // (what Fewer saved, counted, as the card's first line says it, whenever it has chats to count)
    let counted = saved.filter(|m| m.chats > 0 && m.used > 0);
    let same = match counted {
        Some(_) => None,
        None => match compared(before, after) {
            Compared::Fair(s) => Some(s),
            _ => None,
        },
    };
    if let Some(m) = counted {
        let days = if m.days == 1 { "a day".to_string() } else { format!("{} days", m.days) };
        if m.unmeasured() {
            tries.push(format!("Fewer: no difference you can measure in {days}"));
        } else if m.lost > 0 {
            tries.push(format!("Fewer: no tokens saved in {days}"));
        } else {
            tries.push(format!("Fewer: saved {} tokens in {days}, {}", human(m.saved), m.pct_text()));
            tries.push(format!("Fewer: saved {} tokens in {days}", human(m.saved)));
        }
    } else if let Some(s) = same {
        let pct = percent_fewer(s.b, s.a);
        match s.saved() {
            saved if s.a < s.b && saved > 0 => tries.push(format!("Fewer: {pct} tokens per message, about {} saved", human(saved))),
            _ => tries.push(format!("Fewer: {pct} tokens per message since {}", first_day(when, after))),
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
    // (the sessions a program ran, on either side: no chats of the person's, so apart)
    let mut programs = before.programs;
    programs.add(&after.programs);
    if programs.sessions > 0 {
        out.push_str(&format!("and {} that programs ran ({}, {} tokens): in none of the counts above\n", sessions_word(programs.sessions), replies_word(programs.replies), human(programs.tokens)));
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

fn sessions_word(n: u64) -> String {
    if n == 1 { "1 session".into() } else { format!("{} sessions", group(n)) }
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
/// And whether they hold what 1.3's card stands behind (`fair`: what the chat's own thread did,
/// each message's tokens, whether a program ran it; a line kept before has none of these: it
/// loads with its other counts as they are, its messages at each spot's mean (spread), and its
/// chat is counted again while its files are there, which also puts a chat that an untimed
/// `agent-setting` line had sided by another file's time back on its own side).
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    sig: String,
    cwd: String,
    before: Totals,
    after: Totals,
    mode: Mode,
    models: bool,
    held: bool,
    fair: bool,
}

impl Kept {
    /// Whether these counts hold all the card reads from this chat: while they do and its sources
    /// are as they were, it is not read again.
    fn whole(&self) -> bool {
        self.models && self.fair && (self.held || !may_be_held(&self.after))
    }
}

/// A side's `own` as kept: [replies, tokens, told, its tokens, busy, its tokens]. (Beside the
/// counts, as the models are.)
fn own_json(o: &Own) -> Json {
    Json::Arr([o.replies, o.tokens, o.told, o.told_tokens, o.busy, o.busy_tokens].iter().map(|&x| Json::from(x)).collect())
}

fn own_of(j: &Json) -> Option<Own> {
    let n = |x: &Json| x.int().filter(|&i| i >= 0).map(|i| i as u64);
    let [replies, tokens, told, told_tokens, busy, busy_tokens] = j.arr()? else { return None };
    Some(Own { replies: n(replies)?, tokens: n(tokens)?, told: n(told)?, told_tokens: n(told_tokens)?, busy: n(busy)?, busy_tokens: n(busy_tokens)? })
}

/// A side's sessions that a program ran, as kept: [sessions, replies, tokens].
fn programs_json(p: &Programs) -> Json {
    Json::Arr([p.sessions, p.replies, p.tokens].iter().map(|&x| Json::from(x)).collect())
}

fn programs_of(j: &Json) -> Option<Programs> {
    let n = |x: &Json| x.int().filter(|&i| i >= 0).map(|i| i as u64);
    let [sessions, replies, tokens] = j.arr()? else { return None };
    Some(Programs { sessions: n(sessions)?, replies: n(replies)?, tokens: n(tokens)? })
}

/// A chat's messages on a side, as kept: [spot, tokens, spot, tokens, ...], in their order.
fn each_json(e: &[Vec<(u8, u64)>]) -> Json {
    Json::Arr(e.iter().flatten().flat_map(|&(k, t)| [Json::from(u64::from(k)), Json::from(t)]).collect())
}

fn each_of(j: &Json) -> Option<Vec<Vec<(u8, u64)>>> {
    let v = j.arr()?;
    if v.len() % 2 != 0 {
        return None;
    }
    let one = |c: &[Json]| Some((c[0].int().filter(|&k| (0..AT_SPOTS as i64).contains(&k))? as u8, c[1].int().filter(|&i| i >= 0)? as u64));
    let list = v.chunks(2).map(one).collect::<Option<Vec<_>>>()?;
    Some(if list.is_empty() { Vec::new() } else { vec![list] })
}

/// A chat's messages on a side from counts kept before 1.3, which hold them by spot only: each
/// spot's messages at their mean there (the first one with what is left over, so that they add
/// up).
fn spread(at: &[(u64, u64, u64)]) -> Vec<Vec<(u8, u64)>> {
    let mut list = Vec::new();
    for (k, &(n, tokens, _)) in at.iter().enumerate().take(AT_SPOTS) {
        for i in 0..n {
            list.push((k as u8, tokens / n + if i == 0 { tokens % n } else { 0 }));
        }
    }
    if list.is_empty() { Vec::new() } else { vec![list] }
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
        own: Own::default(),
        each: Vec::new(),
        programs: Programs::default(),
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
        // (what 1.3's card stands behind: what the chat's own thread did, each message, the
        // sessions a program ran; none in a line kept before, whose messages are spread by spot)
        let more = (|| Some((own_of(o.get("bo")?)?, own_of(o.get("ao")?)?, each_of(o.get("bx")?)?, each_of(o.get("ax")?)?, programs_of(o.get("bp")?)?, programs_of(o.get("ap")?)?)))();
        let fair = more.is_some();
        match more {
            Some((bo, ao, bx, ax, bp, ap)) => {
                (before.own, after.own, before.each, after.each, before.programs, after.programs) = (bo, ao, bx, ax, bp, ap);
            }
            None => (before.each, after.each) = (spread(&before.at), spread(&after.at)),
        }
        out.insert(k.to_string(), Kept { sig: sig.to_string(), cwd, before, after, mode, models, held: marks.is_some(), fair });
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
        if e.fair {
            line.extend([("bo", own_json(&e.before.own)), ("ao", own_json(&e.after.own)), ("bx", each_json(&e.before.each)), ("ax", each_json(&e.after.each)), ("bp", programs_json(&e.before.programs)), ("ap", programs_json(&e.after.programs))]);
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
            // (the file this piece is of: the chat's own transcript, or a helper's)
            c.file(r.s("source").unwrap_or(""));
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
                k.insert(key, Kept { sig, cwd: String::new(), before: b, after: a, mode, models: true, held: true, fair: true });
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
    let (mut here, mut split, mut line_only, mut json_out, mut why) = (false, None, false, false, false);
    let mut it = args.iter().map(|a| a.to_str());
    while let Some(a) = it.next() {
        match a {
            Some("--here") => here = true,
            // (every number of the card, as JSON)
            Some("--json") => json_out = true,
            // (the plain card and, under it, every line of the full one: why, where the tokens are)
            Some("--why") => why = true,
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
                println!("{USAGE}\n\nWhat Fewer saved you in the last 7 days, first: each chat replayed as it would have been\nwithout what Fewer did (its fresh chats, the chats it made small, fresh helpers, outputs it gave\nshort), from the chats' own records; --json prints every number of the card. Then how many\ntokens a message you send to Claude Code costs before fewer and with it, at the\nsame point in a chat, when that is fair, and what would save more; --why adds every line of\nthe full card (why, where your tokens go, all the counts): counted on this computer from your\nClaude Code chats (token counts only; and fewer's own helper and web runs). All your projects,\nor this one with --here; --split TIME compares before and after a time of your own (UTC,\nYYYY-MM-DD or YYYY-MM-DDTHH:MM). For all your projects it also writes the one line Fewer's\nClaude Code plugin shows above the prompt ({LINE} in the store); --line writes only that and\nprints nothing.");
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
        chats.insert(id.clone(), Kept { sig, cwd, before: b, after: a, mode, models: true, held: true, fair: true });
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
    if json_out {
        println!("{}", card_json(&scope, &before, &after, saved.as_ref()));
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
        // (only sessions that programs ran: said, as under the table)
        let mut programs = before.programs;
        programs.add(&after.programs);
        if programs.sessions > 0 {
            println!("  {} that programs ran ({}, {} tokens) are no chats of yours: not counted here", sessions_word(programs.sessions), replies_word(programs.replies), human(programs.tokens));
        }
        return 0;
    }
    // (the plain card; with --why every line the card said before 1.3's plain one, under it)
    print!("{}", plain_card(&scope, &periods, &before, &after, saving, saved.as_ref(), by_mode, why));
    0
}

/// `fewer tokens --json`: every number of the card: what Fewer saved in the last days (saved.rs;
/// null where it is not counted: one project, a time of the person's own, chats not read), with
/// its part as the card says it; each side's counts; the comparison, when it is fair (null else).
fn card_json(scope: &str, before: &Totals, after: &Totals, saved: Option<&Saved>) -> Json {
    let side = |t: &Totals| {
        Json::o(vec![
            ("chats", Json::from(t.sessions)),
            ("messages", Json::from(t.messages)),
            ("replies", Json::from(t.replies)),
            ("tokens", Json::from(t.tokens())),
            ("helper_tokens", Json::from(t.helper_tokens)),
            ("program_sessions", Json::from(t.programs.sessions)),
        ])
    };
    let saved = match saved {
        None => Json::Null,
        Some(m) => {
            let more = m.more.iter().map(|(n, t)| Json::Arr(vec![n.as_str().into(), Json::from(*t)])).collect();
            Json::o(vec![
                ("days", Json::from(m.days)),
                ("used", Json::from(m.used)),
                ("saved", Json::from(m.saved)),
                ("lost", Json::from(m.lost)),
                ("part", m.pct_text().into()),
                ("fresh_chats", Json::from(m.fresh)),
                ("made_small", Json::from(m.compact)),
                ("fresh_helpers", Json::from(m.handoff)),
                ("outputs_short", Json::from(m.short)),
                ("chats", Json::from(m.chats)),
                ("agents_used", Json::from(m.agents_used)),
                ("agents_saved", Json::from(m.agents_saved)),
                ("more", Json::Arr(more)),
                // (what each way of making chats small would have saved on their own records, in
                // would_days days, and whether the card says it)
                (
                    "would",
                    Json::Arr(
                        m.would
                            .iter()
                            .map(|(w, x)| Json::o(vec![("id", w.id().into()), ("tokens", Json::from(x.touched)), ("saved", Json::from(x.saved())), ("all", Json::from(x.all)), ("times", Json::from(x.times))]))
                            .collect(),
                    ),
                ),
                ("would_days", Json::from(m.would_days)),
            ])
        }
    };
    let same = match compared(before, after) {
        Compared::Fair(s) => Json::o(vec![
            ("now", Json::from(s.a.round() as u64)),
            ("before", Json::from(s.b.round() as u64)),
            ("replies_now", format!("{:.1}", s.ar).into()),
            ("replies_before", format!("{:.1}", s.br).into()),
            ("saved", Json::from(s.saved())),
            ("messages", Json::from(s.m)),
        ]),
        _ => Json::Null,
    };
    Json::o(vec![("v", Json::from(1u64)), ("scope", scope.into()), ("saved", saved), ("before", side(before)), ("after", side(after)), ("compared", same)])
}

/// The days of the map the card and the line say Fewer saved in.
const SAVED_DAYS: u64 = 7;
/// What the map said, kept in the store for the line counted in the background (SAVED_EVERY).
const SAVED_FILE: &str = "saved.json";
const SAVED_V: i64 = 4;
/// The line counted in the background uses what the map said this many seconds ago at most.
const SAVED_EVERY: i64 = 3600;
/// What each way would have saved (Saved::would) is replayed on WOULD_DAYS days where the card's
/// days hold under WOULD_MIN replies (main threads, helpers and workflow agents together).
const WOULD_DAYS: u64 = 14;
const WOULD_MIN: u64 = 1_000;

/// What the map of the last SAVED_DAYS days says Fewer saved (analyze::Map::card_saved), kept in
/// the store; for the line counted in the background (`kept_ok`) as it was kept when that is
/// newer than SAVED_EVERY, so that the map is not made at each start.
fn saved_now(home: &Path, kept_ok: bool) -> Option<Saved> {
    let now = crate::times::now_ms().div_euclid(1000);
    if kept_ok
        && let Some((at, s)) = std::fs::read(home.join(SAVED_FILE)).ok().and_then(|b| json::parse(&b).ok()).and_then(|j| saved_of(&j))
        && (0..SAVED_EVERY).contains(&(now - at))
    {
        return s.map(|s| as_set(home, s));
    }
    let places = crate::sessions::Places::from_env();
    let map = crate::analyze::analyze(home, &places, SAVED_DAYS, now);
    let mut s = map.card_saved();
    // (what each way would have saved: on WOULD_DAYS days where the card's hold too few replies)
    if let Some(s) = s.as_mut()
        && map.would[0].replies < WOULD_MIN
    {
        let wide = crate::analyze::analyze(home, &places, WOULD_DAYS, now);
        if wide.would[0].replies > map.would[0].replies {
            s.would = crate::saved::WAYS.into_iter().zip(wide.would).collect();
            s.would_days = WOULD_DAYS;
        }
    }
    let _ = store::write_atomic(&home.join(SAVED_FILE), format!("{}\n", saved_json(now, s.as_ref())).as_bytes());
    s.map(|s| as_set(home, s))
}

/// What the person has set in the store's config now, for the card's lines of what would save
/// more (Saved::would): `autoclear = off`, `busy = compact` or `busy = fresh`, and the config's
/// path as fewer prints it.
fn as_set(home: &Path, s: Saved) -> Saved {
    let cfg = config::read(home);
    let word = |k: &str| config::get(&cfg, k).map(|v| v.split('#').next().unwrap_or_default().trim().to_ascii_lowercase()).unwrap_or_default();
    let window = crate::savers::helper_window(&config::text(home)).ok().and_then(crate::savers::Window::flow);
    Saved { autoclear_off: word("autoclear") == "off", busy_on: matches!(word("busy").as_str(), "compact" | "fresh"), config: crate::perms::tilde(&config::path(home)), window, ..s }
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
                ("lost", Json::from(s.lost)),
                ("fresh", Json::from(s.fresh)),
                ("compact", Json::from(s.compact)),
                ("handoff", Json::from(s.handoff)),
                ("short", Json::from(s.short)),
                ("chats", Json::from(s.chats)),
                ("would", Json::Arr(s.would.iter().map(|(w, x)| Json::Arr(vec![w.id().into(), Json::from(x.all), Json::from(x.touched), Json::from(x.with), Json::from(x.times), Json::from(x.replies)])).collect())),
                ("would_days", Json::from(s.would_days)),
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
    let mut would = Vec::new();
    for w in s.get("would")?.arr()? {
        let [id, rest @ ..] = w.arr()? else { return None };
        let n: Vec<u64> = rest.iter().map(|x| x.int().filter(|&i| i >= 0).map(|i| i as u64)).collect::<Option<_>>()?;
        let &[all, touched, with, times, replies] = n.as_slice() else { return None };
        would.push((crate::saved::Way::of_id(id.str()?)?, crate::saved::Would { all, touched, with, times, replies }));
    }
    Some((
        at,
        Some(Saved {
            days: n("days")?,
            used: n("used")?,
            saved: n("saved")?,
            more,
            agents_used: n("agents_used")?,
            agents_saved: n("agents_saved")?,
            lost: n("lost")?,
            fresh: n("fresh")?,
            compact: n("compact")?,
            handoff: n("handoff")?,
            short: n("short")?,
            chats: n("chats")?,
            would,
            would_days: n("would_days")?,
            ..Saved::default()
        }),
    ))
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
    // (none only where there is truly nothing to count: no chat in those days)
    let Some(m) = saved.filter(|m| m.chats > 0 && m.used > 0) else {
        let days = Saved { days: saved.map_or(SAVED_DAYS, |m| m.days), ..Saved::default() }.days_words();
        return Err(format!("the token card has no chat of yours to count in {days} (fewer tokens shows it)"));
    };
    let pct = m.pct(m.saved);
    // (the card's own words for its part: under 1% as the number it is, "<0.1%" shorter)
    let value = if m.lost > 0 { "0%".to_string() } else { m.pct_text().replace("less than ", "<") };
    let words = format!("{BADGE_LABEL}: {value} in {}, counted {day}", m.days_words());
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
            Totals { sessions: 1, messages: 1, replies: 3, helper_replies: 1, input: 16, cache_write: 70_500, cache_read: 40_010, output: 600, helper_tokens: 30_005, starts: vec![40_010], compactions: 0, workflows: 1, at: vec![(1, 110_526, 2)], heaviest: 0, since: "2026-11-20T10:00:00Z".into(), models: BTreeMap::new(), top: Top { tokens: 110_526, held: (0, 0) }, own: Own { replies: 2, tokens: 80_521, ..Own::default() }, each: vec![vec![(0, 110_526)]], programs: Programs::default() }
        );
        // (on the other side of the split, m3 is a message of its own; the compaction started
        // the count again: message 1)
        assert_eq!(a, Totals { sessions: 1, messages: 1, replies: 1, input: 2, cache_write: 1_000, cache_read: 30_000, output: 50, compactions: 1, at: vec![(1, 31_002, 1)], since: "2026-11-24T09:00:01Z".into(), top: Top { tokens: 31_002, held: (0, 0) }, own: Own { replies: 1, tokens: 31_002, ..Own::default() }, each: vec![vec![(0, 31_002)]], ..Totals::default() });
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
            one.each.push(Vec::new());
            for k in 1..=len {
                one.add_at(spot(k), base + k * grow, replies);
                one.each[0].push((spot(k) as u8, base + k * grow));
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
        // before: 12 short chats and two of 300 messages; with fewer: 10 short ones and two
        // marathons of 600, each message 80% of before's at the same point. Per message in all, the
        // marathons make fewer look worse (over 50% more); at the same point in a chat, it is 20%
        // fewer. (No chat has half of a side's compared messages: fair.)
        let mut before = chats(12, 20, 40_000, 1_000, 5);
        before.add(&chats(2, 300, 40_000, 1_000, 5));
        let mut after = chats(10, 20, 32_000, 800, 2);
        after.add(&chats(2, 600, 32_000, 800, 2));
        let per = |t: &Totals| t.tokens() as f64 / t.messages as f64;
        assert!(per(&after) > per(&before) * 1.5);
        let c = card("all projects", &on, &before, &after, true);
        let s = same_spots(&before, &after).unwrap();
        // (the spots before has: messages 1-304 of a chat; 10 * 20 + 2 * 304 of 1,400)
        assert_eq!(s.m, 808, "{c}");
        assert!(s.a > s.b * 0.75 && s.a < s.b * 0.85 && s.ar == 2.0 && s.br == 5.0, "{s:?}");
        assert_eq!(fair(&before, &after), None);
        assert!(
            c.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  {} tokens per message you send since {day}, at the same point in a chat: ", percent_fewer(s.b, s.a)))
                && c.contains(" fewer tokens per message")
                && c.contains("\n  Claude answers a message in 2.0 replies now, 5.0 before\n")
                && c.contains(" tokens saved, in 808 messages\n"),
            "{c}"
        );
        // the marathons are named
        assert!(c.ends_with("  your longest chats re-read about 272K tokens every reply: a new chat for each new task saves the most\n"), "{c}");
        // fewer than 10 chats on a side: no percent, why, what is known and the benchmark
        let few = card("all projects", &on, &chats(2, 20, 40_000, 1_000, 5), &after, true);
        assert!(few.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  too few chats before {day} to compare yet (2; it needs 10)\n  since {day}: 12 chats, 1,400 messages; a new chat starts at 32,800 tokens\n  {BENCH_LINE}\n")), "{few}");
        let few = card("all projects", &on, &before, &chats(3, 20, 20_000, 500, 2), true);
        assert!(few.contains(&format!("  too few chats since {day} to compare yet (3; it needs 10)\n")) && !few.contains("longest"), "{few}");
        // enough chats, but most messages since are further into a chat than any before: too few
        let mut long = chats(10, 20, 20_000, 500, 2);
        long.add(&chats(1, 5_000, 20_000, 500, 2));
        let few = card("all projects", &on, &before, &long, true);
        assert!(few.contains(&format!("  too few chats before {day} as long as yours now to compare yet\n")), "{few}");
        // fewer worse at the same point: it says so, and that no saving shows (never "about 0
        // tokens saved"); the same to the token: no saving either
        let worse = card("all projects", &on, &chats(10, 20, 20_000, 500, 2), &chats(10, 20, 40_000, 1_000, 2), true);
        assert!(worse.contains("% more tokens per message you send since ") && worse.contains("\n  no saving shows in this comparison, of 200 messages\n") && !worse.contains("tokens saved"), "{worse}");
        let same = card("all projects", &on, &chats(10, 20, 20_000, 500, 2), &chats(10, 20, 20_000, 500, 2), true);
        assert!(same.contains("  0% fewer tokens per message you send since ") && same.contains("\n  no saving shows in this comparison, of 200 messages\n") && !same.contains("tokens saved"), "{same}");
        // with fewer since an earlier install than this period: since its first message
        let mut early = after.clone();
        early.since = "2026-11-20T08:00:00.000Z".into();
        assert!(card("all projects", &on, &before, &early, true).contains(&format!(" tokens per message you send since {}, ", day_words("2026-11-20T08:00:00"))));
        // the counts kept in the store come back the same (each message beside them: read_kept)
        assert_eq!(totals_of(&totals_json(&early)), Some(Totals { each: Vec::new(), ..early.clone() }));
        assert_eq!(each_of(&each_json(&early.each[..1])), Some(early.each[..1].to_vec()));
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
        assert_eq!(c, format!("{}{ONE_CHAT}: it never moved to a fresh chat because it had started work in the background\n{LONGEST}", top_of(&held)));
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
    fn the_card_says_what_would_save_more() {
        use crate::saved::{Way, Would};
        let on = vec![("2026-11-23".to_string(), None)];
        let (before, after) = (chats(10, 20, 20_000, 500, 2), chats(10, 20, 40_000, 1_000, 2));
        // (almost nothing saved; on the person's own records of 2,000,000 tokens, fresh chats would
        // have saved 300,000 of the main chats' 1,000,000 (30%, 15% of all: 30,000,000 + 1,000,000
        // halves to 15), a compaction while work runs 750,000 (75%, 38%), fresh agents 760,000 of
        // the agents' 1,000,000 (76%, 38%): the largest first)
        let w = |touched, with| Would { all: 2_000_000, touched, with, times: 3, replies: 5_000 };
        let m = Saved {
            days: 7,
            used: 2_000_000,
            saved: 1_000,
            chats: 4,
            short: 2,
            would: vec![(Way::Fresh, w(1_000_000, 700_000)), (Way::Compact, w(1_000_000, 250_000)), (Way::Agents, w(1_000_000, 240_000))],
            would_days: 7,
            config: "~/.fewer/config".into(),
            ..Saved::default()
        };
        let c = card_with("all projects", &on, &before, &after, true, Some(&m));
        let want = [
            "  a fresh helper or workflow agent once its own chat re-reads 100K would have saved about 76% of your helpers' and workflow agents' tokens (38% of all your tokens) on your own last 7 days: for a workflow's agents this version brings a smaller form of it, Claude Code's own compaction, off unless set: to try it, add the line helper_window = 200000 to ~/.fewer/config, then fewer on",
            "  Claude Code's own compaction once a chat re-reads 150K, also while work runs, would have saved about 75% of your main chats' tokens (38% of all your tokens) on your own last 7 days: add the line busy = compact to ~/.fewer/config",
            "  a fresh chat at your next message once a chat re-reads 80K and no work runs in the background would have saved about 30% of your main chats' tokens (15% of all your tokens) on your own last 7 days: it comes with this version",
        ];
        let lines: Vec<&str> = c.lines().collect();
        let at = lines.iter().position(|l| *l == want[0]).unwrap_or_else(|| panic!("{c}"));
        assert_eq!(&lines[at..at + 3], want, "{c}");
        // (1,000 of 2,001,000: under 0.1%, so no difference that can be told; it said "fewer saved you
        // 1,000 tokens" before 1.3's card said such a total plainly)
        assert!(lines[1].starts_with("  fewer made no difference you can measure in the last 7 days") && at > 2, "{c}");
        // (what is in their chats already is not said: a fresh chat of Fewer's, busy set, a
        // compaction of Fewer's, a fresh helper; fresh chats turned off: how to turn them on)
        let has = |s: &Saved| card_with("all projects", &on, &before, &after, true, Some(s));
        let c = has(&Saved { fresh: 1, busy_on: true, handoff: 1, ..m.clone() });
        assert!(!c.contains(" would have saved "), "{c}");
        assert!(!has(&Saved { compact: 1, ..m.clone() }).contains("busy = compact"));
        assert!(has(&Saved { autoclear_off: true, ..m.clone() }).contains("(15% of all your tokens) on your own last 7 days: turn it on: fewer autoclear on\n"));
        // (on 14 days where 7 held too few replies; under 1% of all their tokens, or a cost: no line)
        assert!(has(&Saved { would_days: 14, ..m.clone() }).contains(" on your own last 14 days: for a workflow's agents this version brings"));
        // (a person's own `helper_window = N`: their number, never the default's, and no advice
        // to add a line that the config's first line would hide)
        let own = has(&Saved { window: Some(150_000), ..m.clone() });
        assert!(own.contains("(38% of all your tokens) on your own last 7 days: for a workflow's agents your config turns on a smaller form of it: Claude Code's own compaction at 150K (helper_window in ~/.fewer/config, from your next fewer on)\n") && !own.contains("200K") && !own.contains("add the line helper_window"), "{own}");
        let small = Saved { would: vec![(Way::Fresh, w(1_000_000, 980_001)), (Way::Compact, w(1_000_000, 1_100_000))], ..m.clone() };
        assert!(!has(&small).contains(" would have saved "));
        // (a saving that is large already: none)
        assert!(!has(&Saved { saved: 2_000_000, ..m.clone() }).contains(" would have saved "));
        // (kept in saved.json and read back; in --json)
        let j = json::parse(saved_json(1_796_000_000, Some(&m)).to_string().as_bytes()).unwrap();
        assert_eq!(saved_of(&j).and_then(|(_, s)| s).map(|s| (s.would, s.would_days)), Some((m.would.clone(), 7)));
        let j = card_json("all projects", &before, &after, Some(&m)).to_string();
        assert!(j.contains(r#""would":[{"id":"fresh-chat","tokens":1000000,"saved":300000,"all":2000000,"times":3},"#) && j.contains(r#""would_days":7"#), "{j}");
    }

    #[test]
    fn the_card_leads_with_what_fewer_saved() {
        let on = vec![("2026-11-23".to_string(), None)];
        // (a comparison that reads worse: a chat's length moves it, so it is not said)
        let (before, after) = (chats(10, 20, 20_000, 500, 2), chats(10, 20, 40_000, 1_000, 2));
        // (1.3) what Fewer saved, counted (saved.rs), is the card's first line, always; the
        // comparison after it only when it is fair (this one is: it reads worse, and says so)
        let m = Saved {
            days: 7,
            used: 6_500_000_000,
            saved: 1_900_000_000,
            more: vec![("a reminder to /clear a long chat (Fewer's plugin)".into(), 1_500_000_000)],
            agents_used: 4_300_000_000,
            agents_saved: 500_000_000,
            lost: 0,
            fresh: 12,
            compact: 3,
            handoff: 5,
            short: 400,
            chats: 30,
            ..Saved::default()
        };
        let c = card_with("all projects", &on, &before, &after, true, Some(&m));
        assert_eq!(
            c.lines().take(5).collect::<Vec<_>>(),
            [
                "fewer: your Claude Code tokens, all projects",
                "  fewer saved you 1.9B tokens in the last 7 days: 23% of what your chats would have re-read without it",
                "  counted from your chats' own records: 12 fresh chats, 3 chats made small, 5 fresh helpers, 400 outputs given short",
                "  so you run 1.3 agents for the price of 1; your helpers and workflows alone: 1.1",
                "  about 1.5B more by the map's estimate with a reminder to /clear a long chat (Fewer's plugin) (fewer analyze)",
            ],
            "{c}"
        );
        assert!(c.contains("% more tokens per message you send since ") && !c.contains("why so little"), "{c}");
        assert_eq!(line_with(&on, &before, &after, true, Some(&m)), "Fewer: saved 1.9B tokens in 7 days, 23%");
        // (agents for the price of one: a whole number from 10 on; none saved: 1; no helpers: no part of theirs)
        assert_eq!((per_price(100, 350), per_price(100, 900), per_price(100, 0), per_price(100, 300)), ("4.5".into(), "10".into(), "1".into(), "4".into()));
        let solo = Saved { agents_used: 0, agents_saved: 0, ..m.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&solo)).contains("  so you run 1.3 agents for the price of 1\n"));
        // (nothing more to save: no such line; two more: both named; one of each: said so)
        let none = Saved { more: Vec::new(), ..m.clone() };
        assert!(!card_with("all projects", &on, &before, &after, true, Some(&none)).contains(" more by "));
        let two = Saved { more: vec![("a".into(), 1), ("b".into(), 2), ("c".into(), 3)], ..m.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&two)).contains(" with a, b and c (fewer analyze)\n"));
        let ones = Saved { fresh: 1, compact: 1, handoff: 1, short: 1, ..m.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&ones)).contains(": 1 fresh chat, 1 chat made small, 1 fresh helper, 1 output given short\n"));
        // (under a whole percent: the number it is, never "about 0"; and why, in counts)
        let tiny = Saved { saved: 490_079, agents_saved: 0, more: Vec::new(), fresh: 0, compact: 0, handoff: 0, short: 31, ..m.clone() };
        let c = card_with("all projects", &on, &before, &after, true, Some(&tiny));
        // (under 0.1% either way: no difference that can be told, said plainly; the lines under it as
        // they were)
        assert!(c.starts_with("fewer: your Claude Code tokens, all projects\n  fewer made no difference you can measure in the last 7 days: your chats re-read about the same with it as without it (within 0.1%)\n  counted from your chats' own records: 0 fresh chats, 0 chats made small, 0 fresh helpers, 31 outputs given short\n  why so little: no chat was moved to a fresh one and no agent started afresh in those days\n"), "{c}");
        assert!(!c.contains("about 0") && !c.contains("agents for the price"), "{c}");
        assert_eq!(line_with(&on, &before, &after, true, Some(&tiny)), "Fewer: no difference you can measure in 7 days");
        assert_eq!(line_with(&on, &before, &after, true, Some(&Saved { days: 1, ..tiny.clone() })), "Fewer: no difference you can measure in a day");
        let half = Saved { used: 9_951, saved: 49, ..tiny.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&half)).contains("  fewer saved you 49 tokens in the last 7 days: 0.4% of what"));
        // (0.1% is a real saving: its own words, on the card and the line)
        let tenth = Saved { used: 9_990, saved: 10, ..tiny.clone() };
        assert!(!tenth.unmeasured() && !half.unmeasured() && tiny.unmeasured());
        assert!(card_with("all projects", &on, &before, &after, true, Some(&tenth)).contains("  fewer saved you 10 tokens in the last 7 days: 0.1% of what your chats would have re-read without it\n"));
        assert_eq!(line_with(&on, &before, &after, true, Some(&tenth)), "Fewer: saved 10 tokens in 7 days, 0.1%");
        // (none saved: 0%, with why; below zero: what the chats re-read more, and why)
        let zero = Saved { saved: 0, ..tiny.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&zero)).contains("  fewer saved you 0 tokens in the last 7 days: 0% of what your chats would have re-read without it\n"));
        let lost = Saved { saved: 0, lost: 2_000_000, ..tiny.clone() };
        let c = card_with("all projects", &on, &before, &after, true, Some(&lost));
        // (2M re-read more of 6.5 billion, under 0.1%: no difference that can be told, said plainly;
        // it said "fewer saved you no tokens ... re-read 2M more" before. Its why reads as no cost
        // either: a loss's reason, a later compaction that re-read more, is not given for it)
        assert!(c.contains("  fewer made no difference you can measure in the last 7 days: your chats re-read about the same with it as without it (within 0.1%)\n") && c.contains("\n  why so little: no chat was moved to a fresh one and no agent started afresh in those days\n"), "{c}");
        assert!(!c.contains("compaction later"), "{c}");
        assert!(!c.contains("saved you no tokens") && !c.contains(" more than they would have without it"), "{c}");
        assert_eq!(line_with(&on, &before, &after, true, Some(&lost)), "Fewer: no difference you can measure in 7 days");
        // (a real loss, 0.1% or more: today's words, on the card and the line)
        let real = Saved { saved: 0, lost: 65_000_000, ..tiny.clone() };
        let c = card_with("all projects", &on, &before, &after, true, Some(&real));
        assert!(c.contains("  fewer saved you no tokens in the last 7 days: your chats re-read 65M more than they would have without it (1%)\n") && c.contains("; a chat Fewer kept smaller reached Claude Code's own compaction later"), "{c}");
        assert_eq!(line_with(&on, &before, &after, true, Some(&real)), "Fewer: no tokens saved in 7 days");
        let small = Saved { saved: 0, lost: 6_500_000, ..tiny.clone() };
        let c = card_with("all projects", &on, &before, &after, true, Some(&small));
        assert!(c.contains("  fewer saved you no tokens in the last 7 days: your chats re-read 6.5M more than they would have without it (0.1%)\n") && c.contains("; a chat Fewer kept smaller reached Claude Code's own compaction later, and re-read more until then\n"), "{c}");
        // (no chat in those days: said; the line as before)
        let empty = Saved { chats: 0, used: 0, saved: 0, ..m.clone() };
        assert!(card_with("all projects", &on, &before, &after, true, Some(&empty)).contains("\n  fewer has no chat of yours to count in the last 7 days yet: "));
        assert_eq!(line_with(&on, &before, &after, true, Some(&empty)), line(&on, &before, &after, true));
        // (fewer off: no line)
        assert_eq!(line_with(&[("2026-11-23".to_string(), Some("2026-11-24".to_string()))], &before, &after, true, Some(&m)), "");
        // (what the map said, kept for the line in the background, read back as written)
        for s in [Some(m.clone()), Some(none), Some(lost), None] {
            let j = json::parse(saved_json(1_796_000_000, s.as_ref()).to_string().as_bytes()).unwrap();
            assert_eq!(saved_of(&j), Some((1_796_000_000, s)));
        }
        // (versions 1 to 3, before the count of 1.3 and what would save more: counted again)
        assert_eq!(saved_of(&json::parse(br#"{"v":1,"at":1,"saved":null}"#).unwrap()), None);
        assert_eq!(saved_of(&json::parse(br#"{"v":3,"at":1,"saved":{"days":7,"used":1,"saved":0,"more":[],"agents_used":0,"agents_saved":0,"lost":0,"fresh":0,"compact":0,"handoff":0,"short":0,"chats":1}}"#).unwrap()), None);
        assert_eq!(saved_of(&json::parse(br#"{"v":2,"at":1,"saved":{"days":7,"used":1,"saved":0,"more":[],"agents_used":0,"agents_saved":0}}"#).unwrap()), None);
        // (--json: every number of the card)
        let j = card_json("all projects", &before, &after, Some(&m)).to_string();
        for part in ["\"saved\":1900000000", "\"used\":6500000000", "\"part\":\"23%\"", "\"fresh_chats\":12", "\"made_small\":3", "\"fresh_helpers\":5", "\"outputs_short\":400", "\"compared\":{\"now\":"] {
            assert!(j.contains(part), "{part}: {j}");
        }
    }

    #[test]
    fn the_line_says_what_the_card_says() {
        let day = day_words("2026-11-23");
        let on = vec![("2026-11-23".to_string(), None)];
        let short = |l: &str| l.chars().count() < LINE_MAX && !l.contains('\n');
        // the card's comparison: its percent per message and the tokens it saved, as the card says
        let mut before = chats(12, 20, 40_000, 1_000, 5);
        before.add(&chats(2, 300, 40_000, 1_000, 5));
        let mut after = chats(10, 20, 32_000, 800, 2);
        after.add(&chats(2, 600, 32_000, 800, 2));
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

    // ---- what the card stands behind (1.3): a setting's time from its own file, a program's
    // sessions apart, a comparison said only when it is fair

    /// A chat's files read one after another as read_chat reads them (each with its name), counted
    /// by how the session ran.
    fn count_files(files: &[(&str, &[String])], since: &Periods) -> (Mode, Totals, Totals) {
        let mut c = Chat::default();
        for (name, lines) in files {
            c.file(name);
            for l in lines.iter() {
                c.line(l.as_bytes());
            }
        }
        let (mut b, mut a) = (Totals::default(), Totals::default());
        let mode = c.count(since, true, &[], &mut b, &mut a);
        (mode, b, a)
    }

    #[test]
    fn a_setting_with_no_time_takes_its_time_from_its_own_file() {
        let lean = r#"{"type":"agent-setting","agentSetting":"fewer-lean","sessionId":"s"}"#.to_string();
        let other = r#"{"type":"agent-setting","agentSetting":"reviewer","sessionId":"s"}"#.to_string();
        // (the lines Claude Code ends a transcript with: none has a time)
        let last = [r#"{"type":"last-prompt","lastPrompt":"x","sessionId":"s"}"#.to_string(), r#"{"type":"cost-state","sessionId":"s","totalCostUSD":1}"#.to_string()];
        let since: Periods = vec![("2026-11-28T15:09:41".to_string(), None)];
        let main = |id: &str, ts: &str| reply(id, ts, false, 1, 100, 0, 1, false);
        // the founder's chat: it ran Nov 10 to Nov 24 with no agent of Fewer's. Reopened once
        // Fewer was on, its transcript ends with the agent's setting, which has no time, and
        // nothing after it that has one. Its helper's file, read next, begins on Nov 14
        let mut own = vec![user("2026-11-10T09:00:00Z"), main("m1", "2026-11-10T09:00:05Z"), user("2026-11-20T09:00:00Z"), main("m2", "2026-11-20T09:00:05Z"), user("2026-11-24T22:00:00Z"), main("m3", "2026-11-24T22:29:27Z"), lean.clone()];
        own.extend(last.iter().cloned());
        let helper = vec![reply("h1", "2026-11-14T22:13:37Z", true, 1, 5_000, 0, 1, false), reply("h2", "2026-11-21T10:00:00Z", true, 1, 5_000, 0, 1, false)];
        let (mode, b, a) = count_files(&[("s.jsonl", &own), ("s/subagents/agent-a1.jsonl", &helper)], &since);
        // (no reply ran under that setting: it switches nothing, and all of the chat is before)
        assert_eq!((mode, b.sessions, b.messages, b.replies, b.helper_replies, b.tokens()), (Mode::Start(false), 1, 3, 5, 2, 3 * 101 + 2 * 5_001));
        assert_eq!(a, Totals::default());
        // (the fault this was: with nothing between the two files, the helper's first line gave the
        // setting its time, and the chat's replies from Nov 14 on went to Fewer's side)
        let (mut fb, mut fa) = (Totals::default(), Totals::default());
        let text = own.iter().chain(&helper).cloned().collect::<Vec<_>>().join("\n");
        assert_eq!(add_session(text.as_bytes(), &since, true, &[], &mut fb, &mut fa), Mode::Switches(vec![("2026-11-14T22:13:37Z".to_string(), true)]));
        assert_eq!((fb.messages, fa.messages, fa.replies), (1, 2, 3));
        // the setting in the middle of a transcript: the session switches at the next line of
        // that file that has a time, whatever lines without one, or other files, come between
        let mut middle = vec![user("2026-11-27T09:00:00Z"), main("n1", "2026-11-27T09:00:05Z"), lean.clone()];
        middle.extend(last.iter().cloned());
        middle.extend([user("2026-11-27T21:34:00Z"), main("n2", "2026-11-27T21:34:05Z")]);
        let (mode, b, a) = count_files(&[("t.jsonl", &middle), ("t/subagents/agent-a1.jsonl", &helper)], &since);
        assert_eq!(mode, Mode::Switches(vec![("2026-11-27T21:34:00Z".to_string(), true)]));
        // (the helper's replies of Nov 14 and 21 ran in the first message: before)
        assert_eq!((b.messages, b.replies, a.messages, a.replies), (1, 3, 1, 1));
        // two switches, and a third setting that ends the transcript: with Fewer's agent from the
        // first line, with another agent from the second's next timed line, and nothing more
        let mut two = vec![lean.clone(), user("2026-11-26T16:26:00Z"), main("p1", "2026-11-26T16:26:05Z"), other.clone(), user("2026-11-26T18:00:00Z"), main("p2", "2026-11-26T18:00:05Z"), lean.clone()];
        two.extend(last.iter().cloned());
        let (mode, b, a) = count_files(&[("u.jsonl", &two)], &since);
        assert_eq!(mode, Mode::Switches(vec![("2026-11-26T16:26:00Z".to_string(), true), ("2026-11-26T18:00:00Z".to_string(), false)]));
        assert_eq!((a.messages, a.replies, b.messages, b.replies), (1, 1, 1, 1));
        // the store's pieces of a chat's files come mixed: a setting that ends one piece of the
        // transcript takes its time from the transcript's next piece, not from the helper's piece
        // between them
        let (part1, part2) = (vec![user("2026-11-27T09:00:00Z"), main("q1", "2026-11-27T09:00:05Z"), lean.clone()], vec![user("2026-11-29T08:00:00Z"), main("q2", "2026-11-29T08:00:05Z")]);
        let (mode, _, a) = count_files(&[("v.jsonl", &part1), ("v/subagents/agent-a1.jsonl", &helper), ("v.jsonl", &part2)], &since);
        assert_eq!((mode, a.messages), (Mode::Switches(vec![("2026-11-29T08:00:00Z".to_string(), true)]), 1));
    }

    /// A line of a session's main thread as Claude Code 2.1.332 writes it (probed with the real
    /// program against a made-up API): `line` with the entry point the session was started from.
    fn entered(line: &str, entry: &str) -> String {
        line.replacen("{\"type\":", &format!("{{\"userType\":\"external\",\"entrypoint\":\"{entry}\",\"promptSource\":\"sdk\",\"type\":"), 1)
    }

    #[test]
    fn a_session_a_program_ran_is_no_chat_of_the_persons() {
        let since: Periods = vec![("2026-11-28".to_string(), None)];
        // a session's lines, each naming the entry point given for it (None: a line that names none)
        let session = |tag: &str, entries: &[Option<&str>]| -> Vec<String> {
            let mut out = Vec::new();
            for (k, e) in entries.iter().enumerate() {
                let (q, r) = (user(&format!("2026-11-29T04:{:02}:00Z", 7 + k)), reply(&format!("{tag}{k}"), &format!("2026-11-29T04:{:02}:05Z", 7 + k), false, 1, 17_000, 0, 1, false));
                out.extend(match e {
                    Some(e) => [entered(&q, e), entered(&r, e)],
                    None => [q, r],
                });
            }
            out
        };
        let count = |lines: &[String]| count_files(&[("s.jsonl", lines)], &since).2;
        // `claude -p`: every line names sdk-cli. Its session, replies and tokens are apart, and in
        // no other count: no chat, no message, no first reply of a chat
        let ran = count(&session("a", &[Some("sdk-cli"), Some("sdk-cli")]));
        assert_eq!(ran, Totals { programs: Programs { sessions: 1, replies: 2, tokens: 34_002 }, ..Totals::default() });
        // the VS Code extension runs Claude Code as a program too (its prompts name the source
        // "sdk" as `claude -p`'s do), and its lines name claude-vscode: a chat. So are a
        // terminal's (cli), the desktop app's, a session whose lines name no entry point (an
        // older Claude Code), an Agent SDK program's (sdk-ts, sdk-py: it may be the window the
        // person chats in), and one begun with -p that went on in a terminal
        for entries in [&[Some("claude-vscode"), Some("claude-vscode")][..], &[Some("cli")], &[Some("claude-desktop")], &[None, None], &[Some("sdk-ts")], &[Some("sdk-py")], &[Some("sdk-cli"), Some("cli")], &[None, Some("claude-vscode")]] {
            let t = count(&session("b", entries));
            assert_eq!((t.sessions, t.messages, t.replies, t.starts.clone(), t.programs), (1, entries.len() as u64, entries.len() as u64, vec![17_001], Programs::default()), "{entries:?}");
        }
        // (a helper's lines do not say how the session was started: its file's, or sidechain lines)
        let mut with_helper = session("c", &[Some("cli")]);
        with_helper.push(entered(&reply("h", "2026-11-29T04:07:06Z", true, 1, 100, 0, 1, false), "sdk-cli"));
        assert_eq!(count(&with_helper).programs, Programs::default());
        // the founder's card: 13 chats of his own with fewer that start at 42,000 tokens and
        // more, and 59 sessions a test's program ran in 25 minutes, each of one reply of about
        // 17,000. The table's chats, messages and a chat's first reply are of his chats; the
        // programs' sessions have a line of their own
        let (mut b, mut a) = (Totals::default(), Totals::default());
        for k in 0..13u64 {
            let lines = [entered(&user("2026-11-29T09:00:00Z"), "claude-vscode"), entered(&reply(&format!("v{k}"), "2026-11-29T09:00:05Z", false, 0, 42_000 + k * 1_000, 0, 1, false), "claude-vscode")];
            add_session(lines.join("\n").as_bytes(), &since, true, &[], &mut b, &mut a);
        }
        for k in 0..59u64 {
            let lines = [entered(&user("2026-11-29T04:07:00Z"), "sdk-cli"), entered(&reply(&format!("p{k}"), "2026-11-29T04:07:05Z", false, 0, 17_000 + k, 0, 1, false), "sdk-cli")];
            add_session(lines.join("\n").as_bytes(), &since, true, &[], &mut b, &mut a);
        }
        assert_eq!((a.sessions, a.messages, a.replies, median(&a.starts), a.programs), (13, 13, 13, Some(48_000), Programs { sessions: 59, replies: 59, tokens: 59 * 17_000 + 1_711 }));
        let r = report(Some("2026-11-28"), true, &b, &a);
        let row = |name: &str| r.lines().find(|l| l.starts_with(name)).map(|l| l[name.len()..].split_whitespace().map(str::to_string).collect::<Vec<_>>());
        assert_eq!((row("chats"), row("messages"), row("replies"), row("a chat's first reply")), (Some(vec!["0".into(), "13".into()]), Some(vec!["0".into(), "13".into()]), Some(vec!["0".into(), "13".into()]), Some(vec!["-".into(), "48,000".into()])), "{r}");
        assert!(r.ends_with("\nand 59 sessions that programs ran (59 replies, 1M tokens): in none of the counts above\n\nCounted on this computer, from your own Claude Code chats.\n"), "{r}");
        let c = card("all projects", &since, &b, &a, true);
        assert!(c.contains(&format!("\n  since {}: 13 chats, 13 messages; a new chat starts at 48,000 tokens\n", day_words("2026-11-28"))), "{c}");
        // (none: no such line)
        assert!(!report(Some("2026-11-28"), true, &b, &Totals { programs: Programs::default(), ..a.clone() }).contains("programs ran"));
    }

    /// A background task's notification as Claude Code writes it into a chat.
    fn notification(task: &str, status: &str) -> String {
        format!(r#"<task-notification>\n<task-id>{task}</task-id>\n<tool-use-id>t-x</tool-use-id>\n<output-file>/tmp/tasks/{task}.output</output-file>\n<status>{status}</status>\n<summary>Background command \"x\" {status}</summary>\n</task-notification>"#)
    }

    /// The line of a tool's result in the main thread, with what Claude Code keeps of the result
    /// beside it (`toolUseResult`).
    fn result_line(ts: &str, call: &str, kept: &str) -> String {
        format!(r#"{{"type":"user","timestamp":"{ts}","isSidechain":false,"message":{{"role":"user","content":[{{"tool_use_id":"{call}","type":"tool_result","content":"ok"}}]}},"toolUseResult":{kept}}}"#)
    }

    #[test]
    fn what_a_reply_answers_and_whether_work_ran_in_the_background() {
        let on: Periods = vec![("2026-11-23".to_string(), None)];
        let at = |k: u64| format!("2026-11-24T10:{:02}:{:02}Z", k / 60, k % 60);
        let main = |k: u64| reply(&format!("r{k}"), &at(k * 10), false, 0, 0, k * 1_000, 1, false);
        let call = |k: u64, name: &str, input: &str| calling(&format!("r{k}"), &at(k * 10), false, k * 1_000, name, input);
        // (a line of a notice the person did not send, as a turn of its own; given to Claude while
        // it worked, as a queued command; and as Claude Code queued it)
        let noticed = |ts: &str, text: &str| format!(r#"{{"type":"user","timestamp":"{ts}","isSidechain":false,"origin":{{"kind":"task-notification","producer":"session-task"}},"promptSource":"system","message":{{"role":"user","content":"{text}"}}}}"#);
        let queued = |ts: &str, prompt: &str, mode: &str| format!(r#"{{"type":"attachment","timestamp":"{ts}","isSidechain":false,"attachment":{{"type":"queued_command","prompt":{prompt},"commandMode":"{mode}"}}}}"#);
        let enqueued = |ts: &str, text: &str| format!(r#"{{"type":"queue-operation","operation":"enqueue","timestamp":"{ts}","sessionId":"s","content":"{text}"}}"#);
        let lines = [
            user(&at(0)),
            main(1),
            // a command in the background: the task runs from its result until its notification
            call(2, "Bash", IN_BACKGROUND),
            result_line(&at(21), "t-r2", r#"{"stdout":"","stderr":"","interrupted":false,"backgroundTaskId":"b1"}"#),
            main(3),
            // (its notification, queued when the task ended, then a turn of its own: the replies
            // after it answer the notice, and no work runs)
            enqueued(&at(35), &notification("b1", "completed")),
            noticed(&at(36), &notification("b1", "completed")),
            main(4),
            user(&at(45)),
            main(5),
            // a monitor with a time limit of a minute and no end in the records: over by then
            call(6, "Monitor", r#"{"command":"tail -f log","timeout_ms":60000}"#),
            result_line(&at(61), "t-r6", r#"{"taskId":"m1","timeoutMs":60000,"persistent":false}"#),
            main(7),
            main(13),
            // a helper in the background, and its notification given to Claude while it worked
            call(14, "Agent", r#"{"prompt":"x","run_in_background":true}"#),
            result_line(&at(141), "t-r14", r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#),
            main(15),
            queued(&at(155), &format!("\"{}\"", notification("a1", "completed")), "task-notification"),
            main(16),
            // a message the person sent while Claude worked: the replies answer the person again
            queued(&at(165), r#"[{"type":"text","text":"and this too"}]"#, "prompt"),
            main(17),
            // a command in the background that a call stops; a notification that says no end (a
            // monitor's line) ends nothing, one of a task not started here neither
            call(18, "Bash", IN_BACKGROUND),
            result_line(&at(181), "t-r18", r#"{"stdout":"","backgroundTaskId":"b2"}"#),
            enqueued(&at(185), r#"<task-notification>\n<task-id>b2</task-id>\n<summary>Monitor event</summary>\n</task-notification>"#),
            enqueued(&at(186), &notification("zz", "completed")),
            call(19, "TaskStop", r#"{"task_id":"b2"}"#),
            result_line(&at(191), "t-r19", r#"{"message":"stopped","task_id":"b2"}"#),
            main(20),
            // a helper's own command in the background is not the chat's
            result_line(&at(201), "t-h", r#"{"backgroundTaskId":"b9"}"#).replace("\"isSidechain\":false", "\"isSidechain\":true"),
            main(21),
        ];
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(lines.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        // (the replies: 1 to 7, 13 to 21; told: 4, and 16; busy: 3, 7 (not 13: past the monitor's
        // limit), 15, 19)
        let all: u64 = (1..=7).chain(13..=21).sum::<u64>() * 1_000;
        assert_eq!(a.own, Own { replies: 16, tokens: all, told: 2, told_tokens: 20_000, busy: 4, busy_tokens: 44_000 }, "{a:?}");
        assert_eq!((a.messages, a.replies, a.tokens(), b), (2, 16, all, Totals::default()));
        // (the notice with the person's own message, its frame saying so: a message, and the task
        // it names is over all the same)
        let both = format!("[SYSTEM NOTIFICATION - NOT USER INPUT]\\nThis is an automated background-task event, NOT a message from the user. It is delivered in the same turn as a genuine message from the user.\\n\\n{}\\nwhy does the test fail", notification("b1", "failed"));
        let mine = [user(&at(0)), call(2, "Bash", IN_BACKGROUND), result_line(&at(21), "t-r2", r#"{"backgroundTaskId":"b1"}"#), main(3), format!(r#"{{"type":"user","timestamp":"{}","message":{{"content":"{both}"}}}}"#, at(35)), main(4)];
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(mine.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        assert_eq!((a.messages, a.own), (2, Own { replies: 3, tokens: 9_000, told: 0, told_tokens: 0, busy: 1, busy_tokens: 3_000 }));
        // (a task whose end the chat's records do not show, and that has no time limit, runs at
        // no reply: nothing says it ran past its start, as a command Claude Code stopped when the
        // session closed leaves no line. Its notification after the 4th reply: both ran while it did)
        let open = [user(&at(0)), call(2, "Bash", IN_BACKGROUND), result_line(&at(21), "t-r2", r#"{"backgroundTaskId":"b1"}"#), main(3), user(&at(35)), main(4)];
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(open.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        assert_eq!((a.own.busy, a.own.busy_tokens, a.own.told), (0, 0, 0));
        let mut closed = open.to_vec();
        closed.push(enqueued(&at(45), &notification("b1", "completed")));
        let (mut b, mut a) = (Totals::default(), Totals::default());
        add_session(closed.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        assert_eq!((a.own.busy, a.own.busy_tokens, a.own.told), (2, 7_000, 0));
    }

    /// A side of chats given by hand: each chat's messages' tokens, in order, one reply each.
    fn side_of(chats: &[Vec<u64>]) -> Totals {
        let mut t = Totals::default();
        for c in chats {
            let mut one = Totals { sessions: 1, each: vec![Vec::new()], ..Totals::default() };
            for (k, &tok) in c.iter().enumerate() {
                one.add_at(spot(k as u64 + 1), tok, 1);
                one.each[0].push((spot(k as u64 + 1) as u8, tok));
                one.messages += 1;
                one.replies += 1;
                one.cache_read += tok;
            }
            one.starts.extend(c.first());
            t.add(&one);
        }
        t
    }

    #[test]
    fn the_comparison_is_said_only_when_it_is_fair() {
        let day = day_words("2026-11-23");
        let on = vec![("2026-11-23".to_string(), None)];
        let said = |b: &Totals, a: &Totals| card("all projects", &on, b, a, true);
        let no = |why: &str| format!("fewer: your Claude Code tokens, all projects\n  no before-and-after percent: {why}\n");
        // (1) one chat with half or more of a side's compared messages: with fewer (the one
        // marathon's 304 of 504), or before (the one long chat's 300 of 540)
        let (mut before, mut after) = (chats(12, 20, 40_000, 1_000, 5), chats(10, 20, 32_000, 800, 2));
        before.add(&chats(2, 300, 40_000, 1_000, 5));
        after.add(&chats(1, 600, 32_000, 800, 2));
        assert_eq!(fair(&before, &after), Some(Unfair::OneChat(true, 60)));
        let c = said(&before, &after);
        assert!(c.starts_with(&no("one chat holds 60% of the messages compared with fewer, so the percent would be that chat's, not fewer's")) && !c.contains("tokens per message you send"), "{c}");
        // (where the tokens with fewer are, in its place: each line a count; what the longest
        // chats re-read is in the advice, not said twice; then the benchmark's result)
        let rest = format!(
            "  with fewer since {day}: 171.5M tokens in 11 chats, 800 messages\n  your chats themselves: 100% of them, about 107K re-read every reply\n  what would save the most in your chats themselves: a fresh chat once background work has ended (your longest chats re-read about 272K tokens every reply)\n  {BENCH_LINE}\n"
        );
        assert_eq!(c, format!("{}{rest}", no("one chat holds 60% of the messages compared with fewer, so the percent would be that chat's, not fewer's")));
        // (the line above the prompt says no percent either: what else the card knows)
        assert_eq!(line(&on, &before, &after, true), "Fewer: on; a new chat starts at 32,800 tokens");
        let (mut before, mut after) = (chats(12, 20, 40_000, 1_000, 5), chats(10, 20, 32_000, 800, 2));
        before.add(&chats(1, 300, 40_000, 1_000, 5));
        after.add(&chats(2, 600, 32_000, 800, 2));
        assert_eq!(fair(&before, &after), Some(Unfair::OneChat(false, 55)));
        assert!(said(&before, &after).starts_with(&no("one chat holds 55% of the messages compared before fewer, so the percent would be that chat's, not fewer's")));
        // (2) the replies that answer a notice, not a message the person sent: the founder's 43%
        // with fewer against 17% before; within TOLD_APART points the sides are the same work
        let (mut before, mut after) = (chats(12, 20, 40_000, 1_000, 5), chats(10, 20, 32_000, 800, 2));
        (before.own, after.own) = (Own { replies: 1_000, told: 170, ..Own::default() }, Own { replies: 2_000, told: 860, ..Own::default() });
        assert_eq!(fair(&before, &after), Some(Unfair::Told(43, 17)));
        let c = said(&before, &after);
        assert!(c.starts_with(&no("43% of your chats' own replies with fewer answer a background task's notice or another session, not a message you sent (17% before), so a message is not the same work on both sides")), "{c}");
        for (told, ok) in [(540, true), (140, true), (541, false), (139, false), (340, true)] {
            after.own.told = told;
            assert_eq!(fair(&before, &after).is_none(), ok, "{told} of 2,000 against 170 of 1,000");
        }
        // (a side whose counts do not say it, kept before 1.3: not tested)
        (before.own, after.own.told) = (Own::default(), 2_000);
        assert_eq!(fair(&before, &after), None);
        // (3) a percent that does not hold when the same messages are drawn again: three of 100
        // messages with fewer hold nearly all its tokens. The same each time it is drawn
        let before = side_of(&vec![vec![60_000; 5]; 20]);
        let mut heavy = vec![vec![50_000u64; 5]; 20];
        (heavy[0][1], heavy[7][3], heavy[13][0]) = (50_000_000, 50_000_000, 50_000_000);
        let after = side_of(&heavy);
        let Some(Unfair::Unstable(low, high)) = fair(&before, &after) else { panic!("{:?}", fair(&before, &after)) };
        assert!(high - low > SPREAD && low < 0.0 && fair(&before, &after) == Some(Unfair::Unstable(low, high)), "{low} {high}");
        let c = said(&before, &after);
        assert!(c.starts_with(&no(&format!("it does not hold when the same messages are drawn again: from {:.0}% more to {}", -low, if high < 0.0 { format!("{:.0}% more", -high) } else { format!("{high:.0}% fewer") }))), "{c}");
        // (the same messages without the three: it holds, and the card says its percent)
        let after = side_of(&vec![vec![50_000; 5]; 20]);
        assert_eq!(fair(&before, &after), None);
        assert!(said(&before, &after).contains("\n  17% fewer tokens per message you send since "));
        // (messages that differ as real ones do, within a few times of one another: it holds)
        let vary = |seed: u64, base: u64| -> Vec<Vec<u64>> { (0..30u64).map(|c| (0..20u64).map(|k| base + (c * 7 + k * 13 + seed) % 10 * base / 5).collect()).collect() };
        assert_eq!(fair(&side_of(&vary(1, 50_000)), &side_of(&vary(2, 30_000))), None);
    }

    #[test]
    fn where_the_tokens_with_fewer_are_from_the_chats_own_records() {
        let day = day_words("2026-11-23");
        let on: Periods = vec![("2026-11-23".to_string(), None)];
        let (mut b, mut a) = (Totals::default(), Totals::default());
        // before fewer: 12 chats of 12 messages, a reply of 50,000 tokens each
        for c in 0..12 {
            let lines: Vec<String> = (0..12).flat_map(|k| [user(&format!("2026-11-20T{:02}:{:02}:00Z", c, k)), reply(&format!("b{c}-{k}"), &format!("2026-11-20T{:02}:{:02}:05Z", c, k), false, 0, 0, 50_000, 1, false)]).collect();
            add_session(lines.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        }
        // with fewer: 10 chats of one message (40,000 tokens), and one of 12 messages, a reply of
        // 400,000 tokens each: after its 3rd it runs a command in the background, which ends
        // before its 9th (5 replies while it ran); 4 replies of its helpers, 100,000 each
        for c in 0..10 {
            let lines = [user(&format!("2026-11-24T{:02}:00:00Z", c)), reply(&format!("s{c}"), &format!("2026-11-24T{:02}:00:05Z", c), false, 0, 0, 40_000, 1, false)];
            add_session(lines.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        }
        let mut big = Vec::new();
        for k in 1..=12u64 {
            big.push(user(&format!("2026-11-25T10:{:02}:00Z", k)));
            if k == 3 {
                big.push(calling("g3", "2026-11-25T10:03:05Z", false, 400_000, "Bash", IN_BACKGROUND));
                big.push(result_line("2026-11-25T10:03:06Z", "t-g3", r#"{"stdout":"","backgroundTaskId":"b1"}"#));
            } else {
                big.push(reply(&format!("g{k}"), &format!("2026-11-25T10:{:02}:05Z", k), false, 0, 0, 400_000, 1, false));
            }
            if k == 8 {
                big.push(format!(r#"{{"type":"queue-operation","operation":"enqueue","timestamp":"2026-11-25T10:08:30Z","content":"{}"}}"#, notification("b1", "completed")));
            }
            if k % 3 == 0 {
                big.push(reply(&format!("h{k}"), &format!("2026-11-25T10:{:02}:20Z", k), true, 0, 0, 100_000, 1, false));
            }
        }
        add_session(big.join("\n").as_bytes(), &on, true, &[], &mut b, &mut a);
        assert_eq!((b.sessions, a.sessions, a.messages, a.tokens(), a.helper_tokens, a.own), (12, 11, 22, 5_600_000, 400_000, Own { replies: 22, tokens: 5_200_000, told: 0, told_tokens: 0, busy: 5, busy_tokens: 2_000_000 }));
        // (the long chat holds 12 of the 22 messages compared: its share, then where the tokens are)
        assert_eq!(fair(&b, &a), Some(Unfair::OneChat(true, 54)));
        // (the share read while work ran is said once: in "why so little" when the saving has one, else in the where lines)
        let few = Saved { days: 7, used: 5_600_000, saved: 1_000, chats: 3, ..Saved::default() };
        let c = card_with("all projects", &on, &b, &a, true, Some(&few));
        assert_eq!(c.matches("while work ran in the background").count(), 1, "{c}");
        assert!(c.contains("why so little: ") && c.contains("% of your chats' own tokens with fewer were read while work ran in the background"), "{c}");
        let c = card("all projects", &on, &b, &a, true);
        assert_eq!(
            c,
            format!(
                "fewer: your Claude Code tokens, all projects\n  no before-and-after percent: one chat holds 54% of the messages compared with fewer, so the percent would be that chat's, not fewer's\n  with fewer since {day}: 5.6M tokens in 11 chats, 22 messages\n  your chats themselves: 93% of them, about 236K re-read every reply\n  their helpers and workflow agents: 7%, about 100K every reply\n  38% of your chats' own tokens were read while work ran in the background\n  what would save the most in your chats themselves: a fresh chat once background work has ended\n  {BENCH_LINE}\n  one chat is 92% of your tokens with fewer\n"
            )
        );
    }

    #[test]
    fn counts_kept_before_the_card_stood_behind_its_comparison_still_load() {
        let d = std::env::temp_dir().join(format!("fewer-kept-fair-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let periods = vec![("2026-11-23".to_string(), None)];
        // two made-up chats counted and kept as the card keeps them now: one of the person's with
        // fewer (two messages, a reply that answers a notice), one a program ran
        let own = [user("2026-11-24T09:00:00Z"), reply("m1", "2026-11-24T09:00:05Z", false, 1, 100, 0, 1, false), reply("m2", "2026-11-24T09:00:09Z", false, 1, 100, 100, 1, false), format!(r#"{{"type":"user","timestamp":"2026-11-24T09:05:00Z","message":{{"content":"{}"}}}}"#, notification("b1", "completed")), reply("m3", "2026-11-24T09:05:05Z", false, 1, 100, 200, 1, false), user("2026-11-24T10:00:00Z"), reply("m4", "2026-11-24T10:00:05Z", false, 1, 100, 300, 1, false)];
        let ran = [entered(&user("2026-11-24T11:00:00Z"), "sdk-cli"), entered(&reply("p1", "2026-11-24T11:00:05Z", false, 1, 17_000, 0, 1, false), "sdk-cli")];
        let mut kept = HashMap::new();
        for (id, chat) in [("mine", own.join("\n")), ("ran", ran.join("\n"))] {
            let (mut b, mut a) = (Totals::default(), Totals::default());
            let mode = add_session(chat.as_bytes(), &periods, true, &[], &mut b, &mut a);
            kept.insert(id.to_string(), Kept { sig: "1:2:3".into(), cwd: "/p".into(), before: b, after: a, mode, models: true, held: true, fair: true });
        }
        assert_eq!((kept["mine"].after.own, kept["mine"].after.each.clone(), kept["ran"].after.programs), (Own { replies: 4, tokens: 1_004, told: 1, told_tokens: 301, ..Own::default() }, vec![vec![(0, 603), (4, 401)]], Programs { sessions: 1, replies: 1, tokens: 17_001 }));
        for (name, v) in [(CACHE, CACHE_V), (CHATS, CHATS_V)] {
            write_kept(&d, name, v, &periods, &kept);
            assert_eq!(read_kept(&d, name, v, &periods), kept);
            // the same file as the fewer before this one wrote it: the same version, and none of
            // "bo", "ao", "bx", "ax", "bp", "ap" (it counted the program's session as a chat)
            let text = std::fs::read_to_string(d.join(name)).unwrap();
            let old: String = text
                .lines()
                .map(|l| {
                    let mut o = json::parse(l.as_bytes()).unwrap();
                    if o.get("k").and_then(Json::str) == Some("ran") {
                        o.set("a", totals_json(&Totals { sessions: 1, messages: 1, replies: 1, input: 1, cache_write: 17_000, output: 1, starts: vec![17_001], at: vec![(1, 17_001, 1)], since: "2026-11-24T11:00:00Z".into(), ..Totals::default() }));
                    }
                    if let Json::Obj(f) = &mut o {
                        f.retain(|(k, _)| !["bo", "ao", "bx", "ax", "bp", "ap"].contains(&k.as_str()));
                    }
                    format!("{o}\n")
                })
                .collect();
            assert!(old.len() < text.len() && !old.contains("\"bx\"") && old.lines().next() == text.lines().next(), "{old}");
            std::fs::write(d.join(name), &old).unwrap();
            // every chat loads with its counts as they were: the person's chat with all it had
            // (its messages by spot, at their mean there; nothing of what its own thread did),
            // the program's session as the chat it was counted as
            let loaded = read_kept(&d, name, v, &periods);
            assert_eq!(loaded.len(), 2);
            let (mine, now) = (&loaded["mine"], &kept["mine"]);
            assert_eq!(mine.after, Totals { own: Own::default(), ..now.after.clone() });
            assert_eq!((&mine.before, &mine.mode, &mine.sig, &mine.cwd, mine.models, mine.held, mine.fair), (&now.before, &now.mode, &now.sig, &now.cwd, true, true, false));
            assert_eq!((loaded["ran"].after.sessions, loaded["ran"].after.messages, loaded["ran"].after.programs, loaded["ran"].after.each.clone()), (1, 1, Programs::default(), vec![vec![(0, 17_001)]]));
            // and each is counted again while its files are there (then the program's session is
            // none of the person's chats, and a setting's time is its own file's)
            assert!(loaded.values().all(|k| !k.whole()) && kept.values().all(Kept::whole));
        }
        // (messages kept by spot only: each spot's at their mean, the first with what is left over)
        assert_eq!(spread(&[(2, 101, 2), (0, 0, 0), (1, 7, 1)]), vec![vec![(0, 51), (0, 50), (2, 7)]]);
        assert_eq!(spread(&[]), Vec::<Vec<(u8, u64)>>::new());
        let _ = std::fs::remove_dir_all(d);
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
        let m = Saved { days: 7, used: 6_500_000_000, saved: 1_900_000_000, chats: 30, ..Saved::default() };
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
        for (used, saved, pct) in [(775, 225, 23), (776, 224, 22), (99, 1, 1), (1, 999, 100), (500, 500, 50), (3, 1, 25), (2, 1, 33), (1, 2, 67), (93, 7, 7)] {
            let m = Saved { used, saved, ..m.clone() };
            let b = badge(Some(&m), "2026-12-09").unwrap();
            let card = card_with("all projects", &on, &before, &after, true, Some(&m));
            assert!(card.contains(&format!(" tokens in the last 7 days: {pct}% of what your chats would have re-read without it\n")), "{used} {saved}: {card}");
            assert!(b.pct == pct && b.markdown.starts_with(&format!("[![tokens saved with Fewer: {pct}% in the last 7 days, counted 2026-12-09](")) && b.svg.contains(&format!(">{pct}%</text>")), "{used} {saved}: {b:?}");
        }
        // (the map of one day: the card's words for it)
        assert_eq!(badge(Some(&Saved { days: 1, ..m.clone() }), "2026-12-09").unwrap().words, "tokens saved with Fewer: 23% in the last day, counted 2026-12-09");
        // (under one percent: the card's number, never nothing; none saved: 0%)
        let little = Saved { used: 9_951, saved: 49, ..m.clone() };
        assert!(badge(Some(&little), "2026-12-09").unwrap().svg.contains(">0.4%</text>"));
        assert!(badge(Some(&Saved { used: 10_000_000, saved: 49, ..m.clone() }), "2026-12-09").unwrap().words.starts_with("tokens saved with Fewer: <0.1% in "));
        assert!(badge(Some(&Saved { saved: 0, ..m.clone() }), "2026-12-09").unwrap().svg.contains(">0%</text>"));
        // none only where there is nothing to count: no count, or no chat in those days
        let nothing = Err("the token card has no chat of yours to count in the last 7 days (fewer tokens shows it)".to_string());
        assert_eq!(badge(None, "2026-12-09"), nothing);
        assert_eq!(badge(Some(&Saved { chats: 0, used: 0, saved: 0, ..m.clone() }), "2026-12-09"), nothing);
        // where the side with fewer is not lower in the card's comparison (these two sides: twice
        // the tokens a message with fewer), the card says that no saving shows, never "about 0
        // tokens saved"
        for saved in [None, Some(&little)] {
            let card = card_with("all projects", &on, &before, &after, true, saved);
            assert!(card.contains("% more tokens per message you send since ") && card.contains("\n  no saving shows in this comparison, of 200 messages\n") && !card.contains("about 0") && !card.contains("tokens saved"), "{card}");
            assert_eq!(badge(saved, "2026-12-09").is_err(), saved.is_none());
        }
        // (the help names the card's days)
        assert!(BADGE_HELP.starts_with("usage: fewer badge\n") && BADGE_HELP.contains(&format!("in the last {SAVED_DAYS} days")));
    }

    #[test]
    fn kept_counts_read_back_as_written() {
        let d = std::env::temp_dir().join(format!("fewer-kept-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        let periods = vec![("2026-11-23T18:00:00".to_string(), None)];
        let models = BTreeMap::from([("claude-opus-5-5".to_string(), 80_521), ("claude-haiku-5-5".to_string(), 30_005)]);
        let t = Totals { sessions: 1, messages: 2, replies: 3, helper_replies: 1, input: 16, cache_write: 70_500, cache_read: 40_010, output: 600, helper_tokens: 30_005, starts: vec![40_010], compactions: 2, workflows: 1, at: vec![(1, 40_010, 1), (0, 0, 0), (1, 40_511, 2)], heaviest: 250_000, since: "2026-11-23T19:00:00Z".into(), models, top: Top { tokens: 110_526, held: (2, 80_521) }, own: Own { replies: 2, tokens: 80_521, told: 1, told_tokens: 40_511, busy: 1, busy_tokens: 40_010 }, each: vec![vec![(0, 40_010), (2, 40_511)]], programs: Programs::default() };
        let mut kept = HashMap::new();
        kept.insert("proj-1a2b/s1".to_string(), Kept { sig: "1:10:900:5".into(), cwd: String::new(), before: t.clone(), after: Totals::default(), mode: Mode::Switches(vec![("2026-11-23T19:00:00Z".into(), true), ("2026-11-24T08:00:00Z".into(), false)]), models: true, held: true, fair: true });
        kept.insert("proj-1a2b/s2".to_string(), Kept { sig: "2:4:100:6,7:1:20:9|0::0".into(), cwd: "/p".into(), before: Totals::default(), after: t.clone(), mode: Mode::Start(true), models: true, held: true, fair: true });
        kept.insert("other-9f9f/?".to_string(), Kept { sig: "3:0:0:0".into(), cwd: String::new(), before: Totals::default(), after: Totals::default(), mode: Mode::Start(false), models: true, held: true, fair: true });
        // (a chat kept before the card named models, Claude Code's files gone since: kept as it was)
        kept.insert("proj-1a2b/s0".to_string(), Kept { sig: "0:1:2:3".into(), cwd: String::new(), before: Totals { messages: 4, ..Totals::default() }, after: Totals::default(), mode: Mode::Start(false), models: false, held: false, fair: false });
        // (a chat kept before 1.3: nothing of what it re-read after work started in the background)
        let unheld = Totals { top: Top { tokens: 110_526, held: (0, 0) }, ..t.clone() };
        kept.insert("proj-1a2b/s4".to_string(), Kept { sig: "4:1:2:3".into(), cwd: String::new(), before: unheld.clone(), after: unheld, mode: Mode::Start(true), models: true, held: false, fair: true });
        // (a chat kept before 1.3's card stood behind its comparison: nothing of what its own
        // thread did, its messages by spot only; and a session a program ran, in no other count)
        let unfair = Totals { own: Own::default(), ..t.clone() };
        kept.insert("proj-1a2b/s5".to_string(), Kept { sig: "5:1:2:3".into(), cwd: String::new(), before: unfair.clone(), after: unfair, mode: Mode::Start(true), models: true, held: true, fair: false });
        let ran = Totals { programs: Programs { sessions: 1, replies: 2, tokens: 300 }, ..Totals::default() };
        kept.insert("proj-1a2b/s6".to_string(), Kept { sig: "6:1:2:3".into(), cwd: "/p".into(), before: Totals::default(), after: ran, mode: Mode::Start(true), models: true, held: true, fair: true });
        for (name, v) in [(CACHE, CACHE_V), (CHATS, CHATS_V)] {
            write_kept(&d, name, v, &periods, &kept);
            assert_eq!(read_kept(&d, name, v, &periods), kept);
            // (what each side re-read after work started in the background, beside the counts as the
            // models are; none where none was kept)
            let text = std::fs::read_to_string(d.join(name)).unwrap();
            let of = |k: &str| text.lines().skip(1).map(|l| json::parse(l.as_bytes()).unwrap()).find(|o| o.get("k").and_then(Json::str) == Some(k)).unwrap();
            assert_eq!((of("proj-1a2b/s1").get("bh").map(Json::to_string), of("proj-1a2b/s1").get("ah").map(Json::to_string)), (Some("[2,80521]".to_string()), Some("[0,0]".to_string())), "{text}");
            assert!(["proj-1a2b/s0", "proj-1a2b/s4"].iter().all(|k| of(k).get("bh").is_none() && of(k).get("ah").is_none()), "{text}");
            // (what 1.3's card stands behind, beside the counts too: what the chat's own thread
            // did, each message's spot and tokens, the sessions a program ran; none where none
            // was kept)
            let s1 = of("proj-1a2b/s1");
            assert_eq!((s1.get("bo").map(Json::to_string), s1.get("bx").map(Json::to_string), s1.get("ax").map(Json::to_string), s1.get("bp").map(Json::to_string)), (Some("[2,80521,1,40511,1,40010]".to_string()), Some("[0,40010,2,40511]".to_string()), Some("[]".to_string()), Some("[0,0,0]".to_string())), "{text}");
            assert_eq!(of("proj-1a2b/s6").get("ap").map(Json::to_string), Some("[1,2,300]".to_string()), "{text}");
            assert!(["proj-1a2b/s0", "proj-1a2b/s5"].iter().all(|k| ["bo", "ao", "bx", "ax", "bp", "ap"].iter().all(|f| of(k).get(f).is_none())), "{text}");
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
            kept.insert(id.to_string(), Kept { sig: "1:2:3".into(), cwd: "/p".into(), before: b, after: a, mode, models: true, held: true, fair: true });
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
        let old = |replies: u64, tokens: u64, held: bool| Kept { sig: String::new(), cwd: String::new(), before: Totals::default(), after: Totals { replies, cache_read: tokens, ..Totals::default() }, mode: Mode::Start(true), models: true, held, fair: true };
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
        // a chat from before fewer, reopened once with fewer on and left: its transcript ends with
        // the agent's setting, which has no time, and its helper's file, read next, has times
        let s5 = "55555555-5555-4555-8555-555555555555";
        put(
            &format!("{s5}.jsonl"),
            &[
                said("2026-11-10T09:00:00Z", "/p"),
                reply("m51", "2026-11-10T09:00:05Z", false, 1, 2_000, 0, 1, false),
                said("2026-11-22T09:00:00Z", "/p"),
                reply("m52", "2026-11-22T09:00:05Z", false, 1, 500, 2_001, 1, false),
                r#"{"type":"agent-setting","agentSetting":"fewer-lean"}"#.to_string(),
                r#"{"type":"last-prompt","lastPrompt":"x"}"#.to_string(),
            ],
        );
        put(&format!("{s5}/subagents/agent-a5.jsonl"), &[reply("h51", "2026-11-14T22:13:37Z", true, 5, 30_000, 0, 100, false), reply("h52", "2026-11-22T09:00:07Z", true, 5, 30_000, 0, 100, false)]);
        let claude = d.join("claude");
        let places = crate::sessions::Places::with(&|k: &str| (k == "FEWER_CLAUDE_DIR").then(|| claude.clone().into_os_string()));
        let found = crate::sessions::claude_chats(&places);
        assert_eq!(found.iter().map(|(id, files)| (id.as_str(), files.len())).collect::<Vec<_>>(), [(s1, 2), (s2, 1), (s3, 1), (s4, 1), (s5, 2)]);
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
        // (the setting that ends the transcript switches nothing: the helper's first line, of Nov
        // 14, gives it no time, and all of the chat is before fewer)
        let (_, b, a, mode) = count(4);
        assert_eq!((mode, b.messages, b.replies, b.helper_replies, b.tokens(), a), (Mode::Start(false), 2, 4, 2, 2_001 + 2_502 + 2 * 30_005, Totals::default()));
        // the signature changes with the files
        let sig = files_sig(&found[1].1);
        put(&format!("{s2}.jsonl"), &[said("2026-11-24T09:00:00Z", "/p"), reply("m21", "2026-11-24T09:00:05Z", false, 1, 9_000, 0, 1, false), reply("m22", "2026-11-24T09:00:09Z", false, 1, 9_000, 0, 1, false)]);
        assert_ne!(files_sig(&found[1].1), sig);
        let _ = std::fs::remove_dir_all(d);
    }

    // ---- the plain card (1.3): the saving first, one thing a row, the rest with --why

    /// A side counted by hand at one spot: chats, messages, replies, each message's tokens and
    /// replies (all at the same point in a chat), and the first reply of its chats.
    fn side_at(chats: u64, messages: u64, replies: u64, per: u64, per_replies: u64, start: u64) -> Totals {
        let mut at = vec![(0, 0, 0); AT_SPOTS];
        at[spot(1)] = (messages, messages * per, per_replies);
        Totals { sessions: chats, messages, replies, starts: vec![start], at, ..Totals::default() }
    }

    /// The founder's own 1.2.20 card of Dec 9 (its numbers: 48 chats before fewer, 73 with it,
    /// 9,176,589 tokens a message before and 6,441,717 with it at the same point in a chat, 6.5
    /// replies a message and 5.6, a chat's first reply 44,267 and 17,753, the longest chats 534K).
    fn founders_paste() -> (Totals, Totals) {
        let before = side_at(48, 8_807, 263_844, 9_176_589, 57_246, 44_267);
        let mut after = side_at(73, 1_382, 32_588, 6_441_717, 7_739, 17_753);
        after.heaviest = 534_000;
        (before, after)
    }

    /// What `fewer tokens` printed before the plain card, for the same counts.
    fn old_card(periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saved: Option<&Saved>, by_fewer: bool) -> String {
        format!("{}\n{}", card_with("all projects", periods, before, after, true, saved), report(periods.first().map(|(s, _)| s.as_str()), by_fewer, before, after))
    }

    /// The plain card and its --why for the same counts: every line of the plain card under 100
    /// characters and 16 lines at most; --why holds every line the card said before, word for word,
    /// under the plain card's own lines.
    fn plain_and_why(name: &str, periods: &[(String, Option<String>)], before: &Totals, after: &Totals, saved: Option<&Saved>, by_fewer: bool) -> String {
        let plain = plain_card("all projects", periods, before, after, true, saved, by_fewer, false);
        let why = plain_card("all projects", periods, before, after, true, saved, by_fewer, true);
        println!("=== {name}\n{plain}=== {name} --why\n{why}");
        assert!(plain.lines().all(|l| l.chars().count() <= 100) && plain.lines().count() <= 16, "{plain}");
        // (a line that says nothing was saved names what it is of, so that the table's rows never
        // answer it the other way; a cost is never under the word saving)
        assert!(plain.lines().filter(|l| l.starts_with("  Saved: ")).all(|l| !l.contains("not known") && !l.contains("count")) && !plain.contains("saving\n"), "{plain}");
        let (top, _) = plain.split_once("  More: run fewer tokens --why in a terminal\n").unwrap_or_else(|| panic!("{plain}"));
        assert!(why.starts_with(top) && why[top.len()..].starts_with("\nAll the details:\n"), "{why}");
        let lines: HashSet<&str> = why.lines().collect();
        for l in old_card(periods, before, after, saved, by_fewer).lines().filter(|l| !l.is_empty()) {
            assert!(lines.contains(l), "--why lacks {l:?}:\n{why}");
        }
        plain
    }

    #[test]
    fn the_plain_card_says_the_saving_first_and_one_thing_a_row() {
        let on = vec![("2026-11-26T12:00:00".to_string(), None)];
        let day = day_words("2026-11-26T12:00:00");
        let (before, after) = founders_paste();
        // (his card's words, the same numbers: as it read before)
        let old = old_card(&on, &before, &after, None, true);
        assert!(old.starts_with(&format!("fewer: your Claude Code tokens, all projects\n  30% fewer tokens per message you send since {day}, at the same point in a chat: 6,441,717 now, 9,176,589 before\n  Claude answers a message in 5.6 replies now, 6.5 before\n  about 3.8B tokens saved, in 1,382 messages\n")), "{old}");
        let c = plain_and_why("founder-paste", &on, &before, &after, None, true);
        assert_eq!(
            c,
            format!(
                "fewer: your Claude Code tokens, all projects

  Saved: 30% fewer tokens for each message since {day} (about 3.8 billion tokens)

                                                before Fewer   with Fewer   change
  tokens Claude reads to answer one message        9,176,589    6,441,717   30% fewer
  steps Claude takes for one message                     6.5          5.6   14% fewer
  tokens a new chat starts with                       44,267       17,753   60% fewer

  Counted from 48 of your chats before Fewer and 73 since {day} (8,807 and 1,382 messages).
  To save more: your longest chats re-read about 534,000 tokens at every step.
  A new chat for each new task saves the most.
  More: run fewer tokens --why in a terminal

Counted on this computer, from your own Claude Code chats.
"
            )
        );
        // a time of the person's own: before and after, in the head and the sentence
        let split = plain_and_why("split", &on, &before, &after, None, false);
        assert!(split.contains("\n                                                      before        after   change\n") && split.contains(&format!("\n  Counted from 48 of your chats before {day} and 73 since (8,807 and 1,382 messages).\n")), "{split}");
        // chats that programs started: chats, not you, in steps and words
        let (_, mut ran) = founders_paste();
        ran.programs = Programs { sessions: 59, replies: 109, tokens: 2_000_000 };
        let ran = plain_and_why("programs", &on, &before, &ran, None, true);
        assert!(ran.contains("\n  Not in these counts: 59 chats that programs started, not you (109 steps, 2 million tokens).\n") && !ran.contains("session"), "{ran}");
        // a row that got worse says so, under the word change, the others as they are; no saving
        // per message: said; no longest chats to name: what to do next
        let worse = plain_and_why("worse", &on, &side_at(12, 400, 2_000, 100_000, 2_000, 30_000), &side_at(11, 300, 1_800, 80_000, 1_800, 33_600), None, true);
        assert!(
            worse.starts_with(&format!("fewer: your Claude Code tokens, all projects\n\n  Saved: 20% fewer tokens for each message since {day} (about 6 million tokens)\n\n"))
                && worse.contains("   change\n  tokens Claude reads to answer one message          100,000       80,000   20% fewer\n  steps Claude takes for one message                     5.0          6.0   20% more\n  tokens a new chat starts with                       30,000       33,600   12% more\n")
                && worse.contains("\n  Next: use Claude Code as usual, then run fewer tokens again.\n  More:"),
            "{worse}"
        );
        let more = plain_and_why("more", &on, &side_at(12, 400, 2_000, 80_000, 2_000, 30_000), &side_at(11, 300, 1_800, 100_000, 1_800, 30_000), None, true);
        assert!(more.contains(&format!("\n  Saved: nothing per message since {day}: 25% more tokens for each message\n")) && more.contains("   same\n") && !more.contains("0% fewer") && !more.contains("about 0") && more.contains("\n  Next: "), "{more}");
        // fewer never on: nothing to compare, the counts and how to turn it on
        let off = plain_and_why("never-on", &[], &before, &Totals::default(), None, false);
        assert!(off.starts_with("fewer: your Claude Code tokens, all projects\n\n  Saved: nothing yet: fewer is not on; to turn it on: fewer install\n\n  So far: 48 chats (8,807 messages, 263,844 replies, 0 tokens).\n  More:"), "{off}");
    }

    #[test]
    fn the_plain_card_leaves_out_what_is_not_fair_and_says_why() {
        use crate::saved::{Way, Would};
        let on = vec![("2026-11-23".to_string(), None)];
        let day = day_words("2026-11-23");
        // one chat holds 60% of the messages compared with fewer (as the_comparison_is_said_only_when_it_is_fair)
        let (mut before, mut after) = (chats(12, 20, 40_000, 1_000, 5), chats(10, 20, 32_000, 800, 2));
        before.add(&chats(2, 300, 40_000, 1_000, 5));
        after.add(&chats(1, 600, 32_000, 800, 2));
        assert_eq!(fair(&before, &after), Some(Unfair::OneChat(true, 60)));
        let c = plain_and_why("unfair", &on, &before, &after, None, true);
        assert!(
            c.starts_with(&format!("fewer: your Claude Code tokens, all projects\n\n  Saved per message: not known yet.\n  One chat has 60% of your messages with Fewer, so a number would show only that chat.\n\n                                                before Fewer   with Fewer   change\n  tokens a new chat starts with                       41,000       32,800   20% fewer\n\n  Counted from 14 of your chats before Fewer and 11 since {day} (840 and 800 messages).\n"))
                && !c.contains("tokens Claude reads")
                && !c.contains("Not compared")
                // (the full card's advice for the same counts, where_lines': never two that differ)
                && c.contains("\n  To save more: your longest chats re-read about 272,000 tokens at every step.\n  A new chat once background work has ended saves the most.\n"),
            "{c}"
        );
        // with what Fewer saved in the last days: that first, and why under the table; what would
        // save more, the largest first, each with its line (fresh chats come with this version)
        let w = |touched, with| Would { all: 2_000_000, touched, with, times: 3, replies: 5_000 };
        let m = Saved {
            days: 7,
            used: 2_000_000,
            saved: 1_000,
            chats: 4,
            short: 2,
            would: vec![(Way::Fresh, w(1_000_000, 700_000)), (Way::Compact, w(1_000_000, 250_000)), (Way::Agents, w(1_000_000, 240_000))],
            would_days: 7,
            config: "~/.fewer/config".into(),
            ..Saved::default()
        };
        let c = plain_and_why("unfair-saved", &on, &before, &after, Some(&m), true);
        assert!(
            c.starts_with("fewer: your Claude Code tokens, all projects\n\n  Saved in the last 7 days: no difference you can measure (Fewer started no new chat or helper)\n  Saved per message: not known yet.\n  One chat has 60% of your messages with Fewer, so a number would show only that chat.\n\n")
                && c.contains("\n  tokens a new chat starts with                       41,000       32,800   20% fewer\n\n")
                // (each way on its own, what it would have saved, its line to type under it; never a
                // fresh helper, which no setting of this version brings)
                && c.contains("\n  To save more (what each one alone would have saved in your last 7 days):\n  - 38% of your tokens: let Claude Code shorten a chat at 150,000 tokens, even while work runs.\n    To do it, add the line busy = compact to ~/.fewer/config\n  More: run fewer tokens --why in a terminal\n")
                && !c.contains("helper_window")
                && !c.contains("Not compared")
                && !c.contains("longest"),
            "{c}"
        );
        let has = |s: &Saved| plain_card("all projects", &on, &before, &after, true, Some(s), true, false);
        let fresh = has(&Saved { autoclear_off: true, busy_on: true, ..m.clone() });
        assert!(fresh.contains("\n  - 15% of your tokens: a new chat at your next message once a chat reaches 80,000 tokens.\n    To do it, run: fewer autoclear on\n  More:") && !fresh.contains("helper_window"), "{fresh}");
        let window = has(&Saved { window: Some(150_000), handoff: 0, busy_on: true, ..m.clone() });
        assert!(!window.contains("helper_window") && !window.contains("To save more ("), "{window}");
        // a saving, a loss, no chat: each said as it is, with its period first
        let saved = has(&Saved { saved: 1_000_000, would: Vec::new(), ..m.clone() });
        assert!(saved.contains("\n  Saved in the last 7 days: 33% fewer tokens than without Fewer (1 million tokens)\n") && !saved.contains("To save more ("), "{saved}");
        assert!(has(&Saved { lost: 300_000, would: Vec::new(), ..m.clone() }).contains("\n  Saved in the last 7 days: none; your chats re-read 300,000 more than without Fewer (15%)\n"));
        // (no chat in the last days: nothing of them to say, so no way that would have saved in them)
        let none = has(&Saved { chats: 0, ..m.clone() });
        assert!(none.contains("\n  Saved in the last 7 days: not counted yet, no chat of yours in them\n") && !none.contains("To save more (") && !none.contains("% of your tokens"), "{none}");
        assert!(has(&Saved { saved: 0, ..m.clone() }).contains("\n  Saved in the last 7 days: none; your chats re-read the same as without Fewer\n"));
        // the per-message percent fair too: both, each with its period
        let both = plain_card("all projects", &on, &chats(10, 20, 20_000, 500, 2), &chats(10, 20, 16_000, 400, 2), true, Some(&Saved { saved: 1_000_000, ..m.clone() }), true, false);
        assert!(both.contains(&format!("\n  Saved in the last 7 days: 33% fewer tokens than without Fewer (1 million tokens)\n  Saved: 20% fewer tokens for each message since {day} (about ")), "{both}");
        // a new user: too few chats to compare, said first, then why; no table; what to do next
        let new = plain_and_why("new-user", &on, &chats(12, 20, 40_000, 1_000, 5), &chats(3, 20, 20_000, 500, 2), None, true);
        assert_eq!(new, format!("fewer: your Claude Code tokens, all projects\n\n  Saved per message: not known yet.\n  Fewer needs 10 chats since {day} to compare; you have 3.\n\n  Counted from 12 of your chats before Fewer and 3 since {day} (240 and 60 messages).\n  Next: use Claude Code as usual, then run fewer tokens again.\n  More: run fewer tokens --why in a terminal\n\nCounted on this computer, from your own Claude Code chats.\n"));
        let new = plain_and_why("new-user-saved", &on, &chats(12, 20, 40_000, 1_000, 5), &chats(3, 20, 20_000, 500, 2), Some(&Saved { chats: 0, ..m.clone() }), true);
        assert!(
            new.contains(&format!("\n  Saved in the last 7 days: not counted yet, no chat of yours in them\n  Saved per message: not known yet.\n  Fewer needs 10 chats since {day} to compare; you have 3.\n\n  Counted from "))
                && new.contains("\n  Next: use Claude Code as usual, then run fewer tokens again.\n")
                && !new.contains("To save more ("),
            "{new}"
        );
        // the other reasons, one plain sentence each
        assert_eq!(Unfair::Told(40, 10).short(), "With Fewer, 40% of Claude's steps answer background work, not you (10% before).");
        assert_eq!(Unfair::Unstable(-5.0, 20.0).short(), "The number is not steady: from 5% more to 20% fewer when counted again.");
        assert_eq!((plain_human(9_870), plain_human(534_000), plain_human(2_000_000), plain_human(3_800_000_000)), ("9,870".to_string(), "534,000".to_string(), "2 million".to_string(), "3.8 billion".to_string()));
        // fewer off since, chats not saved: said, as before
        let gone = vec![("2026-11-23".to_string(), Some("2026-11-25T12:00:00".to_string()))];
        let c = plain_card("all projects", &gone, &before, &after, false, None, true, false);
        assert!(c.contains(&format!("\n  fewer is off since {}: fewer on turns it on again\n  your Claude Code chats are not being saved now (fewer memory sessions on), so this does not grow\n  More:", day_words("2026-11-25T12:00:00"))), "{c}");
    }
}
