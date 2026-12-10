//! What Fewer saved (1.3), counted: each thread of a chat (its main thread, or one helper's or
//! workflow agent's own chat) replayed as it would have been WITHOUT what Fewer did. Used by the
//! token card (tokens.rs) and the map (analyze.rs, which reads the chats into `Thread`s).
//!
//! A reply's real size `s` is what its request re-read (input, cache writes and cache reads). `d`
//! is how many tokens larger the same thread would be without Fewer at that reply; it starts at 0.
//! - An output Fewer gave short (its store holds the size before, the chat the size after): `d`
//!   grows by the difference, from the next reply on (Step::Short).
//! - Fewer made the chat small: its own fresh chat (the old chat's last size B, the new one's first
//!   A; the two sessions are ONE thread here: without Fewer the old chat would have gone on), a
//!   compaction Fewer started (its mark in the store, `MARKS`), a fresh helper that goes on from a
//!   handoff (across the two agents): `d` grows by B - A.
//! - Made small NOT by Fewer (Claude Code's own compaction, a /compact or /clear the person
//!   typed): it would have happened without Fewer too, so `d` is 0 again. A compaction of Claude
//!   Code's own that Fewer's history librarian answered with a cut in place of a summary (its mark,
//!   `started: false`): without Fewer the chat would be at a compaction's usual size, so `d` is
//!   that size less `s` (below zero when the cut left more).
//! - Without Fewer the chat cannot grow past where Claude Code compacts it: once `s + d` reaches
//!   that point (Point) while `d` is above 0, the thread without Fewer is compacted too, and `d`
//!   is the size after a compaction less `s` (below zero for a while; counted as it comes).
//! - Saved on a reply: `d`; the tokens used: the sum of `s`; the percent: saved / (used + saved).
//!
//! Counted, never assumed: every token comes from a record (a reply's own size, a size before and
//! after that Fewer or Claude Code wrote down); where a choice must be made, the one that claims
//! less. Not counted, as no record can show them: replies that never happened (a job answered in
//! one reply from files read ahead), a smaller start, elephant memory (the API clears an agent's
//! old tool uses: no record of it in the chat).

use std::collections::HashMap;
use std::path::Path;

use crate::json::{self, Json};

/// How Fewer's own /clear shows in the old chat's record: Claude Code's line for the message the
/// plugin held back for the fresh chat (since 1.2.17), the last thing after its last reply.
pub const DROP: &str = "Prompt dropped by a hook: Fewer: this chat re-reads";
/// How a /clear shows in the new chat's record, before its first reply (Fewer's and the person's
/// alike: only the old chat's DROP tells Fewer's apart).
pub const CLEAR_CMD: &str = "<command-name>/clear</command-name>";
/// Fewer's /clear joins the old chat and the new one when the new one's /clear comes this many
/// seconds after the old one's DROP at most, in the same folder, and no other chat could be either.
pub const JOIN_SECS: i64 = 60;
/// The store's file of the marks Fewer's plugin leaves for what Claude Code's records cannot tell
/// apart: a compaction Fewer started (`started: true`: the librarian's, busy = compact) or answered
/// with its cut (`started: false`). One JSON line each, ids and numbers only:
/// `{"v":1,"kind":"compact","session":ID,"ms":UNIX_MS,"started":true}`.
pub const MARKS: &str = "saved-marks.jsonl";
const MARKS_V: i64 = 1;
/// A mark names the compaction of its session whose record is at most this many seconds before
/// it, or MARK_EARLY after it.
const MARK_LATE: i64 = 300;
const MARK_EARLY: i64 = 30;
/// Where no record says where Claude Code compacts: the window less this (Claude Code's own
/// margin: a 1M window compacts at about 967K), the window 1M once a reply read more than 200K.
pub const MARGIN: u64 = 33_000;
const WINDOW: u64 = 200_000;
const WINDOW_1M: u64 = 1_000_000;

/// One thing in a thread, in its order.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// a reply: its size, and whether it is in the span counted
    Reply { s: u64, inside: bool },
    /// an output Fewer gave short (in the span): the tokens it kept out, and its activity (the
    /// map's IDS)
    Short { tokens: u64, kind: u8 },
    /// a compaction: Claude Code's own by its size (`auto`), else one typed or run (manual);
    /// the size its record says it came at (0: not said); when (seconds)
    Compact { auto: bool, pre: u64, at: i64 },
    /// the end of a turn of a chat's main thread, before a user line that is no tool's result
    /// (`would` only): whether that line is a message the person typed that Fewer's fresh chat
    /// would move (fewer.mjs clearsFirst), and whether work the chat started in the background
    /// still ran, as its records show the work's end (one whose end no record shows runs on until
    /// Claude Code starts again: the choice that claims less)
    Turn { typed: bool, busy: bool },
}

/// One thread as the chat's records hold it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thread {
    /// the chat (session id), and the agent ("" for the chat's own main thread)
    pub chat: String,
    pub agent: String,
    /// the chat's folder
    pub folder: String,
    /// a session a program ran (claude -p): left out, as the token card leaves it out
    pub program: bool,
    /// whose work (the map's KINDS)
    pub kind: u8,
    /// the model of its first reply
    pub model: String,
    /// when Fewer's DROP came after the thread's last reply (seconds)
    pub drop_at: Option<i64>,
    /// when a /clear came before the thread's first reply (seconds)
    pub clear_at: Option<i64>,
    /// a fresh helper: the agent whose handoff it goes on from (Fewer's record in its job names it)
    pub from_agent: Option<String>,
    pub steps: Vec<Step>,
}

impl Thread {
    /// A reply (a DROP before it is not the last thing then).
    pub fn reply(&mut self, s: u64, inside: bool) {
        self.drop_at = None;
        self.steps.push(Step::Reply { s, inside });
    }

    /// Whether it has a reply yet.
    pub fn replied(&self) -> bool {
        self.steps.iter().any(|s| matches!(s, Step::Reply { .. }))
    }
}

/// A mark of the plugin's (MARKS).
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub session: String,
    pub at: i64,
    pub started: bool,
}

/// The marks in the store; none where there is no file (a store from before 1.3), and a line of
/// another version or form passed over.
pub fn read_marks(home: &Path) -> Vec<Mark> {
    let Ok(text) = std::fs::read(home.join(MARKS)) else { return Vec::new() };
    text.split(|&b| b == b'\n')
        .filter_map(|l| {
            let o = json::parse(l.trim_ascii()).ok()?;
            (o.get("v")?.int()? == MARKS_V && o.get("kind")?.str()? == "compact").then_some(())?;
            Some(Mark { session: o.get("session")?.str()?.to_string(), at: o.get("ms")?.int()?.div_euclid(1000), started: o.get("started")?.bool()? })
        })
        .collect()
}

/// Where the thread without Fewer is compacted: the size, and where it was taken from ("chat":
/// the smallest at which Claude Code compacted this chat by itself; "person": the middle one of
/// this person's on this model; "window": the window less MARGIN).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub at: u64,
    pub from: &'static str,
}

/// One thread's count (a chain: threads Fewer joined are one).
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadCount {
    pub chat: String,
    pub agent: String,
    pub kind: u8,
    pub used: u64,
    pub saved: i64,
    pub point: Point,
    pub fresh: u64,
    pub compact: u64,
    pub handoff: u64,
    pub short: u64,
}

/// The count of a set of chats in a span.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Count {
    /// the tokens the replies in the span re-read, and what Fewer saved (below zero: it cost)
    pub used: u64,
    pub saved: i64,
    /// the helpers' and workflow agents' part of both
    pub agents_used: u64,
    pub agents_saved: i64,
    /// what Fewer did in the span: fresh chats, compactions it started or answered, fresh helpers,
    /// outputs given short
    pub fresh: u64,
    pub compact: u64,
    pub handoff: u64,
    pub short: u64,
    /// the size after a compaction taken (and from: "person", their own middle one; "start": none
    /// found, each thread's own first reply)
    pub after: u64,
    pub after_from: &'static str,
    /// the saving by where it came from: the outputs given short by activity (the map's IDS), and
    /// the smaller chats (fresh chats, compactions, fresh helpers; the compaction point too)
    pub by: [f64; 9],
    pub threads: Vec<ThreadCount>,
}

/// The middle one (the upper of two), of a list sorted here.
fn middle(mut v: Vec<u64>) -> Option<u64> {
    v.sort_unstable();
    v.get(v.len() / 2).copied()
}

/// What happens at the next reply after a step that is no reply.
enum Pending {
    None,
    /// d grows by the last size less the next (Fewer made it small)
    Add,
    /// d is 0 again
    Reset,
    /// d is a compaction's usual size less the next (Fewer's cut answered Claude Code's own)
    After,
}

/// The chains: each thread, after the thread Fewer's fresh chat or handoff joined it to (the
/// indexes of `threads`, in order). Only where exactly one thread can be the other's.
fn chains(threads: &[Thread]) -> Vec<Vec<usize>> {
    let n = threads.len();
    let (mut next, mut prev): (Vec<Option<usize>>, Vec<Option<usize>>) = (vec![None; n], vec![None; n]);
    // (Fewer's /clear: the old main thread's DROP, the new one's /clear in the same folder soon after)
    let mut by_folder: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, t) in threads.iter().enumerate() {
        if t.agent.is_empty() && t.clear_at.is_some() && t.replied() {
            by_folder.entry(t.folder.as_str()).or_default().push(i);
        }
    }
    let mut olds_of: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut news_of: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, t) in threads.iter().enumerate() {
        let (Some(drop), true) = (t.drop_at, t.agent.is_empty() && t.replied()) else { continue };
        for &j in by_folder.get(t.folder.as_str()).map_or(&[][..], Vec::as_slice) {
            let gap = threads[j].clear_at.unwrap_or(i64::MIN) - drop;
            if j != i && (0..=JOIN_SECS).contains(&gap) {
                news_of[i].push(j);
                olds_of.entry(j).or_default().push(i);
            }
        }
    }
    for i in 0..n {
        if let &[j] = news_of[i].as_slice()
            && olds_of.get(&j).is_some_and(|o| o.len() == 1)
        {
            (next[i], prev[j]) = (Some(j), Some(i));
        }
    }
    // (a fresh helper: the agent its record names, in the same chat, that nothing joined yet)
    let mut agents: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
    for (i, t) in threads.iter().enumerate() {
        if !t.agent.is_empty() {
            agents.entry((t.chat.as_str(), t.agent.as_str())).or_default().push(i);
        }
    }
    for (j, t) in threads.iter().enumerate() {
        let Some(from) = &t.from_agent else { continue };
        if let Some([i]) = agents.get(&(t.chat.as_str(), from.as_str())).map(Vec::as_slice)
            && *i != j
            && next[*i].is_none()
            && prev[j].is_none()
            && threads[*i].replied()
        {
            (next[*i], prev[j]) = (Some(j), Some(*i));
        }
    }
    let mut out = Vec::new();
    for start in (0..n).filter(|&i| prev[i].is_none()) {
        let (mut c, mut at) = (vec![start], start);
        while let Some(j) = next[at] {
            if c.contains(&j) {
                break;
            }
            c.push(j);
            at = j;
        }
        out.push(c);
    }
    out
}

/// The count of `threads` (a set of chats' threads, read in a span), with the plugin's `marks`.
/// The same threads give the same count on every run.
pub fn count(threads: &[Thread], marks: &[Mark]) -> Count {
    let threads: Vec<Thread> = threads.iter().filter(|t| !t.program).cloned().collect();
    // (each mark names one compaction: of its session, of its kind (one Fewer started runs as a
    // command, "manual"; one it answered is Claude Code's own, "auto"), the latest that came at
    // most MARK_EARLY after the mark and MARK_LATE before it)
    let mut named: HashMap<(String, i64), bool> = HashMap::new();
    for m in marks {
        let at = threads
            .iter()
            .filter(|t| t.chat == m.session)
            .flat_map(|t| t.steps.iter())
            .filter_map(|s| match s {
                Step::Compact { auto, at, .. } if *auto != m.started && (-MARK_EARLY..=MARK_LATE).contains(&(m.at - at)) => Some(*at),
                _ => None,
            })
            .max();
        if let Some(at) = at {
            named.insert((m.session.clone(), at), m.started);
        }
    }
    let fewers = |chat: &str, at: i64| named.get(&(chat.to_string(), at)).copied();
    // (this person's own compactions by Claude Code, by model: where they came, and the first
    // reply after each, the size a compaction leaves)
    let (mut pres, mut afters): (HashMap<&str, Vec<u64>>, Vec<u64>) = (HashMap::new(), Vec::new());
    for t in &threads {
        let mut waiting = false;
        for st in &t.steps {
            match st {
                Step::Compact { auto, pre, at } => {
                    waiting = *auto && fewers(&t.chat, *at).is_none();
                    if waiting && *pre > 0 {
                        pres.entry(t.model.as_str()).or_default().push(*pre);
                    }
                }
                Step::Reply { s, .. } if waiting => {
                    afters.push(*s);
                    waiting = false;
                }
                _ => {}
            }
        }
    }
    let person: HashMap<&str, u64> = pres.into_iter().filter_map(|(m, v)| Some((m, middle(v)?))).collect();
    let after_person = middle(afters);
    let mut out = Count { after: after_person.unwrap_or(0), after_from: if after_person.is_some() { "person" } else { "start" }, ..Count::default() };
    for chain in chains(&threads) {
        let first = &threads[chain[0]];
        let sizes = || chain.iter().flat_map(|&i| threads[i].steps.iter()).filter_map(|s| if let Step::Reply { s, .. } = s { Some(*s) } else { None });
        let most = sizes().max().unwrap_or(0);
        let start = sizes().next().unwrap_or(0);
        let own = chain.iter().flat_map(|&i| threads[i].steps.iter().map(move |s| (i, s))).filter_map(|(i, s)| match s {
            Step::Compact { auto: true, pre, at } if *pre > 0 && fewers(&threads[i].chat, *at).is_none() => Some(*pre),
            _ => None,
        });
        // (the smaller where in doubt; each stretch's own largest size bounds it below: `tops`)
        let point = match own.min() {
            Some(p) => Point { at: p, from: "chat" },
            None => match person.get(first.model.as_str()) {
                Some(&p) => Point { at: p, from: "person" },
                None => Point { at: (if most > WINDOW { WINDOW_1M } else { WINDOW }) - MARGIN, from: "window" },
            },
        };
        let after = after_person.unwrap_or(start).min(point.at);
        // (the point is never under a size the real chat reached with no compaction of Claude
        // Code's or the person's since: the largest of each such stretch, and one more)
        let mut tops = vec![0u64];
        for &i in &chain {
            for st in &threads[i].steps {
                match st {
                    Step::Compact { at, .. } if fewers(&threads[i].chat, *at).is_none() => tops.push(0),
                    Step::Reply { s, .. } => {
                        let top = tops.last_mut().expect("one at least");
                        *top = (*top).max(*s);
                    }
                    _ => {}
                }
            }
        }
        let mut stretch = 0usize;
        let mut tc = ThreadCount { chat: first.chat.clone(), agent: first.agent.clone(), kind: first.kind, used: 0, saved: 0, point, fresh: 0, compact: 0, handoff: 0, short: 0 };
        let (mut d, mut by, mut last, mut pending) = (0i64, [0f64; 9], None::<u64>, Pending::None);
        // (what Fewer did, counted when the reply after it is in the span: 0 fresh, 1 compact, 2 handoff)
        let mut did: Option<usize> = None;
        for (pos, &i) in chain.iter().enumerate() {
            if pos > 0 {
                pending = Pending::Add;
                did = Some(if threads[i].agent.is_empty() { 0 } else { 2 });
            }
            for st in &threads[i].steps {
                match st {
                    Step::Short { tokens, kind } => {
                        d += *tokens as i64;
                        by[usize::from(*kind).min(7)] += *tokens as f64;
                        tc.short += 1;
                    }
                    Step::Turn { .. } => {}
                    Step::Compact { at, .. } => match fewers(&threads[i].chat, *at) {
                        Some(true) => {
                            pending = Pending::Add;
                            did = Some(1);
                        }
                        Some(false) => {
                            pending = Pending::After;
                            did = Some(1);
                        }
                        None => {
                            pending = Pending::Reset;
                            did = None;
                            stretch += 1;
                        }
                    },
                    Step::Reply { s, inside } => {
                        let s = *s;
                        match std::mem::replace(&mut pending, Pending::None) {
                            Pending::Add => {
                                if let Some(b) = last {
                                    let x = b as i64 - s as i64;
                                    d += x;
                                    by[8] += x as f64;
                                }
                            }
                            Pending::Reset => {
                                d = 0;
                                by = [0.0; 9];
                            }
                            Pending::After => {
                                d = after as i64 - s as i64;
                                by = [0.0; 9];
                                by[8] = d as f64;
                            }
                            Pending::None => {}
                        }
                        if let Some(k) = did.take()
                            && *inside
                        {
                            match k {
                                0 => tc.fresh += 1,
                                1 => tc.compact += 1,
                                _ => tc.handoff += 1,
                            }
                        }
                        // (the thread without Fewer reaches where Claude Code compacts it)
                        let at = point.at.max(tops.get(stretch).map_or(0, |t| t + 1));
                        if d > 0 && s as i64 + d >= at as i64 {
                            let nd = after as i64 - s as i64;
                            let f = nd as f64 / d as f64;
                            by.iter_mut().for_each(|x| *x *= f);
                            d = nd;
                        }
                        // (and never re-reads less than its start or what a compaction leaves, nor
                        // than this reply)
                        let here = d.max(s.min(start).min(after) as i64 - s as i64);
                        if *inside {
                            tc.used += s;
                            tc.saved += here;
                            let part = by.iter().sum::<f64>();
                            // (the parts in d's own proportion: they add up to it)
                            for k in 0..9 {
                                out.by[k] += if part != 0.0 { by[k] / part * here as f64 } else { 0.0 };
                            }
                        }
                        last = Some(s);
                    }
                }
            }
        }
        out.used += tc.used;
        out.saved += tc.saved;
        if !tc.agent.is_empty() {
            out.agents_used += tc.used;
            out.agents_saved += tc.saved;
        }
        out.fresh += tc.fresh;
        out.compact += tc.compact;
        out.handoff += tc.handoff;
        out.short += tc.short;
        out.threads.push(tc);
    }
    out
}

/// The ways of making a chat small that `would` replays FORWARD on the person's own records: what
/// each would have saved where it was not in their chats.
/// - Fresh: Fewer's own fresh chat (on by default in 1.3; fewer.mjs AUTO_AT, clearsFirst,
///   working()): at a message the person typed that it would move, once the main thread's last
///   reply read FRESH_AT tokens and no work started in the background runs (every end heard).
/// - Compact: Claude Code's own compaction run by Fewer while work runs (`busy = compact`, off
///   unless set; BUSY_AT): at the end of a turn of the main thread while work runs, once its last
///   reply read COMPACT_AT tokens and it was under that since the last one.
/// - Agents: a fresh helper or workflow agent going on from a note (not built for all agents:
///   `fresh_helpers = on` is the Agent tool's helpers at 200K, `helper_window` Claude Code's own
///   compaction of a Workflow script's agents', fewer-flow's), once its own chat's step read AGENT_AT tokens and it holds AGENT_OWN of
///   its own work past where a fresh one starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Fresh,
    Compact,
    Agents,
}

/// The three, in the map's order.
pub const WAYS: [Way; 3] = [Way::Fresh, Way::Compact, Way::Agents];

impl Way {
    /// Its id in the map's data and the store's saved.json.
    pub fn id(self) -> &'static str {
        match self {
            Way::Fresh => "fresh-chat",
            Way::Compact => "busy-compact",
            Way::Agents => "fresh-agents",
        }
    }

    pub fn of_id(id: &str) -> Option<Way> {
        WAYS.into_iter().find(|w| w.id() == id)
    }

    /// The threads it makes small: the main threads, or the helpers' and workflow agents'.
    fn touches(self, t: &Thread) -> bool {
        (self == Way::Agents) != t.agent.is_empty()
    }
}

/// Where each way makes a chat small (tokens a reply): fewer.mjs AUTO_AT, BUSY_AT; the size the
/// simulation of part E found 60 to 80% at for agents (A3).
pub const FRESH_AT: u64 = 80_000;
pub const COMPACT_AT: u64 = 150_000;
pub const AGENT_AT: u64 = 100_000;
/// A fresh agent only once the agent holds this much of its own work past a fresh one's start.
const AGENT_OWN: u64 = 30_000;
/// A fresh agent's note and Fewer's record of the agent before it, in tokens: no record holds
/// their size, so a stated default (above the 1,100 the simulation took: it claims less).
pub const NOTE: u64 = 2_000;
/// The size a compaction leaves where the person has no compaction of Claude Code's own to take it
/// from (their own middle one is taken where they have).
pub const AFTER: u64 = 80_000;

/// One way replayed forward over a set of threads, in the span.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Would {
    /// the tokens every thread's replies in the span re-read (the card's tokens used)
    pub all: u64,
    /// those of the threads the way touches, and what they would have re-read with it (its own
    /// calls in: a compaction's, a note's)
    pub touched: u64,
    pub with: u64,
    /// how many times it would have made a chat small in the span, and the replies in the span
    pub times: u64,
    pub replies: u64,
}

impl Would {
    /// What it would have saved (below zero: cost).
    pub fn saved(&self) -> i64 {
        self.touched as i64 - self.with as i64
    }
}

/// `way` replayed FORWARD on `threads` (None: no way, which gives back the real tokens exactly):
/// each thread's replies re-read `s`; with the way, `f = s - r`, where `r` (how many tokens smaller
/// the thread would be) changes only where a chat is made small:
/// - by the way, after a reply of size `f`: the next reply re-reads the size it leaves plus the
///   real growth to that reply (`after + (s - s_before)`; that size holds a first message
///   already: it claims less). The size it leaves: a fresh chat, the larger of this person's
///   middle first reply of a main thread and this chat's own; a compaction, the person's middle
///   size after their real compactions (`compacted`, else AFTER); a fresh agent, its own first
///   reply and NOTE. Its cost: a compaction's call reads the chat once (`f`), a fresh agent's
///   note is one more reply of `f` (only where the agent went on after that step: a step that
///   was its last reply leaves no note); a fresh chat makes no call.
/// - by a real compaction: the thread with the way is compacted too (`r` 0), unless it was the
///   smaller (`r` above 0) and Claude Code compacted the real one by its size: then it goes on,
///   from where it was plus the thread's middle growth a reply, or is at the real size where that
///   is larger (the larger: it claims less).
/// - the thread with the way larger than the real one (after such a compaction) cannot pass where
///   Claude Code compacts a chat (the real thread's largest size, the window less MARGIN): there
///   it is taken at the real size.
pub fn would(threads: &[Thread], way: Option<Way>, compacted: Option<u64>) -> Would {
    let threads: Vec<&Thread> = threads.iter().filter(|t| !t.program).collect();
    let sizes = |t: &Thread| t.steps.iter().filter_map(|s| if let Step::Reply { s, .. } = s { Some(*s) } else { None }).collect::<Vec<u64>>();
    let firsts: Vec<u64> = threads.iter().filter(|t| t.agent.is_empty()).filter_map(|t| sizes(t).first().copied()).collect();
    let first_mid = middle(firsts).unwrap_or(0);
    let mut w = Would::default();
    for t in threads {
        let touch = way.is_none_or(|w| w.touches(t));
        let all = sizes(t);
        let start = all.first().copied().unwrap_or(0);
        let most = all.iter().copied().max().unwrap_or(0);
        let hi = (most + 1).max((if most > WINDOW { WINDOW_1M } else { WINDOW }) - MARGIN);
        // (the thread's middle growth from one reply to the next with no compaction between)
        let mut grow = Vec::new();
        let mut prev = None::<u64>;
        for st in &t.steps {
            match st {
                Step::Reply { s, .. } => {
                    if let Some(p) = prev.filter(|p| s > p) {
                        grow.push(s - p);
                    }
                    prev = Some(*s);
                }
                Step::Compact { .. } => prev = None,
                _ => {}
            }
        }
        let grow = middle(grow).unwrap_or(0);
        let after = match way {
            Some(Way::Fresh) => first_mid.max(start),
            Some(Way::Compact) => compacted.unwrap_or(AFTER),
            Some(Way::Agents) => start + NOTE,
            None => 0,
        };
        // (the last reply: its real size, its size with the way, whether in the span; a chat made
        // small by the way before the next reply; a real compaction before it (Claude Code's own
        // by its size: true); whether a compaction may come again: it was under COMPACT_AT since)
        let (mut r, mut last, mut made, mut real, mut armed) = (0i64, None::<(u64, u64, bool)>, false, None::<bool>, true);
        // (a fresh agent due: the step past AGENT_AT, its size and whether in the span)
        let mut due = None::<(u64, bool)>;
        for st in &t.steps {
            match st {
                Step::Short { .. } => {}
                Step::Compact { auto, .. } => real = Some(real.unwrap_or(true) && *auto),
                Step::Turn { typed, busy } => {
                    let Some((_, f, inside)) = last else { continue };
                    let due = match way {
                        Some(Way::Fresh) => *typed && !*busy && f >= FRESH_AT,
                        Some(Way::Compact) => *busy && armed && f >= COMPACT_AT,
                        _ => false,
                    };
                    if touch && due && !made && real.is_none() {
                        made = true;
                        if way == Some(Way::Compact) {
                            armed = false;
                            if inside {
                                w.with += f;
                            }
                        }
                        w.times += u64::from(inside);
                    }
                }
                Step::Reply { s, inside } => {
                    let s = *s;
                    // (the agent went on after its step past AGENT_AT: its next tool calls are
                    // refused, it writes its note (one more reply of that size), and a fresh agent
                    // goes on from it; a step that was its last reply leaves no note)
                    if let Some((pf, was)) = due.take() {
                        made = true;
                        if was {
                            w.with += pf;
                            w.times += 1;
                        }
                    }
                    let f = match (last, real.take()) {
                        (None, _) => s,
                        (Some((_, pf, _)), Some(auto)) => {
                            let from = if made { after } else { pf };
                            if auto && r > 0 { (from + grow).max(s) } else { s }
                        }
                        (Some((ps, _, _)), None) if made => after + s.saturating_sub(ps),
                        // (a real chat that shrank with no compaction (a cut, a rewind): never
                        // under what the way leaves, nor than the reply)
                        (Some(_), None) => (s as i64 - r).max(s.min(after) as i64) as u64,
                    };
                    made = false;
                    let f = if f > s && f >= hi { s } else { f };
                    r = s as i64 - f as i64;
                    if *inside {
                        w.all += s;
                        w.replies += 1;
                        if touch {
                            w.touched += s;
                            w.with += f;
                        }
                    }
                    if f < COMPACT_AT {
                        armed = true;
                    }
                    if touch && way == Some(Way::Agents) && f >= AGENT_AT && f >= after + AGENT_OWN {
                        due = Some((f, *inside));
                    }
                    last = Some((s, f, *inside));
                }
            }
        }
    }
    w
}

/// `total` shared among `parts` by their size (the positive ones; largest remainders), so the
/// shares add up to it exactly: for the map's activities.
pub fn shares<const N: usize>(parts: &[f64; N], total: u64) -> [u64; N] {
    let sum: f64 = parts.iter().map(|x| x.max(0.0)).sum();
    let mut out = [0u64; N];
    if sum <= 0.0 || total == 0 {
        return out;
    }
    let exact: Vec<f64> = parts.iter().map(|x| x.max(0.0) / sum * total as f64).collect();
    for k in 0..N {
        out[k] = exact[k].floor() as u64;
    }
    let mut order: Vec<usize> = (0..N).filter(|&k| parts[k] > 0.0).collect();
    order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
    let mut left = total.saturating_sub(out.iter().sum());
    for &k in order.iter().cycle().take(order.len() * 2) {
        if left == 0 {
            break;
        }
        out[k] += 1;
        left -= 1;
    }
    out
}

/// A thread's record read from Claude Code's lines, beside the map's own counts: the steps (a
/// reply, a compaction; what Fewer's short outputs kept out is the map's to add), Fewer's DROP and
/// a /clear, a fresh helper's record, a program's entrypoint.
impl Thread {
    /// A system line (`o`, of this thread) at `at` seconds: a compaction's boundary, or Fewer's
    /// DROP.
    pub fn system(&mut self, o: &Json, at: Option<i64>) {
        match o.get("subtype").and_then(Json::str) {
            Some("compact_boundary") => {
                let m = o.get("compactMetadata");
                let auto = m.and_then(|m| m.get("trigger")).and_then(Json::str) == Some("auto");
                let pre = m.and_then(|m| m.get("preTokens")).and_then(Json::int).unwrap_or(0).max(0) as u64;
                self.steps.push(Step::Compact { auto, pre, at: at.unwrap_or(0) });
            }
            _ if self.agent.is_empty() && o.get("content").and_then(Json::str).is_some_and(|c| c.starts_with(DROP)) => self.drop_at = at,
            _ => {}
        }
    }

    /// A compaction's summary line: a compaction, unless its boundary was the step before.
    pub fn summary(&mut self, at: Option<i64>) {
        if !matches!(self.steps.last(), Some(Step::Compact { .. })) {
            self.steps.push(Step::Compact { auto: false, pre: 0, at: at.unwrap_or(0) });
        }
    }

    /// A user line's text (no tool's result): a /clear before the first reply; a fresh helper's
    /// job with Fewer's record of the helper before it ("(it handed off; agent ID)").
    pub fn said(&mut self, text: &str, at: Option<i64>) {
        if !self.replied() {
            if self.agent.is_empty() && text.contains(CLEAR_CMD) {
                self.clear_at = at;
            }
            if !self.agent.is_empty()
                && self.from_agent.is_none()
                && let Some(i) = text.find(crate::handoff::RECORD_MARK)
                && let Some(rest) = text[i..].split_once("; agent ").map(|(_, r)| r)
            {
                let id: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
                self.from_agent = (!id.is_empty()).then_some(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main(chat: &str, steps: Vec<Step>) -> Thread {
        Thread { chat: chat.into(), folder: "/w".into(), model: "m".into(), steps, ..Thread::default() }
    }

    fn r(s: u64) -> Step {
        Step::Reply { s, inside: true }
    }

    fn replies(v: &[u64]) -> Vec<Step> {
        v.iter().map(|&s| r(s)).collect()
    }

    #[test]
    fn nothing_done_by_fewer_saves_nothing() {
        // ten replies, nothing of Fewer's: saved 0, used their sum
        let c = count(&[main("a", replies(&[10_000, 20_000, 30_000, 40_000, 50_000, 60_000, 70_000, 80_000, 90_000, 100_000]))], &[]);
        assert_eq!((c.used, c.saved, c.fresh + c.compact + c.handoff + c.short), (550_000, 0, 0));
        assert_eq!(c.threads[0].point, Point { at: 167_000, from: "window" });
    }

    #[test]
    fn an_output_given_short_counts_at_every_later_reply() {
        // an output 10,000 tokens shorter at the third of ten replies: read again by replies 4 to
        // 10, 7 x 10,000 = 70,000
        let mut steps = replies(&[10_000; 3]);
        steps.push(Step::Short { tokens: 10_000, kind: 0 });
        steps.extend(replies(&[10_000; 7]));
        let c = count(&[main("a", steps)], &[]);
        assert_eq!((c.used, c.saved, c.short), (100_000, 70_000, 1));
        assert_eq!(c.by[0].round() as i64, 70_000);
    }

    fn fresh(old: &str, new: &str, old_sizes: &[u64], new_sizes: &[u64], drop: i64) -> (Thread, Thread) {
        let mut a = main(old, replies(old_sizes));
        a.drop_at = Some(drop);
        let mut b = main(new, replies(new_sizes));
        b.clear_at = Some(drop + 2);
        (a, b)
    }

    #[test]
    fn a_fresh_chat_counts_what_the_old_chat_would_have_read() {
        // the old chat at 100,000, the fresh one from 20,000: d = 80,000 at each of the 5 replies
        // after it, 400,000
        let (a, b) = fresh("a", "b", &[50_000, 100_000], &[20_000, 25_000, 30_000, 35_000, 40_000], 1_000);
        let c = count(&[a.clone(), b.clone()], &[]);
        assert_eq!((c.saved, c.fresh, c.used), (400_000, 1, 300_000));
        assert_eq!(c.threads.len(), 1);
        // (a /clear the person typed: no DROP, two threads, nothing saved; one too late: the same)
        let mut typed = a.clone();
        typed.drop_at = None;
        assert_eq!(count(&[typed, b.clone()], &[]).saved, 0);
        let mut late = b.clone();
        late.clear_at = Some(1_000 + JOIN_SECS + 1);
        assert_eq!(count(&[a.clone(), late], &[]).saved, 0);
        // (two chats that could be the new one: none joined, claiming less)
        let mut other = b.clone();
        other.chat = "b2".into();
        assert_eq!(count(&[a, b, other], &[]).saved, 0);
    }

    #[test]
    fn two_fresh_chats_in_a_row() {
        // a ends at 100,000; b: 20,000 and 60,000 (d 80,000 each: 160,000); c from b's 60,000 at
        // 20,000 and 30,000 (d 80,000 + 40,000 = 120,000 each: 240,000); 400,000 in all
        let (a, mut b) = fresh("a", "b", &[100_000], &[20_000, 60_000], 1_000);
        b.drop_at = Some(2_000);
        let mut c3 = main("c", replies(&[20_000, 30_000]));
        c3.clear_at = Some(2_010);
        let c = count(&[a, b, c3], &[]);
        assert_eq!((c.saved, c.fresh, c.threads.len()), (400_000, 2, 1));
    }

    #[test]
    fn claude_codes_own_compaction_between_them_starts_over() {
        // a ends at 100,000; b: 20,000 (d 80,000), Claude Code's compaction (d 0), 30,000 and
        // 40,000 (0 each); c from b's 40,000 at 20,000 (d 20,000): 100,000 in all
        let (a, mut b) = fresh("a", "b", &[100_000], &[20_000], 1_000);
        b.steps.push(Step::Compact { auto: true, pre: 0, at: 1_500 });
        b.steps.extend(replies(&[30_000, 40_000]));
        b.drop_at = Some(2_000);
        let mut c3 = main("c", replies(&[20_000]));
        c3.clear_at = Some(2_001);
        let c = count(&[a, b, c3], &[]);
        assert_eq!((c.saved, c.fresh), (100_000, 2));
    }

    #[test]
    fn the_chat_without_fewer_is_compacted_where_claude_code_compacts_it() {
        // Claude Code compacted this chat at 200,000 (its own point) and left 50,000 (the size
        // after): 100,000; an output 60,000 shorter; 120,000 (d 60,000: 180,000 is under the
        // point); 150,000 (150,000 + 60,000 reaches it: d = 50,000 - 150,000 = -100,000);
        // 170,000 (-100,000); Claude Code's compaction (d 0); 50,000 and 60,000 (0):
        // 60,000 - 200,000 = -140,000
        let mut steps = replies(&[100_000]);
        steps.push(Step::Short { tokens: 60_000, kind: 0 });
        steps.extend(replies(&[120_000, 150_000, 170_000]));
        steps.push(Step::Compact { auto: true, pre: 200_000, at: 5 });
        steps.extend(replies(&[50_000, 60_000]));
        let c = count(&[main("a", steps)], &[]);
        assert_eq!((c.saved, c.after, c.after_from), (-140_000, 50_000, "person"));
        assert_eq!(c.threads[0].point, Point { at: 200_000, from: "chat" });
    }

    #[test]
    fn a_compaction_fewer_started_or_answered_by_its_mark() {
        // Fewer's own compaction (its mark): 150,000 to 30,000, d 120,000 at each of 2 replies;
        // without the mark (a store from before 1.3) it is Claude Code's: 0
        let mut steps = replies(&[150_000]);
        steps.push(Step::Compact { auto: false, pre: 150_001, at: 100 });
        steps.extend(replies(&[30_000, 40_000]));
        let t = main("a", steps);
        let mark = |started| Mark { session: "a".into(), at: 110, started };
        let c = count(std::slice::from_ref(&t), &[mark(true)]);
        assert_eq!((c.saved, c.compact), (240_000, 1));
        assert_eq!(count(std::slice::from_ref(&t), &[]).saved, 0);
        // (a mark of another chat, or far from it in time: not this one)
        assert_eq!(count(std::slice::from_ref(&t), &[Mark { session: "b".into(), ..mark(true) }, Mark { at: 100 + MARK_LATE + 1, ..mark(true) }]).saved, 0);
        // (a mark names one compaction of its kind: one Fewer started is a command's, "manual";
        // so a mark of Fewer's answer does not name it, nor one of Fewer's a later compaction of
        // Claude Code's own, 15 seconds after)
        assert_eq!(count(std::slice::from_ref(&t), &[mark(false)]).saved, 0);
        let mut later = t.clone();
        later.steps.push(Step::Compact { auto: true, pre: 160_000, at: 115 });
        later.steps.extend(replies(&[25_000, 35_000]));
        assert_eq!(count(&[later], &[mark(true)]).compact, 1);
        // (Fewer's cut answered Claude Code's own compaction: without Fewer the chat would be at
        // the size a compaction leaves, here the chat's start, 150,000 (no compaction of the
        // person's): d = 150,000 - 30,000 at each of the 2 replies: 240,000; with a start of
        // 20,000, d = 20,000 - 30,000: -20,000)
        let mut auto = t.clone();
        auto.steps[1] = Step::Compact { auto: true, pre: 150_001, at: 100 };
        let c = count(std::slice::from_ref(&auto), &[mark(false)]);
        assert_eq!((c.saved, c.compact, c.after_from), (240_000, 1, "start"));
        assert_eq!(count(std::slice::from_ref(&auto), &[mark(true)]).saved, 0);
        let mut small = auto.clone();
        small.steps.insert(0, r(20_000));
        assert_eq!(count(&[small], &[mark(false)]).saved, -20_000);
    }

    #[test]
    fn a_fresh_helper_goes_on_from_its_handoff() {
        // helper x at 20,000, 60,000, 100,000; the fresh helper y (Fewer's record names x) at
        // 10,000, 20,000, 30,000: d = 90,000 at each, 270,000
        let mut x = main("a", replies(&[20_000, 60_000, 100_000]));
        x.agent = "x".into();
        let mut y = main("a", replies(&[10_000, 20_000, 30_000]));
        y.agent = "y".into();
        y.from_agent = Some("x".into());
        let c = count(&[x.clone(), y.clone()], &[]);
        assert_eq!((c.saved, c.handoff, c.agents_saved, c.agents_used), (270_000, 1, 270_000, 240_000));
        // (in another chat: not joined)
        y.chat = "b".into();
        assert_eq!(count(&[x, y], &[]).saved, 0);
        // (the record read from the fresh helper's job)
        let mut t = Thread { agent: "y".into(), ..Thread::default() };
        t.said(&format!("the job\n\n{} (it handed off; agent a3f9-1): go on", crate::handoff::RECORD_MARK), Some(1));
        assert_eq!(t.from_agent.as_deref(), Some("a3f9-1"));
    }

    #[test]
    fn a_programs_sessions_are_left_out() {
        // a session a program ran, with a fresh chat of Fewer's: none of it counted
        let (mut a, mut b) = fresh("a", "b", &[100_000], &[20_000, 20_000], 1_000);
        a.program = true;
        b.program = true;
        let c = count(&[a, b, main("c", replies(&[5_000]))], &[]);
        assert_eq!((c.used, c.saved, c.fresh), (5_000, 0, 0));
    }

    #[test]
    fn a_store_from_before_this_version() {
        // no marks file, and a line of another version: no mark; a line of this one: read
        let d = std::env::temp_dir().join(format!("fewer-saved-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        let _ = std::fs::remove_file(d.join(MARKS));
        assert!(read_marks(&d).is_empty());
        std::fs::write(d.join(MARKS), "{\"v\":0,\"kind\":\"compact\",\"session\":\"a\",\"ms\":1000,\"started\":true}\nnot json\n{\"v\":1,\"kind\":\"compact\",\"session\":\"a\",\"ms\":5500,\"started\":true}\n").unwrap();
        assert_eq!(read_marks(&d), vec![Mark { session: "a".into(), at: 5, started: true }]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn records_read_into_a_thread() {
        let mut t = Thread { chat: "a".into(), ..Thread::default() };
        t.said("<command-name>/clear</command-name>", Some(9));
        t.reply(1_000, true);
        t.said("<command-name>/clear</command-name>", Some(20));
        let o = json::parse(br#"{"type":"system","subtype":"informational","content":"Prompt dropped by a hook: Fewer: this chat re-reads 90K tokens a reply"}"#).unwrap();
        t.system(&o, Some(30));
        let b = json::parse(br#"{"type":"system","subtype":"compact_boundary","compactMetadata":{"trigger":"auto","preTokens":160001}}"#).unwrap();
        assert_eq!((t.clear_at, t.drop_at), (Some(9), Some(30)));
        t.system(&b, Some(40));
        t.summary(Some(40));
        t.reply(2_000, true);
        assert_eq!(t.drop_at, None);
        assert_eq!(t.steps, vec![r(1_000), Step::Compact { auto: true, pre: 160_001, at: 40 }, r(2_000)]);
        t.summary(Some(50));
        assert_eq!(t.steps.last(), Some(&Step::Compact { auto: false, pre: 0, at: 50 }));
    }

    fn turn(typed: bool, busy: bool) -> Step {
        Step::Turn { typed, busy }
    }

    #[test]
    fn no_way_gives_back_the_real_tokens() {
        // every fixture of this module's at once (fresh chats, compactions, shorts, a fresh helper,
        // turns): with no way the forward replay re-reads what the replies did, to the token
        let (a, b) = fresh("a", "b", &[50_000, 100_000], &[20_000, 25_000], 1_000);
        let mut c = main("c", replies(&[100_000]));
        c.steps.extend([Step::Short { tokens: 60_000, kind: 0 }, turn(true, false), r(120_000), Step::Compact { auto: true, pre: 200_000, at: 5 }, r(50_000), turn(false, true), r(60_000)]);
        let mut x = main("c", replies(&[20_000, 160_000]));
        x.agent = "x".into();
        let mut p = main("p", replies(&[9_000]));
        p.program = true;
        let set = [a, b, c, x, p];
        let w = would(&set, None, Some(50_000));
        // (150,000 + 45,000 + 330,000 + 180,000, in 10 replies; the program's left out)
        assert_eq!((w.all, w.touched, w.with, w.times, w.replies), (705_000, 705_000, 705_000, 0, 10));
        assert_eq!(w.all, count(&set, &[]).used);
        for way in WAYS {
            assert_eq!(would(&set, Some(way), None).all, 705_000);
        }
    }

    #[test]
    fn a_fresh_chat_where_no_work_runs() {
        // replies 50,000 and 90,000; a message typed with no work running: 90,000 is past 80,000,
        // so it goes to a fresh chat; its first reply's size is the larger of the person's middle
        // first reply (50,000: this chat's own, the only one) and this chat's: 50,000, plus the
        // real growth 10,000 = 60,000 for 100,000; then 70,000 for 110,000. Re-read 350,000; with
        // the fresh chat 270,000: 80,000 saved, 1 fresh chat
        let t = main("a", vec![r(50_000), r(90_000), turn(true, false), r(100_000), r(110_000)]);
        let w = would(std::slice::from_ref(&t), Some(Way::Fresh), None);
        assert_eq!((w.touched, w.with, w.saved(), w.times), (350_000, 270_000, 80_000, 1));
        // (work still running, a notice and not a message, or under 80,000: none)
        for st in [turn(true, true), turn(false, false)] {
            let mut busy = t.clone();
            busy.steps[2] = st;
            assert_eq!(would(&[busy], Some(Way::Fresh), None).saved(), 0);
        }
        let small = main("a", vec![r(50_000), r(70_000), turn(true, false), r(100_000)]);
        assert_eq!(would(&[small], Some(Way::Fresh), None).saved(), 0);
        // (a helper's chat is no main chat: untouched, but in all)
        let mut h = t.clone();
        h.agent = "x".into();
        let w = would(&[h], Some(Way::Fresh), None);
        assert_eq!((w.touched, w.all, w.saved()), (0, 350_000, 0));
    }

    #[test]
    fn a_compaction_while_work_runs() {
        // replies 100,000 and 160,000; the turn ends with work running: 160,000 is past 150,000, so
        // Claude Code's compaction is run: its call reads the chat once (160,000), and it leaves the
        // person's own size after a compaction, 60,000: the next replies 60,000 + 10,000 = 70,000
        // for 170,000, then 80,000, 90,000, 100,000 for 180,000 to 200,000. Re-read 1,000,000; with
        // it 100,000 + 160,000 + 160,000 + 70,000 + 80,000 + 90,000 + 100,000 = 760,000: 240,000
        let t = main("a", vec![r(100_000), r(160_000), turn(false, true), r(170_000), r(180_000), r(190_000), r(200_000)]);
        let w = would(std::slice::from_ref(&t), Some(Way::Compact), Some(60_000));
        assert_eq!((w.touched, w.with, w.saved(), w.times), (1_000_000, 760_000, 240_000, 1));
        // (no work running: none, as busy = compact has it; with none of the person's own, AFTER)
        let mut idle = t.clone();
        idle.steps[2] = turn(true, false);
        assert_eq!(would(&[idle], Some(Way::Compact), Some(60_000)).saved(), 0);
        assert_eq!(would(std::slice::from_ref(&t), Some(Way::Compact), None).saved(), 1_000_000 - (100_000 + 160_000 * 2 + 90_000 + 100_000 + 110_000 + 120_000));
        // (a reply of 210,000 (110,000 with the way), then Claude Code's own compaction of the real
        // chat, then 50,000: the chat with the way was under where Claude Code compacts it, so it
        // goes on: 110,000 + the middle growth (10,000) = 120,000, the larger than the real 50,000,
        // 70,000 more than the real chat at that reply)
        let mut cc = t.clone();
        cc.steps.extend([r(210_000), Step::Compact { auto: true, pre: 215_000, at: 9 }, r(50_000)]);
        let w = would(&[cc], Some(Way::Compact), Some(60_000));
        assert_eq!((w.touched - w.with) as i64, 240_000 + (210_000 - 110_000) + (50_000 - 120_000));
    }

    #[test]
    fn a_fresh_agent_from_its_note() {
        // a helper at 20,000, 60,000, 110,000: past 100,000 and 30,000 past where a fresh one starts
        // (its own first reply and the note: 22,000), so it writes its note (one more reply,
        // 110,000) and a fresh one goes on: 22,000 + 10,000 = 32,000 for 120,000, 42,000 for
        // 130,000. Re-read 440,000; with it 20,000 + 60,000 + 110,000 * 2 + 32,000 + 42,000 =
        // 374,000: 66,000, 1 fresh agent. The main thread is not touched
        let mut x = main("a", replies(&[20_000, 60_000, 110_000, 120_000, 130_000]));
        x.agent = "x".into();
        let m = main("a", replies(&[200_000, 300_000]));
        let w = would(&[x, m.clone()], Some(Way::Agents), None);
        assert_eq!((w.touched, w.with, w.saved(), w.times, w.all), (440_000, 374_000, 66_000, 1, 940_000));
        assert_eq!(would(&[m], Some(Way::Agents), None).saved(), 0);
        // (a helper whose step past 100,000 was its last reply: no note, nothing)
        let mut last = main("a", replies(&[20_000, 60_000, 110_000]));
        last.agent = "z".into();
        assert_eq!(would(&[last], Some(Way::Agents), None).times, 0);
    }

    #[test]
    fn shares_add_up() {
        assert_eq!(shares(&[1.0, 1.0, 1.0], 10), [4, 3, 3]);
        assert_eq!(shares(&[-5.0, 2.0, 0.0], 7), [0, 7, 0]);
        assert_eq!(shares(&[0.0; 3], 7), [0, 0, 0]);
    }
}
