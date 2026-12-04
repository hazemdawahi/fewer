//! `fewer analyze [--days N] [--no-open] [--json]` (the Fewer map, 2026-12-01): where the tokens of
//! the person's own Claude Code chats went in the last N days (30 by default), by what Claude was
//! doing, what Fewer saved in each, and the switches that could save more; numbers only, never a
//! chat's words. It prints a short summary, writes the map (one page, nothing from the network:
//! map/index.html in the store) and opens it in the browser; --json prints only the map's data
//! (the contract the page reads: scratchpad/fewer-map/CONTRACT.md, version 1).
//!
//! What is counted: every reply of the chats in the window, its tokens as Claude read and wrote
//! them (input + cache writes + cache reads + output, as the map's contract says; the token card
//! leaves output out), each reply once by its message id (its first line's usage, as the token
//! card counts it). The chats come from Claude Code's own files as the
//! token card reads them (sessions::claude_chats: each chat's transcript, then its helpers'), while
//! Fewer reads them (`sessions = on`, as for the token card); a chat Claude Code no longer has from
//! the copy fewer's store saved of it (its pieces, as the token card reads them); and fewer's own
//! runs (helpers.jsonl: helper, workflow, look and web, of which Claude Code keeps no transcript).
//!
//! What a reply did (its activity), from its tool calls on all its lines: none, Claude answering
//! in words (chat); several, its tokens split evenly among them. Read: reading files; Edit, Write,
//! MultiEdit, NotebookEdit and commands that write files: fix; Grep, Glob and commands that find
//! things: search; WebFetch, WebSearch and `fewer web`: web; Agent, Task and Workflow (and `fewer
//! helper`, `fewer workflow`): help, which also gets every reply of a helper's or a workflow's
//! agents; any other command by what it runs (command_kind: tests, files written, files read,
//! things found, else build: builds, servers, logs, git, ...).
//!
//! What Fewer saved, by its own records: a command's output it shortened (`fewer run --short`,
//! `fewer test`, the post-bash hook) is a run in the store with its full size (runs.jsonl's
//! `bytes`), and Claude saw its short view, the tool's result in the transcript, which names the
//! run ("307 lines saved as r12"): the difference in tokens (bytes/4: an estimate) between what
//! Claude Code would have kept of the output (its first 30,000 characters at most: CC_KEEPS) and
//! the view, kept out of the chat once for every later reply of it in the window that would have
//! read it again (until the chat was compacted), each reply's part no more than the room its
//! context window had left. While Fewer is off, what it saved before is said in the summary only:
//! the map's switches are the ones on now (an off switch's tokens are what it would save, and
//! those Fewer cannot know).
//!
//! What Fewer's features that keep no record saved (estimates, 2026-12-01: "let it guess"), each
//! a switch on only where the chats show the feature was used, from the chats (a pass of their own
//! over them) and Fewer's measured ratios alone, each capped: read-ahead (its hook's text, which
//! Claude Code keeps in the transcript as a `hook_additional_context` attachment): the files and
//! commands it gave whole (3 at most; not a run it stopped, nor the outline of many files) each a
//! reply spared, of the chat's size at the reply that answered; whole files (`fewer read`, its
//! output shown whole): the Read calls of 2,000 lines its longest file shown in one go would have
//! taken, less one (READ_MOST at most), each of the chat's size at the next reply, and what its
//! folds left out (bytes/4, once, CC_KEEPS at most); short web answers (`fewer web` with a
//! question, not in the background): the answer's tokens times the benchmark's web ratio less one,
//! at most what Claude Code keeps of an output, read again as a short output is; lean helpers
//! (agents Claude Code ran as fewer-worker, as its file beside each one's transcript says):
//! LEAN_HELPER_RATE of their tokens; the carry-over after /clear (Fewer's handoff card): the
//! earlier reads, in the chat the /clear ended, of the files the card names, CARRY_MOST a /clear
//! at most.
//!
//! What more could save (estimates): the reminder to /clear a long chat (the line of Fewer's
//! plugin), when the plugin is not installed and a chat re-read more than LONG tokens a reply: what
//! its replies re-read past LONG; a smaller start, while Fewer is on (`fewer on` brings it), when
//! Claude Code's folder has skills not listed by name only: their descriptions' tokens, once every
//! reply.
//!
//! Who did the work (the map's agents, 2026-12-01): the same tokens split by agent kind. The chats
//! themselves (main); a workflow's agents (`<session>/subagents/workflows/<run>/`, or a .meta.json
//! saying `inWorkflowRun` or agentType workflow-subagent); a helper of the Agent or Task tool by its
//! type: the .meta.json beside its file, else the subagent_type of the call that started it (its
//! result names the helper's agentId), else the type its lines name: Explore, code review agents
//! (review), Claude Code's general-purpose and its other own types, plugins' and Fewer's lean
//! helper type `fewer-worker` (general), any other type the person made (own: never named, only counted);
//! fewer's own runs (helpers.jsonl, and a chat Claude Code kept of one: fewer). Each kind's agents
//! run (chats for main), and what Fewer's short outputs kept out of its replies. The most at once:
//! each agent's stretches of work from its replies' times (a new one after a pause of more than
//! PAUSE, or when the person sent a message), the most of them at one moment.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::answer::group;
use crate::config;
use crate::json::{self, Json};
use crate::sessions::Places;
use crate::tokens::human;

const USAGE: &str = "usage: fewer analyze [--days N] [--no-open] [--json]";

const ABOUT: &str = "The Fewer map: where your Claude Code tokens went in the last N days (30 by default),
counted on this computer from your own chats (token counts only, never a chat's words), by what
Claude was doing: running tests, changing files, reading files, answering in words, finding
things, other commands, helpers and workflows, the web. With what Fewer saved in each, and what
could save more. The same tokens by who did the work too: your chats, workflows' agents, Claude
Code's helpers, Fewer's own helpers and your own agents (counted, never named), and the most that
worked at once. It prints a short summary, writes the map in Fewer's store (map/index.html: one
page, nothing is sent anywhere) and opens it in your browser (--no-open: not); --json prints only
the map's numbers. In a terminal it then asks before turning on each of Fewer's switches that
could save more.";

/// The activities, in the map's order: an activity's number is its place in each array here.
pub const IDS: [&str; 8] = ["test", "fix", "read", "chat", "search", "build", "help", "web"];
const TEST: usize = 0;
const FIX: usize = 1;
const READ: usize = 2;
const CHAT: usize = 3;
const SEARCH: usize = 4;
const BUILD: usize = 5;
const HELP: usize = 6;
const WEB: usize = 7;

/// The agent kinds, in the map's order (who did the work): an agent kind's number is its place in
/// each array here.
pub const KINDS: [&str; 7] = ["main", "workflow", "explore", "review", "general", "fewer", "own"];
const MAIN: usize = 0;
const WORKFLOW: usize = 1;
const EXPLORE: usize = 2;
const REVIEW: usize = 3;
const GENERAL: usize = 4;
const FEWER: usize = 5;
const OWN: usize = 6;
/// Claude Code's own helper types that are no Explore and no review (general-purpose when a call
/// names none), lowercase.
const CLAUDE_TYPES: [&str; 8] = ["", "general-purpose", "plan", "statusline-setup", "output-style-setup", "claude-code-guide", "fork", "worker"];
/// An agent's replies further apart than this (seconds) are two stretches of work, not one.
const PAUSE: i64 = 600;

/// Each activity as the summary says it.
const WORDS: [&str; 8] =["running tests", "changing files", "reading files", "answering in words", "finding things", "other commands", "helpers and workflows", "the web"];

/// The days looked back without --days, and the most --days takes.
const DAYS: u64 = 30;
const MAX_DAYS: u64 = 3650;
/// The map says more from this many chats: with fewer, how many so far (the page is written all the same).
const MIN_CHATS: u64 = 10;
/// A reply that re-reads more than this is one the reminder to /clear is for (the handoff's
/// first hint, handoff::NUDGE).
const LONG: u64 = crate::handoff::NUDGE[0];
/// What Claude Code keeps of a command's output, in characters (hook.rs, read.rs): without Fewer,
/// Claude would have read no more of a long output than this.
const CC_KEEPS: u64 = 30_000;
/// A chat's context window in tokens: 200K, or 1M for a chat whose reply read more than 200K.
const WINDOW: u64 = 200_000;
const WINDOW_1M: u64 = 1_000_000;

/// The map's page in the store, and the page it is made from: the data goes between the tags of
/// its one element DATA_OPEN ... DATA_CLOSE, in place of what is there.
pub const PAGE_DIR: &str = "map";
const TEMPLATE: &str = include_str!("map_page.html");
const DATA_OPEN: &str = "<script type=\"application/json\" id=\"fewer-map-data\">";
const DATA_CLOSE: &str = "</script>";

/// The plugin's two commands, typed in a Claude Code chat (README.md).
const PLUGIN_ADD: [&str; 2] = ["/plugin marketplace add hazemdawahi/fewer", "/plugin install fewer@fewer"];

// ---------------------------------------------------------------------------- the counts

/// What the chats of the window add up to, by activity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totals {
    /// each activity's tokens (they add up to the total exactly)
    pub tokens: [u64; 8],
    /// how many of it: tool calls of that kind, replies with no tool call for chat, calls that
    /// started a helper for help
    pub count: [u64; 8],
    /// the replies by activity, a reply of n calls 1/n to each (a smaller start saves per reply)
    pub share: [f64; 8],
    /// the tokens Fewer's short outputs kept out, by activity (each once for every reply that
    /// would have read it)
    pub short: [f64; 8],
    /// what main-thread replies re-read past LONG, by activity
    pub long: [f64; 8],
    pub chats: u64,
    pub messages: u64,
    pub replies: u64,
    /// the chats with a reply past LONG, and the outputs Fewer shortened that kept something out
    pub long_chats: u64,
    pub shortened: u64,
    /// by agent kind (KINDS): its tokens (they add up to the total too), its agents run (chats for
    /// main), and what Fewer's short outputs kept out of its replies
    pub agent_tokens: [u64; 7],
    pub agent_count: [u64; 7],
    pub agent_short: [f64; 7],
    /// every agent's stretches of work, from and until (seconds), for the most at once
    pub spans: Vec<(i64, i64)>,
}

impl Totals {
    fn add(&mut self, o: &Totals) {
        for k in 0..8 {
            self.tokens[k] += o.tokens[k];
            self.count[k] += o.count[k];
            self.share[k] += o.share[k];
            self.short[k] += o.short[k];
            self.long[k] += o.long[k];
        }
        for k in 0..7 {
            self.agent_tokens[k] += o.agent_tokens[k];
            self.agent_count[k] += o.agent_count[k];
            self.agent_short[k] += o.agent_short[k];
        }
        self.spans.extend_from_slice(&o.spans);
        self.chats += o.chats;
        self.messages += o.messages;
        self.replies += o.replies;
        self.long_chats += o.long_chats;
        self.shortened += o.shortened;
    }

    pub fn total(&self) -> u64 {
        self.tokens.iter().sum()
    }
}

/// One reply as its lines say it: whether a helper's, its time, its usage (input, cache writes,
/// cache reads, output: its first line's) and its tool calls' activities; whether it is the first
/// of its thread after a message the person sent; a helper's reply in a chat's own file: the
/// helper's agentId and the type its line names (attributionAgent).
struct Reply {
    side: bool,
    ts: String,
    tok: [u64; 4],
    kinds: Vec<usize>,
    turn: bool,
    agent: Option<(String, String)>,
}

/// A reply added to the totals: a helper's all to help; else its tokens split evenly among its
/// tool calls (none: chat), a call to a tool that only plans or asks counted as chat's tokens but
/// not as a reply with no tool call. Whether it re-read more than LONG.
fn add_reply(t: &mut Totals, r: &Reply) -> bool {
    let total: u64 = r.tok.iter().sum();
    t.replies += 1;
    if r.side {
        t.tokens[HELP] += total;
        t.share[HELP] += 1.0;
        return false;
    }
    let kinds: &[usize] = if r.kinds.is_empty() { &[CHAT] } else { &r.kinds };
    let n = kinds.len() as u64;
    let context = r.tok[0] + r.tok[1] + r.tok[2];
    let past = context.saturating_sub(LONG) as f64;
    for (i, &k) in kinds.iter().enumerate() {
        t.tokens[k] += total / n + u64::from((i as u64) < total % n);
        if k != CHAT || r.kinds.is_empty() {
            t.count[k] += 1;
        }
        t.share[k] += 1.0 / n as f64;
        t.long[k] += past / n as f64;
    }
    context > LONG
}

/// A project's runs by id: each one's full size in bytes, and its lines.
type Sizes = HashMap<u64, (u64, Option<u64>)>;

/// The runs whose output Fewer saved, as its records say them: each project's id, root and runs.
#[derive(Default)]
pub struct Runs {
    projects: Vec<(String, String, Sizes)>,
}

impl Runs {
    pub fn read(home: &Path) -> Runs {
        let mut out = Runs::default();
        for p in crate::store::list_projects(home) {
            let mut m = HashMap::new();
            for r in crate::store::read_runs(&p.dir) {
                if r.kind() == "run"
                    && let Some(b) = r.i("bytes")
                {
                    m.insert(r.id(), (b.max(0) as u64, r.i("lines").map(|l| l.max(0) as u64)));
                }
            }
            if !m.is_empty() {
                out.projects.push((p.pid, p.root, m));
            }
        }
        out
    }

    /// A run's full size: in the project the view names (`fewer-3fa2/r7`), else in the one whose
    /// root holds the chat's folder (the deepest); only when its lines are the view's.
    fn bytes(&self, pid: Option<&str>, id: u64, lines: u64, cwd: &str) -> Option<u64> {
        let p = match pid {
            Some(pid) => self.projects.iter().find(|(p, _, _)| p == pid),
            None => self.projects.iter().filter(|(_, root, _)| within(cwd, root)).max_by_key(|(_, root, _)| root.len()),
        }?;
        let &(bytes, l) = p.2.get(&id)?;
        l.is_none_or(|l| l == lines).then_some(bytes)
    }
}

/// Whether folder `cwd` is `root` or inside it ('/' and '\\' alike; a Windows path's case not
/// minded, as Windows does not).
fn within(cwd: &str, root: &str) -> bool {
    let norm = |s: &str| {
        let windows = s.contains('\\') || s.as_bytes().get(1) == Some(&b':');
        let t = s.replace('\\', "/").trim_end_matches('/').to_string();
        if windows { t.to_lowercase() } else { t }
    };
    let (c, r) = (norm(cwd), norm(root));
    !r.is_empty() && (c == r || c.starts_with(&format!("{r}/")))
}

/// The runs a command's result names as Fewer's short views, one a line ("cargo test: exit 101
/// after 41 s; 307 lines saved as r12", "...; 4 lines saved as fewer-3fa2/r7, all shown:"): each
/// one's project when named, id and lines.
fn views(text: &str) -> Vec<(Option<String>, u64, u64)> {
    let mut v = Vec::new();
    for l in text.lines() {
        let Some(at) = l.rfind(" saved as ") else { continue };
        let rest = l[at + " saved as ".len()..].trim_end();
        let rest = rest.strip_suffix(", all shown:").unwrap_or(rest);
        let (pid, r) = match rest.rsplit_once('/') {
            Some((p, r)) => (Some(p.to_string()), r),
            None => (None, rest),
        };
        let Some(id) = r.strip_prefix('r').filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).and_then(|d| d.parse::<u64>().ok()) else { continue };
        if pid.as_deref().is_some_and(|p| p.is_empty() || !p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')) {
            continue;
        }
        let Some((_, n)) = l[..at].rsplit_once("; ") else { continue };
        let Some(lines) = n.strip_suffix(" lines").or_else(|| n.strip_suffix(" line")).and_then(|d| d.replace(',', "").parse::<u64>().ok()) else { continue };
        v.push((pid, id, lines));
    }
    v
}

/// A tool result's text: its content as a string, or its text parts.
fn result_text(c: Option<&Json>) -> String {
    match c {
        Some(Json::Str(s)) => s.clone(),
        Some(Json::Arr(parts)) => parts.iter().filter_map(|p| p.get("text").and_then(Json::str)).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

/// One file of a chat as it is read: its replies, the activities of its tool calls by their ids,
/// and what Fewer's short views kept out of it.
struct FileRead {
    /// a helper's or a workflow agent's own transcript: every reply in it is a helper's
    helper: bool,
    order: Vec<String>,
    replies: HashMap<String, Reply>,
    tools: HashMap<String, usize>,
    /// what the outputs Fewer shortened in this part of the thread (since it began or was
    /// compacted) kept out, by activity: each later reply of the thread would have read it again
    waiting: [f64; 8],
    short: [f64; 8],
    shortened: u64,
    /// a message the person sent in the window that no reply answered yet, and those answered
    asked: bool,
    messages: u64,
    /// a message the person sent (in the window or not) since the thread's last reply
    turn: bool,
    /// a helper's file: the type its lines name (attributionAgent, the first)
    attribution: Option<String>,
    /// a chat's own file: its Agent and Task calls (id: the subagent_type they name, "" for none),
    /// the helpers their results name (agentId: the call's id), and whether it ran a workflow
    calls: HashMap<String, String>,
    launched: HashMap<String, String>,
    workflow: bool,
}

impl FileRead {
    fn new(helper: bool) -> FileRead {
        FileRead {
            helper,
            order: Vec::new(),
            replies: HashMap::new(),
            tools: HashMap::new(),
            waiting: [0.0; 8],
            short: [0.0; 8],
            shortened: 0,
            asked: false,
            messages: 0,
            turn: false,
            attribution: None,
            calls: HashMap::new(),
            launched: HashMap::new(),
            workflow: false,
        }
    }

    /// One line. Only a line that can matter is parsed: a reply (with usage), a tool's result that
    /// names a saved run or a helper started (its agentId), a user line that is no tool's result,
    /// the first naming a folder.
    fn line(&mut self, l: &[u8], since: &str, runs: &Runs, cwd: &mut String) {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let reply = s.contains("\"usage\"");
        let result = s.contains("\"tool_result\"") && s.contains(" saved as ");
        let started = !self.helper && s.contains("\"tool_result\"") && s.contains("\"agentId\"");
        // (JSON with spaces after its colons too: "type": "user")
        let user = s.contains("\"user\"") && !s.contains("\"tool_result\"");
        let folder = cwd.is_empty() && s.contains("\"cwd\"");
        if !(reply || result || started || user || folder) {
            return;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { return };
        if cwd.is_empty()
            && let Some(c) = o.get("cwd").and_then(Json::str)
        {
            *cwd = c.to_string();
        }
        let ts = o.get("timestamp").and_then(Json::str).unwrap_or("");
        let inside = !ts.is_empty() && ts >= since;
        match o.get("type").and_then(Json::str) {
            Some("assistant") => {
                let Some(m) = o.get("message") else { return };
                let Some(id) = m.get("id").and_then(Json::str) else { return };
                let side = self.helper || o.get("isSidechain").and_then(Json::bool) == Some(true);
                let named = |k: &str| o.get(k).and_then(Json::str).unwrap_or("").to_string();
                if self.helper && self.attribution.is_none() {
                    self.attribution = o.get("attributionAgent").and_then(Json::str).map(str::to_string);
                }
                if !self.replies.contains_key(id) {
                    let u = m.get("usage");
                    let n = |k: &str| u.and_then(|u| u.get(k)).and_then(Json::int).unwrap_or(0).max(0) as u64;
                    let tok = [n("input_tokens"), n("cache_creation_input_tokens"), n("cache_read_input_tokens"), n("output_tokens")];
                    let turn = !side && std::mem::take(&mut self.turn);
                    let agent = (side && !self.helper).then(|| (named("agentId"), named("attributionAgent")));
                    self.replies.insert(id.to_string(), Reply { side, ts: ts.to_string(), tok, kinds: Vec::new(), turn, agent });
                    self.order.push(id.to_string());
                    // (a reply of this file's own thread reads again all that came before it)
                    if inside && side == self.helper {
                        self.read_again(tok[0] + tok[1] + tok[2]);
                        if !side && self.asked {
                            self.messages += 1;
                            self.asked = false;
                        }
                    }
                }
                let Some(Json::Arr(content)) = m.get("content") else { return };
                for p in content.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use")) {
                    let name = p.get("name").and_then(Json::str).unwrap_or("");
                    let k = tool_kind(name, p.get("input"));
                    if let Some(r) = self.replies.get_mut(id) {
                        r.kinds.push(k);
                    }
                    if let Some(t) = p.get("id").and_then(Json::str) {
                        self.tools.insert(t.to_string(), if side { HELP } else { k });
                        if !side && matches!(name, "Agent" | "Task") {
                            let ty = p.get("input").and_then(|i| i.get("subagent_type")).and_then(Json::str).unwrap_or("");
                            self.calls.insert(t.to_string(), ty.to_string());
                        }
                        self.workflow |= !side && name == "Workflow";
                    }
                }
            }
            Some("user") => {
                if o.get("isCompactSummary").and_then(Json::bool) == Some(true) {
                    // (a compaction: what came before it is not read again)
                    self.close();
                    return;
                }
                // (an Agent or Task call's result names the helper it started: its agentId)
                if started
                    && let Some(agent) = o.get("toolUseResult").and_then(|r| r.get("agentId")).and_then(Json::str)
                    && let Some(Json::Arr(parts)) = o.get("message").and_then(|m| m.get("content"))
                    && let Some(call) = parts.iter().find_map(|p| p.get("tool_use_id").and_then(Json::str))
                {
                    self.launched.insert(agent.to_string(), call.to_string());
                }
                if result {
                    let Some(Json::Arr(parts)) = o.get("message").and_then(|m| m.get("content")) else { return };
                    for p in parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_result")) {
                        let text = result_text(p.get("content"));
                        let found = views(&text);
                        if found.is_empty() || !inside {
                            continue;
                        }
                        let shown = text.len() as u64 / found.len() as u64;
                        let kind = p.get("tool_use_id").and_then(Json::str).and_then(|t| self.tools.get(t)).copied().unwrap_or(if self.helper { HELP } else { BUILD });
                        for (pid, id, lines) in found {
                            // (without Fewer, Claude would have read the output as Claude Code
                            // keeps it: CC_KEEPS characters at most)
                            let kept = runs.bytes(pid.as_deref(), id, lines, cwd).map_or(0, |full| full.min(CC_KEEPS).saturating_sub(shown));
                            if kept > 0 {
                                self.shortened += 1;
                                self.waiting[kind] += kept as f64 / 4.0;
                            }
                        }
                    }
                    return;
                }
                if !self.helper && crate::tokens::sent(&o) {
                    self.turn = true;
                    self.asked |= inside;
                }
            }
            _ => {}
        }
    }

    /// A reply of the file's own thread that read `context` tokens: it would have read again what
    /// the outputs Fewer shortened before it kept out, as far as its context window had room.
    fn read_again(&mut self, context: u64) {
        let waiting: f64 = self.waiting.iter().sum();
        if waiting <= 0.0 {
            return;
        }
        let window = if context > WINDOW { WINDOW_1M } else { WINDOW };
        let room = window.saturating_sub(context) as f64;
        let part = if waiting > room { room / waiting } else { 1.0 };
        for k in 0..8 {
            self.short[k] += self.waiting[k] * part;
        }
    }

    /// The end of a part of the thread (a compaction, the file's end): what came before it is not
    /// read again.
    fn close(&mut self) {
        self.waiting = [0.0; 8];
    }
}

/// What gives a file's lines: it calls the function it gets with each line.
type Feed<'f> = dyn FnMut(&mut dyn FnMut(&[u8])) + 'f;

/// A helper's own file (`<session>/subagents/[workflows/<run>/]agent-<id>.jsonl`): whether a
/// workflow's agent, its id, and what the .meta.json beside it says (its type, whether Claude
/// Code's own, the call that started it).
#[derive(Debug, Default, PartialEq)]
struct Helper {
    workflow: bool,
    id: String,
    ty: Option<String>,
    built_in: Option<bool>,
    call: Option<String>,
}

impl Helper {
    fn of(p: &Path) -> Helper {
        let parts: Vec<String> = p.components().map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase()).collect();
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let meta = std::fs::read(p.with_extension("meta.json")).ok().and_then(|t| json::parse(&t).ok());
        let field = |k: &str| meta.as_ref().and_then(|m| m.get(k)).and_then(Json::str).map(str::to_string);
        Helper {
            workflow: parts.windows(2).any(|w| w[0] == "subagents" && w[1] == "workflows") || meta.as_ref().and_then(|m| m.get("inWorkflowRun")).and_then(Json::bool) == Some(true),
            id: stem.strip_prefix("agent-").unwrap_or(stem).to_string(),
            ty: field("agentType"),
            built_in: meta.as_ref().and_then(|m| m.get("isBuiltIn")).and_then(Json::bool),
            call: field("toolUseId"),
        }
    }

    /// Its kind: a workflow's agent; else by its type, from its .meta.json, else the call that
    /// started it (`calls`: by the call's id; `launched`: the call's id by the helper's agentId),
    /// else what its lines name.
    fn kind(&self, calls: &HashMap<String, String>, launched: &HashMap<String, String>, attribution: Option<&str>) -> usize {
        if self.workflow {
            return WORKFLOW;
        }
        let call = self.call.as_ref().or_else(|| launched.get(&self.id)).and_then(|c| calls.get(c));
        let ty = self.ty.as_deref().or(call.map(String::as_str)).or(attribution).unwrap_or("");
        agent_kind(ty, self.built_in)
    }
}

/// An agent type's kind: workflow-subagent a workflow's; Explore; Claude Code's own types,
/// plugins' (`plugin:name`) and Fewer's lean helper types (`fewer-...`: the type Fewer's rules
/// give every Claude Code helper; Fewer's own runs are its helpers.jsonl's): review when its name
/// says so, else general (general-purpose when none is named); a type the person made: own
/// (`built_in`: the .meta.json's word on it; without one, a name with "review" is taken for a
/// review agent).
fn agent_kind(ty: &str, built_in: Option<bool>) -> usize {
    let t = ty.trim().to_ascii_lowercase();
    let (plugin, name) = match t.rsplit_once(':') {
        Some((_, n)) => (true, n),
        None => (false, t.as_str()),
    };
    let review = name.contains("review");
    if t == "workflow-subagent" {
        WORKFLOW
    } else if name == "explore" {
        EXPLORE
    } else if built_in == Some(true) || plugin || CLAUDE_TYPES.contains(&name) || name.starts_with("fewer-") || (built_in.is_none() && review) {
        if review { REVIEW } else { GENERAL }
    } else {
        OWN
    }
}

/// A UTC time as transcripts and helpers.jsonl write it ("2026-11-25T10:00:05.123Z",
/// "2026-11-25T10:00:05") in seconds since 1970; None for anything else.
fn seconds(ts: &str) -> Option<i64> {
    let b = ts.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| -> Option<u32> { ts.get(r)?.parse().ok() };
    let (y, mo, d, h, mi, s) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    Some(crate::times::days_from_civil(y as i32, mo, d) * 86_400 + i64::from(h * 3600 + mi * 60 + s))
}

/// An agent's stretches of work from its replies' times (seconds; whether the reply is the first
/// after a message the person sent): a new one after a pause of more than PAUSE, or at a message.
/// One agent's stretches never touch (at_once would count it twice): a reply in the second its
/// stretch ends goes on with it, the first after a message too.
fn stretches(mut times: Vec<(i64, bool)>, out: &mut Vec<(i64, i64)>) {
    times.sort_by_key(|&(t, _)| t);
    let mut cur: Option<(i64, i64)> = None;
    for (t, turn) in times {
        cur = match cur {
            Some((a, b)) if (!turn || t == b) && t - b <= PAUSE => Some((a, b.max(t))),
            Some(s) => {
                out.push(s);
                Some((t, t))
            }
            None => Some((t, t)),
        };
    }
    out.extend(cur);
}

/// The most stretches of work at one moment (one ending as another begins: both).
pub fn at_once(spans: &[(i64, i64)]) -> u64 {
    let mut ev: Vec<(i64, i64)> = spans.iter().flat_map(|&(a, b)| [(a, -1), (b.max(a), 1)]).collect();
    ev.sort_unstable();
    let (mut n, mut most) = (0i64, 0i64);
    for (_, d) in ev {
        n -= d;
        most = most.max(n);
    }
    most.max(0) as u64
}

/// Whole numbers in proportion to `parts` that add up to `total` exactly (each part rounded down,
/// the rest one each to the biggest remainders); all 0 when the parts are.
fn whole_parts(parts: &[f64; 7], total: u64) -> [u64; 7] {
    let sum: f64 = parts.iter().map(|x| x.max(0.0)).sum();
    let mut out = [0u64; 7];
    if sum <= 0.0 || total == 0 {
        return out;
    }
    let exact: Vec<f64> = parts.iter().map(|x| x.max(0.0) / sum * total as f64).collect();
    for k in 0..7 {
        out[k] = exact[k].floor() as u64;
    }
    let mut order: Vec<usize> = (0..7).collect();
    order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
    let mut left = total.saturating_sub(out.iter().sum());
    for k in order.into_iter().cycle().take(7 * 2) {
        if left == 0 {
            break;
        }
        if parts[k] > 0.0 {
            out[k] += 1;
            left -= 1;
        }
    }
    out
}

/// One chat being counted, a file at a time; each reply once by its message id. A chat Claude Code
/// kept of one of fewer's own runs (`own`) is Fewer's agents' work, not the person's chat.
struct ChatCount<'a> {
    since: &'a str,
    runs: &'a Runs,
    own: bool,
    t: Totals,
    seen: HashSet<String>,
    cwd: String,
    any: bool,
    long: bool,
    calls: HashMap<String, String>,
    launched: HashMap<String, String>,
    workflow: bool,
}

impl<'a> ChatCount<'a> {
    fn new(since: &'a str, runs: &'a Runs, own: bool) -> ChatCount<'a> {
        ChatCount { since, runs, own, t: Totals::default(), seen: HashSet::new(), cwd: String::new(), any: false, long: false, calls: HashMap::new(), launched: HashMap::new(), workflow: false }
    }

    /// The kind of a helper whose replies a chat's own file holds (fewer's saved copy of a chat
    /// holds them all), by its agentId and the type its lines name: the call that started it,
    /// else a workflow's agent when the chat ran one, else that type.
    fn side_kind(&self, agent: &str, ty: &str) -> usize {
        match self.launched.get(agent).and_then(|c| self.calls.get(c)) {
            _ if self.own => FEWER,
            Some(called) => agent_kind(called, None),
            None if self.workflow && !agent.is_empty() => WORKFLOW,
            None => agent_kind(ty, None),
        }
    }

    /// One file's lines, as `feed` gives them (a helper's own file: `helper`).
    fn file(&mut self, helper: Option<&Helper>, feed: &mut Feed<'_>) {
        let mut fr = FileRead::new(helper.is_some());
        let (since, runs, cwd) = (self.since, self.runs, &mut self.cwd);
        feed(&mut |l| fr.line(l, since, runs, cwd));
        fr.close();
        if helper.is_none() {
            self.calls.extend(std::mem::take(&mut fr.calls));
            self.launched.extend(std::mem::take(&mut fr.launched));
            self.workflow |= fr.workflow;
        }
        // (whose work: the file's own thread, and in a chat's own file the helpers' replies it
        // holds, each helper by its agentId)
        let kind = match helper {
            _ if self.own => FEWER,
            None => MAIN,
            Some(h) => h.kind(&self.calls, &self.launched, fr.attribution.as_deref()),
        };
        let (mut times, mut got) = (Vec::new(), false);
        let mut sides: HashMap<String, (usize, Vec<(i64, bool)>)> = HashMap::new();
        for id in &fr.order {
            if !self.seen.insert(id.clone()) {
                continue;
            }
            let Some(r) = fr.replies.get(id) else { continue };
            if r.ts.is_empty() || r.ts.as_str() < since {
                continue;
            }
            self.any = true;
            self.long |= add_reply(&mut self.t, r);
            let at = seconds(&r.ts);
            match &r.agent {
                Some((agent, ty)) => {
                    let k = self.side_kind(agent, ty);
                    self.t.agent_tokens[k] += r.tok.iter().sum::<u64>();
                    let e = sides.entry(agent.clone()).or_insert((k, Vec::new()));
                    e.1.extend(at.map(|s| (s, false)));
                }
                None => {
                    self.t.agent_tokens[kind] += r.tok.iter().sum::<u64>();
                    times.extend(at.map(|s| (s, r.turn)));
                    got = true;
                }
            }
        }
        // (an agent run: a helper's file with a reply in the window, a helper in the chat's own
        // file; the chat itself is counted once, at its end; a run of fewer's, in helpers.jsonl)
        if helper.is_some() && got && !self.own {
            self.t.agent_count[kind] += 1;
        }
        stretches(times, &mut self.t.spans);
        for (_, (k, at)) in sides {
            self.t.agent_count[k] += u64::from(!self.own);
            stretches(at, &mut self.t.spans);
        }
        self.t.messages += fr.messages;
        self.t.shortened += fr.shortened;
        for k in 0..8 {
            self.t.short[k] += fr.short[k];
            self.t.agent_short[kind] += fr.short[k];
        }
    }

    /// The chat's counts; None when nothing of it is in the window.
    fn done(mut self) -> Option<Totals> {
        self.any.then(|| {
            self.t.chats = 1;
            self.t.agent_count[MAIN] += u64::from(!self.own);
            self.t.long_chats = u64::from(self.long);
            self.t
        })
    }
}

/// One chat counted from Claude Code's files (its own transcript first: without it, none). A chat
/// none of whose files changed since the window began (`cutoff`) is not read. `own`: a chat Claude
/// Code kept of one of fewer's own runs.
fn read_chat(files: &[PathBuf], since: &str, cutoff: SystemTime, runs: &Runs, own: bool) -> Option<Totals> {
    if !files.iter().any(|p| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t >= cutoff)) {
        return None;
    }
    let mut c = ChatCount::new(since, runs, own);
    for (k, p) in files.iter().enumerate() {
        let Ok(mut f) = std::fs::File::open(p) else {
            if k == 0 {
                return None;
            }
            continue;
        };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let mut failed = false;
        let helper = (k > 0).then(|| Helper::of(p));
        c.file(helper.as_ref(), &mut |line| match crate::sessions::each_line(&mut f, len, &mut |l| {
            line(l);
            Ok(())
        }) {
            // (a last line without its '\n' yet)
            Ok(rest) => line(&rest),
            Err(_) => failed = true,
        });
        if failed && k == 0 {
            return None;
        }
    }
    c.done()
}

/// The chats only fewer's store holds (Claude Code no longer has them: not in `skip`), each from
/// its saved pieces in order, as the token card reads them (its helpers' lines among them, each
/// marked as a helper's); a chat whose pieces were all saved before the window (`cutoff_ms`) is
/// not read. Their totals, added, and every chat the store holds (by id). `own`: the chats Claude
/// Code kept of fewer's own runs.
fn store_chats(home: &Path, skip: &HashSet<String>, since: &str, cutoff_ms: i64, runs: &Runs, own: &HashSet<String>) -> (Totals, HashSet<String>) {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let (mut total, mut ids) = (Totals::default(), HashSet::new());
    for p in crate::store::list_projects(home) {
        let mut sessions: std::collections::BTreeMap<String, Vec<crate::store::RunRec>> = std::collections::BTreeMap::new();
        for r in crate::store::read_runs(&p.dir).into_iter().filter(|r| r.kind() == "session" && r.s("agent") == Some("claude") && r.state() == "ready") {
            sessions.entry(r.s("session").unwrap_or("?").to_string()).or_default().push(r);
        }
        for (id, mut pieces) in sessions {
            ids.insert(id.clone());
            if skip.contains(&id) || pieces.iter().all(|r| r.i("end").is_some_and(|e| e < cutoff_ms)) {
                continue;
            }
            pieces.sort_by_key(|r| r.id());
            let mut c = ChatCount::new(since, runs, own.contains(&id));
            c.file(None, &mut |line| {
                for r in &pieces {
                    let n = r.i("lines").unwrap_or(0).max(0) as u64;
                    if n > 0
                        && let Ok(got) = crate::fetch::fetch(&p.dir.join(crate::store::run_file(r.id())), &[(1, n)], threads)
                    {
                        for (_, l) in got {
                            line(&l);
                        }
                    }
                }
            });
            if let Some(t) = c.done() {
                total.add(&t);
            }
        }
    }
    (total, ids)
}

/// The chats counted on all cores; their totals added in the chats' order (the same sums on
/// every run). `own`: the chats Claude Code kept of fewer's own runs.
fn count_chats(chats: &[(String, Vec<PathBuf>)], since: &str, cutoff: SystemTime, runs: &Runs, own: &HashSet<String>) -> Totals {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 16);
    let next = AtomicUsize::new(0);
    let mut each: Vec<Option<Totals>> = vec![None; chats.len()];
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut got = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((id, files)) = chats.get(i) else { break };
                        if let Some(t) = read_chat(files, since, cutoff, runs, own.contains(id)) {
                            got.push((i, t));
                        }
                    }
                    got
                })
            })
            .collect();
        for h in hs {
            for (i, t) in h.join().unwrap_or_default() {
                each[i] = Some(t);
            }
        }
    });
    let mut total = Totals::default();
    for t in each.iter().flatten() {
        total.add(t);
    }
    total
}

/// The sessions of fewer's own runs (helpers.jsonl's `session`): a chat Claude Code kept of one
/// is Fewer's agents' work.
fn own_sessions(text: &[u8]) -> HashSet<String> {
    let mut out = HashSet::new();
    for l in text.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty()) {
        if let Ok(o) = json::parse(l)
            && let Some(s) = o.get("session").and_then(Json::str).filter(|s| !s.is_empty())
        {
            out.insert(s.to_string());
        }
    }
    out
}

/// fewer's own runs in the window (helpers.jsonl): helper and workflow runs to help, web to web,
/// look to read; their tokens (input and output) and turns; each one agent run of Fewer's, working
/// at its time. A run Claude Code kept as a chat of its own (one of `ids`) is that chat (its
/// tokens and its stretches of work counted there, as Fewer's).
fn own_runs(text: &[u8], since: &str, ids: &HashSet<String>, t: &mut Totals) {
    for l in text.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty()) {
        let Ok(o) = json::parse(l) else { continue };
        let Some(time) = o.get("time").and_then(Json::str) else { continue };
        if time < since {
            continue;
        }
        t.agent_count[FEWER] += 1;
        if o.get("session").and_then(Json::str).is_some_and(|s| !s.is_empty() && ids.contains(s)) {
            continue;
        }
        let n = |k: &str| o.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
        let k = match o.get("kind").and_then(Json::str) {
            Some("web") => WEB,
            Some("look") => READ,
            _ => HELP,
        };
        t.tokens[k] += n("tokens") + n("output");
        t.agent_tokens[FEWER] += n("tokens") + n("output");
        t.replies += n("turns");
        t.spans.extend(seconds(time).map(|s| (s, s)));
    }
}

// ---------------------------------------------------------------------------- what a call does

/// A tool call's activity: by the tool, a command by what it runs, Claude Code's tools that only
/// plan or ask (TodoWrite, AskUserQuestion, ExitPlanMode, ...) chat.
pub fn tool_kind(name: &str, input: Option<&Json>) -> usize {
    let field = |k: &str| input.and_then(|i| i.get(k)).and_then(Json::str).unwrap_or("");
    match name {
        "Bash" | "PowerShell" => command_kind(field("command")),
        "Read" | "NotebookRead" | "Skill" => READ,
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => FIX,
        "Grep" | "Glob" | "LS" | "ToolSearch" => SEARCH,
        "WebFetch" | "WebSearch" => WEB,
        "Agent" | "Task" | "Workflow" => HELP,
        "BashOutput" | "KillShell" | "KillBash" | "Monitor" => BUILD,
        n if n.starts_with("mcp__") => {
            // (fewer's own MCP server: its tools find or read what it saved; another add-on's
            // tools, other commands)
            let mut parts = n.split("__").skip(1);
            match (parts.next(), parts.next()) {
                (Some("fewer"), Some("lines" | "outline")) => READ,
                (Some("fewer"), _) => SEARCH,
                _ => BUILD,
            }
        }
        _ => CHAT,
    }
}

/// A command's activity, the highest of its pipelines' (tests, then files written, the web,
/// helpers, other commands, finding, reading); a command of only `cd`, `echo` and the like: build.
pub fn command_kind(cmd: &str) -> usize {
    let rank = |k: usize| [7, 6, 1, 0, 2, 3, 4, 5][k];
    shell(cmd).iter().filter_map(|p| pipe_kind(p)).max_by_key(|&k| rank(k)).unwrap_or(BUILD)
}

/// A pipeline's activity: its first stage's that has one (what reads, searches or filters after
/// a `|` works on that one's output), a test run's even when its output goes to a file; else fix
/// when a stage changes files (cp, rm, sed -i, ...), when text goes into a file (`>`, tee) from
/// stages that only make text (echo, cat, a heredoc, sed, jq, ...), or when a program's output
/// goes into a file named as code or data (out.json, p.diff): a build's or another program's
/// output kept in a log (build.log, `2> err.txt`) is that command's own activity.
fn pipe_kind(pipe: &[Stage]) -> Option<usize> {
    let kinds: Vec<Option<usize>> = pipe.iter().map(|s| stage_kind(&s.words)).collect();
    let first = kinds.iter().flatten().next().copied();
    if first == Some(TEST) {
        return Some(TEST);
    }
    let (mut text, mut fix) = (true, false);
    for (s, k) in pipe.iter().zip(&kinds) {
        // (a tee writes what the stages before it made)
        let tee = program(&s.words).filter(|(p, _)| TEES.contains(&p.as_str()));
        let tee_keeps = tee.as_ref().is_some_and(|(_, rest)| rest.iter().any(|w| !w.starts_with('-') && kept_file(w)));
        fix |= *k == Some(FIX) && (tee.is_none() || text || tee_keeps);
        text &= makes_text(&s.words);
        fix |= (s.writes && text) || s.keeps;
    }
    if fix { Some(FIX) } else { first }
}

/// File types a program's output written into is a file made, not a log.
const KEPT: [&str; 38] = [
    "json", "jsonl", "yaml", "yml", "toml", "csv", "tsv", "xml", "html", "css", "md", "py", "rs", "js", "mjs", "ts", "tsx", "jsx", "go", "java", "kt", "c", "h", "cc", "cpp", "hpp", "rb",
    "php", "sh", "sql", "diff", "patch", "swift", "cs", "proto", "ini", "cfg", "conf",
];

/// Whether a file's name reads as code or data (src/gen.rs, out.json, p.diff), not as a log
/// (build.log, out.txt).
fn kept_file(name: &str) -> bool {
    let n = name.rsplit(['/', '\\']).next().unwrap_or(name).to_ascii_lowercase();
    n.rsplit_once('.').is_some_and(|(stem, ext)| !stem.is_empty() && KEPT.contains(&ext))
}

/// Programs that write what comes in on their input into a file: what a `>` does.
const TEES: [&str; 4] = ["tee", "out-file", "set-content", "add-content"];
/// Programs that only make text: what they write into a file is a file written.
const MAKES_TEXT: [&str; 31] = [
    "echo", "printf", "cat", "type", "sed", "gsed", "awk", "gawk", "jq", "yq", "sort", "uniq", "cut", "tr", "head", "tail", "tac", "rev", "paste", "column", "fold", "fmt", "envsubst",
    "base64", "iconv", "nl", ":", "true", "get-content", "gc", "write-output",
];

/// Whether a stage only makes text: one of MAKES_TEXT or TEES, or no program at all (`> file`
/// alone, the `}` of a group `{ echo a; echo b; } > file`).
fn makes_text(words: &[String]) -> bool {
    program(words).is_none_or(|(p, _)| MAKES_TEXT.contains(&p.as_str()) || TEES.contains(&p.as_str()))
}

/// One stage of a pipeline: its words, whether a redirection of it writes to a file, and whether
/// its output goes into a file named as code or data (kept_file).
#[derive(Debug, Default, PartialEq)]
struct Stage {
    words: Vec<String>,
    writes: bool,
    keeps: bool,
}

/// What a backslash outside quotes takes as it is (the shell's own characters); before any other
/// it is part of a Windows path (C:\Users\me\app), kept.
const ESCAPED: &str = " \t\n'\"\\$`;&|<>()*?[]#~{}!";

/// Where a redirection sends output when it is to no file: nothing, the terminal, another stream
/// (Windows' NUL and PowerShell's $null too).
fn no_file(t: &str) -> bool {
    let l = t.to_ascii_lowercase();
    t.is_empty() || t.starts_with('&') || matches!(l.as_str(), "/dev/null" | "/dev/stdout" | "/dev/stderr" | "/dev/tty" | "nul" | "nul:" | "$null" | "con")
}

/// The words of the stage being read, and what is done.
#[derive(Default)]
struct Split {
    all: Vec<Vec<Stage>>,
    pipe: Vec<Stage>,
    st: Stage,
    word: String,
    /// a word begun, even an empty one ('')
    begun: bool,
    /// the next word is a redirection's file (OUT: the output, ERR: only the errors, IN: none
    /// written), or a here-string's text (IN)
    target: Option<u8>,
    /// inside `[[ ... ]]`, where `<` and `>` compare
    test: bool,
}

/// What a redirection sends to its file.
const IN: u8 = 0;
const OUT: u8 = 1;
const ERR: u8 = 2;

impl Split {
    fn word(&mut self) {
        if !self.word.is_empty() || self.begun {
            let w = std::mem::take(&mut self.word);
            match self.target.take() {
                Some(to) => {
                    if to != IN && !no_file(&w) {
                        self.st.writes = true;
                        self.st.keeps |= to == OUT && kept_file(&w);
                    }
                }
                None => {
                    match w.as_str() {
                        // (a test as the stage's command: `[[`, `if [[`, `! [[`)
                        "[[" if self.st.words.iter().all(|x| KEYWORDS.contains(&x.as_str())) => self.test = true,
                        "]]" => self.test = false,
                        _ => {}
                    }
                    self.st.words.push(w);
                }
            }
        }
        self.begun = false;
    }

    fn stage(&mut self) {
        self.word();
        self.target = None;
        let st = std::mem::take(&mut self.st);
        if !st.words.is_empty() || st.writes {
            self.pipe.push(st);
        }
    }

    fn pipeline(&mut self) {
        self.stage();
        if !self.pipe.is_empty() {
            let p = std::mem::take(&mut self.pipe);
            self.all.push(p);
        }
    }

    /// A descriptor's number just before a redirection (`2>`, `&>`) is no word: whether it was
    /// the errors' (2).
    fn descriptor(&mut self) -> bool {
        if !self.begun && (self.word == "&" || (!self.word.is_empty() && self.word.bytes().all(|b| b.is_ascii_digit()))) {
            let errors = self.word == "2";
            self.word.clear();
            errors
        } else {
            self.word();
            false
        }
    }
}

/// `$(...)`, `<(...)` or `>(...)` from `i`, kept whole in `word` (parentheses inside counted);
/// where it ends.
fn whole_group(cs: &[char], mut i: usize, word: &mut String) -> usize {
    let mut depth = 0i32;
    while i < cs.len() {
        let d = cs[i];
        word.push(d);
        i += 1;
        if d == '(' {
            depth += 1;
        } else if d == ')' {
            depth -= 1;
            if depth <= 0 {
                break;
            }
        }
    }
    i
}

/// A command (as sh, bash or zsh read it; PowerShell's and cmd's alike for what matters here) as
/// pipelines of stages: quotes read as the shell reads them; `;`, `&&`, `||`, `&`, new lines and
/// parentheses end a pipeline, `|` a stage; a redirection's file is no word, and whether it is
/// written is kept; the bodies of heredocs and comments are left out; a backslash before a
/// letter, digit or dot is a Windows path's.
fn shell(cmd: &str) -> Vec<Vec<Stage>> {
    let cs: Vec<char> = cmd.chars().collect();
    let mut s = Split::default();
    let mut heredocs: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let next = cs.get(i + 1).copied();
        match c {
            '\'' => {
                s.begun = true;
                i += 1;
                while i < cs.len() && cs[i] != '\'' {
                    s.word.push(cs[i]);
                    i += 1;
                }
                i += 1;
            }
            '"' => {
                s.begun = true;
                i += 1;
                while i < cs.len() && cs[i] != '"' {
                    if cs[i] == '\\' && matches!(cs.get(i + 1), Some('"' | '\\' | '$' | '`')) {
                        i += 1;
                    }
                    s.word.push(cs[i]);
                    i += 1;
                }
                i += 1;
            }
            '`' => {
                s.begun = true;
                s.word.push(c);
                i += 1;
                while i < cs.len() && cs[i] != '`' {
                    s.word.push(cs[i]);
                    i += 1;
                }
                i += 1;
            }
            '$' if next == Some('(') => i = whole_group(&cs, i, &mut s.word),
            // (a comparison inside `[[ ]]`, no redirection)
            '<' | '>' if s.test => {
                s.word.push(c);
                i += 1;
            }
            // (`(( n > 3 ))`, `for ((i = 0; i < n; i++))`: arithmetic, no command and no file)
            '(' if next == Some('(') && s.word.is_empty() && !s.begun => {
                let mut skipped = String::new();
                i = whole_group(&cs, i, &mut skipped);
            }
            '\\' => match next {
                Some('\n') => i += 2,
                Some(d) if ESCAPED.contains(d) => {
                    s.word.push(d);
                    i += 2;
                }
                _ => {
                    s.word.push('\\');
                    i += 1;
                }
            },
            '#' if s.word.is_empty() && !s.begun => {
                while i < cs.len() && cs[i] != '\n' {
                    i += 1;
                }
            }
            ' ' | '\t' | '\r' => {
                s.word();
                i += 1;
            }
            '\n' => {
                s.pipeline();
                i += 1;
                // (the bodies of the line's heredocs: text, not commands)
                for (delim, tabs) in heredocs.drain(..) {
                    while i < cs.len() {
                        let end = cs[i..].iter().position(|&d| d == '\n').map_or(cs.len(), |p| i + p);
                        let line: String = cs[i..end].iter().collect();
                        i = end + 1;
                        let l = line.trim_end_matches('\r');
                        if (if tabs { l.trim_start_matches('\t') } else { l }) == delim {
                            break;
                        }
                    }
                }
            }
            '<' if next == Some('<') && cs.get(i + 2) == Some(&'<') => {
                // (a here-string: its text is no command and no file)
                s.word();
                s.target = Some(IN);
                i += 3;
            }
            '<' if next == Some('<') => {
                s.word();
                i += 2;
                let tabs = cs.get(i) == Some(&'-');
                if tabs {
                    i += 1;
                }
                while matches!(cs.get(i), Some(' ' | '\t')) {
                    i += 1;
                }
                let mut delim = String::new();
                while let Some(&d) = cs.get(i) {
                    if d.is_whitespace() || ";|&<>()".contains(d) {
                        break;
                    }
                    if !matches!(d, '\'' | '"' | '\\') {
                        delim.push(d);
                    }
                    i += 1;
                }
                if !delim.is_empty() {
                    heredocs.push((delim, tabs));
                }
            }
            '<' | '>' if next == Some('(') => i = whole_group(&cs, i, &mut s.word),
            '<' => {
                s.descriptor();
                i += 1;
                if cs.get(i) == Some(&'&') {
                    i += 1;
                }
                s.target = Some(IN);
            }
            '>' => {
                let to = if s.descriptor() { ERR } else { OUT };
                i += 1;
                if matches!(cs.get(i), Some('>' | '|')) {
                    i += 1;
                }
                if cs.get(i) == Some(&'&') {
                    // (`>&2`, `2>&1`, `>&-`: another stream; `>& FILE`: both streams to the file)
                    i += 1;
                    let at = i;
                    while cs.get(i).is_some_and(|d| d.is_ascii_digit() || *d == '-') {
                        i += 1;
                    }
                    if i == at {
                        s.target = Some(to);
                    }
                } else {
                    s.target = Some(to);
                }
            }
            '&' if next == Some('>') => {
                s.word();
                i += 2;
                if cs.get(i) == Some(&'>') {
                    i += 1;
                }
                s.target = Some(OUT);
            }
            '|' if next != Some('|') => {
                s.stage();
                i += 1;
                if cs.get(i) == Some(&'&') {
                    i += 1;
                }
            }
            '&' | '|' | ';' => {
                s.pipeline();
                i += if next == Some(c) { 2 } else { 1 };
            }
            '(' | ')' if s.word.is_empty() && !s.begun => {
                s.pipeline();
                i += 1;
            }
            _ => {
                s.word.push(c);
                i += 1;
            }
        }
    }
    s.pipeline();
    s.all
}

/// Words before the program itself (with their own flags): `sudo -E`, `time`, `env A=1`,
/// `timeout 600`, `xargs -I {}`.
const WRAPPERS: [&str; 12] = ["sudo", "time", "env", "nice", "nohup", "command", "exec", "builtin", "xargs", "timeout", "caffeinate", "stdbuf"];
/// Their flags that take the next word.
const WITH_VALUE: [&str; 12] = ["-n", "-I", "-u", "-P", "-L", "-d", "-s", "-k", "-C", "-g", "-p", "-S"];
/// What a shell reads around a command.
const KEYWORDS: [&str; 12] = ["if", "then", "else", "elif", "fi", "do", "done", "while", "until", "{", "}", "!"];

/// A program's name as its file is named: the last part of its path ('/' or '\\'), lowercase,
/// without a Windows program's extension.
fn base(w: &str) -> String {
    let name = w.rsplit(['/', '\\']).next().unwrap_or(w).to_ascii_lowercase();
    for ext in [".exe", ".cmd", ".bat", ".ps1", ".com"] {
        if let Some(s) = name.strip_suffix(ext).filter(|s| !s.is_empty()) {
            return s.to_string();
        }
    }
    name
}

/// A stage's program (base) and the words after it, past settings (A=1), keywords and wrappers;
/// None for none, and for a loop's or a case's head.
fn program(words: &[String]) -> Option<(String, &[String])> {
    let mut i = 0;
    while i < words.len() {
        let w = words[i].as_str();
        let name = base(w);
        let setting = w.split_once('=').is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'));
        if setting || KEYWORDS.contains(&w) {
            i += 1;
        } else if WRAPPERS.contains(&name.as_str()) {
            i += 1;
            while let Some(f) = words.get(i).filter(|f| f.starts_with('-')) {
                i += 1 + usize::from(WITH_VALUE.contains(&f.as_str()));
            }
            if name == "timeout" {
                i += 1;
            }
        } else if matches!(name.as_str(), "for" | "case" | "select" | "function") {
            return None;
        } else {
            return Some((name, &words[i + 1..]));
        }
    }
    None
}

/// The words past the first ones that are flags.
fn past_flags(rest: &[String]) -> &[String] {
    &rest[rest.iter().position(|w| !w.starts_with('-')).unwrap_or(rest.len())..]
}

/// The first word that is not a flag (lowercase): a program's subcommand.
fn sub(rest: &[String]) -> String {
    rest.iter().find(|w| !w.starts_with('-') && !w.starts_with('+')).map(|w| w.to_ascii_lowercase()).unwrap_or_default()
}

/// Programs that do nothing to count of their own: going to a folder, printing a word, settings.
const NEUTRAL: [&str; 44] = [
    "cd", "pushd", "popd", "echo", "printf", "true", "false", ":", "set", "export", "unset", "source", ".", "sleep", "pwd", "clear", "cls", "exit", "return", "wait", "alias", "unalias",
    "shopt", "trap", "local", "declare", "typeset", "readonly", "ulimit", "umask", "history", "hash", "test", "[", "[[", "let", "date", "read", "shift", "write-host", "write-output",
    "set-location", "rem", "setlocal",
];
/// Programs that find things.
const SEARCHES: [&str; 26] = [
    "grep", "egrep", "fgrep", "rg", "ag", "ack", "find", "fd", "fdfind", "locate", "mdfind", "ls", "dir", "tree", "which", "where", "whereis", "get-childitem", "gci", "select-string",
    "sls", "findstr", "get-command", "gcm", "eza", "exa",
];
/// Programs that read files.
const READS: [&str; 32] = [
    "cat", "head", "tail", "less", "more", "bat", "batcat", "nl", "wc", "od", "xxd", "hexdump", "strings", "file", "stat", "readlink", "realpath", "diff", "cmp", "sed", "gsed", "awk",
    "gawk", "jq", "yq", "column", "sort", "uniq", "cut", "type", "get-content", "gc",
];

/// A stage's activity by its program; None for a program that does nothing to count.
fn stage_kind(words: &[String]) -> Option<usize> {
    let (p, rest) = program(words)?;
    let p = p.as_str();
    if p == "fewer" {
        return Some(fewer_kind(rest));
    }
    if NEUTRAL.contains(&p) {
        return None;
    }
    if is_test(p, rest) {
        return Some(TEST);
    }
    if writes(p, rest) {
        return Some(FIX);
    }
    Some(match p {
        "git" => match sub(rest).as_str() {
            "grep" | "ls-files" | "ls-tree" => SEARCH,
            "apply" | "restore" | "mv" | "rm" => FIX,
            "checkout" if rest.iter().any(|w| w == "--") => FIX,
            _ => BUILD,
        },
        _ if SEARCHES.contains(&p) => SEARCH,
        _ if READS.contains(&p) => READ,
        _ => BUILD,
    })
}

/// A fewer command's activity.
fn fewer_kind(rest: &[String]) -> usize {
    let rest = past_flags(rest);
    let more = rest.get(1..).unwrap_or(&[]);
    match rest.first().map(|w| w.to_ascii_lowercase()).unwrap_or_default().as_str() {
        "test" => TEST,
        "read" | "table" | "look" | "changes" | "skill" => READ,
        "web" => WEB,
        "helper" | "workflow" => HELP,
        // (`fewer run [--short] [--] COMMAND`: the command's)
        "run" => stage_kind(past_flags(more)).unwrap_or(BUILD),
        "tool" => match past_flags(more).first().map(String::as_str) {
            Some("lines" | "outline") => READ,
            _ => SEARCH,
        },
        "grep" | "keys" | "catalog" => SEARCH,
        _ => BUILD,
    }
}

/// Whether a file's name reads as a test's or a check's: test_x.py, x_test.go, x.test.ts,
/// x.spec.js, run-tests.sh, tokens_check.py.
fn test_like(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    if n.contains(".test.") || n.contains(".spec.") {
        return true;
    }
    let stem = n.split('.').next().unwrap_or("");
    matches!(stem, "test" | "tests" | "spec")
        || ["test_", "test-", "tests_", "tests-"].iter().any(|p| stem.starts_with(p))
        || ["_test", "-test", "_tests", "-tests", "_spec", "_check", "-check"].iter().any(|p| stem.ends_with(p))
}

/// Whether the words run tests.
fn runs_test(words: &[String]) -> bool {
    program(words).is_some_and(|(p, r)| is_test(&p, r))
}

/// Whether a program with these words runs tests.
fn is_test(p: &str, rest: &[String]) -> bool {
    let s = sub(rest);
    let any = |ws: &[&str]| rest.iter().any(|w| ws.contains(&w.to_ascii_lowercase().as_str()));
    // (the words after a word: `uv run pytest`, `bundle exec rspec`)
    let after = |w: &str| rest.iter().position(|x| x == w).map(|k| &rest[k + 1..]);
    let script = || rest.iter().find(|w| !w.starts_with('-')).is_some_and(|w| test_like(&base(w)));
    match p {
        "pytest" | "py.test" | "tox" | "nox" | "jest" | "vitest" | "mocha" | "rspec" | "phpunit" | "pest" | "ctest" | "nextest" | "karma" | "ava" | "jasmine" | "bats" | "busted" | "prove"
        | "invoke-pester" | "nose2" => true,
        "cargo" => matches!(s.as_str(), "test" | "t" | "nextest" | "tarpaulin" | "llvm-cov" | "miri"),
        "go" | "deno" | "swift" | "dotnet" | "mix" | "flutter" | "dart" | "lein" | "sbt" | "stack" | "cabal" | "bazel" | "bazelisk" | "rails" | "hatch" | "rye" => s == "test",
        "zig" | "xcodebuild" | "mvn" | "mvnw" => any(&["test", "verify"]) && (p != "zig" || s == "build"),
        "gradle" | "gradlew" => any(&["test", "check", "connectedcheck"]) || rest.iter().any(|w| w.ends_with(":test")),
        "make" | "gmake" | "nmake" | "just" | "task" | "rake" | "invoke" => any(&["test", "tests", "check", "spec", "test-all"]),
        "npm" | "pnpm" | "yarn" | "bun" => {
            matches!(s.as_str(), "test" | "t" | "tst")
                || s.starts_with("test:")
                || s.starts_with("test-")
                || (matches!(s.as_str(), "run" | "run-script") && past_flags(rest).get(1).is_some_and(|w| w.to_ascii_lowercase().starts_with("test")))
                || (matches!(s.as_str(), "exec" | "dlx" | "x") && runs_test(past_flags(&past_flags(rest)[1..])))
                || (p == "bun" && script())
        }
        "npx" | "bunx" | "pnpx" | "uvx" => runs_test(past_flags(rest)),
        "uv" | "poetry" | "pipenv" | "pdm" | "conda" | "pipx" => after("run").is_some_and(|r| runs_test(past_flags(r))),
        "bundle" => after("exec").is_some_and(runs_test),
        _ if p.starts_with("python") || p == "py" || p == "pypy" || p == "pypy3" => match after("-m") {
            Some(m) => m.first().is_some_and(|m| matches!(m.as_str(), "pytest" | "unittest" | "nose2" | "nose" | "tox" | "nox")),
            None => script(),
        },
        "node" | "tsx" | "ts-node" | "ruby" | "php" | "perl" | "bash" | "sh" | "zsh" | "pwsh" | "powershell" => rest.iter().any(|w| w == "--test") || script(),
        _ => test_like(p),
    }
}

/// Whether a program with these words writes files.
fn writes(p: &str, rest: &[String]) -> bool {
    let flag = |w: &String, c: char| w.starts_with('-') && !w.starts_with("--") && w[1..].contains(c);
    match p {
        "cp" | "mv" | "rm" | "rmdir" | "touch" | "mkdir" | "ln" | "patch" | "truncate" | "rsync" | "unlink" | "copy" | "move" | "del" | "erase" | "ren" | "rename" | "md" | "rd" | "xcopy"
        | "robocopy" => true,
        "set-content" | "add-content" | "out-file" | "new-item" | "remove-item" | "copy-item" | "move-item" | "rename-item" | "clear-content" | "ni" | "ri" | "cpi" | "mi" | "rni" | "ac" => true,
        "sed" | "gsed" => rest.iter().any(|w| flag(w, 'i') || w.starts_with("--in-place")),
        "perl" => rest.iter().any(|w| flag(w, 'i') && w.len() <= 5 && !w[1..].starts_with(['I', 'M', 'm'])),
        "tee" => rest.iter().any(|w| !w.starts_with('-') && !no_file(w)),
        "dd" => rest.iter().any(|w| w.strip_prefix("of=").is_some_and(|f| !no_file(f))),
        _ => false,
    }
}

// ---------------------------------------------------------------------------- estimates

/// Claude Code's Read gives a file this many lines a call: a longer one takes a call a piece.
const READ_LINES: u64 = 2_000;
/// The benchmark's web tasks (README): Claude Code alone read 407,892 tokens, Fewer 42,473 (9.6x).
const WEB_RATIO: f64 = 407_892.0 / 42_473.0;
/// What a lean helper (fewer-worker) keeps out per token it used: a placeholder for the
/// multi-agent benchmark's number, cautious until it is measured (a lean helper uses at most half
/// of what a Claude Code helper would).
const LEAN_HELPER_RATE: f64 = 0.5;
/// The replies read-ahead spares a message at most (the files and commands it gave), and the
/// tokens the carry-over saves a /clear at most.
const AHEAD_MOST: usize = 3;
const CARRY_MOST: u64 = 20_000;
/// How read-ahead's text and the handoff card after a /clear begin.
const AHEAD_MARK: &str = "fewer, before your first reply";
const CARD_HEAD: &str = "Carried over from your chat before /clear:";

/// What Fewer's features that keep no record saved, estimated from the chats: tokens by activity,
/// and how often each was used (messages read-ahead answered, `fewer read` views that spared a
/// read, `fewer web` answers); the handoff cards after a /clear, matched with their chats later.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Est {
    pub ahead: [f64; 8],
    pub whole: [f64; 8],
    pub web: [f64; 8],
    pub ahead_n: u64,
    pub whole_n: u64,
    pub web_n: u64,
    pub cards: Vec<Card>,
}

impl Est {
    fn add(&mut self, o: &Est) {
        for k in 0..8 {
            self.ahead[k] += o.ahead[k];
            self.whole[k] += o.whole[k];
            self.web[k] += o.web[k];
        }
        self.ahead_n += o.ahead_n;
        self.whole_n += o.whole_n;
        self.web_n += o.web_n;
        self.cards.extend(o.cards.iter().cloned());
    }
}

/// A handoff card after a /clear: the chat that shows it (its id), when, its folder, and the files
/// the card names (as it shows them: from the folder).
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub chat: String,
    pub ts: String,
    pub cwd: String,
    pub files: Vec<String>,
}

/// A `fewer read` or a `fewer web` whose output is awaited.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FewerCall {
    Read,
    Web,
}

/// One file of a chat as its estimates read it, apart from the map's counts (its own pass over the
/// file, as lean_helpers and carry_over make theirs): its thread (a helper's own file: `helper`),
/// the replies seen (by message id), its folder; the calls awaited (by their ids, with their
/// activity); what read-ahead gave, waiting for the reply that answers it; the most Read calls a
/// `fewer read` view spared, with its activity, waiting for the thread's next reply (its size
/// each); the `fewer web` answers each later reply of the thread would have read again, longer.
#[derive(Default)]
struct EstRead {
    helper: bool,
    seen: HashSet<String>,
    cwd: String,
    calls: HashMap<String, (FewerCall, usize)>,
    ahead_next: Vec<usize>,
    whole_next: Option<(usize, u64)>,
    web_waiting: [f64; 8],
    got: Est,
}

impl EstRead {
    fn new(helper: bool) -> EstRead {
        EstRead { helper, ..EstRead::default() }
    }

    /// Whether the thread's next reply makes tokens of what waits for it.
    fn waiting(&self) -> bool {
        !self.ahead_next.is_empty() || self.whole_next.is_some() || self.web_waiting.iter().any(|&x| x > 0.0)
    }

    /// One line. Only a line that can matter is parsed: a reply's line with a tool call, or any
    /// while something waits for the next reply; a compaction; read-ahead's or a handoff's text; an
    /// awaited call's result; the first naming a folder.
    fn line(&mut self, l: &[u8], since: &str) {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let reply = s.contains("\"usage\"") && (s.contains("\"tool_use\"") || self.waiting());
        let hook = s.contains("\"hook_additional_context\"") && (s.contains(AHEAD_MARK) || s.contains(CARD_HEAD));
        let awaited = !self.calls.is_empty() && s.contains("\"tool_result\"") && self.calls.keys().any(|id| s.contains(id.as_str()));
        let folder = self.cwd.is_empty() && s.contains("\"cwd\"");
        if !(reply || hook || awaited || folder || s.contains("\"isCompactSummary\"")) {
            return;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { return };
        if self.cwd.is_empty()
            && let Some(c) = o.get("cwd").and_then(Json::str)
        {
            self.cwd = c.to_string();
        }
        let ts = o.get("timestamp").and_then(Json::str).unwrap_or("");
        let inside = !ts.is_empty() && ts >= since;
        // (a line of the file's own thread: a helper's in its own file, else the main thread's)
        let own = self.helper || o.get("isSidechain").and_then(Json::bool) != Some(true);
        match o.get("type").and_then(Json::str) {
            Some("assistant") if own => {
                let Some(m) = o.get("message") else { return };
                let Some(id) = m.get("id").and_then(Json::str) else { return };
                // (a reply reads again all that came before it: once, by its first line read)
                if self.seen.insert(id.to_string()) && inside {
                    let u = m.get("usage");
                    let n = |k: &str| u.and_then(|u| u.get(k)).and_then(Json::int).unwrap_or(0).max(0) as u64;
                    self.reply(n("input_tokens") + n("cache_creation_input_tokens") + n("cache_read_input_tokens"));
                }
                let Some(Json::Arr(content)) = m.get("content") else { return };
                for p in content.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_use")) {
                    let kind = if self.helper { HELP } else { tool_kind(p.get("name").and_then(Json::str).unwrap_or(""), p.get("input")) };
                    self.call(p, kind);
                }
            }
            // (a compaction: what came before it is not read again)
            Some("user") if o.get("isCompactSummary").and_then(Json::bool) == Some(true) => self.close(),
            Some("user") if awaited => self.result(&o, inside),
            // (a hook's text Claude Code keeps: read-ahead's, the handoff card after a /clear)
            Some("attachment") if hook && inside && own && !self.helper => self.attachment(&o, ts),
            _ => {}
        }
    }

    /// A tool call: a command that runs `fewer read` or `fewer web`, awaited; not one run in the
    /// background (its result is Claude Code's notice that it runs, not the output).
    fn call(&mut self, p: &Json, kind: usize) {
        let (Some(id), Some("Bash" | "PowerShell")) = (p.get("id").and_then(Json::str), p.get("name").and_then(Json::str)) else { return };
        let input = p.get("input");
        if input.and_then(|i| i.get("run_in_background")).and_then(Json::bool) == Some(true) {
            return;
        }
        if let Some(c) = fewer_call(input.and_then(|i| i.get("command")).and_then(Json::str).unwrap_or("")) {
            self.calls.insert(id.to_string(), (c, kind));
        }
    }

    /// A user line with tool results: an awaited call's output, counted in the window (`inside`)
    /// unless it is an error or Claude Code showed it only in part (shown_in_part).
    fn result(&mut self, o: &Json, inside: bool) {
        let Some(Json::Arr(parts)) = o.get("message").and_then(|m| m.get("content")) else { return };
        for p in parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_result")) {
            let Some((call, kind)) = p.get("tool_use_id").and_then(Json::str).and_then(|t| self.calls.remove(t)) else { continue };
            let text = result_text(p.get("content"));
            if !inside || p.get("is_error").and_then(Json::bool) == Some(true) || shown_in_part(&text) {
                continue;
            }
            match call {
                FewerCall::Web => {
                    let kept = web_kept(text.len() as u64);
                    if kept > 0.0 {
                        self.web_waiting[kind] += kept;
                        self.got.web_n += 1;
                    }
                }
                FewerCall::Read => {
                    let (pieces, folded) = whole_spared(&text);
                    if pieces > 0 || folded > 0.0 {
                        self.got.whole_n += 1;
                        self.got.whole[kind] += folded;
                        // (the reads of several views go side by side: the most of them)
                        if pieces > self.whole_next.map_or(0, |(_, n)| n) {
                            self.whole_next = Some((kind, pieces));
                        }
                    }
                }
            }
        }
    }

    /// A hook's text in the window: read-ahead's with a message (what it gave waits for the reply
    /// that answers it), a handoff card after a /clear.
    fn attachment(&mut self, o: &Json, ts: &str) {
        let Some(a) = o.get("attachment").filter(|a| a.get("type").and_then(Json::str) == Some("hook_additional_context")) else { return };
        let texts: Vec<&str> = match a.get("content") {
            Some(Json::Arr(v)) => v.iter().filter_map(Json::str).collect(),
            Some(Json::Str(s)) => vec![s.as_str()],
            _ => return,
        };
        match a.get("hookEvent").and_then(Json::str) {
            Some("UserPromptSubmit") => {
                for t in texts.iter().filter(|t| t.starts_with(crate::ahead::HEAD)) {
                    self.ahead_next.extend(ahead_given(t));
                }
                self.ahead_next.truncate(AHEAD_MOST);
            }
            Some("SessionStart") => {
                for t in texts {
                    let files = card_files(t);
                    if !files.is_empty() {
                        let chat = o.get("sessionId").and_then(Json::str).unwrap_or("").to_string();
                        let cwd = o.get("cwd").and_then(Json::str).unwrap_or(&self.cwd).to_string();
                        self.got.cards.push(Card { chat, ts: ts.to_string(), cwd, files });
                    }
                }
            }
            _ => {}
        }
    }

    /// A reply of the thread in the window that read `context` tokens: what read-ahead gave and a
    /// `fewer read` view spared, a reply of its size each; the `fewer web` answers before it, in the
    /// room its window had left.
    fn reply(&mut self, context: u64) {
        if !self.ahead_next.is_empty() {
            let saved = round_trips(&self.ahead_next, context);
            for k in 0..8 {
                self.got.ahead[k] += saved[k] as f64;
            }
            self.got.ahead_n += 1;
            self.ahead_next.clear();
        }
        if let Some((kind, pieces)) = self.whole_next.take() {
            self.got.whole[kind] += (pieces * context) as f64;
        }
        let waiting: f64 = self.web_waiting.iter().sum();
        if waiting > 0.0 {
            let window = if context > WINDOW { WINDOW_1M } else { WINDOW };
            let room = window.saturating_sub(context) as f64;
            let part = if waiting > room { room / waiting } else { 1.0 };
            for k in 0..8 {
                self.got.web[k] += self.web_waiting[k] * part;
            }
        }
    }

    /// A compaction or the file's end: the answers before it are not read again.
    fn close(&mut self) {
        self.web_waiting = [0.0; 8];
    }
}

/// The `fewer read` or `fewer web` a command runs: its one fewer stage, alone in its pipeline (an
/// output cut by a `| head` is not the view), with a file or a question (`fewer web --help` and a
/// call of flags only show no view).
fn fewer_call(cmd: &str) -> Option<FewerCall> {
    let mut found = None;
    for pipe in shell(cmd) {
        for st in &pipe {
            let Some((p, rest)) = program(&st.words) else { continue };
            if p != "fewer" {
                continue;
            }
            let args = past_flags(rest);
            let call = match args.first().map(String::as_str) {
                Some("read") => FewerCall::Read,
                Some("web") => FewerCall::Web,
                _ => return None,
            };
            if found.is_some() || pipe.len() > 1 || args[1..].iter().all(|a| a.starts_with('-')) || args[1..].iter().any(|a| a == "--help" || a == "-h") {
                return None;
            }
            found = Some(call);
        }
    }
    found
}

/// What read-ahead gave with a message (its hook's text, HEAD first): each file and command given,
/// as the activity Claude would have spent a reply on, in order (a label line `$ fewer read a b`,
/// `$ fewer run --short -- cargo test`, ..., and what it shows below it); those left out for want
/// of room not, nor those it did not give whole (given_whole).
fn ahead_given(text: &str) -> Vec<usize> {
    // (each thing: the words after fewer's in its label, whether it was given, the lines below it)
    let mut things: Vec<(Vec<String>, bool, String)> = Vec::new();
    for l in text.lines().skip(1) {
        let words: Vec<String> = l.strip_prefix("$ ").map(|label| label.split_whitespace().map(String::from).collect()).unwrap_or_default();
        // (`cd DIR && fewer test -- ...`; fewer by its whole path, quoted)
        match words.iter().position(|w| base(w.trim_matches(['\'', '"'])) == "fewer") {
            Some(at) => things.push((words[at + 1..].to_vec(), !l.ends_with("(run it if the job needs it)"), String::new())),
            None => {
                if let Some((_, _, below)) = things.last_mut() {
                    below.push_str(l);
                    below.push('\n');
                }
            }
        }
    }
    let mut v = Vec::new();
    for (rest, _, _) in things.iter().filter(|(_, given, below)| *given && given_whole(below)) {
        match rest.first().map(String::as_str) {
            Some("read") => v.extend(std::iter::repeat_n(READ, rest.len().saturating_sub(1).max(1))),
            Some("table" | "changes" | "web" | "run" | "test") => v.push(fewer_kind(rest)),
            _ => {}
        }
    }
    v
}

/// Whether what read-ahead shows below a label is the thing whole: not a run it stopped ("(still
/// running after 30 seconds: stopped; run it yourself)"), not the outline of many files ("4 files,
/// 53,104 bytes together, past the ..."), not a file it stopped in ("… stopped at line 400 of
/// ...").
fn given_whole(below: &str) -> bool {
    !below.trim_end().ends_with("stopped; run it yourself)") && !below.lines().any(|l| outline_line(l) || l.starts_with("… stopped at line "))
}

/// The first line of a `fewer read` view of many files past what it shows at once (their
/// outlines): "4 files, 53,104 bytes together, past the 10,000 characters shown at once: ...".
fn outline_line(l: &str) -> bool {
    let rest = l.trim_start_matches(|c: char| c.is_ascii_digit());
    rest.len() < l.len() && rest.starts_with(" files, ") && rest.contains(" bytes together, past the ")
}

/// read-ahead: each of the first AHEAD_MOST things given (`kinds`) a reply spared, of the chat's
/// size at the reply that answered (`context`: its input, cache reads and writes).
fn round_trips(kinds: &[usize], context: u64) -> [u64; 8] {
    let mut out = [0u64; 8];
    for &k in kinds.iter().take(AHEAD_MOST) {
        out[k] += context;
    }
    out
}

/// The files a handoff card after a /clear names (its "Files changed" line); none for any other
/// text.
fn card_files(text: &str) -> Vec<String> {
    if !text.starts_with(CARD_HEAD) {
        return Vec::new();
    }
    text.lines().find_map(|l| l.strip_prefix("  Files changed: ")).map(|f| f.split(", ").filter(|f| !f.is_empty()).map(String::from).collect()).unwrap_or_default()
}

/// The lines of a file a `fewer read` header names ("== src/a.rs (1,985 lines)", "== a (3 lines,
/// 1 secret hidden)").
fn header_lines(l: &str) -> Option<u64> {
    let rest = l.strip_prefix("== ")?.strip_suffix(')')?;
    let inner = &rest[rest.rfind(" (")? + 2..];
    let n = &inner[..inner.find(|c: char| !c.is_ascii_digit() && c != ',').unwrap_or(inner.len())];
    if !inner[n.len()..].starts_with(" line") {
        return None;
    }
    n.replace(',', "").parse().ok()
}

/// The number a line starts with ("12 fn main", "3-9: ...", "41 of a.rs").
fn lead_number(s: &str) -> Option<u64> {
    s[..s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())].parse().ok()
}

/// Whether a `fewer read` output is its view of many files (their outlines, not their lines).
fn view_of_many(view: &str) -> bool {
    view.lines().next().is_some_and(outline_line)
}

/// Whether Claude Code showed an output only in part: saved to a file with a preview of it, or
/// cut (2.1.333: "<persisted-output>", "<truncated-output>").
fn shown_in_part(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("<persisted-output>") || l.starts_with("<truncated-output>"))
}

/// The most Read calls one `fewer read` view is taken to have spared.
const READ_MOST: u64 = 3;

/// whole files: what a `fewer read` view spared: the Read calls past the first (pieces_spared),
/// READ_MOST at most, and what its folds left out (fold_kept), in tokens (bytes/4), no more than
/// Claude Code keeps of an output (CC_KEEPS).
fn whole_spared(view: &str) -> (u64, f64) {
    (pieces_spared(view).min(READ_MOST), fold_kept(view).min(CC_KEEPS) as f64 / 4.0)
}

/// whole files: the Read calls a `fewer read` view spared, its longest file's (read_pieces):
/// Claude Code's Reads of several files go side by side, a reply for them all.
fn pieces_spared(view: &str) -> u64 {
    if view_of_many(view) {
        return 0;
    }
    let mut spared = 0;
    // (the file being shown: its lines, and the first of them shown)
    let mut file: Option<(u64, Option<u64>)> = None;
    for l in view.lines() {
        if let Some(n) = header_lines(l) {
            spared = spared.max(file.take().map_or(0, |(n, first)| read_pieces(n, first, None)));
            file = Some((n, None));
        } else if let Some(at) = l.strip_prefix("… stopped at line ").and_then(lead_number) {
            spared = spared.max(file.take().map_or(0, |(n, first)| read_pieces(n, first, Some(at))));
        } else if let Some((_, first @ None)) = &mut file {
            *first = lead_number(l);
        }
    }
    spared.max(file.map_or(0, |(n, first)| read_pieces(n, first, None)))
}

/// whole files: a file of `lines` lines shown in one go from its line `first` (1 when none was
/// seen) to `stop` (the first not shown; its end when none) would have taken Claude Code's Read a
/// call each READ_LINES: those calls, less the one made.
fn read_pieces(lines: u64, first: Option<u64>, stop: Option<u64>) -> u64 {
    let first = first.unwrap_or(1).max(1);
    stop.unwrap_or(lines + 1).saturating_sub(first).div_ceil(READ_LINES).saturating_sub(1)
}

/// whole files: what the folds of a `fewer read` view left out, in bytes: each fold's copies at
/// its template's size (template_bytes; a template shown earlier in the view found by its name),
/// less the fold as shown; nothing in a view of many.
fn fold_kept(view: &str) -> u64 {
    if view_of_many(view) {
        return 0;
    }
    let lines: Vec<&str> = view.lines().collect();
    let mut sizes: HashMap<&str, u64> = HashMap::new();
    let (mut kept, mut i) = (0, 0);
    while i < lines.len() {
        let Some((copies, name)) = fold_head(lines[i]) else {
            i += 1;
            continue;
        };
        let (start, mut size) = (i, 0);
        i += 1;
        while i < lines.len() && lines[i].starts_with("  ") {
            if let Some(t) = lines[i].strip_prefix("  | ") {
                size += template_bytes(t);
            }
            i += 1;
        }
        if size > 0 {
            sizes.insert(name, size);
        }
        let shown: u64 = lines[start..i].iter().map(|l| l.len() as u64 + 1).sum();
        kept += sizes.get(name).map_or(0, |s| (copies * s).saturating_sub(shown));
    }
    kept
}

/// A fold's first line ("2-41: 10 copies of block T1 (4 lines, ...), differing only in «a»:"):
/// its copies and its block's name.
fn fold_head(l: &str) -> Option<(u64, &str)> {
    let (span, rest) = l.split_once(": ")?;
    let (a, b) = span.split_once('-')?;
    if a.is_empty() || b.is_empty() || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (copies, rest) = rest.split_once(" copies of block ")?;
    Some((copies.parse().ok()?, rest.split_once(" (")?.0))
}

/// A template line's size in a copy, at the least: each «letter» (or «letter:width») one
/// character, two for the line's number and its space, one for its end.
fn template_bytes(t: &str) -> u64 {
    let (mut n, mut inside) = (3u64, false);
    for c in t.chars() {
        match c {
            '«' => {
                inside = true;
                n += 1;
            }
            '»' => inside = false,
            _ if !inside => n += c.len_utf8() as u64,
            _ => {}
        }
    }
    n
}

/// web-short: what a `fewer web` answer of `chars` characters kept out of a reply that read it, in
/// tokens (bytes/4): Claude Code's own web reading took WEB_RATIO times Fewer's tokens in the
/// benchmark, so the answer's tokens times WEB_RATIO less one, no more than Claude Code keeps of
/// an output (CC_KEEPS).
fn web_kept(chars: u64) -> f64 {
    ((chars as f64 * WEB_RATIO).min(CC_KEEPS as f64) - chars as f64).max(0.0) / 4.0
}

/// lean-helpers: what the agents run as fewer-worker kept out, of their `tokens`.
fn lean_saved(tokens: u64) -> u64 {
    (tokens as f64 * LEAN_HELPER_RATE).round() as u64
}

/// carry-over: what a /clear's handoff card saved: the earlier reads of the files it names (their
/// `bytes`), which Claude would have read again, in tokens (bytes/4), CARRY_MOST at most.
fn carry_saved(bytes: &[u64]) -> u64 {
    (bytes.iter().sum::<u64>() / 4).min(CARRY_MOST)
}

/// Each line of a file, as `f` takes it (the last one without its '\n' too); whether it was read.
fn each_line_of(path: &Path, f: &mut dyn FnMut(&[u8])) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else { return false };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    match crate::sessions::each_line(&mut file, len, &mut |l| {
        f(l);
        Ok(())
    }) {
        Ok(rest) => {
            f(&rest);
            true
        }
        Err(_) => false,
    }
}

/// Whether a file changed since `cutoff`.
fn changed_since(p: &Path, cutoff: SystemTime) -> bool {
    std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t >= cutoff)
}

/// The helpers and workflows' agents Claude Code ran as fewer-worker (the file it keeps beside an
/// agent's transcript, agent-x.meta.json, names its agentType), changed in the window: their
/// tokens in the window (each reply once, as the map counts them), and how many.
fn lean_helpers(chats: &[(String, Vec<PathBuf>)], since: &str, cutoff: SystemTime) -> (u64, u64) {
    let (mut tokens, mut n) = (0, 0);
    for f in chats.iter().flat_map(|(_, files)| files.iter().skip(1)) {
        let worker = changed_since(f, cutoff)
            && std::fs::read(f.with_extension("meta.json")).ok().and_then(|b| json::parse(&b).ok()).is_some_and(|m| {
                m.get("agentType").and_then(Json::str).is_some_and(|t| t == crate::savers::WORKER_AGENT || t.ends_with(&format!(":{}", crate::savers::WORKER_AGENT)))
            });
        if !worker {
            continue;
        }
        let (mut seen, mut used) = (HashSet::new(), 0);
        each_line_of(f, &mut |l| {
            let Some(o) = std::str::from_utf8(l).ok().filter(|s| s.contains("\"usage\"")).and_then(|_| json::parse(l.trim_ascii()).ok()) else { return };
            let Some(m) = o.get("message").filter(|_| o.get("type").and_then(Json::str) == Some("assistant")) else { return };
            let ts = o.get("timestamp").and_then(Json::str).unwrap_or("");
            if ts.is_empty() || ts < since || !m.get("id").and_then(Json::str).is_some_and(|id| seen.insert(id.to_string())) {
                return;
            }
            let u = m.get("usage");
            used += ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens"].iter().map(|k| u.and_then(|u| u.get(k)).and_then(Json::int).unwrap_or(0).max(0) as u64).sum::<u64>();
        });
        if used > 0 {
            tokens += used;
            n += 1;
        }
    }
    (tokens, n)
}

/// What the handoff cards after a /clear carried over (each card's chat found among Claude Code's
/// chats): the chat the /clear ended is the other one of its folder, changed in the window, that
/// last changed a file the card names before the card; the files' reads in it (each one's largest
/// Read result) are what Claude would have read again (carry_saved). Each chat of a folder is read
/// once for all the folder's cards. The tokens, and the /clears.
fn carry_over(cards: &[Card], chats: &[(String, Vec<PathBuf>)], cutoff: SystemTime) -> (u64, u64) {
    let folder_of: HashMap<&str, &Path> = chats.iter().filter_map(|(id, f)| Some((id.as_str(), f.first()?.parent()?))).collect();
    let card_folder: Vec<Option<&Path>> = cards.iter().map(|c| folder_of.get(c.chat.as_str()).copied()).collect();
    // (the files as the transcripts name them: from the card's folder)
    let files: Vec<Vec<String>> = cards.iter().map(|c| c.files.iter().map(|f| if Path::new(f).is_absolute() { f.clone() } else { Path::new(&c.cwd).join(f).to_string_lossy().into_owned() }).collect()).collect();
    let mut best: Vec<Option<(String, Vec<u64>)>> = vec![None; cards.len()];
    let mut folders: Vec<&Path> = card_folder.iter().flatten().copied().collect();
    folders.sort();
    folders.dedup();
    for folder in folders {
        for (id, f) in chats {
            let Some(own) = f.first().filter(|p| p.parent() == Some(folder) && changed_since(p, cutoff)) else { continue };
            // (the folder's cards but the chat's own)
            let here: Vec<usize> = (0..cards.len()).filter(|&i| card_folder[i] == Some(folder) && cards[i].chat != *id).collect();
            if here.is_empty() {
                continue;
            }
            let wanted: Vec<(&[String], &str)> = here.iter().map(|&i| (files[i].as_slice(), cards[i].ts.as_str())).collect();
            for (&i, got) in here.iter().zip(reads_before(own, &wanted)) {
                if let Some((last, sizes)) = got
                    && best[i].as_ref().is_none_or(|(b, _)| last > *b)
                {
                    best[i] = Some((last, sizes));
                }
            }
        }
    }
    let (mut tokens, mut n) = (0, 0);
    for (_, sizes) in best.iter().flatten() {
        let saved = carry_saved(sizes);
        if saved > 0 {
            tokens += saved;
            n += 1;
        }
    }
    (tokens, n)
}

/// A file's name as a card's files and a transcript's paths are compared: on Windows `/` and `\`
/// are one separator (Claude Code writes `\`; a card's file joined to its folder, or a path
/// written with `/`, holds the other), elsewhere the name as it is.
fn path_key(s: &str) -> std::borrow::Cow<'_, str> {
    if cfg!(windows) && s.contains('/') { std::borrow::Cow::Owned(s.replace('/', "\\")) } else { std::borrow::Cow::Borrowed(s) }
}

/// A chat's transcript, read once for several cards (each one's files and time): for each card,
/// when the chat last changed one of its files before the card (None: never), and each file's
/// largest Read result before it (bytes). Only a line with a file's path, or the result of a Read
/// of one of the files, is parsed.
fn reads_before(path: &Path, cards: &[(&[String], &str)]) -> Vec<Option<(String, Vec<u64>)>> {
    let mut last = vec![String::new(); cards.len()];
    let mut sizes: Vec<Vec<u64>> = cards.iter().map(|(files, _)| vec![0; files.len()]).collect();
    // (each file: the cards that name it, and where; named as path_key compares them)
    let keys: Vec<Vec<std::borrow::Cow<'_, str>>> = cards.iter().map(|(files, _)| files.iter().map(|f| path_key(f)).collect()).collect();
    let mut named: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
    for (j, fs) in keys.iter().enumerate() {
        for (k, f) in fs.iter().enumerate() {
            named.entry(f.as_ref()).or_default().push((j, k));
        }
    }
    let mut reading: HashMap<String, &str> = HashMap::new();
    each_line_of(path, &mut |l| {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let path_named = s.contains("\"file_path\"") || s.contains("\"notebook_path\"");
        if !path_named && !(s.contains("\"tool_result\"") && reading.keys().any(|id| s.contains(id.as_str()))) {
            return;
        }
        let Ok(o) = json::parse(l.trim_ascii()) else { return };
        let ts = o.get("timestamp").and_then(Json::str).unwrap_or("");
        let Some(Json::Arr(parts)) = o.get("message").and_then(|m| m.get("content")).filter(|_| !ts.is_empty()) else { return };
        for p in parts {
            match p.get("type").and_then(Json::str) {
                Some("tool_use") => {
                    let input = p.get("input");
                    let Some((&f, at)) = input.and_then(|i| i.get("file_path").or_else(|| i.get("notebook_path"))).and_then(Json::str).and_then(|f| named.get_key_value(path_key(f).as_ref())) else { continue };
                    match p.get("name").and_then(Json::str) {
                        Some("Edit" | "MultiEdit" | "Write" | "NotebookEdit") => {
                            for &(j, _) in at {
                                if ts < cards[j].1 && ts > last[j].as_str() {
                                    last[j] = ts.to_string();
                                }
                            }
                        }
                        Some("Read") => {
                            if let Some(id) = p.get("id").and_then(Json::str) {
                                reading.insert(id.to_string(), f);
                            }
                        }
                        _ => {}
                    }
                }
                Some("tool_result") => {
                    let Some(f) = p.get("tool_use_id").and_then(Json::str).and_then(|t| reading.remove(t)) else { continue };
                    let n = result_text(p.get("content")).len() as u64;
                    for &(j, k) in named.get(f).map_or(&[][..], Vec::as_slice) {
                        if ts < cards[j].1 {
                            sizes[j][k] = sizes[j][k].max(n);
                        }
                    }
                }
                _ => {}
            }
        }
    });
    last.into_iter().zip(sizes).map(|(l, s)| (!l.is_empty()).then_some((l, s))).collect()
}

/// One chat's estimates: each of its files read once (its own transcript first; a helper's file:
/// the helper's thread).
fn est_chat(files: &[PathBuf], since: &str) -> Est {
    let mut out = Est::default();
    for (k, p) in files.iter().enumerate() {
        let mut e = EstRead::new(k > 0);
        if each_line_of(p, &mut |l| e.line(l, since)) {
            e.close();
            out.add(&e.got);
        }
    }
    out
}

/// The estimates of the chats (a chat none of whose files changed since the window began,
/// `cutoff`, not read), on all cores; added in the chats' order (the same sums on every run).
fn est_chats(chats: &[(String, Vec<PathBuf>)], since: &str, cutoff: SystemTime) -> Est {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 16);
    let next = AtomicUsize::new(0);
    let mut each: Vec<Option<Est>> = vec![None; chats.len()];
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut got = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some((_, files)) = chats.get(i) else { break };
                        if files.iter().any(|p| changed_since(p, cutoff)) {
                            got.push((i, est_chat(files, since)));
                        }
                    }
                    got
                })
            })
            .collect();
        for h in hs {
            for (i, e) in h.join().unwrap_or_default() {
                each[i] = Some(e);
            }
        }
    });
    let mut total = Est::default();
    for e in each.iter().flatten() {
        total.add(e);
    }
    total
}

// ---------------------------------------------------------------------------- the map

/// One switch the map shows: its id, whether it is on now, who turns it ("fewer" or "claude"),
/// its tokens by activity (on: what it saved; off: what it would have), and a few words for the
/// summary.
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    pub id: &'static str,
    pub on: bool,
    pub by: &'static str,
    pub effect: [u64; 8],
    pub detail: String,
}

impl Switch {
    fn total(&self) -> u64 {
        self.effect.iter().sum()
    }
}

/// Each switch as the summary names it.
fn switch_name(id: &str) -> &'static str {
    match id {
        "short-output" => "shorter command output",
        "whole-files" => "whole files in one read",
        "read-ahead" => "read-ahead",
        "web-short" => "short web answers",
        "lean-helpers" => "lean helpers",
        "carry-over" => "the carry-over after /clear",
        "clear-reminder" => "a reminder to /clear a long chat (Fewer's plugin)",
        "smaller-start" => "a smaller start",
        _ => "another switch",
    }
}

/// The map: what the page shows (the contract), and what the summary says.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    pub made: String,
    pub days: u64,
    pub t: Totals,
    pub fewer_since: Option<String>,
    pub switches: Vec<Switch>,
    /// why the chats were not read (Fewer reads them only while it saves them)
    pub not_read: bool,
    /// Fewer is off now, after it was on: what it saved in the window while it was on (the
    /// summary says it; the map's switches are the ones on now)
    pub off_saved: Option<u64>,
}

/// Tokens by activity, rounded.
fn rounded(v: &[f64; 8]) -> [u64; 8] {
    v.map(|x| x.max(0.0).round() as u64)
}

impl Map {
    /// What Fewer saved by activity: what its switches that are on saved.
    pub fn saved(&self) -> [u64; 8] {
        let mut s = [0u64; 8];
        for sw in self.switches.iter().filter(|s| s.on) {
            for k in 0..8 {
                s[k] += sw.effect[k];
            }
        }
        s
    }

    /// The map's data, as the contract says it.
    pub fn json(&self) -> Json {
        let saved = self.saved();
        let acts = (0..8).map(|k| Json::o(vec![("id", IDS[k].into()), ("tokens", Json::from(self.t.tokens[k])), ("count", Json::from(self.t.count[k])), ("saved", Json::from(saved[k]))])).collect();
        let switches = self
            .switches
            .iter()
            .map(|s| {
                let effect = (0..8).filter(|&k| s.effect[k] > 0).map(|k| (IDS[k].to_string(), Json::from(s.effect[k]))).collect();
                Json::o(vec![("id", s.id.into()), ("on", Json::Bool(s.on)), ("by", s.by.into()), ("effect", Json::Obj(effect))])
            })
            .collect();
        Json::o(vec![
            ("v", Json::from(1u64)),
            ("made", self.made.as_str().into()),
            ("days", Json::from(self.days)),
            ("tokens", Json::from(self.t.total())),
            ("chats", Json::from(self.t.chats)),
            ("messages", Json::from(self.t.messages)),
            ("replies", Json::from(self.t.replies)),
            ("fewerSince", self.fewer_since.as_deref().map_or(Json::Null, Json::from)),
            ("activities", Json::Arr(acts)),
            ("switches", Json::Arr(switches)),
            // (every switch's tokens are estimates: bytes/4, or what would have been)
            ("estimate", Json::Bool(!self.switches.is_empty())),
            ("agents", self.agents_json(saved.iter().sum())),
        ])
    }

    /// The agents block: the most at once, and each kind (all of them, in KINDS' order) with its
    /// tokens, its agents run and what Fewer saved in its replies (`saved`, Fewer's savings in
    /// all, split by what its short outputs kept out of each kind's replies).
    fn agents_json(&self, saved: u64) -> Json {
        let by_kind = whole_parts(&self.t.agent_short, saved);
        let kinds = (0..7)
            .map(|k| Json::o(vec![("id", KINDS[k].into()), ("tokens", Json::from(self.t.agent_tokens[k])), ("count", Json::from(self.t.agent_count[k])), ("saved", Json::from(by_kind[k]))]))
            .collect();
        Json::o(vec![("peak", Json::from(at_once(&self.t.spans))), ("kinds", Json::Arr(kinds))])
    }

    /// The summary in the terminal: the total, the biggest activities with their share, what
    /// Fewer saved, and each switch that could save more with its tokens.
    pub fn summary(&self) -> String {
        let days = if self.days == 1 { "day".to_string() } else { format!("{} days", self.days) };
        let mut out = format!("Your Claude Code chats of the last {days}, on this computer:\n");
        if self.not_read {
            out.push_str("  Fewer is not saving your Claude Code chats now, so only those it saved before are counted (fewer memory sessions on turns it on).\n");
        } else if self.t.chats < MIN_CHATS {
            let so_far = if self.t.chats == 1 { "1 chat".to_string() } else { format!("{} chats", self.t.chats) };
            out.push_str(&format!("  The map says more after {MIN_CHATS} chats: {so_far} so far.\n"));
        }
        let total = self.t.total();
        if total == 0 {
            out.push_str("  No tokens to count yet.\n");
            return out;
        }
        out.push_str(&format!("  {} tokens Claude read and wrote: {}, {}, {}\n", human(total), words(self.t.chats, "chat"), words(self.t.messages, "message"), words(self.t.replies, "reply")));
        let mut order: Vec<usize> = (0..8).filter(|&k| self.t.tokens[k] > 0).collect();
        order.sort_by(|&a, &b| self.t.tokens[b].cmp(&self.t.tokens[a]).then(a.cmp(&b)));
        let top: Vec<String> = order.iter().take(4).map(|&k| format!("{} {} ({})", WORDS[k], share(self.t.tokens[k], total), human(self.t.tokens[k]))).collect();
        out.push_str(&format!("  Most went to {}\n", and_list(&top)));
        let saved: u64 = self.saved().iter().sum();
        if saved > 0 {
            let by: Vec<String> = self.switches.iter().filter(|s| s.on && s.total() > 0).map(|s| format!("{} ({})", switch_name(s.id), s.detail)).collect();
            out.push_str(&format!("  Fewer saved about {} tokens: {}\n", human(saved), and_list(&by)));
        }
        match self.off_saved {
            Some(0) => out.push_str("  Fewer is off now: fewer on turns it on again.\n"),
            Some(n) => out.push_str(&format!("  Fewer is off now. While it was on, it saved about {} tokens (shorter command output). fewer on turns it on again.\n", human(n))),
            None => {}
        }
        let more: Vec<&Switch> = self.switches.iter().filter(|s| !s.on && s.total() > 0).collect();
        if !more.is_empty() {
            out.push_str("  Could save more:\n");
            for s in more {
                out.push_str(&format!("    {}: about {} tokens in {days} ({})\n", switch_name(s.id), human(s.total()), s.detail));
            }
        }
        out
    }
}

/// "1 chat", "1,204 replies".
fn words(n: u64, one: &str) -> String {
    match (n, one) {
        (1, _) => format!("1 {one}"),
        (_, "reply") => format!("{} replies", group(n)),
        _ => format!("{} {one}s", group(n)),
    }
}

/// A part of a whole in whole percent ("<1%" for a little).
fn share(part: u64, whole: u64) -> String {
    match (part * 100 + whole / 2) / whole.max(1) {
        0 => "<1%".to_string(),
        p => format!("{p}%"),
    }
}

/// "a, b and c".
fn and_list(v: &[String]) -> String {
    match v {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A time in seconds since 1970 as UTC: "2026-12-01T19:50:00".
fn utc(secs: i64) -> String {
    let (y, mo, d, h, mi, s) = crate::times::civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}")
}

/// A time of fewer's periods (YYYY-MM-DD[THH:MM[:SS]]) with its seconds and its Z.
fn with_z(t: &str) -> String {
    match t.len() {
        10 => format!("{t}T00:00:00Z"),
        16 => format!("{t}:00Z"),
        _ => format!("{t}Z"),
    }
}

/// Whether Fewer is on now, as the token card reads it from the config (its last period has no end).
fn fewer_on(cfg: &[(String, String)]) -> bool {
    crate::tokens::periods_of(cfg).last().is_some_and(|(_, off)| off.is_none())
}

/// A smaller start not on yet: the skills in Claude Code's folder not listed by name only (none
/// set for them in settings.json), and their descriptions' tokens (bytes/4); None when there is
/// nothing to save.
fn start_left(places: &Places) -> Option<(Vec<String>, u64)> {
    let file = crate::savers::settings_file(places).ok()?;
    let (_, now) = crate::savers::read(&file).ok()?;
    let skills = crate::savers::start_skills(file.parent()?);
    let names = crate::savers::start_plan(&now, &skills);
    let tokens = skills.iter().filter(|s| names.contains(&s.name)).map(|s| s.description as u64).sum::<u64>() / 4;
    (!names.is_empty() && tokens > 0).then_some((names, tokens))
}

/// The switches of Fewer's features that keep no record, on, each with its estimate where the
/// chats show it was used (`ahead`: read-ahead is not turned off), in the map's order; the summary
/// says "about" and "estimated" for each.
fn estimates(chats: &[(String, Vec<PathBuf>)], since: &str, cutoff: SystemTime, ahead: bool) -> Vec<Switch> {
    let e = est_chats(chats, since, cutoff);
    let (lean, helpers) = lean_helpers(chats, since, cutoff);
    let (carried, clears) = carry_over(&e.cards, chats, cutoff);
    let one = |k: usize, n: u64| {
        let mut v = [0u64; 8];
        v[k] = n;
        v
    };
    [
        ("whole-files", rounded(&e.whole), format!("{} of long or repeating files", words(e.whole_n, "fewer read"))),
        ("read-ahead", if ahead { rounded(&e.ahead) } else { [0; 8] }, format!("{} answered with what it read ahead", words(e.ahead_n, "message"))),
        ("web-short", rounded(&e.web), words(e.web_n, "fewer web answer")),
        ("lean-helpers", one(HELP, lean_saved(lean)), format!("{} run as fewer-worker", words(helpers, "helper"))),
        ("carry-over", one(READ, carried), format!("{} with Fewer's handoff", words(clears, "/clear"))),
    ]
    .into_iter()
    .filter(|(_, effect, _)| effect.iter().any(|&x| x > 0))
    .map(|(id, effect, what)| {
        let n: u64 = effect.iter().sum();
        Switch { id, on: true, by: "fewer", effect, detail: format!("about {} token{}, estimated from {what}", human(n), if n == 1 { "" } else { "s" }) }
    })
    .collect()
}

/// The map of the last `days` days: the chats counted, fewer's own runs, the switches.
pub fn analyze(home: &Path, places: &Places, days: u64, now_secs: i64) -> Map {
    let start = now_secs - days as i64 * 86_400;
    let since = utc(start);
    let cfg = config::read(home);
    let periods = crate::tokens::periods_of(&cfg);
    let on = fewer_on(&cfg);
    // (Claude Code's chats are read while Fewer saves them, as for the token card)
    let reading = crate::sessions::agents_on(&cfg, &mut Vec::new()).contains(&"claude");
    let chats = if reading { crate::sessions::claude_chats(places) } else { Vec::new() };
    let runs = Runs::read(home);
    let cutoff = UNIX_EPOCH + Duration::from_secs(start.max(0) as u64);
    // (fewer's own runs, and the chats Claude Code kept of them: Fewer's agents' work)
    let own_text = std::fs::read(home.join("helpers.jsonl")).unwrap_or_default();
    let own = own_sessions(&own_text);
    let mut t = count_chats(&chats, &since, cutoff, &runs, &own);
    // (the chats only fewer's store holds, as the token card counts them)
    let mut ids: HashSet<String> = chats.iter().map(|(id, _)| id.clone()).collect();
    let (stored, more) = store_chats(home, &ids, &since, start * 1000, &runs, &own);
    t.add(&stored);
    ids.extend(more);
    own_runs(&own_text, &since, &ids, &mut t);
    let mut switches = Vec::new();
    let short = rounded(&t.short);
    // (what Fewer's short outputs kept out, a switch on now; while Fewer is off, what it saved
    // before is no switch's: an off switch's tokens are what it would save, taken off the tokens
    // in the map's preview, and these were kept out already. The summary says them)
    if on && short.iter().any(|&x| x > 0) {
        switches.push(Switch { id: "short-output", on: true, by: "fewer", effect: short, detail: words(t.shortened, "output") });
    }
    // (what Fewer's features that keep no record saved, estimated: while Fewer is on, each where
    // the chats show it was used; read-ahead while `ahead = off` does not turn it off)
    if on {
        switches.extend(estimates(&chats, &since, cutoff, config::get(&cfg, "ahead") != Some("off")));
    }
    let long = rounded(&t.long);
    if !crate::tokens::plugin_installed(places.claude.as_ref().ok().map(PathBuf::as_path)) && long.iter().any(|&x| x > 0) {
        let detail = format!("{} re-read over {} tokens a reply", words(t.long_chats, "chat"), human(LONG));
        switches.push(Switch { id: "clear-reminder", on: false, by: "fewer", effect: long, detail });
    }
    // (a smaller start comes with Fewer: while Fewer is off, `fewer on` brings it, and its record
    // alone would read as Fewer on already to `fewer on` and install)
    if on
        && t.replies > 0
        && let Some((names, tokens)) = start_left(places)
    {
        let effect = rounded(&t.share.map(|x| x * tokens as f64));
        if effect.iter().any(|&x| x > 0) {
            let detail = format!("{} listed by name only", words(names.len() as u64, "skill"));
            switches.push(Switch { id: "smaller-start", on: false, by: "fewer", effect, detail });
        }
    }
    let off_saved = (!on && !periods.is_empty()).then(|| short.iter().sum());
    Map { made: format!("{}Z", utc(now_secs)), days, t, fewer_since: periods.first().map(|(s, _)| with_z(s)), switches, not_read: !reading, off_saved }
}

// ---------------------------------------------------------------------------- the page

/// The page: the template with the map's data in its one data element. The data is numbers, ids
/// and times only; a '<' in it is written \u003c all the same, so that nothing in it can ever
/// end the element.
pub fn page_text(data: &str) -> String {
    let data = data.replace('<', "\\u003c");
    let Some(at) = TEMPLATE.find(DATA_OPEN).map(|a| a + DATA_OPEN.len()) else {
        return format!("{TEMPLATE}{DATA_OPEN}{data}{DATA_CLOSE}");
    };
    let end = TEMPLATE[at..].find(DATA_CLOSE).map_or(TEMPLATE.len(), |e| at + e);
    format!("{}{data}{}", &TEMPLATE[..at], &TEMPLATE[end..])
}

/// The page written to the store (map/index.html), whole, then put in place; its path.
fn write_page(home: &Path, data: &str) -> Result<PathBuf, String> {
    let dir = home.join(PAGE_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let p = dir.join("index.html");
    crate::store::write_atomic(&p, page_text(data).as_bytes()).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(p)
}

/// The line `fewer install` ends with (install::map_line): the map of the last DAYS days, made in a
/// thread of its own and waited for `wait` at most. Done in time with MIN_CHATS chats or more: its
/// page written and named; fewer chats: how many so far; not done in time: the command alone.
/// Nothing is opened and nothing asked.
pub fn install_line(home: &Path, places: &Places, wait: Duration) -> String {
    let (tx, rx) = std::sync::mpsc::channel();
    let (home, places) = (home.to_path_buf(), places.clone());
    let now = crate::times::now_ms().div_euclid(1000);
    std::thread::spawn(move || {
        let map = analyze(&home, &places, DAYS, now);
        let page = (map.t.chats >= MIN_CHATS).then(|| write_page(&home, &map.json().to_string()));
        let _ = tx.send((map.t.chats, page));
    });
    install_words(rx.recv_timeout(wait).ok())
}

/// The install line's words: the chats counted in time and the page written (None: fewer than
/// MIN_CHATS chats, no page); None: not done in time.
fn install_words(done: Option<(u64, Option<Result<PathBuf, String>>)>) -> String {
    match done {
        Some((_, Some(Ok(p)))) => format!("Your Fewer map: {} (fewer analyze shows it again)", p.display()),
        Some((n, None)) => format!("Your Fewer map: fewer analyze (after {MIN_CHATS} chats; {n} so far)"),
        // (the page could not be written: fewer analyze says why)
        Some((_, Some(Err(_)))) => "Your Fewer map: fewer analyze".to_string(),
        None => format!("Your Fewer map: fewer analyze (after {MIN_CHATS} chats)"),
    }
}

/// Whether there is a screen to open a page on: not over SSH (unless Linux names a display), on
/// Linux only with a display.
fn display() -> bool {
    let set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    let named = set("DISPLAY") || set("WAYLAND_DISPLAY");
    if cfg!(any(target_os = "macos", windows)) { !(set("SSH_CONNECTION") || set("SSH_TTY")) } else { named }
}

/// The page opened in the browser: with FEWER_OPEN_BIN when it is set (the checks' own), else the
/// system's (macOS open, Linux xdg-open, Windows explorer: no shell reads the path, so a '&' or a
/// '%' in it is only a name), never in development or with no display; whether one was started
/// (never waited for).
fn open_page(p: &Path) -> bool {
    let mut c = match std::env::var_os("FEWER_OPEN_BIN").filter(|v| !v.is_empty()) {
        Some(bin) => std::process::Command::new(bin),
        None if crate::defaults::dev() || !display() => return false,
        None if cfg!(target_os = "macos") => std::process::Command::new("open"),
        None if cfg!(windows) => std::process::Command::new("explorer"),
        None => std::process::Command::new("xdg-open"),
    };
    c.arg(p).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    c.spawn().is_ok()
}

// ---------------------------------------------------------------------------- switches turned on

/// A smaller start turned on as install turns it on (savers.rs): the skills listed by name only
/// in Claude Code's settings.json (a copy of the file kept first), and what fewer put there
/// added to its record (savers.start), so `fewer off` takes it back. The skills listed, and the
/// copy.
fn smaller_start_on(home: &Path, places: &Places) -> Result<(usize, Option<PathBuf>), String> {
    // (only while Fewer is on: its record alone would read as Fewer on already to `fewer on` and
    // install, which bring a smaller start with them)
    if !fewer_on(&config::read(home)) {
        return Err("Fewer is off, and fewer on turns it on with it".to_string());
    }
    let file = crate::savers::settings_file(places)?;
    let dir = file.parent().ok_or("Claude Code's settings have no folder")?;
    let (was, now) = crate::savers::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let names = crate::savers::start_plan(&now, &crate::savers::start_skills(dir));
    if names.is_empty() {
        return Ok((0, None));
    }
    let mut after = now.clone();
    let record = crate::savers::add_start(&mut after, &names).map_err(|e| format!("{}: {e}", file.display()))?;
    let copy = crate::savers::write(&file, was.as_deref(), &after).map_err(|e| format!("{}: {e}", file.display()))?;
    let old = config::get(&config::read(home), "savers.start").unwrap_or("").to_string();
    let merged = if old.is_empty() { record } else { format!("{old},{record}") };
    config::set(home, "savers.start", &merged).map_err(|e| e.to_string())?;
    Ok((names.len(), copy))
}

/// One yes or no, asked in the terminal (no: anything but y or yes).
fn yes(question: &str) -> bool {
    print!("{question} [y/N] ");
    let _ = std::io::stdout().flush();
    let mut a = String::new();
    let _ = std::io::stdin().lock().read_line(&mut a);
    matches!(a.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/// In a terminal, each of Fewer's switches that is off and applies, asked about once and turned
/// on at yes: the smaller start here; the reminder to /clear by Fewer's plugin, added in a chat.
/// Whether the map changed.
fn ask_switches(home: &Path, places: &Places, map: &mut Map) -> bool {
    let mut changed = false;
    let ids: Vec<(&'static str, u64, String)> = map.switches.iter().filter(|s| !s.on && s.by == "fewer").map(|s| (s.id, s.total(), s.detail.clone())).collect();
    for (id, tokens, detail) in ids {
        match id {
            "smaller-start" => {
                if !yes(&format!("Turn on a smaller start? {detail} (each still works), about {} fewer tokens in {} days.", human(tokens), map.days)) {
                    continue;
                }
                match smaller_start_on(home, places) {
                    Ok((n, copy)) if n > 0 => {
                        let copy = copy.map(|c| format!(" (a copy of the file before: {})", c.display())).unwrap_or_default();
                        println!("✓ A smaller start is on for new chats: {} listed by name only{copy}. fewer off takes it back.", words(n as u64, "skill"));
                        map.switches.retain(|s| s.id != "smaller-start");
                        changed = true;
                    }
                    Ok(_) => println!("A smaller start is on already."),
                    Err(e) => println!("A smaller start is not on: {e}"),
                }
            }
            "clear-reminder" if yes(&format!("Show you when a long chat should /clear? Fewer's plugin shows it above the prompt, about {} fewer tokens in {} days.", human(tokens), map.days)) => {
                println!("Type these two in a Claude Code chat:\n  {}\n  {}", PLUGIN_ADD[0], PLUGIN_ADD[1]);
            }
            _ => {}
        }
    }
    changed
}

pub fn cmd_analyze(args: Vec<OsString>) -> i32 {
    let (mut days, mut open, mut as_json) = (DAYS, true, false);
    let mut it = args.iter().map(|a| a.to_str());
    while let Some(a) = it.next() {
        let given = match a {
            Some("--days") => it.next().flatten(),
            Some(d) if d.starts_with("--days=") => d.strip_prefix("--days="),
            Some("--no-open") => {
                open = false;
                continue;
            }
            Some("--json") => {
                as_json = true;
                continue;
            }
            Some("-h" | "--help") => {
                println!("{USAGE}\n\n{ABOUT}");
                return 0;
            }
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        };
        match given.and_then(|d| d.parse::<u64>().ok()).filter(|d| (1..=MAX_DAYS).contains(d)) {
            Some(d) => days = d,
            None => {
                eprintln!("fewer analyze: --days takes a number of days, 1 to {MAX_DAYS}\n{USAGE}");
                return 2;
            }
        }
    }
    let home = match crate::store::home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("fewer analyze: {e}");
            return 2;
        }
    };
    let places = Places::from_env();
    let mut map = analyze(&home, &places, days, crate::times::now_ms().div_euclid(1000));
    let data = map.json().to_string();
    let page = write_page(&home, &data);
    if as_json {
        println!("{data}");
        return 0;
    }
    print!("{}", map.summary());
    let page = match page {
        Ok(p) => {
            println!("Your Fewer map: {}", p.display());
            p
        }
        Err(e) => {
            eprintln!("fewer analyze: the map's page could not be written: {e}");
            return 1;
        }
    };
    if open {
        open_page(&page);
    }
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() && ask_switches(&home, &places, &mut map) {
        let _ = write_page(&home, &map.json().to_string());
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-analyze-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn line(o: Json) -> String {
        format!("{o}\n")
    }

    /// A reply as Claude Code writes it: one line a content block, each with the reply's usage.
    fn reply(id: &str, ts: &str, side: bool, u: [u64; 4], blocks: Vec<Json>) -> String {
        let usage = Json::o(vec![("input_tokens", Json::from(u[0])), ("cache_creation_input_tokens", Json::from(u[1])), ("cache_read_input_tokens", Json::from(u[2])), ("output_tokens", Json::from(u[3]))]);
        let blocks = if blocks.is_empty() { vec![Json::o(vec![("type", "text".into()), ("text", "done".into())])] } else { blocks };
        let one = |b: Json| line(Json::o(vec![("type", "assistant".into()), ("timestamp", ts.into()), ("isSidechain", Json::Bool(side)), ("cwd", "/w/proj/sub".into()), ("message", Json::o(vec![("id", id.into()), ("model", "claude-opus-5-5".into()), ("content", Json::Arr(vec![b])), ("usage", usage.clone())]))]));
        blocks.into_iter().map(one).collect()
    }

    fn call(id: &str, name: &str, input: Json) -> Json {
        Json::o(vec![("type", "tool_use".into()), ("id", id.into()), ("name", name.into()), ("input", input)])
    }

    fn bash(id: &str, cmd: &str) -> Json {
        call(id, "Bash", Json::o(vec![("command", cmd.into())]))
    }

    fn said(ts: &str, text: &str) -> String {
        line(Json::o(vec![("type", "user".into()), ("timestamp", ts.into()), ("cwd", "/w/proj/sub".into()), ("message", Json::o(vec![("role", "user".into()), ("content", text.into())]))]))
    }

    fn result(ts: &str, tool: &str, text: &str) -> String {
        let part = Json::o(vec![("type", "tool_result".into()), ("tool_use_id", tool.into()), ("content", text.into())]);
        line(Json::o(vec![("type", "user".into()), ("timestamp", ts.into()), ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![part]))]))]))
    }

    fn compacted(ts: &str) -> String {
        line(Json::o(vec![("type", "user".into()), ("timestamp", ts.into()), ("isCompactSummary", Json::Bool(true)), ("message", Json::o(vec![("role", "user".into()), ("content", "the summary".into())]))]))
    }

    /// A chat's files written (its own transcript, then its helpers') and counted.
    fn count(name: &str, files: &[String], since: &str, runs: &Runs) -> Totals {
        let d = tmp(name);
        let paths: Vec<PathBuf> = files.iter().enumerate().map(|(k, text)| {
            let p = d.join(format!("f{k}.jsonl"));
            std::fs::write(&p, text).unwrap();
            p
        }).collect();
        let t = read_chat(&paths, since, UNIX_EPOCH, runs, false).unwrap_or_default();
        std::fs::remove_dir_all(&d).unwrap();
        t
    }

    #[test]
    fn commands_by_what_they_do() {
        let cases: &[(&str, usize)] = &[
            // tests, however they are run
            ("cargo test", TEST),
            ("cd search && cargo test --release 2>&1 | tail -20", TEST),
            ("python3 -m pytest -q tests/", TEST),
            ("npm run test:unit", TEST),
            ("npx --yes vitest run", TEST),
            ("uv run pytest -x", TEST),
            ("python3 search/checks/tokens_check.py a b c", TEST),
            ("fewer test", TEST),
            ("fewer run --short -- cargo test", TEST),
            ("go test ./...", TEST),
            ("make check", TEST),
            ("bundle exec rspec spec/a_spec.rb", TEST),
            ("cargo test > out.txt 2>&1", TEST),
            // shell commands that write files
            ("cat > src/a.py <<'EOF'\nimport os\nprint(1) > 2\ncargo test\nEOF", FIX),
            ("sed -i 's/a/b/' f.txt", FIX),
            ("echo hi >> notes.md", FIX),
            ("mkdir -p x && touch x/y", FIX),
            ("git apply p.diff", FIX),
            ("cp a b", FIX),
            ("echo x | tee out.txt", FIX),
            ("find . -name '*.tmp' | xargs rm -f", FIX),
            ("perl -pi -e 's/a/b/' f.c", FIX),
            ("{ echo a; echo b; } > notes.txt", FIX),
            ("jq '.a = 1' x.json > y.json", FIX),
            ("cat a b | sort > c", FIX),
            (": > empty.log", FIX),
            // a program's output kept in a file: a log of it, its own activity; comparisons
            ("cargo build --release > /tmp/build.log 2>&1", BUILD),
            ("./configure > config.log && make", BUILD),
            ("npm run build 2>&1 | tee build.log", BUILD),
            ("python3 gen.py | tee out.txt", BUILD),
            ("cargo build 2>&1 | grep error > errors.txt", BUILD),
            ("[[ \"$a\" > \"$b\" ]] && echo later", BUILD),
            ("if (( n > 3 )); then echo big; fi", BUILD),
            ("for ((i = 0; i < 3; i++)); do echo $i; done", BUILD),
            ("[[ -f x ]] && echo hi > x", FIX),
            ("echo '[[' > notes.txt", FIX),
            ("node build.js 2> err.txt", BUILD),
            ("node build.js 2> err.json", BUILD),
            ("ls > files.txt", SEARCH),
            // a program's output written into a file named as code or data: a file made
            ("python3 script.py > out.json", FIX),
            ("git diff > /tmp/patch.diff", FIX),
            ("python3 gen.py | tee src/gen.rs", FIX),
            ("curl -s https://example.com/data &> data.csv", FIX),
            (r"python gen.py > C:\proj\src\gen.py", FIX),
            // read-only ones: not fix
            ("sed -n '1,20p' src/a.rs", READ),
            ("cat src/a.rs", READ),
            ("head -50 log.txt 2>&1", READ),
            ("fewer read a.rs b.rs", READ),
            ("jq . data.json > /dev/null", READ),
            ("cat <<EOF\ncargo test\nrm -rf x\nEOF", READ),
            ("ls -la > /dev/null 2>&1", SEARCH),
            ("grep -rn foo src | head", SEARCH),
            ("rg -n 'fn main' src", SEARCH),
            ("git grep TODO", SEARCH),
            ("# cargo test\nls src", SEARCH),
            ("echo 'a > b' && grep -n \"x|y\" f", SEARCH),
            ("cargo build --release 2>&1 >/dev/null", BUILD),
            ("git status && git diff", BUILD),
            ("npm install", BUILD),
            ("curl -s https://example.com", BUILD),
            ("cd x", BUILD),
            ("python3 - <<'EOF'\nimport subprocess\nsubprocess.run(['rm', 'x'])\nEOF", BUILD),
            ("fewer web \"rust 1.90 release notes\"", WEB),
            ("fewer helper \"find the retry limit\"", HELP),
            ("fewer tool lines r12:1-40", READ),
            // Windows paths, read as such
            (r"C:\Users\me\.local\bin\fewer.exe read C:\proj\src\main.rs", READ),
            (r#""C:\Program Files\nodejs\npm.cmd" test"#, TEST),
            (r"python tests\test_api.py", TEST),
            (r"cd C:\proj && .\gradlew.bat test", TEST),
            (r"type C:\proj\README.md > C:\temp\out.txt", FIX),
            (r"dir C:\proj\src 2> NUL", SEARCH),
            ("Get-Content .\\src\\a.ps1 | Select-String foo", READ),
            ("echo done > $null", BUILD),
        ];
        for (cmd, want) in cases {
            assert_eq!(IDS[command_kind(cmd)], IDS[*want], "{cmd}");
        }
    }

    #[test]
    fn tools_by_what_they_do() {
        let input = Json::o(vec![("file_path", r"C:\proj\a.rs".into())]);
        for (name, want) in [("Read", READ), ("Edit", FIX), ("Write", FIX), ("MultiEdit", FIX), ("NotebookEdit", FIX), ("Grep", SEARCH), ("Glob", SEARCH), ("WebFetch", WEB), ("WebSearch", WEB), ("Agent", HELP), ("Task", HELP), ("Workflow", HELP), ("TodoWrite", CHAT), ("mcp__fewer__lines", READ), ("mcp__fewer__search", SEARCH), ("mcp__other__query", BUILD)] {
            assert_eq!(IDS[tool_kind(name, Some(&input))], IDS[want], "{name}");
        }
    }

    #[test]
    fn a_reply_with_two_calls_splits_its_tokens() {
        let since = "2026-11-01T00:00:00";
        let main = [
            said("2026-11-25T10:00:00Z", "run the tests and read the parser"),
            // (one reply, three lines: its text and its two calls; its usage counted once)
            reply("m1", "2026-11-25T10:00:05Z", false, [3, 1000, 20000, 500], vec![Json::o(vec![("type", "text".into()), ("text", "ok".into())]), bash("t1", "cargo test"), call("t2", "Read", Json::o(vec![("file_path", "/w/proj/src/a.rs".into())]))]),
            result("2026-11-25T10:00:30Z", "t1", "test result: ok"),
            result("2026-11-25T10:00:31Z", "t2", "fn main() {}"),
            reply("m2", "2026-11-25T10:01:00Z", false, [2, 300, 21500, 40], vec![]),
            // (before the window: left out)
            reply("m0", "2026-10-01T10:00:00Z", false, [9, 9, 9, 9], vec![bash("t0", "cargo build")]),
        ]
        .concat();
        let t = count("split", &[main], since, &Runs::default());
        let m1 = 3 + 1000 + 20000 + 500;
        let m2 = 2 + 300 + 21500 + 40;
        assert_eq!(t.total(), m1 + m2);
        assert_eq!((t.tokens[TEST], t.tokens[READ], t.tokens[CHAT], t.tokens[BUILD]), (m1 / 2 + 1, m1 / 2, m2, 0));
        assert_eq!((t.count[TEST], t.count[READ], t.count[CHAT]), (1, 1, 1));
        assert_eq!((t.chats, t.messages, t.replies), (1, 1, 2));
        assert_eq!(t.share[TEST], 0.5);
    }

    #[test]
    fn helpers_and_workflows_agents_count_to_help() {
        let since = "2026-11-01T00:00:00";
        let main = [said("2026-11-25T10:00:00Z", "look into it"), reply("m1", "2026-11-25T10:00:05Z", false, [1, 100, 0, 10], vec![call("a1", "Agent", Json::o(vec![("prompt", "x".into())])), call("w1", "Workflow", Json::o(vec![("script", "y".into())]))])].concat();
        // the Agent tool's helper and a workflow's agent: their calls are theirs, all of it help;
        // a reply the chat's own file has too, once
        let helper = [reply("h1", "2026-11-25T10:00:10Z", true, [5, 2000, 0, 50], vec![bash("t1", "cargo test"), call("t2", "Edit", Json::o(vec![]))]), reply("m1", "2026-11-25T10:00:05Z", true, [1, 100, 0, 10], vec![])].concat();
        let flow = reply("f1", "2026-11-25T10:00:20Z", true, [7, 3000, 100, 70], vec![call("t3", "Read", Json::o(vec![]))]);
        let t = count("help", &[main, helper, flow], since, &Runs::default());
        assert_eq!(t.tokens[HELP], 111 + 2055 + 3177);
        assert_eq!(t.total(), 111 + 2055 + 3177);
        assert_eq!((t.count[HELP], t.count[TEST], t.count[FIX], t.count[READ]), (2, 0, 0, 0));
        assert_eq!(t.replies, 3);
    }

    #[test]
    fn outputs_fewer_shortened_and_what_they_kept_out() {
        let since = "2026-11-01T00:00:00";
        let mut m = HashMap::new();
        m.insert(12u64, (40_000u64, Some(307u64)));
        m.insert(13u64, (90_000u64, Some(5u64)));
        m.insert(14u64, (40u64, Some(1u64)));
        let runs = Runs { projects: vec![("proj-1a2b".to_string(), "/w/proj".to_string(), m)] };
        let view = "cargo test: exit 101 after 41 s; 307 lines saved as r12\nproblems: 1 line\n  12 error[E0308]: mismatched types";
        let wrong = "make: exit 2 after 1 s; 9 lines saved as r13";
        let small = "ls: exit 0 after 0.0 s; 1 line saved as r14, all shown:\nsrc";
        let main = [
            said("2026-11-25T10:00:00Z", "fix the test"),
            reply("m1", "2026-11-25T10:00:05Z", false, [1, 10, 0, 1], vec![bash("t1", "fewer run --short -- cargo test"), bash("t2", "make"), bash("t3", "fewer run --short -- ls")]),
            result("2026-11-25T10:00:30Z", "t1", view),
            // (a view whose lines are not the run's: not that run)
            result("2026-11-25T10:00:31Z", "t2", wrong),
            // (an output no longer than its view: nothing kept out, not counted)
            result("2026-11-25T10:00:32Z", "t3", small),
            reply("m2", "2026-11-25T10:01:00Z", false, [1, 10, 0, 1], vec![]),
            reply("m3", "2026-11-25T10:02:00Z", false, [1, 10, 0, 1], vec![]),
            // (a reply 5,000 tokens short of its window: no more than that)
            reply("m4", "2026-11-25T10:03:00Z", false, [1, 10, 194_989, 1], vec![]),
            // (compacted: not read again after this)
            compacted("2026-11-25T10:04:00Z"),
            reply("m5", "2026-11-25T10:05:00Z", false, [1, 10, 0, 1], vec![]),
        ]
        .concat();
        let t = count("short", &[main], since, &runs);
        // (of the 40,000 bytes, Claude Code would have kept 30,000 characters)
        let kept = (30_000 - view.len()) as f64 / 4.0;
        assert!(kept > 5_000.0);
        assert!((t.short[TEST] - (kept * 2.0 + 5_000.0)).abs() < 1e-6, "{:?}", t.short);
        assert!((t.short.iter().sum::<f64>() - (kept * 2.0 + 5_000.0)).abs() < 1e-6, "{:?}", t.short);
        assert_eq!(t.shortened, 1);
        // (kept out of the chat's own replies: the main agent's)
        assert!((t.agent_short[MAIN] - (kept * 2.0 + 5_000.0)).abs() < 1e-6 && t.agent_short[1..].iter().all(|&x| x == 0.0), "{:?}", t.agent_short);
        // (a chat past 200K: a window of 1M)
        let big = [
            reply("b1", "2026-11-25T10:00:05Z", false, [1, 10, 300_000, 1], vec![bash("t1", "fewer run --short -- cargo test")]),
            result("2026-11-25T10:00:30Z", "t1", view),
            reply("b2", "2026-11-25T10:01:00Z", false, [1, 10, 310_000, 1], vec![]),
        ]
        .concat();
        assert_eq!(count("short-1m", &[big], since, &runs).short[TEST], kept);
    }

    #[test]
    fn views_name_their_runs() {
        assert_eq!(views("cargo test: exit 101 after 41 s; 307 lines saved as r12\nproblems: 1"), [(None, 12, 307)]);
        assert_eq!(views("ls: exit 0 after 0.0 s; 2 lines saved as r3, all shown:\na\nb"), [(None, 3, 2)]);
        assert_eq!(views("x: exit 0; 1 line saved as fewer-3fa2/r7, all shown:"), [(Some("fewer-3fa2".to_string()), 7, 1)]);
        assert_eq!(views("big: exit 0 after 9 s; 1,234 lines saved as r5"), [(None, 5, 1234)]);
        assert!(views("the report was saved as r12 yesterday").is_empty());
        assert!(views("x; 3 lines saved as r1x").is_empty());
    }

    #[test]
    fn folders_inside_a_project() {
        assert!(within("/w/proj/sub", "/w/proj"));
        assert!(within("/w/proj", "/w/proj/"));
        assert!(!within("/w/project", "/w/proj"));
        assert!(within(r"C:\Users\Me\proj\src", r"c:\users\me\proj"));
        assert!(!within(r"C:\Users\Me\projX", r"C:\Users\Me\proj"));
        assert!(!within("/w", ""));
    }

    #[test]
    fn fewers_own_runs_count_by_kind() {
        let text = [
            r#"{"time":"2026-11-25T10:00:00","kind":"helper","turns":3,"tokens":12000,"output":500,"session":"h-1","parent":"p"}"#,
            r#"{"time":"2026-11-25T10:01:00","kind":"web","turns":2,"tokens":9000,"output":300}"#,
            r#"{"time":"2026-11-25T10:02:00","kind":"look","turns":1,"tokens":7000,"output":200}"#,
            r#"{"time":"2026-10-01T10:00:00","kind":"helper","turns":9,"tokens":99999,"output":9}"#,
            r#"{"time":"2026-11-25T10:03:00","kind":"helper","turns":5,"tokens":5000,"output":1,"session":"chat-1"}"#,
            "not json",
        ]
        .join("\n");
        let mut t = Totals::default();
        own_runs(text.as_bytes(), "2026-11-01T00:00:00", &HashSet::from(["chat-1".to_string()]), &mut t);
        assert_eq!((t.tokens[HELP], t.tokens[WEB], t.tokens[READ], t.replies), (12_500, 9_300, 7_200, 6));
    }

    #[test]
    fn the_page_holds_the_data_and_nothing_else() {
        let data = r#"{"v":1,"tokens":5,"x":"</script><b>x</b><!--"}"#;
        let page = page_text(data);
        let at = page.find(DATA_OPEN).unwrap() + DATA_OPEN.len();
        let end = at + page[at..].find(DATA_CLOSE).unwrap();
        assert_eq!(&page[at..end], r#"{"v":1,"tokens":5,"x":"\u003c/script>\u003cb>x\u003c/b>\u003c!--"}"#);
        assert_eq!(json::parse(&page.as_bytes()[at..end]).unwrap(), json::parse(data.as_bytes()).unwrap());
        // the rest is the template's own
        let t_at = TEMPLATE.find(DATA_OPEN).unwrap() + DATA_OPEN.len();
        let t_end = t_at + TEMPLATE[t_at..].find(DATA_CLOSE).unwrap();
        assert_eq!((&page[..at], &page[end..]), (&TEMPLATE[..t_at], &TEMPLATE[t_end..]));
        assert_eq!(page.matches("</script>").count(), TEMPLATE.matches("</script>").count());
        assert_eq!(TEMPLATE.matches(DATA_OPEN).count(), 1);
    }

    fn sample() -> Map {
        let mut t = Totals { chats: 12, messages: 337, replies: 2190, ..Totals::default() };
        t.tokens = [38_400_000, 30_200_000, 27_500_000, 22_100_000, 11_600_000, 11_000_000, 7_600_000, 5_200_000];
        t.count = [412, 318, 1036, 480, 392, 131, 7, 18];
        let switches = vec![
            Switch { id: "short-output", on: true, by: "fewer", effect: [18_900_000, 0, 0, 0, 0, 5_200_000, 0, 0], detail: "41 outputs".into() },
            Switch { id: "clear-reminder", on: false, by: "fewer", effect: [9_600_000, 8_100_000, 0, 0, 0, 0, 0, 0], detail: "3 chats re-read over 150K tokens a reply".into() },
        ];
        Map { made: "2026-12-01T19:50:00Z".into(), days: 30, t, fewer_since: Some("2026-11-28T15:09:00Z".into()), switches, not_read: false, off_saved: None }
    }

    #[test]
    fn the_data_is_the_contracts() {
        let j = sample().json();
        let keys: Vec<&str> = j.obj().unwrap().iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["v", "made", "days", "tokens", "chats", "messages", "replies", "fewerSince", "activities", "switches", "estimate", "agents"]);
        let agents = j.get("agents").unwrap();
        assert_eq!(agents.obj().unwrap().iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["peak", "kinds"]);
        assert_eq!(agents.get("kinds").and_then(Json::arr).unwrap().iter().map(|k| k.get("id").and_then(Json::str).unwrap()).collect::<Vec<_>>(), KINDS);
        let acts = j.get("activities").and_then(Json::arr).unwrap();
        assert_eq!(acts.iter().map(|a| a.get("id").and_then(Json::str).unwrap()).collect::<Vec<_>>(), IDS);
        let sum: i64 = acts.iter().map(|a| a.get("tokens").and_then(Json::int).unwrap()).sum();
        assert_eq!(Some(sum), j.get("tokens").and_then(Json::int));
        // what was saved: the switches on, by activity
        assert_eq!(acts[0].get("saved").and_then(Json::int), Some(18_900_000));
        assert_eq!(acts[1].get("saved").and_then(Json::int), Some(0));
        assert_eq!(j.get("switches").unwrap().to_string(), r#"[{"id":"short-output","on":true,"by":"fewer","effect":{"test":18900000,"build":5200000}},{"id":"clear-reminder","on":false,"by":"fewer","effect":{"test":9600000,"fix":8100000}}]"#);
        assert_eq!(j.get("estimate"), Some(&Json::Bool(true)));
        let none = Map { switches: Vec::new(), fewer_since: None, ..sample() };
        assert_eq!((none.json().get("estimate"), none.json().get("fewerSince")), (Some(&Json::Bool(false)), Some(&Json::Null)));
    }

    #[test]
    fn the_summary_in_plain_words() {
        let s = sample().summary();
        assert_eq!(
            s,
            "Your Claude Code chats of the last 30 days, on this computer:\n  153.6M tokens Claude read and wrote: 12 chats, 337 messages, 2,190 replies\n  Most went to running tests 25% (38.4M), changing files 20% (30.2M), reading files 18% (27.5M) and answering in words 14% (22.1M)\n  Fewer saved about 24.1M tokens: shorter command output (41 outputs)\n  Could save more:\n    a reminder to /clear a long chat (Fewer's plugin): about 17.7M tokens in 30 days (3 chats re-read over 150K tokens a reply)\n"
        );
        let few = Map { t: Totals { chats: 3, ..sample().t }, ..sample() };
        assert!(few.summary().contains("\n  The map says more after 10 chats: 3 chats so far.\n"), "{}", few.summary());
        let none = Map { t: Totals::default(), switches: Vec::new(), ..sample() };
        assert!(none.summary().ends_with("The map says more after 10 chats: 0 chats so far.\n  No tokens to count yet.\n"), "{}", none.summary());
        // Fewer off now: what it saved while it was on, said once, and how to turn it on
        let off = Map { switches: sample().switches[1..].to_vec(), off_saved: Some(9_982), ..sample() };
        let s = off.summary();
        assert!(!s.contains("Fewer saved") && !s.contains("((") && s.contains("\n  Fewer is off now. While it was on, it saved about 9,982 tokens (shorter command output). fewer on turns it on again.\n"), "{s}");
        assert!(Map { off_saved: Some(0), ..off }.summary().contains("\n  Fewer is off now: fewer on turns it on again.\n"));
    }

    /// A made-up Claude Code folder and store, for the map as a whole.
    fn setup(d: &Path, long: bool) -> (PathBuf, Places) {
        let (home, claude) = (d.join("store"), d.join("claude"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("config"), "sessions = on\nsavers.on = 2026-11-20T10:00:00\n").unwrap();
        let folder = claude.join("projects").join("-w-proj");
        std::fs::create_dir_all(&folder).unwrap();
        let context = if long { [1, 1000, 199_000, 10] } else { [1, 1000, 9_000, 10] };
        let chat = [said("2026-11-25T10:00:00Z", "go"), reply("m1", "2026-11-25T10:00:05Z", false, context, vec![bash("t1", "cargo test")])].concat();
        std::fs::write(folder.join("11111111-2222-4333-8444-555555555555.jsonl"), chat).unwrap();
        let skill = claude.join("skills").join("deploy");
        std::fs::create_dir_all(&skill).unwrap();
        std::fs::write(skill.join("SKILL.md"), format!("---\nname: deploy\ndescription: {}\n---\nship it\n", "d".repeat(400))).unwrap();
        let c = claude.clone();
        let places = Places::with(&move |k: &str| (k == "FEWER_CLAUDE_DIR").then(|| OsString::from(&c)));
        (home, places)
    }

    fn ids(m: &Map) -> Vec<&str> {
        m.switches.iter().map(|s| s.id).collect()
    }

    /// An Agent or Task call's result as Claude Code writes it: it names the helper started.
    fn started(ts: &str, tool: &str, agent: &str) -> String {
        let part = Json::o(vec![("type", "tool_result".into()), ("tool_use_id", tool.into()), ("content", "done".into())]);
        line(Json::o(vec![
            ("type", "user".into()),
            ("timestamp", ts.into()),
            ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![part]))])),
            ("toolUseResult", Json::o(vec![("status", "completed".into()), ("agentId", agent.into())])),
        ]))
    }

    fn agent_call(id: &str, tool: &str, ty: Option<&str>) -> Json {
        let mut input = vec![("prompt", Json::from("look"))];
        input.extend(ty.map(|t| ("subagent_type", Json::from(t))));
        call(id, tool, Json::o(input))
    }

    #[test]
    fn agents_by_kind_and_at_once() {
        // made-up chats in Claude Code's own layout (2.1.332: <session>/subagents/agent-<id>.jsonl
        // and .meta.json beside it, a workflow's under subagents/workflows/<run>/)
        let now = crate::times::days_from_civil(2026, 12, 1) * 86_400 + 12 * 3600;
        let d = tmp("agents");
        let (home, claude) = (d.join("store"), d.join("claude"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join("config"), "sessions = on\nsavers.on = 2026-11-20T10:00:00\n").unwrap();
        let folder = claude.join("projects").join("-w-proj");
        let (sid, sid2, sid3) = ("11111111-2222-4333-8444-555555555555", "22222222-2222-4333-8444-555555555555", "33333333-2222-4333-8444-555555555555");
        let put = |rel: &str, text: &str| {
            let p = folder.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        let at = |hms: &str| format!("2026-11-25T{hms}.000Z");
        // the chat: six helpers started, a workflow, then words; a new message an hour later
        let calls = vec![agent_call("a1", "Agent", Some("Explore")), agent_call("a2", "Agent", Some("code-reviewer")), agent_call("a4", "Task", Some("my-deployer")), agent_call("a5", "Agent", Some("fewer-worker")), agent_call("a6", "Agent", None), call("wf", "Workflow", Json::o(vec![("script", "x".into())]))];
        let main = [
            said(&at("10:00:00"), "go"),
            reply("m1", &at("10:00:05"), false, [1, 100, 1000, 10], calls),
            started(&at("10:01:01"), "a2", "r2"),
            started(&at("10:01:02"), "a4", "o4"),
            started(&at("10:01:03"), "a5", "f5"),
            reply("m2", &at("10:03:00"), false, [1, 100, 2000, 10], vec![]),
            said(&at("11:00:00"), "again"),
            reply("m3", &at("11:00:05"), false, [1, 100, 3000, 10], vec![]),
        ]
        .concat();
        put(&format!("{sid}.jsonl"), &main);
        let sub = |name: &str| format!("{sid}/subagents/{name}");
        // Explore by its .meta.json; a code reviewer and a fewer-worker by the call that started
        // them (no .meta.json); the person's own type by its .meta.json; a helper no call names,
        // by the type its lines name
        put(&sub("agent-e1.jsonl"), &[reply("e1a", &at("10:00:10"), true, [5, 0, 500, 5], vec![]), reply("e1b", &at("10:01:00"), true, [5, 0, 600, 5], vec![])].concat());
        put(&sub("agent-e1.meta.json"), r#"{"agentType":"Explore","isBuiltIn":true,"toolUseId":"a1"}"#);
        put(&sub("agent-r2.jsonl"), &reply("r2a", &at("10:00:20"), true, [7, 0, 700, 7], vec![]));
        put(&sub("agent-o4.jsonl"), &reply("o4a", &at("10:00:30"), true, [3, 0, 300, 3], vec![]));
        put(&sub("agent-o4.meta.json"), r#"{"agentType":"my-deployer","isBuiltIn":false}"#);
        put(&sub("agent-f5.jsonl"), &reply("f5a", &at("10:00:40"), true, [4, 0, 400, 4], vec![]));
        put(&sub("agent-g6.jsonl"), &reply("g6a", &at("10:00:50"), true, [6, 0, 600, 6], vec![]).replace(r#""isSidechain":true"#, r#""isSidechain":true,"attributionAgent":"general-purpose""#));
        // a workflow's two agents (one of Fewer's lean type: a workflow's all the same), at once
        put(&sub("workflows/wf_1/agent-w1.jsonl"), &[reply("w1a", &at("10:01:00"), true, [8, 0, 800, 8], vec![]), reply("w1b", &at("10:02:00"), true, [8, 0, 900, 8], vec![])].concat());
        put(&sub("workflows/wf_1/agent-w1.meta.json"), r#"{"agentType":"workflow-subagent","inWorkflowRun":true}"#);
        put(&sub("workflows/wf_1/agent-w2.jsonl"), &reply("w2a", &at("10:01:45"), true, [9, 0, 900, 9], vec![]));
        put(&sub("workflows/wf_1/agent-w2.meta.json"), r#"{"agentType":"fewer-worker","inWorkflowRun":true}"#);
        // another chat at the same time; a chat Claude Code kept of a fewer helper run (Fewer's)
        put(&format!("{sid2}.jsonl"), &[said(&at("10:01:40"), "and this"), reply("n1", &at("10:01:45"), false, [2, 200, 2000, 20], vec![])].concat());
        put(&format!("{sid3}.jsonl"), &[said(&at("09:00:00"), "the helper's job"), reply("s1", &at("09:00:05"), false, [9, 0, 900, 9], vec![])].concat());
        let own = [
            format!(r#"{{"time":"2026-11-25T09:00:30","kind":"helper","turns":1,"tokens":918,"output":9,"session":"{sid3}","parent":"{sid}"}}"#),
            r#"{"time":"2026-11-25T10:01:45","kind":"web","turns":1,"tokens":1000,"output":10}"#.to_string(),
        ];
        std::fs::write(home.join("helpers.jsonl"), own.join("\n")).unwrap();
        let c = claude.clone();
        let places = Places::with(&move |k: &str| (k == "FEWER_CLAUDE_DIR").then(|| OsString::from(&c)));
        let m = analyze(&home, &places, 30, now);
        let main = 1111 + 2111 + 3111 + 2222;
        // (the fewer-worker a Claude Code helper: general; Fewer's own, its helpers.jsonl runs)
        assert_eq!(m.t.agent_tokens, [main, 816 + 916 + 918, 510 + 610, 714, 612 + 408, 918 + 1010, 306]);
        assert_eq!(m.t.agent_tokens.iter().sum::<u64>(), m.t.total());
        assert_eq!(m.t.agent_count, [2, 2, 1, 1, 2, 2, 1]);
        // at 10:01:45: the chat (10:00:05 to 10:03:00), the workflow's two agents, the other chat
        // and the web run
        assert_eq!(at_once(&m.t.spans), 5);
        assert_eq!(
            m.json().get("agents").unwrap().to_string(),
            r#"{"peak":5,"kinds":[{"id":"main","tokens":8555,"count":2,"saved":0},{"id":"workflow","tokens":2650,"count":2,"saved":0},{"id":"explore","tokens":1120,"count":1,"saved":0},{"id":"review","tokens":714,"count":1,"saved":0},{"id":"general","tokens":1020,"count":2,"saved":0},{"id":"fewer","tokens":1928,"count":2,"saved":0},{"id":"own","tokens":306,"count":1,"saved":0}]}"#
        );
        // nothing the person named reaches the data
        assert!(!m.json().to_string().contains("my-deployer"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn helpers_replies_in_a_chats_own_file() {
        // (as fewer's saved copy of a chat holds them: each helper's lines marked isSidechain,
        // with its agentId and the type it names)
        let since = "2026-11-01T00:00:00";
        let side = |id: &str, ts: &str, agent: &str, ty: &str| reply(id, ts, true, [1, 0, 99, 0], vec![]).replace(r#""isSidechain":true"#, &format!(r#""isSidechain":true,"agentId":"{agent}","attributionAgent":"{ty}""#));
        let with_flow = [
            said("2026-11-25T10:00:00Z", "go"),
            reply("m1", "2026-11-25T10:00:05Z", false, [1, 0, 99, 0], vec![agent_call("a1", "Agent", Some("Explore")), call("wf", "Workflow", Json::o(vec![]))]),
            side("x1", "2026-11-25T10:00:06Z", "e1", "general-purpose"),
            side("x2", "2026-11-25T10:00:07Z", "w1", "fewer-worker"),
            side("x3", "2026-11-25T10:00:08Z", "w1", "fewer-worker"),
            started("2026-11-25T10:00:09Z", "a1", "e1"),
            reply("m2", "2026-11-25T10:00:10Z", false, [1, 0, 99, 0], vec![]),
        ]
        .concat();
        // the helper by the call that started it; the agent no call started: the workflow's; the
        // chat (10:00:05 to 10:00:10) at work with each of them
        let t = count("side", &[with_flow], since, &Runs::default());
        assert_eq!((t.agent_tokens, t.agent_count), ([200, 200, 100, 0, 0, 0, 0], [1, 1, 1, 0, 0, 0, 0]));
        assert_eq!(at_once(&t.spans), 2);
        // no workflow: by the type its lines name
        let plain = [said("2026-11-25T10:00:00Z", "go"), reply("m1", "2026-11-25T10:00:05Z", false, [1, 0, 99, 0], vec![]), side("x2", "2026-11-25T10:00:07Z", "f1", "fewer-worker")].concat();
        let t = count("side-plain", &[plain], since, &Runs::default());
        assert_eq!((t.agent_tokens, t.agent_count), ([100, 0, 0, 0, 100, 0, 0], [1, 0, 0, 0, 1, 0, 0]));
    }

    #[test]
    fn the_install_line() {
        assert_eq!(install_words(Some((12, Some(Ok(PathBuf::from("/s/map/index.html")))))), "Your Fewer map: /s/map/index.html (fewer analyze shows it again)");
        assert_eq!(install_words(Some((3, None))), "Your Fewer map: fewer analyze (after 10 chats; 3 so far)");
        assert_eq!(install_words(None), "Your Fewer map: fewer analyze (after 10 chats)");
        assert_eq!(install_words(Some((12, Some(Err("no room".into()))))), "Your Fewer map: fewer analyze");
        // (nothing to wait for: the command alone, never a wait past it)
        let d = tmp("install-line");
        let started = std::time::Instant::now();
        let places = Places::with(&|_: &str| None);
        let line = install_line(&d, &places, Duration::ZERO);
        assert!(line.starts_with("Your Fewer map: fewer analyze (after 10 chats") && started.elapsed() < Duration::from_secs(2), "{line}");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn agent_types_and_their_kinds() {
        let cases: &[(&str, Option<bool>, usize)] = &[
            ("workflow-subagent", None, WORKFLOW),
            ("Explore", Some(true), EXPLORE),
            ("general-purpose", None, GENERAL),
            ("", None, GENERAL),
            ("Plan", Some(true), GENERAL),
            ("code-reviewer", None, REVIEW),
            ("pr-review-toolkit:code-reviewer", Some(false), REVIEW),
            ("feature-dev:code-explorer", Some(false), GENERAL),
            ("fewer-worker", Some(false), GENERAL),
            ("my-deployer", Some(false), OWN),
            ("my-deployer", None, OWN),
            ("my-reviewer", Some(false), OWN),
        ];
        for &(ty, built_in, want) in cases {
            assert_eq!(KINDS[agent_kind(ty, built_in)], KINDS[want], "{ty} {built_in:?}");
        }
        // a workflow's agent by its folder, whatever its type
        let h = Helper { workflow: true, ty: Some("fewer-worker".into()), ..Helper::default() };
        assert_eq!(h.kind(&HashMap::new(), &HashMap::new(), None), WORKFLOW);
        assert!(Helper::of(Path::new("/c/projects/-w/s/subagents/workflows/wf_1/agent-a1.jsonl")).workflow);
        assert_eq!(Helper::of(Path::new("/c/projects/-w/s/subagents/agent-a9.jsonl")), Helper { id: "a9".into(), ..Helper::default() });
    }

    #[test]
    fn stretches_of_work_and_the_most_at_once() {
        assert_eq!(seconds("2026-11-25T10:00:05.123Z"), Some(crate::times::days_from_civil(2026, 11, 25) * 86_400 + 36_005));
        assert_eq!(seconds("2026-11-25T10:00:05"), seconds("2026-11-25T10:00:05Z"));
        assert_eq!(seconds("yesterday"), None);
        let mut s = Vec::new();
        // a pause of more than PAUSE, and a message the person sent: new stretches
        stretches(vec![(100, true), (160, false), (100 + 60 + PAUSE + 1, false), (2000, true), (2001, false)], &mut s);
        assert_eq!(s, [(100, 160), (761, 761), (2000, 2001)]);
        // one agent, replies in one second (the first after a message, or a message in the
        // second its last reply came): one stretch, one at once
        for times in [vec![(5, true), (5, false)], vec![(5, false), (5, true)], vec![(0, true), (5, false), (5, true), (9, false)]] {
            let mut s = Vec::new();
            stretches(times, &mut s);
            assert_eq!((s.len(), at_once(&s)), (1, 1), "{s:?}");
        }
        let quick = [said("2026-11-25T10:00:00.000Z", "go"), reply("q1", "2026-11-25T10:00:05.100Z", false, [1, 0, 99, 0], vec![]), reply("q2", "2026-11-25T10:00:05.900Z", false, [1, 0, 99, 0], vec![])].concat();
        assert_eq!(at_once(&count("same-second", &[quick], "2026-11-01T00:00:00", &Runs::default()).spans), 1);
        assert_eq!(at_once(&[(0, 10), (5, 20), (10, 12), (21, 30)]), 3);
        assert_eq!(at_once(&[]), 0);
        assert_eq!(whole_parts(&[1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0], 10), [4, 3, 3, 0, 0, 0, 0]);
        assert_eq!(whole_parts(&[0.0; 7], 10), [0; 7]);
    }

    #[test]
    fn switches_only_where_they_apply() {
        let now = crate::times::days_from_civil(2026, 12, 1) * 86_400 + 12 * 3600;
        let d = tmp("switches");
        let (home, places) = setup(&d, true);
        let m = analyze(&home, &places, 30, now);
        assert_eq!((m.t.chats, m.t.replies, m.t.tokens[TEST]), (1, 1, 200_011));
        assert_eq!(ids(&m), ["clear-reminder", "smaller-start"]);
        assert_eq!(m.switches[0].effect, [50_001, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(m.switches[1].effect, [100, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!((m.made.as_str(), m.fewer_since.as_deref(), m.days), ("2026-12-01T12:00:00Z", Some("2026-11-20T10:00:00Z"), 30));
        // (a window that ends before the chat: nothing)
        assert_eq!(analyze(&home, &places, 1, now - 5 * 86_400).t.chats, 0);
        // the plugin's line installed: no reminder to suggest; the skills listed by name only
        // (turned on as install does): no smaller start
        std::fs::create_dir_all(d.join("claude/plugins")).unwrap();
        std::fs::write(d.join("claude/plugins/installed_plugins.json"), r#"{"plugins":{"fewer@fewer":[{}]}}"#).unwrap();
        assert_eq!(smaller_start_on(&home, &places).map(|(n, _)| n), Ok(1));
        let settings = json::parse(&std::fs::read(d.join("claude/settings.json")).unwrap()).unwrap();
        assert_eq!(settings.get("skillOverrides").and_then(|o| o.get("deploy")).and_then(Json::str), Some("name-only"));
        assert_eq!(config::get(&config::read(&home), "savers.start"), Some("skill:deploy"));
        assert!(ids(&analyze(&home, &places, 30, now)).is_empty());
        // a chat that never re-read 150K: no reminder either; chats not read while Fewer does not
        // save them
        let d2 = tmp("switches-short");
        let (home2, places2) = setup(&d2, false);
        assert_eq!(ids(&analyze(&home2, &places2, 30, now)), ["smaller-start"]);
        // Fewer off now, or never on: no smaller start (`fewer on` brings it), and none turned on
        // (its record would read as Fewer on already)
        for config in ["sessions = on\nsavers.on = 2026-11-20T10:00:00\nsavers.off = 2026-11-30T10:00:00\n", "sessions = on\n"] {
            std::fs::write(home2.join("config"), config).unwrap();
            let m = analyze(&home2, &places2, 30, now);
            assert!(ids(&m).is_empty() && m.t.chats == 1, "{config}: {:?}", ids(&m));
            assert_eq!(m.off_saved, config.contains("savers.off").then_some(0), "{config}");
            assert!(smaller_start_on(&home2, &places2).is_err());
            assert!(!d2.join("claude/settings.json").exists() && config::get(&config::read(&home2), "savers.start").is_none());
        }
        std::fs::write(home2.join("config"), "sessions = off\n").unwrap();
        let off = analyze(&home2, &places2, 30, now);
        assert!(off.not_read && off.t.chats == 0 && off.summary().contains("fewer memory sessions on"));
        std::fs::remove_dir_all(&d).unwrap();
        std::fs::remove_dir_all(&d2).unwrap();
    }

    /// A hook's text as Claude Code keeps it in a transcript (2.1.332): an attachment line.
    fn hook_text(ts: &str, event: &str, text: &str, session: &str, cwd: &str) -> String {
        let a = Json::o(vec![("type", "hook_additional_context".into()), ("content", Json::Arr(vec![text.into()])), ("hookName", event.into()), ("toolUseID", "hook-1".into()), ("hookEvent", event.into())]);
        line(Json::o(vec![("type", "attachment".into()), ("timestamp", ts.into()), ("isSidechain", Json::Bool(false)), ("cwd", cwd.into()), ("sessionId", session.into()), ("attachment", a)]))
    }

    #[test]
    fn read_ahead_a_reply_for_each_thing_it_gave() {
        let text = format!(
            "{}\n$ fewer read src/a.py src/b.py\n== src/a.py (1 line)\n1 $ not a label\n$ '/opt/my tools/fewer' run --short -- cargo test\nok\n$ fewer web \"(your message)\"\nan answer\n$ fewer table big.csv: left out, 12,000 characters (run it if the job needs it)\n",
            crate::ahead::HEAD
        );
        assert_eq!(ahead_given(&text), [READ, READ, TEST, WEB]);
        // (3 at most, each a reply of the chat's size)
        assert_eq!(round_trips(&ahead_given(&text), 10_000), [10_000, 0, 20_000, 0, 0, 0, 0, 0]);
        assert_eq!(ahead_given(&format!("{}\n$ cd sub && fewer test -- pytest -q\n$ fewer changes HEAD\n", crate::ahead::HEAD)), [TEST, READ]);
        assert!(ahead_given("x\n$ cargo test\n").is_empty());
        // not what it did not give whole: a run it stopped (a note left out below it), the outline
        // of many files, a file it stopped in; a file given whole in a later part, yes
        let stopped = "$ fewer test -- cargo test\nrunning 12 tests\n(still running after 30 seconds: stopped; run it yourself)\n$ fewer table big.csv: left out, 12,000 characters (run it if the job needs it)\n";
        let many = "$ fewer read a.rs b.rs c.rs d.rs\n4 files, 53,104 bytes together, past the 10,000 characters shown at once: each file's lines\n== a.rs (900 lines)\n";
        let cut = "$ fewer read big.rs\n== big.rs (9,000 lines)\n1 x\n… stopped at line 400 of big.rs, to keep this output under 9,000 characters; read on: fewer read --from 400 big.rs\n";
        let later = "$ fewer read c.rs\n(given whole with this message, in read-ahead's part 2: no need to read it again)\n";
        assert_eq!(ahead_given(&format!("{}\n{stopped}{many}{cut}{later}$ fewer run --short -- make\nok\n", crate::ahead::HEAD)), [READ, BUILD]);
        assert!(outline_line("4 files, 53,104 bytes together, past the 10,000 characters shown at once: x") && !outline_line("221         \"{} files, {} bytes together, past the {} characters") &&!outline_line("12 4 files, 1 bytes together, past the"));
    }

    const FOLD: &str = "2-4401: 1100 copies of block T1 (4 lines, no empty line between; copy k (from 0) at line 2+4k), differing only in «a»:\n  | row «a» start\n  | value «a»\n  | more «a» text here\n  | end\n  «a» = 1-1100\n";

    #[test]
    fn whole_files_the_read_calls_spared_and_the_folds() {
        // (Claude Code's Read: 2,000 lines a call)
        assert_eq!((read_pieces(2_000, None, None), read_pieces(2_001, None, None), read_pieces(4_500, Some(1), None), read_pieces(9_000, Some(1), Some(4_002)), read_pieces(9_000, Some(6_000), None)), (0, 1, 2, 2, 1));
        assert_eq!((header_lines("== src/a.rs (1,985 lines)"), header_lines("== x (1 line, 2 secrets hidden)"), header_lines("== odd (name) (3 lines)"), header_lines("== a.rs: cannot be read")), (Some(1985), Some(1), Some(3), None));
        let again = "4402-4501: 25 copies of block T1 (above; 4 lines, no empty line between; copy k (from 0) at line 4402+4k), differing only in «a»:\n  «a» = 1-25\n";
        let view = format!("== big.txt (4,600 lines)\n1 first\n{FOLD}{again}4502 last\n== b.txt (3,000 lines)\n1 x\n2 y\n… stopped at line 3 of b.txt, to keep this output under 28,000 characters; read on: fewer read --from 3 b.txt\n");
        assert_eq!(pieces_spared(&view), 2);
        assert_eq!(pieces_spared("== c.txt (5,000 lines)\n2001 x\n"), 1);
        // (a template's letters one character each: 14 + 10 + 19 + 6 bytes a copy)
        assert_eq!((template_bytes("row «a» start"), template_bytes("x «b:2»")), (14, 6));
        assert_eq!(fold_kept(&view), (1100 * 49 - FOLD.len() as u64) + (25 * 49 - again.len() as u64));
        // (a view of many shows outlines: nothing)
        let many = format!("2 files, 90,000 bytes together, past the 10,000 characters shown at once: ...\n== big.txt (4,600 lines)\n{FOLD}");
        assert_eq!((pieces_spared(&many), fold_kept(&many)), (0, 0));
        // (several files: their Reads go side by side, so the longest one's pieces; READ_MOST of
        // them at most, and the folds no more than CC_KEEPS)
        assert_eq!(pieces_spared("== a (9,000 lines)\n1 x\n== b (5,000 lines)\n1 y\n"), 4);
        assert_eq!(whole_spared("== a (9,000 lines)\n1 x\n== b (5,000 lines)\n1 y\n"), (3, 0.0));
        assert_eq!(whole_spared("== data/seq.txt (100,000 lines)\n1 row 1 value\n"), (3, 0.0));
        assert!(fold_kept(&view) > CC_KEEPS);
        assert_eq!(whole_spared(&view), (2, 7_500.0));
        // (an output Claude Code showed only in part)
        assert!(shown_in_part("<persisted-output>\nOutput too large (212.7KB). Full output saved to: /x/y.txt\n\nPreview (first 2KB):\n== a (9,000 lines)\n") && !shown_in_part(&view));
    }

    #[test]
    fn web_answers_at_the_benchmarks_ratio_capped() {
        assert!((WEB_RATIO - 9.6).abs() < 0.01);
        // (2,000 characters, 500 tokens: 8.6 times them; no more than the 30,000 characters
        // Claude Code keeps of an output)
        assert!((web_kept(2_000) - 500.0 * (WEB_RATIO - 1.0)).abs() < 1e-6);
        assert_eq!((web_kept(10_000), web_kept(40_000)), (5_000.0, 0.0));
        assert_eq!((fewer_call("fewer web \"rust 1.90\""), fewer_call("cd x && fewer read a.rs b.rs")), (Some(FewerCall::Web), Some(FewerCall::Read)));
        assert_eq!((fewer_call("fewer read a.rs | head -5"), fewer_call("fewer test"), fewer_call("fewer read a && fewer web q")), (None, None, None));
        // (its help, or flags only: no view)
        assert_eq!((fewer_call("fewer web --help"), fewer_call("fewer read -h a.rs"), fewer_call("fewer web"), fewer_call("fewer read --help")), (None, None, None, None));
        assert_eq!(fewer_call("fewer read --max 9000 a.rs"), Some(FewerCall::Read));
    }

    #[test]
    fn lean_helpers_at_a_cautious_rate() {
        assert_eq!(LEAN_HELPER_RATE, 0.5);
        assert_eq!((lean_saved(3_100), lean_saved(0), lean_saved(3)), (1_550, 0, 2));
    }

    #[test]
    fn carry_over_the_earlier_reads_capped() {
        assert_eq!((carry_saved(&[8_000, 4_000]), carry_saved(&[400_000]), carry_saved(&[])), (3_000, 20_000, 0));
        let card = format!("{CARD_HEAD} where the person was.\n  Their last messages, oldest first:\n    - fix it\n  Files changed: src/a.rs, /elsewhere/b.rs\n  Last commands: `cargo test`\n");
        assert_eq!(card_files(&card), ["src/a.rs", "/elsewhere/b.rs"]);
        assert!(card_files("Carried over from the chat before this compaction: where the person was.\n  Files changed: a.rs\n").is_empty());
        // (a chat read once for several cards, each by its own time and files)
        let d = tmp("carry");
        let (a, b) = (Json::o(vec![("file_path", "/w/a.rs".into())]), Json::o(vec![("file_path", "/w/b.rs".into())]));
        let chat = [
            reply("o1", "2026-11-26T09:00:00Z", false, [1, 1, 1, 1], vec![call("r1", "Read", a.clone())]),
            result("2026-11-26T09:00:01Z", "r1", &"a".repeat(800)),
            reply("o2", "2026-11-26T09:00:02Z", false, [1, 1, 1, 1], vec![call("e1", "Edit", a)]),
            reply("o3", "2026-11-26T09:00:03Z", false, [1, 1, 1, 1], vec![call("r2", "Read", b.clone())]),
            result("2026-11-26T09:00:04Z", "r2", &"b".repeat(400)),
            reply("o4", "2026-11-26T09:00:05Z", false, [1, 1, 1, 1], vec![call("e2", "Write", b)]),
        ]
        .concat();
        std::fs::write(d.join("c.jsonl"), chat).unwrap();
        let (one, two, three) = (["/w/a.rs".to_string()], ["/w/a.rs".to_string(), "/w/b.rs".to_string()], ["/w/c.rs".to_string()]);
        let got = reads_before(&d.join("c.jsonl"), &[(&one[..], "2026-11-26T09:00:03Z"), (&two[..], "2026-11-26T10:00:00Z"), (&three[..], "2026-11-26T10:00:00Z"), (&two[..], "2026-11-26T09:00:01Z")]);
        assert_eq!(got, [Some(("2026-11-26T09:00:02Z".to_string(), vec![800])), Some(("2026-11-26T09:00:05Z".to_string(), vec![800, 400])), None, None]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn estimates_from_what_the_chat_shows() {
        let since = "2026-11-01T00:00:00";
        let ahead = format!("{}\n$ fewer read src/a.py src/b.py\n== src/a.py (1 line)\n1 x\n$ fewer run --short -- cargo test\nok\n$ fewer web \"(your message)\"\nan answer\n", crate::ahead::HEAD);
        let big = format!("== data/big.txt (4,500 lines)\n1 first\n{FOLD}4402 last\n");
        let answer = "x".repeat(2_000);
        // (none of these: a `fewer web` in the background, whose result is Claude Code's notice;
        // `fewer web --help`; a `fewer read` Claude Code saved to a file and showed in part)
        let background = Json::o(vec![("command", "fewer web \"rust 1.91\"".into()), ("run_in_background", Json::Bool(true))]);
        let persisted = "<persisted-output>\nOutput too large (212.7KB). Full output saved to: /x/t5.txt\n\nPreview (first 2KB):\n== data/seq.txt (100,000 lines)\n1 row 1 value\n";
        let main = [
            said("2026-11-25T10:00:00Z", "read src/a.py and src/b.py, run cargo test"),
            hook_text("2026-11-25T10:00:01Z", "UserPromptSubmit", &ahead, "s-1", "/w/proj/sub"),
            reply("m1", "2026-11-25T10:00:05Z", false, [1, 1000, 9000, 10], vec![bash("t1", "fewer read data/big.txt"), bash("t2", "fewer web \"rust 1.90\""), call("t3", "Bash", background), bash("t4", "fewer web --help"), bash("t5", "fewer read data/seq.txt")]),
            result("2026-11-25T10:00:10Z", "t1", &big),
            result("2026-11-25T10:00:11Z", "t2", &answer),
            result("2026-11-25T10:00:12Z", "t3", "Command running in background with ID: bk3a9x2. Output is being written to: /x/bk3a9x2.output"),
            result("2026-11-25T10:00:13Z", "t4", &"usage: fewer web QUESTION\n".repeat(80)),
            result("2026-11-25T10:00:14Z", "t5", persisted),
            reply("m2", "2026-11-25T10:00:20Z", false, [1, 2000, 18_000, 10], vec![]),
            // (3,000 tokens of room left: no more than that)
            reply("m3", "2026-11-25T10:00:30Z", false, [1, 99, 196_900, 10], vec![]),
            compacted("2026-11-25T10:01:00Z"),
            reply("m4", "2026-11-25T10:02:00Z", false, [1, 100, 1000, 10], vec![]),
        ]
        .concat();
        let mut e = EstRead::new(false);
        for l in main.lines() {
            e.line(l.as_bytes(), since);
        }
        e.close();
        // read-ahead: two files and a command of the four things it gave, each a reply the size
        // of m1 (10,001)
        assert_eq!((rounded(&e.got.ahead), e.got.ahead_n), ([10_001, 0, 20_002, 0, 0, 0, 0, 0], 1));
        // whole files: 4,500 lines in one call, not 3: two of m2's size (20,001), and the fold
        // (CC_KEEPS at most: 7,500 tokens)
        assert_eq!((e.got.whole[READ], e.got.whole_n), (2.0 * 20_001.0 + 7_500.0, 1));
        // the web: read again by m2 whole, by m3 as far as its room, not after the compaction
        let kept = web_kept(2_000);
        assert!((e.got.web[WEB] - (kept + 3_000.0)).abs() < 1e-6 && e.got.web_n == 1, "{:?}", e.got.web);
        // (a helper's own file: its replies and calls are the helper's)
        let mut h = EstRead::new(true);
        for l in [reply("h1", "2026-11-25T10:00:05Z", true, [1, 1000, 9000, 10], vec![bash("u1", "fewer read data/big.txt")]), result("2026-11-25T10:00:10Z", "u1", &big), reply("h2", "2026-11-25T10:00:20Z", true, [1, 2000, 18_000, 10], vec![])].concat().lines() {
            h.line(l.as_bytes(), since);
        }
        assert_eq!(h.got.whole[HELP], 2.0 * 20_001.0 + 7_500.0);
    }

    #[test]
    fn estimate_switches_where_the_chats_show_them() {
        let now = crate::times::days_from_civil(2026, 12, 1) * 86_400 + 12 * 3600;
        let d = tmp("estimates-map");
        let (home, places) = setup(&d, false);
        let folder = d.join("claude/projects/-w-proj");
        // none of these features in the chats: no estimate
        assert_eq!(ids(&analyze(&home, &places, 30, now)), ["smaller-start"]);
        // a helper Claude Code ran as fewer-worker (its meta file says so), one of its own
        let sub = folder.join("11111111-2222-4333-8444-555555555555").join("subagents");
        std::fs::create_dir_all(&sub).unwrap();
        for (name, kind) in [("w1", "fewer-worker"), ("g1", "general-purpose")] {
            std::fs::write(sub.join(format!("agent-{name}.jsonl")), reply(name, "2026-11-25T10:00:10Z", true, [5, 2000, 1000, 95], vec![])).unwrap();
            std::fs::write(sub.join(format!("agent-{name}.meta.json")), format!("{{\"agentType\":\"{kind}\"}}")).unwrap();
        }
        // a /clear: the chat it ended read src/a.rs (8,000 bytes) and changed it; the new chat's
        // card names it, and read-ahead gave a file with the next message
        let (old, new) = ("aaaaaaaa-0000-4000-8000-00000000000a", "bbbbbbbb-0000-4000-8000-00000000000b");
        let file = Json::o(vec![("file_path", "/w/proj/src/a.rs".into())]);
        let before = [
            said("2026-11-26T09:00:00Z", "fix a.rs"),
            reply("o1", "2026-11-26T09:00:05Z", false, [1, 100, 1000, 10], vec![call("r1", "Read", file.clone())]),
            result("2026-11-26T09:00:06Z", "r1", &"r".repeat(8_000)),
            reply("o2", "2026-11-26T09:00:10Z", false, [1, 100, 1000, 10], vec![call("e1", "Edit", file)]),
        ]
        .concat();
        std::fs::write(folder.join(format!("{old}.jsonl")), before).unwrap();
        let card = format!("{CARD_HEAD} where the person was. fewer keeps that chat whole, word for word.\n  Files changed: src/a.rs\n");
        let ahead = format!("{}\n$ fewer read src/a.rs\n== src/a.rs (1 line)\n1 x\n", crate::ahead::HEAD);
        let after = [
            hook_text("2026-11-26T09:10:00Z", "SessionStart", &card, new, "/w/proj"),
            said("2026-11-26T09:10:05Z", "what does src/a.rs do"),
            hook_text("2026-11-26T09:10:06Z", "UserPromptSubmit", &ahead, new, "/w/proj"),
            reply("n1", "2026-11-26T09:10:10Z", false, [1, 100, 1000, 10], vec![]),
        ]
        .concat();
        std::fs::write(folder.join(format!("{new}.jsonl")), after).unwrap();
        let m = analyze(&home, &places, 30, now);
        assert_eq!(ids(&m), ["read-ahead", "lean-helpers", "carry-over", "smaller-start"]);
        assert_eq!((m.switches[0].effect, m.switches[1].effect, m.switches[2].effect), ([0, 0, 1_101, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 1_550, 0], [0, 0, 2_000, 0, 0, 0, 0, 0]));
        assert!(m.switches[..3].iter().all(|s| s.on && s.by == "fewer"));
        // (what was saved: the switches on, added up; the page says "about")
        assert_eq!(m.saved(), [0, 0, 3_101, 0, 0, 0, 1_550, 0]);
        assert_eq!(m.json().get("estimate"), Some(&Json::Bool(true)));
        let s = m.summary();
        assert!(
            s.contains("\n  Fewer saved about 4,651 tokens: read-ahead (about 1,101 tokens, estimated from 1 message answered with what it read ahead), lean helpers (about 1,550 tokens, estimated from 1 helper run as fewer-worker) and the carry-over after /clear (about 2,000 tokens, estimated from 1 /clear with Fewer's handoff)\n"),
            "{s}"
        );
        // read-ahead turned off: not its switch; Fewer off: none of them
        std::fs::write(home.join("config"), "sessions = on\nsavers.on = 2026-11-20T10:00:00\nahead = off\n").unwrap();
        assert_eq!(ids(&analyze(&home, &places, 30, now)), ["lean-helpers", "carry-over", "smaller-start"]);
        std::fs::write(home.join("config"), "sessions = on\nsavers.on = 2026-11-20T10:00:00\nsavers.off = 2026-11-30T10:00:00\n").unwrap();
        assert!(ids(&analyze(&home, &places, 30, now)).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
