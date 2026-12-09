//! The map's observability: where the tokens went, from the chats' own records (1.3).
//!
//! Numbers and ids only, never a chat's words: a chat is named by its project folder's last
//! name, its first day and the first six characters of its id. What it holds (`fewer analyze
//! --json`, key `observe`; the page's part "Where your tokens go"; the summary's lines):
//! - by day (the last 30), the tokens by who (the person's chats themselves, helpers, workflow
//!   agents) and by kind (plain input, cache writes, cache reads, output);
//! - the size bands of a reply's re-read (input, cache writes and cache reads together): under
//!   60K, 60 to 200K, 200 to 500K, 500K and over: their replies and tokens;
//! - the ten largest chats (a chat's own thread plus the helpers it ran): replies, tokens, the
//!   median and the largest re-read, how many times it was made small and by whom, the replies
//!   that answer one of Claude Code's notices and the replies made while work it started ran;
//! - for the three largest, the re-read from reply to reply (at most 200 points, each the largest
//!   of its stretch) with a mark where the chat was made small;
//! - the agents by kind.
//!
//! The chats are read as the token card reads them (tokens::Chat: its way of telling a program's
//! sessions from a person's chats, a notice from a message, a background task's end); what it
//! counts of each reply is the same: a reply once by its message id. A chat made small: Claude
//! Code's own compaction (trigger auto), or one the person asked for (trigger manual: a /compact
//! typed, or Fewer's own /compact: the records do not tell them apart, so it is counted as the
//! person's, never as Fewer's). Fewer's own fresh chats and compactions are not told apart in the
//! chats' records: `fewer` stays 0 here, and what Fewer saved by them is the saved count's, not
//! this part's. Chats only Fewer's store holds (Claude Code no longer has them) are not read.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use crate::json::{self, Json};
use crate::tokens::{Chat, Ev};

/// The bands' upper limits (a reply that re-reads this much or more is in the next band).
pub const BANDS: [u64; 3] = [60_000, 200_000, 500_000];
/// The largest chats listed, those with a curve, a curve's most points, the days shown.
const TOP: usize = 10;
const CURVES: usize = 3;
const POINTS: usize = 200;
const DAYS: u64 = 30;
/// Who made a chat small: Claude Code, the person, Fewer.
pub const SMALL_BY: [&str; 3] = ["code", "person", "fewer"];
/// Who used the tokens.
pub const WHO: [&str; 3] = ["chat", "helper", "workflow"];

/// A reply's re-read: input, cache writes and cache reads.
fn context(c: &[u64; 4]) -> u64 {
    c[0] + c[1] + c[2]
}

fn band(ctx: u64) -> usize {
    BANDS.iter().filter(|&&b| ctx >= b).count()
}

fn median(v: &mut [u64]) -> Option<u64> {
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

/// One chat, in the window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatObs {
    pub name: String,
    pub first: String,
    pub id: String,
    /// its own thread's replies, tokens (all four kinds) and re-reads, in order
    pub replies: u64,
    pub tokens: u64,
    pub contexts: Vec<u64>,
    /// their median and largest (kept when `contexts` is dropped)
    pub median: u64,
    pub max: u64,
    /// the helpers' and workflow agents' replies and tokens it ran
    pub helper_replies: u64,
    pub helper_tokens: u64,
    /// times made small, by SMALL_BY, and where (the number of the first reply after, by)
    pub small: [u64; 3],
    pub marks: Vec<(u64, usize)>,
    /// replies, and their tokens, that answer a notice; that were made while work ran
    pub told: [u64; 2],
    pub busy: [u64; 2],
}

impl ChatObs {
    fn total(&self) -> u64 {
        self.tokens + self.helper_tokens
    }
}

/// What a chat's replies add up to, for the sums that need no order.
#[derive(Clone, Debug, Default, PartialEq)]
struct Acc {
    /// by day (YYYY-MM-DD), by who, the four kinds
    day: HashMap<String, [[u64; 4]; 3]>,
    /// by who: replies, tokens
    who: [[u64; 2]; 3],
    /// by band: replies, tokens
    bands: [[u64; 2]; 4],
    /// by agent kind (analyze::KINDS): agents run, replies, tokens
    kinds: [[u64; 3]; 7],
}

impl Acc {
    fn reply(&mut self, who: usize, day: &str, c: &[u64; 4]) {
        let total: u64 = c.iter().sum();
        let d = self.day.entry(day.to_string()).or_default();
        for k in 0..4 {
            d[who][k] += c[k];
        }
        self.who[who][0] += 1;
        self.who[who][1] += total;
        let b = &mut self.bands[band(context(c))];
        b[0] += 1;
        b[1] += total;
    }

    fn add(&mut self, o: &Acc) {
        for (d, v) in &o.day {
            let e = self.day.entry(d.clone()).or_default();
            for w in 0..3 {
                for k in 0..4 {
                    e[w][k] += v[w][k];
                }
            }
        }
        for w in 0..3 {
            for k in 0..2 {
                self.who[w][k] += o.who[w][k];
            }
        }
        for b in 0..4 {
            for k in 0..2 {
                self.bands[b][k] += o.bands[b][k];
            }
        }
        for a in 0..7 {
            for k in 0..3 {
                self.kinds[a][k] += o.kinds[a][k];
            }
        }
    }
}

/// One chat as counted: itself, its sums, the re-reads of its agents by kind, or (a program's
/// session, no chat of the person's) its replies and tokens.
#[derive(Default)]
struct One {
    chat: ChatObs,
    acc: Acc,
    agent_ctx: Vec<(usize, u64)>,
    program: Option<(u64, u64)>,
}

/// What the lines of a chat's own transcript say of its compactions: when, and who asked.
fn boundary(l: &[u8]) -> Option<(String, usize)> {
    let s = std::str::from_utf8(l).ok()?;
    if !s.contains("compact_boundary") {
        return None;
    }
    let o = json::parse(l.trim_ascii()).ok()?;
    if o.get("subtype").and_then(Json::str) != Some("compact_boundary") {
        return None;
    }
    let by = match o.get("compactMetadata").and_then(|m| m.get("trigger")).and_then(Json::str) {
        Some("manual") => 1,
        _ => 0,
    };
    Some((o.get("timestamp").and_then(Json::str).unwrap_or("").to_string(), by))
}

/// What a chat's own transcript says beside what tokens::Chat reads: its compactions' triggers,
/// its Agent and Task calls (the call's id: the subagent_type it names) and the helpers their
/// results name (agentId: the call's id), for a helper's kind as the map's own count tells it.
#[derive(Default)]
struct Side {
    bounds: Vec<(String, usize)>,
    calls: HashMap<String, String>,
    launched: HashMap<String, String>,
}

impl Side {
    fn line(&mut self, l: &[u8]) {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let call = (s.contains("\"Agent\"") || s.contains("\"Task\"")) && s.contains("\"tool_use\"");
        let started = s.contains("\"agentId\"") && s.contains("\"tool_result\"");
        if !(call || started || s.contains("compact_boundary")) {
            return;
        }
        if let Some(x) = boundary(l) {
            self.bounds.push(x);
            return;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { return };
        if o.get("isSidechain").and_then(Json::bool) == Some(true) {
            return;
        }
        let Some(Json::Arr(parts)) = o.get("message").and_then(|m| m.get("content")) else { return };
        if call && o.get("type").and_then(Json::str) == Some("assistant") {
            for p in parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use") && matches!(p.get("name").and_then(Json::str), Some("Agent" | "Task"))) {
                if let Some(id) = p.get("id").and_then(Json::str) {
                    let ty = p.get("input").and_then(|i| i.get("subagent_type")).and_then(Json::str).unwrap_or("");
                    self.calls.insert(id.to_string(), ty.to_string());
                }
            }
        } else if started
            && let Some(agent) = o.get("toolUseResult").and_then(|r| r.get("agentId")).and_then(Json::str)
            && let Some(call) = parts.iter().find_map(|p| p.get("tool_use_id").and_then(Json::str))
        {
            self.launched.insert(agent.to_string(), call.to_string());
        }
    }
}

fn feed(p: &std::path::Path, c: &mut Chat, mut side: Option<&mut Side>) -> bool {
    let Ok(mut f) = std::fs::File::open(p) else { return false };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    c.file(&p.to_string_lossy());
    let mut one = |l: &[u8]| {
        if let Some(s) = side.as_deref_mut() {
            s.line(l);
        }
        c.line(l);
    };
    match crate::sessions::each_line(&mut f, len, &mut |l| {
        one(l);
        Ok(())
    }) {
        Ok(rest) => {
            one(&rest);
            true
        }
        Err(_) => false,
    }
}

/// The last component of a folder as a chat's name.
fn folder_name(cwd: &str) -> String {
    cwd.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("").to_string()
}

/// One chat from its files (its own transcript first), counted from `since` on. None when no
/// file of it changed since `cutoff`, or nothing of it is in the window.
fn read_one(id: &str, files: &[PathBuf], since: &str, cutoff: SystemTime) -> Option<One> {
    if !files.iter().any(|p| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t >= cutoff)) {
        return None;
    }
    let mut main = Chat::default();
    let mut side = Side::default();
    if !feed(files.first()?, &mut main, Some(&mut side)) {
        return None;
    }
    let bounds = std::mem::take(&mut side.bounds);
    let inside = |ts: &str| !ts.is_empty() && ts >= since;
    let mut out = One::default();
    out.chat.id = id.chars().take(6).collect();
    out.chat.name = main.cwd.as_deref().map(folder_name).unwrap_or_default();
    out.chat.first = main.start.as_deref().unwrap_or("").chars().take(10).collect();
    let mut seen: HashSet<String> = HashSet::new();
    // (the replay is tokens::Chat::count_chat's: whether the replies answer a notice, and which
    // background tasks that have not ended may still run)
    let mut told = false;
    let mut running: HashMap<String, Option<i64>> = HashMap::new();
    let ends: HashSet<String> = main.main.iter().filter_map(|e| if let Ev::Ended(i) = e { Some(i.clone()) } else { None }).collect();
    let (mut bi, mut sum) = (0usize, (0u64, 0u64));
    let program = main.program();
    let helpers = std::mem::take(&mut main.helpers);
    let events = std::mem::take(&mut main.main);
    for ev in events {
        match ev {
            Ev::Notice => told = true,
            Ev::Typed => told = false,
            Ev::Sent(_) => told = false,
            Ev::Task(t, over) => {
                if over.is_some() || ends.contains(&t) {
                    running.insert(t, over);
                }
            }
            Ev::Ended(t) => {
                running.remove(&t);
            }
            Ev::Workflows(..) | Ev::Background(_) => {}
            Ev::Compaction(ts) => {
                let by = match bounds.get(bi) {
                    Some((at, by)) if at.as_str() <= ts.as_str() => {
                        bi += 1;
                        *by
                    }
                    _ => 0,
                };
                if inside(&ts) {
                    out.chat.small[by] += 1;
                    out.chat.marks.push((out.chat.replies + 1, by));
                }
            }
            Ev::Reply(ts, rid, c, _) => {
                if !seen.insert(rid) || !inside(&ts) {
                    continue;
                }
                let total: u64 = c.iter().sum();
                let ctx = context(&c);
                out.chat.replies += 1;
                out.chat.tokens += total;
                out.chat.contexts.push(ctx);
                sum.0 += 1;
                sum.1 += total;
                let at = crate::analyze::seconds(&ts);
                let busy = running.values().any(|over| over.zip(at).is_none_or(|(end, now)| now < end));
                if told {
                    out.chat.told[0] += 1;
                    out.chat.told[1] += total;
                }
                if busy {
                    out.chat.busy[0] += 1;
                    out.chat.busy[1] += total;
                }
                out.acc.reply(0, ts.get(..10).unwrap_or(""), &c);
            }
        }
    }
    // (a mark after the chat's last reply marks nothing)
    let n = out.chat.replies;
    out.chat.marks.retain(|&(x, _)| x <= n);
    out.acc.kinds[0] = [1, sum.0, sum.1];
    // (the helpers' replies in the chat's own file, and in their own files)
    let mut agents: Vec<(usize, Vec<(String, [u64; 4])>)> = vec![(4, helpers.into_iter().map(|(ts, i, c)| (format!("{i}\u{0}{ts}"), c)).collect())];
    for p in &files[1..] {
        let mut h = Chat::default();
        if !feed(p, &mut h, None) {
            continue;
        }
        let me = crate::analyze::Helper::of(p);
        let kind = me.kind(&side.calls, &side.launched, None);
        agents.push((kind, std::mem::take(&mut h.helpers).into_iter().map(|(ts, i, c)| (format!("{i}\u{0}{ts}"), c)).collect()));
    }
    for (kind, list) in agents {
        let (mut n, mut tok) = (0u64, 0u64);
        for (key, c) in list {
            let (rid, ts) = key.split_once('\u{0}').unwrap_or((&key, ""));
            if !inside(ts) || !seen.insert(rid.to_string()) {
                continue;
            }
            let who = usize::from(kind == 1) + 1;
            let total: u64 = c.iter().sum();
            out.acc.reply(who, ts.get(..10).unwrap_or(""), &c);
            out.agent_ctx.push((kind, context(&c)));
            out.chat.helper_replies += 1;
            out.chat.helper_tokens += total;
            n += 1;
            tok += total;
        }
        if n > 0 {
            out.acc.kinds[kind][0] += 1;
            out.acc.kinds[kind][1] += n;
            out.acc.kinds[kind][2] += tok;
        }
    }
    if program {
        return Some(One { program: Some((out.chat.replies + out.chat.helper_replies, out.chat.tokens + out.chat.helper_tokens)), ..One::default() });
    }
    (out.chat.replies + out.chat.helper_replies > 0).then_some(out)
}

/// A curve: the re-read from reply to reply, at most POINTS points (each the largest of its
/// stretch of replies, at its own reply's number).
fn thin(ctx: &[u64]) -> Vec<(u64, u64)> {
    let n = ctx.len();
    if n <= POINTS {
        return ctx.iter().enumerate().map(|(i, &y)| (i as u64 + 1, y)).collect();
    }
    (0..POINTS)
        .filter_map(|b| {
            let (lo, hi) = (b * n / POINTS, (b + 1) * n / POINTS);
            let (i, &y) = ctx[lo..hi].iter().enumerate().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))?;
            Some(((lo + i) as u64 + 1, y))
        })
        .collect()
}

/// The map's observability.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Observe {
    /// the days shown (oldest first), each its tokens by who and kind
    pub days: Vec<(String, [[u64; 4]; 3])>,
    pub acc: AccPub,
    /// the largest chats, most tokens first (their re-reads kept for the first CURVES only)
    pub chats: Vec<ChatObs>,
    /// all the chats' tokens (their own thread and their helpers), and how many chats
    pub tokens: u64,
    pub n_chats: u64,
    /// the median and largest re-read of all the chats' own replies, and of the agents' (by
    /// agent kind the median)
    pub chat_median: Option<u64>,
    pub chat_max: u64,
    pub agent_median: Option<u64>,
    pub kind_median: [Option<u64>; 7],
    /// all the chats' own replies; those answering a notice and made while work ran (replies,
    /// tokens); made small by SMALL_BY
    pub replies: u64,
    pub chat_tokens: u64,
    pub told: [u64; 2],
    pub busy: [u64; 2],
    pub small: [u64; 3],
    /// the sessions a program ran (`claude -p`), left out of all the rest: their replies, tokens
    pub programs: [u64; 3],
}

/// Acc's public sums.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccPub {
    pub who: [[u64; 2]; 3],
    pub bands: [[u64; 2]; 4],
    pub kinds: [[u64; 3]; 7],
}

/// The chats counted on all cores, put together in the chats' order (the same sums on every
/// run). `own`: the chats Claude Code kept of fewer's own runs (not the person's). None when
/// there is nothing to say.
pub fn read(chats: &[(String, Vec<PathBuf>)], own: &HashSet<String>, since: &str, cutoff: SystemTime, now_secs: i64, days: u64) -> Option<Observe> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 16);
    let next = AtomicUsize::new(0);
    let mut each: Vec<Option<One>> = (0..chats.len()).map(|_| None).collect();
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut got = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((id, files)) = chats.get(i) else { break };
                        if own.contains(id) {
                            continue;
                        }
                        if let Some(o) = read_one(id, files, since, cutoff) {
                            got.push((i, o));
                        }
                    }
                    got
                })
            })
            .collect();
        for h in hs {
            for (i, o) in h.join().unwrap_or_default() {
                each[i] = Some(o);
            }
        }
    });
    put_together(each.into_iter().flatten().collect(), now_secs, days)
}

fn put_together(ones: Vec<One>, now_secs: i64, days: u64) -> Option<Observe> {
    let mut acc = Acc::default();
    let mut o = Observe::default();
    let (mut chat_ctx, mut kind_ctx): (Vec<u64>, Vec<Vec<u64>>) = (Vec::new(), vec![Vec::new(); 7]);
    let mut list: Vec<ChatObs> = Vec::new();
    for one in ones {
        if let Some((r, t)) = one.program {
            o.programs[0] += 1;
            o.programs[1] += r;
            o.programs[2] += t;
            continue;
        }
        acc.add(&one.acc);
        chat_ctx.extend(&one.chat.contexts);
        for (k, c) in one.agent_ctx {
            kind_ctx[k].push(c);
        }
        o.replies += one.chat.replies;
        o.chat_tokens += one.chat.tokens;
        for k in 0..2 {
            o.told[k] += one.chat.told[k];
            o.busy[k] += one.chat.busy[k];
        }
        for k in 0..3 {
            o.small[k] += one.chat.small[k];
        }
        list.push(one.chat);
    }
    let all: u64 = acc.who.iter().map(|w| w[1]).sum();
    if all == 0 {
        return None;
    }
    o.tokens = all;
    o.n_chats = list.len() as u64;
    o.chat_max = chat_ctx.iter().copied().max().unwrap_or(0);
    o.chat_median = median(&mut chat_ctx);
    let mut agents: Vec<u64> = Vec::new();
    for k in 1..7 {
        o.kind_median[k] = median(&mut kind_ctx[k]);
        agents.extend(&kind_ctx[k]);
    }
    o.kind_median[0] = o.chat_median;
    o.agent_median = median(&mut agents);
    // (the days: the last DAYS, or the window's days when fewer)
    let n = days.min(DAYS) as i64;
    for i in (0..n).rev() {
        let d: String = crate::analyze::utc(now_secs - i * 86_400).chars().take(10).collect();
        let v = acc.day.get(&d).copied().unwrap_or_default();
        o.days.push((d, v));
    }
    o.acc = AccPub { who: acc.who, bands: acc.bands, kinds: acc.kinds };
    list.sort_by(|a, b| b.total().cmp(&a.total()).then(a.id.cmp(&b.id)).then(a.first.cmp(&b.first)));
    list.truncate(TOP);
    for (i, c) in list.iter_mut().enumerate() {
        // (the median and the largest are kept; the re-reads only for the curves)
        c.max = c.contexts.iter().copied().max().unwrap_or(0);
        c.median = median(&mut c.contexts.clone()).unwrap_or(0);
        if i >= CURVES {
            c.contexts = Vec::new();
        }
    }
    o.chats = list;
    Some(o)
}

fn pct(part: u64, whole: u64) -> u64 {
    if whole == 0 { 0 } else { (part as f64 * 100.0 / whole as f64).round() as u64 }
}

fn arr(v: impl IntoIterator<Item = u64>) -> Json {
    Json::Arr(v.into_iter().map(Json::from).collect())
}

impl Observe {
    /// The largest chats that hold at least 90% of all the tokens (all ten when they do not):
    /// how many, and their share in percent.
    fn few_hold(&self) -> (usize, u64) {
        let mut held = 0u64;
        for (i, c) in self.chats.iter().enumerate() {
            held += c.total();
            if pct(held, self.tokens) >= 90 {
                return (i + 1, pct(held, self.tokens));
            }
        }
        (self.chats.len(), pct(held, self.tokens))
    }

    /// The data, for the contract's key `observe`: numbers and ids only.
    pub fn json(&self) -> Json {
        let days = self
            .days
            .iter()
            .map(|(d, v)| {
                let mut f = vec![("d", Json::from(d.as_str()))];
                for (w, name) in WHO.iter().enumerate() {
                    f.push((name, arr(v[w])));
                }
                Json::o(f)
            })
            .collect();
        let who = (0..3).map(|w| Json::o(vec![("id", WHO[w].into()), ("replies", Json::from(self.acc.who[w][0])), ("tokens", Json::from(self.acc.who[w][1]))])).collect();
        let names = ["under60k", "60to200k", "200to500k", "over500k"];
        let bands = (0..4)
            .map(|b| {
                let upto = BANDS.get(b).map_or(Json::Null, |&u| Json::from(u));
                Json::o(vec![("id", names[b].into()), ("upto", upto), ("replies", Json::from(self.acc.bands[b][0])), ("tokens", Json::from(self.acc.bands[b][1]))])
            })
            .collect();
        let chats = self
            .chats
            .iter()
            .map(|c| {
                let mut f = vec![
                    ("name", Json::from(c.name.as_str())),
                    ("first", Json::from(c.first.as_str())),
                    ("id", Json::from(c.id.as_str())),
                    ("replies", Json::from(c.replies)),
                    ("tokens", Json::from(c.tokens)),
                    ("helperReplies", Json::from(c.helper_replies)),
                    ("helperTokens", Json::from(c.helper_tokens)),
                    ("small", Json::o((0..3).map(|k| (SMALL_BY[k], Json::from(c.small[k]))).collect())),
                    ("told", Json::from(c.told[0])),
                    ("toldTokens", Json::from(c.told[1])),
                    ("busy", Json::from(c.busy[0])),
                    ("busyTokens", Json::from(c.busy[1])),
                ];
                if c.replies > 0 {
                    f.push(("median", Json::from(c.median)));
                    f.push(("max", Json::from(c.max)));
                }
                Json::o(f)
            })
            .collect();
        let curves = self
            .chats
            .iter()
            .enumerate()
            .take(CURVES)
            .filter(|(_, c)| !c.contexts.is_empty())
            .map(|(i, c)| {
                let points = Json::Arr(thin(&c.contexts).into_iter().map(|(x, y)| arr([x, y])).collect());
                let marks = Json::Arr(c.marks.iter().map(|&(x, by)| Json::Arr(vec![Json::from(x), SMALL_BY[by].into()])).collect());
                Json::o(vec![("chat", Json::from(i as u64)), ("replies", Json::from(c.replies)), ("points", points), ("marks", marks)])
            })
            .collect();
        let agents = (0..7)
            .filter(|&k| self.acc.kinds[k][1] > 0)
            .map(|k| {
                let a = self.acc.kinds[k];
                let mut f = vec![("id", Json::from(crate::analyze::KINDS[k])), ("count", Json::from(a[0])), ("replies", Json::from(a[1])), ("tokens", Json::from(a[2]))];
                f.extend(self.kind_median[k].map(|m| ("median", Json::from(m))));
                Json::o(f)
            })
            .collect();
        let mut f = vec![
            ("kinds", Json::Arr(["input", "write", "read", "output"].iter().map(|&k| k.into()).collect())),
            ("tokens", Json::from(self.tokens)),
            ("chats", Json::from(self.n_chats)),
            ("days", Json::Arr(days)),
            ("who", Json::Arr(who)),
            ("bands", Json::Arr(bands)),
            ("top", Json::Arr(chats)),
            ("curves", Json::Arr(curves)),
            ("agents", Json::Arr(agents)),
            ("replies", Json::from(self.replies)),
            ("told", Json::from(self.told[0])),
            ("busy", Json::from(self.busy[0])),
            ("chatTokens", Json::from(self.chat_tokens)),
            ("toldTokens", Json::from(self.told[1])),
            ("busyTokens", Json::from(self.busy[1])),
            ("small", Json::o((0..3).map(|k| (SMALL_BY[k], Json::from(self.small[k]))).collect())),
            ("chatMax", Json::from(self.chat_max)),
        ];
        f.extend(self.chat_median.map(|m| ("chatMedian", Json::from(m))));
        f.extend(self.agent_median.map(|m| ("agentMedian", Json::from(m))));
        // (what Fewer saved by chat and by day is the saved count's: no place filled here)
        Json::o(f)
    }

    /// The summary's lines, the largest facts first.
    pub fn lines(&self) -> Vec<String> {
        let h = crate::tokens::human;
        let mut v = Vec::new();
        if let Some(m) = self.chat_median {
            let mut l = format!("your chats' own replies re-read {} tokens each, the largest {}", h(m), h(self.chat_max));
            if let Some(a) = self.agent_median {
                l.push_str(&format!("; an agent's reply {}", h(a)));
            }
            let made: u64 = self.small.iter().sum();
            if made > 0 {
                l.push_str(&format!("; made small {} times (Claude Code {}, you {})", made, self.small[0], self.small[1]));
            }
            v.push(l);
        }
        let over: u64 = self.acc.bands[2][1] + self.acc.bands[3][1];
        v.push(format!("{}% of your tokens are in replies that re-read over {}", pct(over, self.tokens), h(BANDS[1])));
        if !self.chats.is_empty() {
            let (n, share) = self.few_hold();
            v.push(if n == 1 { format!("1 chat holds {share}% of your tokens") } else { format!("{n} chats hold {share}% of your tokens") });
        }
        let who: Vec<String> = (0..3).filter(|&w| self.acc.who[w][1] > 0).map(|w| format!("{} {}%", ["your chats", "helpers", "workflow agents"][w], pct(self.acc.who[w][1], self.tokens))).collect();
        if !who.is_empty() {
            v.push(format!("who used them: {}", who.join(", ")));
        }
        if self.replies > 0 {
            v.push(format!("{}% of your chats' replies answer a notice, not a message you typed; {}% of their tokens were read while work ran in the background", pct(self.told[0], self.replies), pct(self.busy[1], self.chat_tokens)));
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn dir(name: &str) -> PathBuf {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-observe-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn reply(id: &str, ts: &str, side: bool, u: [u64; 4]) -> String {
        format!(
            "{{\"type\":\"assistant\",\"timestamp\":\"{ts}\",\"isSidechain\":{side},\"cwd\":\"/w/proj/sub\",\"message\":{{\"id\":\"{id}\",\"model\":\"claude-opus-5-5\",\"content\":[{{\"type\":\"text\",\"text\":\"done\"}}],\"usage\":{{\"input_tokens\":{},\"cache_creation_input_tokens\":{},\"cache_read_input_tokens\":{},\"output_tokens\":{}}}}}}}\n",
            u[0], u[1], u[2], u[3]
        )
    }

    fn said(ts: &str, text: &str) -> String {
        format!("{{\"type\":\"user\",\"timestamp\":\"{ts}\",\"cwd\":\"/w/proj/sub\",\"message\":{{\"role\":\"user\",\"content\":\"{text}\"}}}}\n")
    }

    fn started(ts: &str, task: &str) -> String {
        format!("{{\"type\":\"user\",\"timestamp\":\"{ts}\",\"toolUseResult\":{{\"backgroundTaskId\":\"{task}\"}},\"message\":{{\"role\":\"user\",\"content\":[{{\"type\":\"tool_result\",\"tool_use_id\":\"t1\",\"content\":\"ok\"}}]}}}}\n")
    }

    fn done(ts: &str, task: &str) -> String {
        said(ts, &format!("<task-notification>\\n<task-id>{task}</task-id>\\n<status>completed</status>\\n</task-notification>"))
    }

    fn boundary_line(ts: &str, trigger: &str) -> String {
        format!("{{\"type\":\"system\",\"subtype\":\"compact_boundary\",\"timestamp\":\"{ts}\",\"compactMetadata\":{{\"trigger\":\"{trigger}\",\"preTokens\":9}}}}\n")
    }

    fn summary(ts: &str) -> String {
        format!("{{\"type\":\"user\",\"timestamp\":\"{ts}\",\"isCompactSummary\":true,\"message\":{{\"role\":\"user\",\"content\":\"the summary\"}}}}\n")
    }

    fn write(p: &Path, text: &str) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// A made-up chat: 6 replies of its own (one before the window), two compactions (Claude
    /// Code's and the person's), a task that ran, a notice; a workflow agent's file with two
    /// replies, a helper's with one.
    fn made_up(d: &Path) -> Vec<(String, Vec<PathBuf>)> {
        let main = d.join("abcdef123456.jsonl");
        let mut t = said("2026-11-01T09:00:00Z", "hello");
        t += &reply("old", "2026-11-01T09:00:05Z", false, [1, 0, 999_999, 1]);
        t += &said("2026-12-01T10:00:00Z", "start");
        t += &reply("r1", "2026-12-01T10:00:05Z", false, [10, 1_000, 40_000, 100]);
        t += &started("2026-12-01T10:00:06Z", "b1");
        t += &reply("r2", "2026-12-01T10:00:10Z", false, [10, 0, 70_000, 50]);
        t += &boundary_line("2026-12-01T10:00:20Z", "auto");
        t += &summary("2026-12-01T10:00:21Z");
        t += &reply("r3", "2026-12-01T10:00:30Z", false, [5, 0, 30_000, 10]);
        t += &done("2026-12-02T10:00:00Z", "b1");
        t += &reply("r4", "2026-12-02T10:00:05Z", false, [5, 0, 250_000, 10]);
        t += &boundary_line("2026-12-02T10:00:20Z", "manual");
        t += &summary("2026-12-02T10:00:21Z");
        t += &said("2026-12-03T10:00:00Z", "typed");
        t += &reply("r5", "2026-12-03T10:00:05Z", false, [5, 0, 600_000, 10]);
        write(&main, &t);
        let flow = d.join("abcdef123456").join("subagents").join("workflows").join("run1").join("agent-w1.jsonl");
        write(&flow, &(reply("w1", "2026-12-01T10:01:00Z", true, [1, 0, 100_000, 5]) + &reply("w2", "2026-12-02T10:01:00Z", true, [1, 0, 300_000, 5])));
        let help = d.join("abcdef123456").join("subagents").join("agent-h1.jsonl");
        write(&help, &reply("h1", "2026-12-03T10:01:00Z", true, [1, 0, 50_000, 5]));
        vec![("abcdef123456".to_string(), vec![main, flow, help])]
    }

    fn observed(d: &Path) -> Observe {
        let chats = made_up(d);
        read(&chats, &HashSet::new(), "2026-11-30T00:00:00", SystemTime::UNIX_EPOCH, 1_796_428_800, 30).unwrap()
    }

    #[test]
    fn a_chat_counted_by_who_size_and_what_made_it_small() {
        let d = dir("one");
        let o = observed(&d);
        let c = &o.chats[0];
        assert_eq!((c.name.as_str(), c.first.as_str(), c.id.as_str()), ("sub", "2026-11-01", "abcdef"));
        // (the reply before the window is not counted)
        assert_eq!(c.replies, 5);
        assert_eq!(c.contexts, vec![41_010, 70_010, 30_005, 250_005, 600_005]);
        assert_eq!(c.tokens, 41_110 + 70_060 + 30_015 + 250_015 + 600_015);
        assert_eq!((c.helper_replies, c.helper_tokens), (3, 100_006 + 300_006 + 50_006));
        assert_eq!(c.small, [1, 1, 0]);
        assert_eq!(c.marks, vec![(3, 0), (5, 1)]);
        // (the replies after the notice, and while b1 ran: r2 and r3 until its end)
        assert_eq!(c.busy[0], 2);
        assert_eq!(c.told[0], 1);
        assert_eq!(o.small, [1, 1, 0]);
        assert_eq!(o.acc.who[0][0], 5);
        assert_eq!(o.acc.who[1][0], 1);
        assert_eq!(o.acc.who[2][0], 2);
        assert_eq!(o.acc.who.iter().map(|w| w[1]).sum::<u64>(), o.tokens);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_bands_the_days_and_the_agents() {
        let d = dir("two");
        let o = observed(&d);
        // (re-reads: 41K 70K 30K 250K 600K, agents' 100K 300K 50K)
        assert_eq!(o.acc.bands.map(|b| b[0]), [3, 2, 2, 1]);
        assert_eq!(o.acc.bands.iter().map(|b| b[1]).sum::<u64>(), o.tokens);
        assert_eq!(o.days.len(), 30);
        let day = |s: &str| o.days.iter().find(|(d, _)| d == s).map(|(_, v)| *v).unwrap();
        assert_eq!(day("2026-12-01")[0], [25, 1_000, 140_000, 160]);
        assert_eq!(day("2026-12-01")[2], [1, 0, 100_000, 5]);
        assert_eq!(day("2026-12-03")[1], [1, 0, 50_000, 5]);
        // (the workflow agent's and the helper's kinds)
        assert_eq!(o.acc.kinds[1], [1, 2, 300_000 + 100_000 + 12]);
        assert_eq!(o.acc.kinds[4][1], 1);
        assert_eq!(o.acc.kinds[0], [1, 5, o.chat_tokens]);
        assert_eq!(o.chat_median, Some(70_010));
        assert_eq!(o.chat_max, 600_005);
        assert_eq!(o.kind_median[1], Some(300_001));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_data_the_page_and_the_lines() {
        let d = dir("three");
        let o = observed(&d);
        let j = o.json().to_string();
        assert!(j.contains("\"curves\":[{\"chat\":0,\"replies\":5,\"points\":[[1,41010],[2,70010]"), "{j}");
        assert!(j.contains("\"marks\":[[3,\"code\"],[5,\"person\"]]"), "{j}");
        assert!(j.contains("\"id\":\"abcdef\""), "{j}");
        assert!(!j.contains("hello") && !j.contains("typed") && !j.contains("summary"), "{j}");
        let l = o.lines().join("\n");
        assert!(l.contains("re-read 70.0K tokens each") || l.contains("re-read 70K tokens each"), "{l}");
        assert!(l.contains("1 chat holds 100% of your tokens"), "{l}");
        assert!(l.contains("your chats ") && l.contains("workflow agents "), "{l}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_curve_is_thinned_to_its_largest_points_and_nothing_to_say_shows_nothing() {
        let ctx: Vec<u64> = (0..1_000u64).map(|i| (i % 50) * 1_000).collect();
        let t = thin(&ctx);
        assert_eq!(t.len(), POINTS);
        assert!(t.iter().all(|&(x, y)| ctx[x as usize - 1] == y));
        assert!(t.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(t.iter().map(|p| p.1).max(), Some(49_000));
        assert_eq!(thin(&ctx[..7]).len(), 7);
        assert!(put_together(Vec::new(), 1_796_428_800, 30).is_none());
        // (past the third chat the re-reads are dropped, the median and the largest kept)
        let mk = |n: u64| {
            let mut acc = Acc::default();
            acc.reply(0, "2026-12-01", &[1, 0, 10, 0]);
            One { chat: ChatObs { id: format!("c{n}"), replies: 2, tokens: 100 - n, contexts: vec![10 * n, 30 * n], ..Default::default() }, acc, ..Default::default() }
        };
        let o = put_together((1..=5).map(mk).collect(), 1_796_428_800, 30).unwrap();
        assert_eq!((o.chats[4].contexts.len(), o.chats[4].median, o.chats[4].max), (0, 150, 150));
        assert_eq!(o.chats[0].contexts.len(), 2);
        assert!(o.json().to_string().contains("\"id\":\"c5\",\"replies\":2,\"tokens\":95,\"helperReplies\":0,\"helperTokens\":0,\"small\":{\"code\":0,\"person\":0,\"fewer\":0},\"told\":0,\"toldTokens\":0,\"busy\":0,\"busyTokens\":0,\"median\":150,\"max\":150"));
    }

    #[test]
    fn a_programs_session_and_fewers_own_runs_are_no_chats() {
        let d = dir("four");
        let chats = made_up(&d);
        let p = d.join("prog.jsonl");
        let line = reply("p1", "2026-12-01T10:00:05Z", false, [1, 0, 5_000, 1]).replacen("{\"type\":", "{\"entrypoint\":\"sdk-cli\",\"type\":", 1);
        write(&p, &line);
        let mut all = chats.clone();
        all.push(("prog00".to_string(), vec![p]));
        all.push(("abcdef123456".to_string(), chats[0].1.clone()));
        let own: HashSet<String> = HashSet::new();
        let o = read(&all[..2], &own, "2026-11-30T00:00:00", SystemTime::UNIX_EPOCH, 1_796_428_800, 30).unwrap();
        assert_eq!((o.n_chats, o.programs), (1, [1, 1, 5_002]));
        let mine: HashSet<String> = ["abcdef123456".to_string()].into_iter().collect();
        assert!(read(&all[..1], &mine, "2026-11-30T00:00:00", SystemTime::UNIX_EPOCH, 1_796_428_800, 30).is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
