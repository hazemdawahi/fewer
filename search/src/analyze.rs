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
//! What the map says Fewer saved is that and nothing else (2026-12-09, the founder: never a
//! number that was not counted or measured): each activity's `saved` and `before`, the page's
//! rings and its percent, the token card's percent and the badge's hold only what the shortened
//! outputs kept out, by Fewer's own records. Up to then the map also counted, as saved, estimates
//! of the features that keep no record, among them half of the tokens of every agent run as
//! fewer-worker (a rate nothing had measured: 99.96% of what the founder's own map of a week said
//! Fewer saved). That one is gone, with its rate; the others are still worked out, and said apart:
//! one line of the summary, "Estimated, not counted (in no total)", and no part of the data.
//!
//! What Fewer's features that keep no record may have saved (estimates, 2026-12-01: "let it
//! guess"; since 2026-12-09 in no total: Map::estimated), each only where the chats show the
//! feature was used, from the chats (a pass of their own
//! over them) and Fewer's measured ratios alone, each capped: read-ahead (its hook's text, which
//! Claude Code keeps in the transcript as a `hook_additional_context` attachment): the files and
//! commands it gave whole (3 at most; not a run it stopped, nor the outline of many files) each a
//! reply spared, of the chat's size at the reply that answered; whole files (`fewer read`, its
//! output shown whole): the Read calls of 2,000 lines its longest file shown in one go would have
//! taken, less one (READ_MOST at most), each of the chat's size at the next reply, and what its
//! folds left out (bytes/4, once, CC_KEEPS at most); short web answers (`fewer web` with a
//! question, not in the background): the answer's tokens times the benchmark's web ratio less one,
//! at most what Claude Code keeps of an output, read again as a short output is; the carry-over
//! after /clear (Fewer's handoff card): the
//! earlier reads, in the chat the /clear ended, of the files the card names, CARRY_MOST a /clear
//! at most.
//!
//! What more could save (estimates): the reminder to /clear a long chat (the line of Fewer's
//! plugin), when the plugin is not installed and a chat re-read more than LONG tokens a reply: what
//! its replies re-read past LONG; a smaller start, while Fewer is on (`fewer on` brings it), when
//! Claude Code's folder has skills not listed by name only: their descriptions' tokens, once every
//! reply.
//!
//! Before and after (the map's rings, 2026-12-09): each activity's tokens as they would have been
//! without Fewer (`before`: its tokens and what the switches on saved in it), and whether that is
//! by Fewer's own records alone (`exact`): all of it from outputs Fewer shortened, each kept whole
//! in its store with its full size. The switches on hold nothing else now, so every activity is
//! exact; the data keeps the key, and the page its "est." for data that says otherwise (an earlier
//! map's, whose switches on held estimates). The page draws a thin
//! ring at that size around the circle, with how much smaller the circle is now, and says in its
//! center what Fewer saved of all the tokens, in whole percent as the token card says it
//! (tokens::Saved::pct of the same two numbers: card_saved's used and saved).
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
//!
//! The helpers on another model (the model estimate, 2026-12-03; the founder: "should we add
//! estimate based on changing model for your work ??"): the replies of every agent but the chats
//! themselves (Claude Code's helpers, workflows' agents, Fewer's own), each at the list prices of
//! the model its line names (PRICES: the Claude API's, per kind of token), and the same tokens at
//! the prices of each model Fewer's model benchmark measured (with Fewer, about the same tokens on
//! every model). In dollars at API list prices, about, a part of its own: never in the tokens saved,
//! and never the chats themselves (there Fewer's promise is the same answers). With the settings
//! that put Claude Code's helpers, and Fewer's, on another model: CLAUDE_CODE_SUBAGENT_MODEL, and
//! CLAUDE_CODE_SUBAGENT_MODEL_FORCE for Explore, Plan and the helpers given a model of their own
//! (the person's choice, which Fewer only names, as answers may differ; said to be set already when
//! Claude Code's settings.json or fewer's environment sets them). What no setting moves is at its
//! own price on every model: a fork of a chat, and the own session of a `fewer workflow` run, run
//! on the chat's model. A model PRICES does not know is not priced, nor is a run of fewer's own
//! whose transcript is not kept (its model is not known): their tokens are said, left out. Nothing
//! at all when no helper ran on a priced model in the window, when they cost less than FLOOR as
//! they ran (said to the cent, the models could not be told apart), or when none of the
//! benchmark's models would cost less (they all ran on the cheapest, or the rest is work no setting
//! moves). Amounts are counted in hundredths of a cent, so that the page's "N% less" holds for a
//! few cents too.
//!
//! The three reports (2026-12-09; reports only: Fewer changes none of Claude Code's settings, the
//! person does), each a short part of the summary, after its blank line, and of the map's data
//! (`reports`, its last key; the page does not show them yet), from numbers of the same replies,
//! and none where it has nothing to say.
//!
//! THE CACHE: of the tokens the replies read (every reply the map counts from a transcript; fewer's
//! own runs that left none have theirs unsplit), those read from the prompt cache, written to it
//! and plain input; the part read from the cache in whole percent (what Claude Code's own /usage
//! calls the share of input tokens served from cache: costs.md, "Prompt cache statistics"); and
//! what each kind cost at the list prices of its reply's model (PRICES), with what the cache
//! reads would have cost as plain input. A model PRICES does not know: its tokens said, left out
//! of the dollars.
//!
//! TOOL SEARCH: Claude Code 2.1.332 writes the tools a request sends whole into the chat's own
//! file (an `api-request-shape` line: its `shape.tools`, each with its name, description and
//! input_schema). Probed 2026-12-09 with the real 2.1.332 against a made-up API and a made-up MCP
//! server of 12 tools: with tool search as it comes none of the 12 is in that line, and a
//! `deferred_tools_delta` attachment names them; with ENABLE_TOOL_SEARCH=false, or with
//! CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1, all 12 are there whole and no such attachment is
//! written. So where a chat's record has the line, the MCP tools (`mcp__...`) its first request
//! sent whole are known for sure: MCP_MANY or more in a chat, and the report says in how many
//! chats, about how many tools a chat and their definitions' tokens (characters/4), that tool
//! search would keep them out of the start, and how it is turned on. Where no chat's record has
//! the line (an older Claude Code) and none shows tools deferred, which tools load cannot be
//! told: the advice is then given on the size of a chat's start alone (the first reply's prompt,
//! the median chat's START_LARGE or more), and says so.
//!
//! CACHE TIME: the chats' own threads (the main conversation, whose cache lifetime Claude Code's
//! `promptCacheTtl` sets; the helpers have a setting of their own), replies on a priced model:
//! those that came more than 5 minutes and no more than an hour after the reply before them in
//! the chat, by the replies' times (the same model and no compaction between: the cache starts
//! over then, either way). The 5-minute cache has dropped the chat by then, and the reply writes
//! it again; the 1-hour cache still holds it, and the reply reads it; and every cache write costs
//! more with the 1-hour cache (PRICES: 2 times the input price against 1.25). Which of the two a
//! reply's record shows is told by how long the thread's cache writes are kept (its usage's
//! cache_creation; the chat's first reply apart, whose start Claude Code may keep an hour
//! whatever the setting), else by whether it read all the reply before had left in the cache;
//! the other way is worked out by moving those tokens (the smaller cache part of the two
//! prompts) between read and written. Each way prices every cache write of the threads at its
//! own rate. A part of the chat another chat kept in the cache meanwhile, or that Claude Code
//! keeps an hour whatever the setting, cannot be told from a record of the 1-hour cache: the
//! 5-minute way counts all of it as written again, at the 5-minute price. The report: how
//! many such replies, their tokens, what the threads' cache writes and reads cost both ways,
//! which is cheaper, which the chats use now, and the setting.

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
could save more. For your helpers and workflows (never your chats themselves), it also says about
what they cost at API list prices, and would on another Claude model, with the Claude Code settings
that change their model (CLAUDE_CODE_SUBAGENT_MODEL and CLAUDE_CODE_SUBAGENT_MODEL_FORCE: your
choice, as answers may differ). And three reports, each only when it has something to say: how
much of what your chats read came from the prompt cache, in tokens and in dollars; many MCP tools
loading in full at the start of your chats, which Claude Code's tool search would keep out; and,
by your own pauses between replies, whether the 5-minute or the 1-hour prompt cache is cheaper for
you. They name Claude Code's settings; Fewer changes none of them.";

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
    /// the replies of the helpers and workflows' agents by model, for the model estimate: their
    /// tokens on each model PRICES knows and what they cost there (dollars), their tokens on any
    /// other model or one not known, what the priced ones would cost on each model the benchmark
    /// measured (PRICES' first BENCHED; the work no setting moves at its own price), and the
    /// priced tokens of that work (`stays`)
    pub model_tokens: [u64; PRICED],
    pub model_cost: [f64; PRICED],
    pub unpriced: u64,
    pub cost_on: [f64; BENCHED],
    pub stays: u64,
    /// the three reports' counts: the cache, the tools the chats load, the cache's lifetime
    pub cache: CacheUse,
    pub tools: ToolsLoaded,
    pub gaps: CacheTime,
    /// each thread's record, for what Fewer saved (saved.rs: counted once every chat is read)
    pub threads: Vec<crate::saved::Thread>,
}

/// The cache (a report): the tokens the replies read by kind (`tok`: plain input, written to the
/// prompt cache, read from it); what each kind cost at the list prices of its reply's model, in
/// dollars (`cost`), and what the tokens read from the cache would have cost as plain input
/// (`as_plain`); the tokens of the replies on a model PRICES does not know (`unpriced`: in `tok`,
/// in no dollars).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheUse {
    pub tok: [u64; 3],
    pub cost: [f64; 3],
    pub as_plain: f64,
    pub unpriced: u64,
}

impl CacheUse {
    fn add(&mut self, o: &CacheUse) {
        for k in 0..3 {
            self.tok[k] += o.tok[k];
            self.cost[k] += o.cost[k];
        }
        self.as_plain += o.as_plain;
        self.unpriced += o.unpriced;
    }

    fn reply(&mut self, r: &Reply) {
        for k in 0..3 {
            self.tok[k] += r.tok[k];
        }
        let Some(m) = r.model else {
            self.unpriced += r.tok[0] + r.tok[1] + r.tok[2];
            return;
        };
        let p = rates_at(&PRICES[m], r.tok);
        let hour = r.hour.min(r.tok[1]);
        self.cost[0] += r.tok[0] as f64 * p.input / 1e6;
        self.cost[1] += ((r.tok[1] - hour) as f64 * p.write + hour as f64 * p.write_hour) / 1e6;
        self.cost[2] += r.tok[2] as f64 * p.read / 1e6;
        self.as_plain += r.tok[2] as f64 * p.input / 1e6;
    }
}

/// Tool search (a report): what the chats' own records say of the tools they load. `told`: the
/// chats whose record names the tools its first request sent whole (Claude Code's
/// api-request-shape line); `many`: those of them with MCP_MANY or more MCP tools among these,
/// their MCP tools (`tools`) and those definitions' characters (`chars`), added; `deferred`: the
/// chats with no such line whose record shows tools deferred (a deferred_tools_delta
/// attachment: tool search at work); `starts`: the first reply's prompt (input and cache) of
/// each chat begun in the window whose record says neither.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolsLoaded {
    pub told: u64,
    pub many: u64,
    pub tools: u64,
    pub chars: u64,
    pub deferred: u64,
    pub starts: Vec<u64>,
}

impl ToolsLoaded {
    fn add(&mut self, o: &ToolsLoaded) {
        self.told += o.told;
        self.many += o.many;
        self.tools += o.tools;
        self.chars += o.chars;
        self.deferred += o.deferred;
        self.starts.extend_from_slice(&o.starts);
    }
}

/// Cache time (a report): the chats' own threads, replies on a priced model. `replies`: those
/// that came more than CACHE_SHORT and no more than CACHE_LONG after the reply before them, and
/// whose chat the two caches treat apart; `tokens`: what of their prompts the reply before had
/// left in the cache (written again with the 5-minute cache, read with the 1-hour one); `cost`:
/// the threads' cache writes and reads in dollars, with the 5-minute cache and with the 1-hour
/// one (every write at that cache's price); `wrote`: the threads' cache writes by how their
/// reply kept them, 5 minutes (any of it) or an hour (all of it), each chat's first reply apart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheTime {
    pub replies: u64,
    pub tokens: u64,
    pub cost: [f64; 2],
    pub wrote: [u64; 2],
}

impl CacheTime {
    fn add(&mut self, o: &CacheTime) {
        self.replies += o.replies;
        self.tokens += o.tokens;
        for k in 0..2 {
            self.cost[k] += o.cost[k];
            self.wrote[k] += o.wrote[k];
        }
    }

    /// A reply of a chat's own thread on a priced model; `gap`: when it came after a pause that
    /// only the 1-hour cache outlasts, what of its prompt the reply before had left in the cache
    /// (`kept`), and whether its record is the 1-hour cache's (`held`: it read the chat) or the
    /// 5-minute one's (it wrote it again). The other way: those tokens moved between read and
    /// written.
    fn reply(&mut self, r: &Reply, gap: Option<(u64, bool)>) {
        let Some(m) = r.model else { return };
        let p = rates_at(&PRICES[m], r.tok);
        let (written, read) = (r.tok[1], r.tok[2]);
        let (mut five, mut hour) = ((written, read), (written, read));
        if let Some((kept, held)) = gap {
            let moved = if held { kept.min(read) } else { kept.saturating_sub(read).min(written) };
            if held {
                five = (written + moved, read - moved);
            } else {
                hour = (written - moved, read + moved);
            }
            if moved > 0 {
                self.replies += 1;
                self.tokens += moved;
            }
        }
        self.cost[0] += (five.0 as f64 * p.write + five.1 as f64 * p.read) / 1e6;
        self.cost[1] += (hour.0 as f64 * p.write_hour + hour.1 as f64 * p.read) / 1e6;
    }
}

impl Totals {
    fn add(&mut self, o: &Totals) {
        self.cache.add(&o.cache);
        self.tools.add(&o.tools);
        self.gaps.add(&o.gaps);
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
        for m in 0..PRICED {
            self.model_tokens[m] += o.model_tokens[m];
            self.model_cost[m] += o.model_cost[m];
        }
        for j in 0..BENCHED {
            self.cost_on[j] += o.cost_on[j];
        }
        self.unpriced += o.unpriced;
        self.stays += o.stays;
        self.spans.extend_from_slice(&o.spans);
        self.chats += o.chats;
        self.messages += o.messages;
        self.replies += o.replies;
        self.long_chats += o.long_chats;
        self.shortened += o.shortened;
        self.threads.extend_from_slice(&o.threads);
    }

    pub fn total(&self) -> u64 {
        self.tokens.iter().sum()
    }

    /// A reply of a helper or a workflow's agent, for the model estimate: at the list prices of
    /// the model it ran on and of each model the benchmark measured, or, when no setting moves
    /// it (`moves` false: a fork of a chat, a `fewer workflow` run's own session), at its own
    /// model's on each; on a model without a price, its tokens alone.
    fn helper_reply(&mut self, r: &Reply, moves: bool) {
        let tokens = r.tok.iter().sum::<u64>();
        let Some(m) = r.model else {
            self.unpriced += tokens;
            return;
        };
        let here = cost(&PRICES[m], r.tok, r.hour);
        self.model_tokens[m] += tokens;
        self.model_cost[m] += here;
        if !moves {
            self.stays += tokens;
        }
        for j in 0..BENCHED {
            self.cost_on[j] += if moves { cost(&PRICES[j], r.tok, r.hour) } else { here };
        }
    }
}

/// One reply as its lines say it: whether a helper's, its time, its usage (input, cache writes,
/// cache reads, output: its first line's) and its tool calls' activities; whether it is the first
/// of its thread after a message the person sent; a helper's reply in a chat's own file: the
/// helper's agentId and the type its line names (attributionAgent). The model it ran on, as PRICES
/// knows it (None: another, or none named), and how many of its cache writes are kept for an hour.
/// Whether its thread was compacted since the reply before (`fresh`: its prompt is a new one).
struct Reply {
    side: bool,
    ts: String,
    tok: [u64; 4],
    kinds: Vec<usize>,
    turn: bool,
    agent: Option<(String, String)>,
    model: Option<usize>,
    hour: u64,
    fresh: bool,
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
    /// each thread's record (saved.rs), by thread (FileRead::thread): the file's own (""), and in
    /// a chat's own file each helper whose lines it holds, by its agentId (fewer's saved copy of
    /// a chat holds them all, mixed with the chat's own); what an output Fewer shortened kept out
    /// is a step of its own thread's, so it is read again by that thread's later replies only
    threads: std::collections::BTreeMap<String, crate::saved::Thread>,
    shortened: u64,
    /// the entrypoints the main thread's lines name: a program's (sdk-cli), another
    sdk: bool,
    other: bool,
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
    /// the thread was compacted since its last reply (the next one's prompt is a new one)
    fresh: bool,
    /// a chat's own file: the MCP tools its first request sent whole, how many and their
    /// definitions' characters, as Claude Code's api-request-shape line names them (None: no such
    /// line); and whether its record shows tools deferred (a deferred_tools_delta attachment)
    shape: Option<(u64, u64)>,
    deferred: bool,
    /// a chat's own file, its main thread's work in the background as its records show it, for
    /// the ends of its turns (saved.rs Step::Turn): the calls whose result may name some (id: the
    /// tool, whether asked to run in the background, the task a TaskStop names), each task
    /// running (id: whether a helper's, when a monitor's time limit ends it), whether work started
    /// with no task named (it runs until Claude Code starts again), and Claude Code's version (a
    /// new one: it started again, and the work it ran ended with it)
    bg_calls: HashMap<String, (String, bool, String)>,
    tasks: HashMap<String, (bool, Option<i64>)>,
    unnamed: bool,
    version: String,
}

/// How a task's notification says it ended (fewer.mjs ENDED): any other word, or none, and it
/// still runs (a monitor's line).
const ENDED: [&str; 4] = ["completed", "failed", "killed", "stopped"];

/// Whether a message the person sent is one Fewer's fresh chat would move (fewer.mjs clearsFirst,
/// AUTO_WORDS): no picture, document or @file, no slash, ! or # line, 4 words or more of their
/// own.
fn moves(o: &Json) -> bool {
    let texts: Vec<&str> = match o.get("message").and_then(|m| m.get("content")) {
        Some(Json::Str(t)) => vec![t.as_str()],
        Some(Json::Arr(parts)) => {
            if parts.iter().any(|p| matches!(p.get("type").and_then(Json::str), Some("image" | "document"))) {
                return false;
            }
            parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("text")).filter_map(|p| p.get("text").and_then(Json::str)).collect()
        }
        _ => return false,
    };
    let own = texts.iter().map(|t| crate::ahead::own_words(t)).collect::<Vec<_>>().join(" ");
    let own = own.trim();
    !own.starts_with(['/', '!', '#']) && !own.split_whitespace().any(|w| w.len() > 1 && w.starts_with('@')) && own.split_whitespace().count() >= 4
}

impl FileRead {
    fn new(helper: bool) -> FileRead {
        FileRead {
            helper,
            order: Vec::new(),
            replies: HashMap::new(),
            tools: HashMap::new(),
            threads: std::collections::BTreeMap::new(),
            shortened: 0,
            sdk: false,
            other: false,
            asked: false,
            messages: 0,
            turn: false,
            attribution: None,
            calls: HashMap::new(),
            launched: HashMap::new(),
            workflow: false,
            fresh: false,
            shape: None,
            deferred: false,
            bg_calls: HashMap::new(),
            tasks: HashMap::new(),
            unnamed: false,
            version: String::new(),
        }
    }

    /// Whether work the main thread started in the background still runs at `at` (seconds): a
    /// monitor past its time limit has ended.
    fn working(&mut self, at: Option<i64>) -> bool {
        if let Some(at) = at {
            self.tasks.retain(|_, (_, limit)| limit.is_none_or(|l| l > at));
        }
        self.unnamed || !self.tasks.is_empty()
    }

    /// A main-thread line's part in its work in the background (fewer.mjs backgroundCall,
    /// backgroundEnded): a call's result that names a task started (a command's backgroundTaskId,
    /// a monitor's or a workflow's taskId, with a monitor's time limit, a helper started in the
    /// background) or stopped (TaskStop's); work asked to run in the background with no task
    /// named; a task's notification (a user line's text, a queued one's content) that says it
    /// ended (ENDED; a helper's, any word).
    fn background(&mut self, o: &Json, at: Option<i64>) {
        let res = o.get("toolUseResult");
        let field = |k: &str| res.and_then(|r| r.get(k)).and_then(Json::str).filter(|v| !v.is_empty()).map(str::to_string);
        let content = o.get("message").and_then(|m| m.get("content"));
        if let Some(Json::Arr(parts)) = content {
            for p in parts.iter().filter(|p| p.get("type").and_then(Json::str) == Some("tool_result")) {
                let Some(id) = p.get("tool_use_id").and_then(Json::str) else { continue };
                let (name, asked, named) = match self.bg_calls.remove(id) {
                    Some(c) => c,
                    None if field("backgroundTaskId").is_some() => ("Bash".to_string(), false, String::new()),
                    None => continue,
                };
                if p.get("is_error").and_then(Json::bool) == Some(true) {
                    continue;
                }
                match name.as_str() {
                    "TaskStop" => {
                        if let Some(task) = field("task_id").or((!named.is_empty()).then_some(named)) {
                            self.tasks.remove(&task);
                        }
                    }
                    "Bash" => match field("backgroundTaskId") {
                        Some(task) => {
                            self.tasks.insert(task, (false, None));
                        }
                        None => self.unnamed |= asked,
                    },
                    "Monitor" | "Workflow" => match field("taskId") {
                        Some(task) => {
                            let ms = res.and_then(|r| r.get("timeoutMs")).and_then(Json::int).filter(|_| name == "Monitor");
                            self.tasks.insert(task, (false, ms.zip(at).map(|(ms, at)| at + ms.div_euclid(1000))));
                        }
                        None => self.unnamed |= res.and_then(|r| r.get("error")).is_none(),
                    },
                    _ => {
                        if res.and_then(|r| r.get("status")).and_then(Json::str) == Some("async_launched")
                            && let Some(agent) = field("agentId")
                        {
                            self.tasks.insert(agent, (true, None));
                        }
                    }
                }
            }
            if parts.iter().any(|p| p.get("type").and_then(Json::str) == Some("tool_result")) {
                return;
            }
        }
        let text = if o.get("type").and_then(Json::str) == Some("queue-operation") { o.get("content").and_then(Json::str).unwrap_or("").to_string() } else { result_text(content) };
        for part in text.split("<task-notification>").skip(1) {
            let tag = |k: &str| part.split_once(&format!("<{k}>")).and_then(|(_, r)| r.split_once(&format!("</{k}>"))).map(|(v, _)| v.trim().to_string());
            let Some(task) = tag("task-id") else { continue };
            let how = tag("status").unwrap_or_default().to_ascii_lowercase();
            if let Some(&(agent, _)) = self.tasks.get(&task)
                && (ENDED.contains(&how.as_str()) || (agent && !how.is_empty()))
            {
                self.tasks.remove(&task);
            }
        }
    }

    /// One line. Only a line that can matter is parsed: a reply (with usage), a tool's result that
    /// names a saved run or a helper started (its agentId), a user line that is no tool's result,
    /// the first naming a folder; in a chat's own file, the first naming the tools a request
    /// sent whole, and the first naming tools deferred.
    fn line(&mut self, l: &[u8], since: &str, runs: &Runs, cwd: &mut String) {
        let Ok(s) = std::str::from_utf8(l) else { return };
        let reply = s.contains("\"usage\"");
        let result = s.contains("\"tool_result\"") && s.contains(" saved as ");
        let started = !self.helper && s.contains("\"tool_result\"") && s.contains("\"agentId\"");
        // (JSON with spaces after its colons too: "type": "user")
        let user = s.contains("\"user\"") && !s.contains("\"tool_result\"");
        let folder = cwd.is_empty() && s.contains("\"cwd\"");
        let shape = !self.helper && self.shape.is_none() && s.contains("\"api-request-shape\"");
        let deferral = !self.helper && !self.deferred && s.contains("\"deferred_tools_delta\"");
        // (a compaction's boundary, and Fewer's held message for its fresh chat: saved.rs)
        let system = s.contains("\"compact_boundary\"") || s.contains(crate::saved::DROP);
        // (the main thread's work in the background: a call's result that may name its task, a
        // task's notification)
        let work = !self.helper && ((s.contains("\"tool_result\"") && (s.contains("\"backgroundTaskId\"") || self.bg_calls.keys().any(|k| s.contains(k.as_str())))) || s.contains("<task-notification>"));
        if !(reply || result || started || user || folder || shape || deferral || system || work) {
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
        // (the entrypoint the main thread's lines name: a program's session, as the token card
        // tells it, is left out of what Fewer saved)
        if !self.helper && o.get("isSidechain").and_then(Json::bool) != Some(true) {
            match o.get("entrypoint").and_then(Json::str) {
                Some("sdk-cli") => self.sdk = true,
                Some(_) => self.other = true,
                None => {}
            }
            // (Claude Code started again: the work it ran in the background ended with it)
            if let Some(v) = o.get("version").and_then(Json::str)
                && v != self.version
            {
                if !self.version.is_empty() {
                    self.tasks.clear();
                    self.unnamed = false;
                }
                self.version = v.to_string();
            }
        }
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
                    // (the model that answered, and its cache writes by how long they are kept)
                    let model = m.get("model").and_then(Json::str).and_then(priced);
                    let hour = u.and_then(|u| u.get("cache_creation")).and_then(|c| c.get("ephemeral_1h_input_tokens")).and_then(Json::int).unwrap_or(0).max(0) as u64;
                    let fresh = side == self.helper && std::mem::take(&mut self.fresh);
                    // (a call's result comes before the main thread's next reply: one that never
                    // came, an interrupted call's, is looked for no more)
                    if !side {
                        self.bg_calls.clear();
                    }
                    self.replies.insert(id.to_string(), Reply { side, ts: ts.to_string(), tok, kinds: Vec::new(), turn, agent, model, hour, fresh });
                    self.order.push(id.to_string());
                    // (a reply: a step of its own thread's record)
                    let th = self.thread_of(&o);
                    if th.model.is_empty() {
                        th.model = m.get("model").and_then(Json::str).unwrap_or("").to_string();
                    }
                    th.reply(tok[0] + tok[1] + tok[2], inside);
                    if inside {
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
                        // (a call that may start work in the background, or stop it)
                        let input = p.get("input");
                        let asked = input.and_then(|i| i.get("run_in_background")).and_then(Json::bool) == Some(true);
                        if !side && (matches!(name, "Monitor" | "Workflow" | "TaskStop") || (asked && matches!(name, "Bash" | "Agent" | "Task"))) {
                            let named = input.and_then(|i| i.get("task_id").or_else(|| i.get("shell_id"))).and_then(Json::str).unwrap_or("");
                            self.bg_calls.insert(t.to_string(), (name.to_string(), asked, named.to_string()));
                        }
                    }
                }
            }
            Some("user") => {
                if o.get("isCompactSummary").and_then(Json::bool) == Some(true) {
                    // (a compaction: a step of its thread's record)
                    self.fresh |= self.thread(&o).is_empty();
                    self.thread_of(&o).summary(seconds(ts));
                    return;
                }
                if !self.helper && self.thread(&o).is_empty() {
                    // (the end of a turn of the main thread: before the person's message or one of
                    // Claude Code's notices; whether Fewer's fresh chat would move the message,
                    // and whether work still ran: saved.rs Step::Turn)
                    let said = crate::tokens::said(&o);
                    if said != crate::tokens::Said::Other && self.thread_of(&o).replied() {
                        let busy = self.working(seconds(ts));
                        let typed = said == crate::tokens::Said::Sent && moves(&o);
                        self.thread_of(&o).steps.push(crate::saved::Step::Turn { typed, busy });
                    }
                    if work {
                        self.background(&o, seconds(ts));
                    }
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
                                // (in tokens a quarter of its bytes, rounded down: fewer than
                                // Claude makes of most outputs, about 2.5 characters a token)
                                self.thread_of(&o).steps.push(crate::saved::Step::Short { tokens: kept / 4, kind: kind as u8 });
                            }
                        }
                    }
                    return;
                }
                // (a /clear before a chat's first reply; a fresh helper's job that names the
                // helper it goes on from)
                if !self.thread_of(&o).replied() {
                    let text = result_text(o.get("message").and_then(|m| m.get("content")));
                    self.thread_of(&o).said(&text, seconds(ts));
                }
                if !self.helper && crate::tokens::sent(&o) {
                    self.turn = true;
                    self.asked |= inside;
                }
            }
            // (the tools the chat's first request sent whole: those of an MCP server, `mcp__...`,
            // each with its whole definition; a line that names no tool is not the chat's own
            // request)
            Some("api-request-shape") if shape => {
                if let Some(Json::Arr(tools)) = o.get("shape").and_then(|s| s.get("tools"))
                    && !tools.is_empty()
                {
                    let whole = |t: &&Json| t.get("name").and_then(Json::str).is_some_and(|n| n.starts_with("mcp__")) && t.get("defer_loading").and_then(Json::bool) != Some(true);
                    let mcp: Vec<&Json> = tools.iter().filter(whole).collect();
                    self.shape = Some((mcp.len() as u64, mcp.iter().map(|t| t.to_string().len() as u64).sum()));
                }
            }
            Some("queue-operation") if work => self.background(&o, seconds(ts)),
            Some("attachment") if deferral => {
                self.deferred |= o.get("attachment").and_then(|a| a.get("type")).and_then(Json::str) == Some("deferred_tools_delta");
            }
            Some("system") => {
                let at = seconds(ts);
                self.thread_of(&o).system(&o, at);
            }
            _ => {}
        }
    }

    /// The thread a line of this file is of: the file's own (""), or, in a chat's own file, the
    /// helper's whose line it is (isSidechain), by its agentId ("?" when it names none).
    fn thread(&self, o: &Json) -> String {
        if self.helper || o.get("isSidechain").and_then(Json::bool) != Some(true) {
            return String::new();
        }
        o.get("agentId").and_then(Json::str).filter(|a| !a.is_empty()).unwrap_or("?").to_string()
    }

    /// The record of the thread a line is of (FileRead::thread): in a helper's own file an agent
    /// with no id yet ("?": ChatCount names it), in a chat's own file a helper by its agentId.
    fn thread_of(&mut self, o: &Json) -> &mut crate::saved::Thread {
        let key = self.thread(o);
        let agent = if key.is_empty() && self.helper { "?".to_string() } else { key.clone() };
        self.threads.entry(key).or_insert_with(|| crate::saved::Thread { agent, ..Default::default() })
    }
}

/// What gives a file's lines: it calls the function it gets with each line.
type Feed<'f> = dyn FnMut(&mut dyn FnMut(&[u8])) + 'f;

/// A helper's own file (`<session>/subagents/[workflows/<run>/]agent-<id>.jsonl`): whether a
/// workflow's agent, its id, and what the .meta.json beside it says (its type, whether Claude
/// Code's own, the call that started it).
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Helper {
    workflow: bool,
    id: String,
    ty: Option<String>,
    built_in: Option<bool>,
    call: Option<String>,
}

impl Helper {
    pub(crate) fn of(p: &Path) -> Helper {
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
    pub(crate) fn kind(&self, calls: &HashMap<String, String>, launched: &HashMap<String, String>, attribution: Option<&str>) -> usize {
        if self.workflow {
            return WORKFLOW;
        }
        agent_kind(self.type_of(calls, launched, attribution), self.built_in)
    }

    /// Its type: from its .meta.json, else the call that started it, else what its lines name.
    fn type_of<'a>(&'a self, calls: &'a HashMap<String, String>, launched: &HashMap<String, String>, attribution: Option<&'a str>) -> &'a str {
        let call = self.call.as_ref().or_else(|| launched.get(&self.id)).and_then(|c| calls.get(c));
        self.ty.as_deref().or(call.map(String::as_str)).or(attribution).unwrap_or("")
    }
}

/// Whether a helper of this type is a fork of the chat (Claude Code's `fork`: the Agent tool's
/// subagent_type, /subtask): it runs on the model of the chat it copies, whatever
/// CLAUDE_CODE_SUBAGENT_MODEL and its FORCE say (sub-agents.md, 2026-11-30). (A fork a helper
/// started runs on the helper's model, which they move; counted with the others all the same, it
/// makes the estimate say less, never more.)
fn forked(ty: &str) -> bool {
    ty.trim().eq_ignore_ascii_case("fork")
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
pub(crate) fn seconds(ts: &str) -> Option<i64> {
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

/// Whose a chat is: the person's, or one Claude Code kept of one of fewer's own runs, Fewer's
/// agents' work (`Workflow`: a `fewer workflow` run's, whose own session runs on the chat's model,
/// ondemand::cmd_workflow; its agents follow CLAUDE_CODE_SUBAGENT_MODEL).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Whose {
    Person,
    Fewer,
    Workflow,
}

/// The prompt cache's two lifetimes, in seconds: 5 minutes and an hour (Claude Code's
/// prompt-caching.md, "Cache lifetime").
const CACHE_SHORT: i64 = 300;
const CACHE_LONG: i64 = 3_600;

/// A chat's own thread as its replies go by, for the cache's lifetime: how many went by; the
/// reply before: its time (seconds), the cache part of its prompt (written and read) and its
/// model; and whether the thread's cache writes are kept an hour, as its latest reply with one
/// says (the chat's first reply apart: Claude Code may keep a chat's start an hour whatever the
/// main conversation's lifetime is).
#[derive(Default)]
struct Thread {
    n: u64,
    at: Option<i64>,
    cached: u64,
    model: Option<usize>,
    hour: Option<bool>,
}

impl Thread {
    /// The thread's next reply. When it came after a pause that only the 1-hour cache outlasts
    /// (more than CACHE_SHORT and no more than CACHE_LONG after the reply before, on the same
    /// priced model, with no compaction between): what of its prompt the reply before had left in
    /// the cache, and whether its record is the 1-hour cache's (the thread's cache writes are
    /// kept an hour; where no reply says, it read all of that) or the 5-minute one's.
    fn step(&mut self, r: &Reply) -> Option<(u64, bool)> {
        let (cached, at) = (r.tok[1] + r.tok[2], seconds(&r.ts));
        let pause = match (self.at, at) {
            (Some(a), Some(b)) => b - a,
            _ => 0,
        };
        let kept = self.cached.min(cached);
        let apart = self.n > 0 && !r.fresh && r.model.is_some() && self.model == r.model && pause > CACHE_SHORT && pause <= CACHE_LONG && kept > 0;
        let gap = apart.then(|| (kept, self.hour.unwrap_or(r.tok[2] >= kept)));
        // (kept an hour: all of what it wrote; a reply that writes a dropped chat again may keep
        // the chat's start an hour and the rest 5 minutes)
        if self.n > 0 && r.tok[1] > 0 {
            self.hour = Some(r.hour >= r.tok[1]);
        }
        self.n += 1;
        (self.at, self.cached, self.model) = (at, cached, r.model);
        gap
    }
}

/// One chat being counted, a file at a time; each reply once by its message id. A chat Claude Code
/// kept of one of fewer's own runs (`own`) is Fewer's agents' work, not the person's chat; a
/// `fewer workflow` run's (`flow`) has its own session's replies at their own price in the model
/// estimate.
struct ChatCount<'a> {
    since: &'a str,
    runs: &'a Runs,
    own: bool,
    flow: bool,
    t: Totals,
    seen: HashSet<String>,
    cwd: String,
    any: bool,
    long: bool,
    calls: HashMap<String, String>,
    launched: HashMap<String, String>,
    workflow: bool,
    /// the chat's id (its session), and whether a program ran it (its own file tells)
    id: String,
    program: bool,
}

impl<'a> ChatCount<'a> {
    fn new(since: &'a str, runs: &'a Runs, whose: Whose) -> ChatCount<'a> {
        let (own, flow) = (whose != Whose::Person, whose == Whose::Workflow);
        ChatCount { since, runs, own, flow, t: Totals::default(), seen: HashSet::new(), cwd: String::new(), any: false, long: false, calls: HashMap::new(), launched: HashMap::new(), workflow: false, id: String::new(), program: false }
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

    /// The type of a helper whose replies a chat's own file holds: the call that started it, else
    /// the type its lines name.
    fn side_type<'b>(&'b self, agent: &str, ty: &'b str) -> &'b str {
        self.launched.get(agent).and_then(|c| self.calls.get(c)).map_or(ty, String::as_str)
    }

    /// One file's lines, as `feed` gives them (a helper's own file: `helper`).
    fn file(&mut self, helper: Option<&Helper>, feed: &mut Feed<'_>) {
        let mut fr = FileRead::new(helper.is_some());
        let (since, runs, cwd) = (self.since, self.runs, &mut self.cwd);
        feed(&mut |l| fr.line(l, since, runs, cwd));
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
        // (whether the file's own thread is work no setting moves to another model, for the model
        // estimate: a fork, or the own session of a `fewer workflow` run)
        let stays = match helper {
            Some(h) => !h.workflow && forked(h.type_of(&self.calls, &self.launched, fr.attribution.as_deref())),
            None => self.flow,
        };
        let (mut times, mut got) = (Vec::new(), false);
        let mut sides: HashMap<String, (usize, Vec<(i64, bool)>)> = HashMap::new();
        // (the person's own chat: its own thread's replies in turn, for the cache's lifetime, in
        // the window or not, as the reply before one in the window may be before it; and its
        // first reply, the chat's start)
        let person = helper.is_none() && !self.own;
        let mut thread = Thread::default();
        let mut start: Option<u64> = None;
        for id in &fr.order {
            let Some(r) = fr.replies.get(id) else { continue };
            let own_thread = person && !r.side;
            let first = own_thread && thread.n == 0;
            let gap = if own_thread { thread.step(r) } else { None };
            if !self.seen.insert(id.clone()) {
                continue;
            }
            if r.ts.is_empty() || r.ts.as_str() < since {
                continue;
            }
            self.any = true;
            self.long |= add_reply(&mut self.t, r);
            self.t.cache.reply(r);
            if own_thread {
                self.t.gaps.reply(r, gap);
                if first {
                    start = Some(r.tok[0] + r.tok[1] + r.tok[2]);
                } else if r.tok[1] > 0 {
                    self.t.gaps.wrote[usize::from(r.hour >= r.tok[1])] += r.tok[1];
                }
            }
            let at = seconds(&r.ts);
            let (k, moves) = match &r.agent {
                Some((agent, ty)) => {
                    let k = self.side_kind(agent, ty);
                    let e = sides.entry(agent.clone()).or_insert((k, Vec::new()));
                    e.1.extend(at.map(|s| (s, false)));
                    (k, !forked(self.side_type(agent, ty)))
                }
                None => {
                    times.extend(at.map(|s| (s, r.turn)));
                    got = true;
                    (kind, !stays)
                }
            };
            self.t.agent_tokens[k] += r.tok.iter().sum::<u64>();
            // (every agent's reply but the chat's own, for the model estimate)
            if k != MAIN {
                self.t.helper_reply(r, moves);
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
        // (what the person's own chat's record says of the tools it loads: those its first
        // request sent whole; else that tools were deferred; else nothing, and its start's size
        // is all there is)
        if person {
            match fr.shape {
                Some((tools, chars)) => {
                    self.t.tools.told += 1;
                    if tools >= MCP_MANY {
                        self.t.tools.many += 1;
                        self.t.tools.tools += tools;
                        self.t.tools.chars += chars;
                    }
                }
                None if fr.deferred => self.t.tools.deferred += 1,
                None => self.t.tools.starts.extend(start),
            }
        }
        self.t.messages += fr.messages;
        self.t.shortened += fr.shortened;
        // (each thread's record with its chat, folder and kind; a program's session's all, as
        // the chat's own file tells it)
        if helper.is_none() {
            self.program = fr.sdk && !fr.other;
        }
        for (key, mut th) in std::mem::take(&mut fr.threads) {
            th.chat = self.id.clone();
            th.folder = self.cwd.clone();
            th.program = self.program;
            th.kind = if key.is_empty() { kind } else { self.side_kind(&key, "") } as u8;
            if key.is_empty() {
                th.agent = helper.map_or(String::new(), |h| h.id.clone());
            }
            self.t.threads.push(th);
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
/// none of whose files changed since the window began (`cutoff`) is not read. `own`: whose it is
/// (the person's, or one Claude Code kept of one of fewer's own runs).
fn read_chat(files: &[PathBuf], since: &str, cutoff: SystemTime, runs: &Runs, own: Whose) -> Option<Totals> {
    if !files.iter().any(|p| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t >= cutoff)) {
        return None;
    }
    let mut c = ChatCount::new(since, runs, own);
    // (the session's id: its transcript's name)
    c.id = files.first().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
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
fn store_chats(home: &Path, skip: &HashSet<String>, since: &str, cutoff_ms: i64, runs: &Runs, own: &HashMap<String, Whose>) -> (Totals, HashSet<String>) {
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
            let mut c = ChatCount::new(since, runs, own.get(&id).copied().unwrap_or(Whose::Person));
            c.id = id.clone();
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
fn count_chats(chats: &[(String, Vec<PathBuf>)], since: &str, cutoff: SystemTime, runs: &Runs, own: &HashMap<String, Whose>) -> Totals {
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
                        if let Some(t) = read_chat(files, since, cutoff, runs, own.get(id).copied().unwrap_or(Whose::Person)) {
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
/// is Fewer's agents' work, a `fewer workflow` run's (its `kind`) Whose::Workflow.
fn own_sessions(text: &[u8]) -> HashMap<String, Whose> {
    let mut out = HashMap::new();
    for l in text.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty()) {
        if let Ok(o) = json::parse(l)
            && let Some(s) = o.get("session").and_then(Json::str).filter(|s| !s.is_empty())
        {
            let whose = if o.get("kind").and_then(Json::str) == Some("workflow") { Whose::Workflow } else { Whose::Fewer };
            out.insert(s.to_string(), whose);
        }
    }
    out
}

/// fewer's own runs in the window (helpers.jsonl): helper and workflow runs to help, web to web,
/// look to read; their tokens (input and output) and turns; each one agent run of Fewer's, working
/// at its time; its model not known (helpers.jsonl does not name it), so not priced. A run Claude
/// Code kept as a chat of its own (one of `ids`) is that chat (its tokens, its models and its
/// stretches of work counted there, as Fewer's).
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
        t.unpriced += n("tokens") + n("output");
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
/// file, as carry_over makes one of its own): its thread (a helper's own file: `helper`),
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

// ---------------------------------------------------------------------------- the model estimate

/// A model's list prices in dollars per million tokens: input, cache writes kept 5 minutes, cache
/// writes kept an hour, cache reads, output.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rates {
    input: f64,
    write: f64,
    write_hour: f64,
    read: f64,
    output: f64,
}

const fn rates(input: f64, write: f64, write_hour: f64, read: f64, output: f64) -> Rates {
    Rates { input, write, write_hour, read, output }
}

/// A model the estimate knows the prices of: its id (as a reply's line and the API name it, and
/// CLAUDE_CODE_SUBAGENT_MODEL takes it), its name as the summary says it, its prices, and for a
/// model whose longer prompts cost more (Claude Haiku 5.5) the prompt past which they do (input
/// and cache, in tokens) and its prices there.
struct Price {
    id: &'static str,
    name: &'static str,
    rates: Rates,
    long: Option<(u64, Rates)>,
}

/// The models PRICES knows; its first BENCHED are those Fewer's model benchmark measured, dearest
/// first: the helpers' work is put on each of them. With Fewer, the same 9 tasks took about the
/// same tokens on each, on GitHub's Linux machine: Sonnet 5.5 176,784, Haiku 5.5 177,022, Fable 5.2
/// 176,768 (README, "Other Claude models"), Opus 5.5 176,494 (bench/results/linux-1 and linux-2,
/// `bench.py report`; the README's 208,591 adds its Windows runs, 241,974 alone).
pub const PRICED: usize = 12;
pub const BENCHED: usize = 4;

/// The month of PRICES, as the summary and the map's page say it (the page's own words: a test
/// holds them to it).
const PRICES_AS_OF: &str = "December 2026";

/// Anthropic's list prices for the Claude API, from the Claude API guide (the claude-api skill of
/// Claude Code 2.1.332: shared/models.md), as of 2026-12-03 (PRICES_AS_OF). Where models.md names no price, cache
/// writes cost 1.25 times the input price (kept 5 minutes) or 2 times (kept an hour), and cache
/// reads 0.1 times (shared/prompt-caching.md, "Economics"); Claude Mythos 5.2, 5.1 and 5 cost what
/// Claude Fable 5.2, 5.1 and 5 do (models.md). The same as Claude Code's own cost of the
/// benchmark's runs (their costUSD) for Opus 5.5, Sonnet 5.5, Fable 5.2, and Haiku 5.5's prompts
/// of 100K tokens or fewer. A model not here is not priced, never guessed.
const PRICES: [Price; PRICED] = [
    Price { id: "claude-fable-5-2", name: "Fable 5.2", rates: rates(8.0, 10.0, 16.0, 0.20, 40.0), long: None },
    Price { id: "claude-opus-5-5", name: "Opus 5.5", rates: rates(4.0, 5.0, 8.0, 0.20, 20.0), long: None },
    Price { id: "claude-sonnet-5-5", name: "Sonnet 5.5", rates: rates(2.0, 2.5, 4.0, 0.10, 10.0), long: None },
    Price { id: "claude-haiku-5-5", name: "Haiku 5.5", rates: rates(0.10, 0.125, 0.20, 0.01, 0.50), long: Some((100_000, rates(0.50, 0.625, 1.0, 0.05, 2.50))) },
    Price { id: "claude-mythos-5-2", name: "Mythos 5.2", rates: rates(8.0, 10.0, 16.0, 0.20, 40.0), long: None },
    Price { id: "claude-fable-5-1", name: "Fable 5.1", rates: rates(10.0, 12.5, 20.0, 0.25, 50.0), long: None },
    Price { id: "claude-mythos-5-1", name: "Mythos 5.1", rates: rates(10.0, 12.5, 20.0, 0.25, 50.0), long: None },
    Price { id: "claude-fable-5", name: "Fable 5", rates: rates(10.0, 12.5, 20.0, 1.0, 50.0), long: None },
    Price { id: "claude-mythos-5", name: "Mythos 5", rates: rates(10.0, 12.5, 20.0, 1.0, 50.0), long: None },
    Price { id: "claude-opus-5", name: "Opus 5", rates: rates(5.0, 6.25, 10.0, 0.50, 25.0), long: None },
    Price { id: "claude-opus-4-8", name: "Opus 4.8", rates: rates(5.0, 6.25, 10.0, 0.50, 25.0), long: None },
    Price { id: "claude-sonnet-5", name: "Sonnet 5", rates: rates(2.0, 2.5, 4.0, 0.20, 10.0), long: None },
];

/// The model a reply's line names, as PRICES knows it: its id, or its id with a date after it
/// ("claude-opus-5-5-20261201"); None for any other, and for Claude Code's own rows ("<synthetic>").
fn priced(model: &str) -> Option<usize> {
    PRICES.iter().position(|p| model.strip_prefix(p.id).is_some_and(|rest| rest.is_empty() || (rest.len() == 9 && rest.starts_with('-') && rest[1..].bytes().all(|b| b.is_ascii_digit()))))
}

/// A model's list prices for one reply, by its tokens (input, cache writes, cache reads, output):
/// a prompt (input and cache) past the model's long size at its prices there, every kind.
fn rates_at(p: &Price, tok: [u64; 4]) -> Rates {
    match p.long {
        Some((past, long)) if tok[0] + tok[1] + tok[2] > past => long,
        _ => p.rates,
    }
}

/// What one reply cost at a model's list prices, in dollars: its tokens by kind (input, cache
/// writes, cache reads, output), `hour` of its cache writes kept an hour (the rest 5 minutes); a
/// prompt (input and cache) past the model's long size at its prices there, every kind.
fn cost(p: &Price, tok: [u64; 4], hour: u64) -> f64 {
    let r = rates_at(p, tok);
    let hour = hour.min(tok[1]);
    (tok[0] as f64 * r.input + (tok[1] - hour) as f64 * r.write + hour as f64 * r.write_hour + tok[2] as f64 * r.read + tok[3] as f64 * r.output) / 1e6
}

/// The model estimate as the map shows it, in hundredths of a cent: the priced models the helpers
/// ran on (most tokens first: each one's index in PRICES, tokens and what they cost there), what
/// they cost in all as they ran (`now`: those added), the tokens on other models or with none
/// recorded (left out), what the same priced tokens would cost on each of the benchmark's models,
/// and how many of them no setting moves (`stays`: on each model at what they cost as they ran).
#[derive(Clone, Debug, PartialEq)]
pub struct ModelEst {
    pub ran: Vec<(usize, u64, u64)>,
    pub now: u64,
    pub unpriced: u64,
    pub on: [u64; BENCHED],
    pub stays: u64,
}

/// The least the helpers must have cost as they ran for the estimate to be shown, in hundredths of
/// a cent: 10 cents. Below it, its dollars, said to the cent, could not tell the models apart (the
/// page has the same floor, MODEL_FLOOR, in cents).
const FLOOR: u64 = 1_000;

impl ModelEst {
    /// The benchmark's model that would cost the least (of two the same, the cheaper one's,
    /// later in PRICES).
    fn cheapest(&self) -> usize {
        (0..BENCHED).fold(0, |best, j| if self.on[j] <= self.on[best] { j } else { best })
    }
}

/// Dollars as the estimate says them, from hundredths of a cent: "$0.87", "$26.17", "$412" from
/// $100 on (about, so whole dollars), "under $0.01".
fn dollars(units: u64) -> String {
    let cents = (units + 50) / 100;
    match cents {
        0 => "under $0.01".to_string(),
        10_000.. => format!("${}", group((units + 5_000) / 10_000)),
        _ => format!("${}.{:02}", cents / 100, cents % 100),
    }
}

/// Hundredths of a cent as the map's data gives them, in cents: 83071 is 830.71, 150 is 1.5, 100
/// is 1.
fn cents_json(units: u64) -> Json {
    let text = format!("{}.{:02}", units / 100, units % 100);
    Json::Num(text.trim_end_matches('0').trim_end_matches('.').to_string())
}

impl Totals {
    /// The model estimate, or None when there is nothing to show: no reply of a helper or a
    /// workflow's agent on a priced model in the window, less than FLOOR as they ran, or none of
    /// the benchmark's models would cost less than they did (they all ran on the cheapest already,
    /// or the rest is work no setting moves).
    pub fn model_est(&self) -> Option<ModelEst> {
        let mut ran: Vec<(usize, u64, u64)> = (0..PRICED).filter(|&m| self.model_tokens[m] > 0).map(|m| (m, self.model_tokens[m], units(self.model_cost[m]))).collect();
        ran.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let now = ran.iter().map(|r| r.2).sum::<u64>();
        let on = self.cost_on.map(units);
        (now >= FLOOR && on.iter().any(|&c| c < now)).then_some(ModelEst { ran, now, unpriced: self.unpriced, on, stays: self.stays })
    }
}

/// The estimate's block in the map's data: the priced models the helpers ran on (id, tokens,
/// cents), their tokens on other models or with none recorded, those of their tokens no setting
/// moves, the same work on each of the benchmark's models (id, cents), dearest first; and for the
/// line for another model, the system fewer runs on (`os`: "windows" has PowerShell's form of it),
/// Claude Code's folder (`claudeDir`: "usual", ~/.claude, or "set", the one CLAUDE_CONFIG_DIR
/// names), and what is set already (`setModel`: the model CLAUDE_CODE_SUBAGENT_MODEL names, an id
/// of PRICES, "other" or ""; `setForce`: CLAUDE_CODE_SUBAGENT_MODEL_FORCE on; `setModelFrom` and
/// `setForceFrom`: where each is set, "settings", "shell" or "": the last keys, added later, so a
/// page of before passes them over).
fn models_json(e: &ModelEst, m: &Map) -> Json {
    let ran = e.ran.iter().map(|&(k, tokens, units)| Json::o(vec![("id", PRICES[k].id.into()), ("tokens", Json::from(tokens)), ("cents", cents_json(units))])).collect();
    let on = (0..BENCHED).map(|j| Json::o(vec![("id", PRICES[j].id.into()), ("cents", cents_json(e.on[j]))])).collect();
    Json::o(vec![
        ("ran", Json::Arr(ran)),
        ("unpriced", Json::from(e.unpriced)),
        ("stays", Json::from(e.stays)),
        ("on", Json::Arr(on)),
        ("os", m.os.into()),
        ("claudeDir", m.claude_dir.into()),
        ("setModel", m.set_model.into()),
        ("setForce", Json::Bool(m.set_force)),
        ("setModelFrom", m.set_model_from.into()),
        ("setForceFrom", m.set_force_from.into()),
    ])
}

/// CLAUDE_CODE_SUBAGENT_MODEL and CLAUDE_CODE_SUBAGENT_MODEL_FORCE as Claude Code gets them: the
/// "env" of its settings.json (in its folder, `claude`), else fewer's own environment (`var`: a
/// shell's export reaches both; inside Claude Code, settings.json's "env" is there too). The model
/// as the map names it: an id of PRICES (its own, dated, or the Claude API's alias for it: haiku,
/// sonnet, opus or best, fable), "other" for any other, "" for none ("inherit" and "default" name
/// none); FORCE on as Claude Code turns a switch on: "1", "true", "yes" or "on", in any letter case
/// (env-vars.md); and where each is set, the model's and FORCE's, whatever it says: "settings"
/// (settings.json's "env": a value there takes the place of a shell's, so a shell's line for it
/// would do nothing, and a line for it there takes the place of the one it has), "shell" (fewer's
/// own environment) or "" (neither).
fn subagent_set(claude: Option<&Path>, var: &dyn Fn(&str) -> Option<String>) -> (&'static str, bool, &'static str, &'static str) {
    let settings = claude.and_then(|d| std::fs::read(d.join("settings.json")).ok()).and_then(|t| json::parse(&t).ok());
    let get = |k: &str| match settings.as_ref().and_then(|s| s.get("env")).and_then(|e| e.get(k)) {
        Some(Json::Str(v) | Json::Num(v)) => Some((v.clone(), "settings")),
        _ => var(k).map(|v| (v, "shell")),
    };
    let (model, model_from) = get("CLAUDE_CODE_SUBAGENT_MODEL").unwrap_or_default();
    let model = model.trim().to_ascii_lowercase();
    let id = match model.strip_suffix("[1m]").unwrap_or(&model) {
        "" | "inherit" | "default" => "",
        "haiku" => "claude-haiku-5-5",
        "sonnet" => "claude-sonnet-5-5",
        "opus" | "best" => "claude-opus-5-5",
        "fable" => "claude-fable-5-2",
        other => priced(other).map_or("other", |k| PRICES[k].id),
    };
    let (force, force_from) = get("CLAUDE_CODE_SUBAGENT_MODEL_FORCE").unwrap_or_default();
    let on = matches!(force.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on");
    (id, on, model_from, force_from)
}

/// Claude Code's folder, for where the page says its settings.json is: "usual" (~/.claude in the
/// home folder `home`, and when it is not known) or "set" (another, as CLAUDE_CONFIG_DIR names it).
fn claude_dir(claude: &Result<PathBuf, String>, home: Option<PathBuf>) -> &'static str {
    match claude {
        Ok(d) if home.map(|h| h.join(".claude")).as_ref() != Some(d) => "set",
        _ => "usual",
    }
}

/// The estimate in the summary, one line: what the helpers cost as they ran and on each of the
/// benchmark's models that would cost less, at API list prices (PRICES_AS_OF), about; the work no
/// setting moves, when there is some; that answers may differ, and that on a plan (no dollars a
/// token) a smaller model uses less of its limits; and the settings for the cheapest that are not
/// set already, as they go in Claude Code's settings.json (whose "env" takes the place of a
/// shell's), or that both are set already (`set`: the model CLAUDE_CODE_SUBAGENT_MODEL names, as
/// subagent_set says it; `force`: its FORCE on).
fn models_line(e: &ModelEst, set: &str, force: bool) -> String {
    let names: Vec<String> = e.ran.iter().map(|&(m, _, _)| PRICES[m].name.to_string()).collect();
    let left = if e.unpriced > 0 { format!("; left out: {} tokens whose model has no list price here or is not recorded", human(e.unpriced)) } else { String::new() };
    let less: Vec<String> = (0..BENCHED).filter(|&j| e.on[j] < e.now).map(|j| format!("{} on {}", dollars(e.on[j]), PRICES[j].name)).collect();
    let stays = if e.stays > 0 { format!(" Forks of your chats and fewer workflow's own sessions ({} tokens) stay on the chat's model, so each amount has them as they ran.", human(e.stays)) } else { String::new() };
    let pick = &PRICES[e.cheapest()];
    let try_it = match (set == pick.id, force) {
        (true, true) => format!("CLAUDE_CODE_SUBAGENT_MODEL and CLAUDE_CODE_SUBAGENT_MODEL_FORCE put them on {} already: what ran on another model most likely ran before they were set.", pick.name),
        (true, false) => format!("CLAUDE_CODE_SUBAGENT_MODEL names {} already; to move Explore, Plan and the helpers given a model of their own too: \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json.", pick.name),
        (false, true) => format!("To try {}: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"{}\" in the \"env\" of Claude Code's settings.json (CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: it moves Explore, Plan and the helpers given a model of their own too).", pick.name, pick.id),
        (false, false) => format!("To try {}: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"{}\" and \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json (the second moves Explore, Plan and the helpers given a model of their own too).", pick.name, pick.id),
    };
    format!("  Helpers and workflows on another model, at API list prices ({PRICES_AS_OF}): about {} as they ran ({}{left}), {}.{stays} Answers may differ. On a Claude plan, a smaller model also uses less of its limits. {try_it}\n", dollars(e.now), and_list(&names), and_list(&less))
}

// ---------------------------------------------------------------------------- the three reports

/// Dollars in hundredths of a cent, as the estimates count amounts.
fn units(d: f64) -> u64 {
    (d.max(0.0) * 10_000.0).round() as u64
}

/// The MCP tools a chat's first request must send whole for the tool search report to speak of
/// the chat: a few that a person keeps loaded on purpose (a server's alwaysLoad) are not many.
const MCP_MANY: u64 = 10;

/// A chat's start (its first reply's prompt, input and cache) from which on the tool search
/// report speaks where the chats' records do not name their tools: room for what Claude Code
/// itself takes for many MCP tools (ENABLE_TOOL_SEARCH=auto: definitions of 10% of the context
/// window, 20,000 tokens of 200,000) on top of a start with none (about 10,000 tokens: Claude
/// Code 2.1.332 alone, against a made-up API).
const START_LARGE: u64 = 30_000;

/// How Claude Code's tool search is turned on, as its documentation says it (read 2026-12-09:
/// https://code.claude.com/docs/en/mcp#configure-tool-search and
/// https://code.claude.com/docs/en/env-vars, ENABLE_TOOL_SEARCH). It is on by default ("MCP tools
/// are deferred and discovered on demand"); ENABLE_TOOL_SEARCH `false` loads all tools upfront,
/// `auto` those that total under 10% of the context window, and the value may go in
/// settings.json's "env"; CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS keeps it off whatever
/// ENABLE_TOOL_SEARCH says; a deny rule for ToolSearch loads the MCP tools upfront; a server's
/// alwaysLoad loads its tools whatever the setting. Fewer sets none of them.
const TOOL_SEARCH_ON: &str = "To turn it on: \"ENABLE_TOOL_SEARCH\": \"true\" in the \"env\" of Claude Code's settings.json (it stays off while CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS is set, ToolSearch is denied, or a server has alwaysLoad).";

/// What tool search does, in the report's words.
const TOOL_SEARCH_DOES: &str = "Claude Code's tool search would keep them out of the start, loading a tool only when it is needed.";

/// The Claude Code setting for the main conversation's cache lifetime, as its documentation says
/// it (read 2026-12-09: https://code.claude.com/docs/en/prompt-caching#cache-lifetime and
/// https://code.claude.com/docs/en/settings-reference#promptcachettl): a key of settings.json,
/// "5m" or "1h", from Claude Code 2.1.242 on. Unset, the main conversation gets an hour on a
/// Claude subscription within its plan's usage, and 5 minutes with usage credits, an API key or
/// a cloud provider. Fewer does not set it.
const CACHE_TTL_KEY: &str = "promptCacheTtl";

/// The cache report: the tokens the replies read from the prompt cache, wrote to it and read as
/// plain input; what each cost (`cost`, in that order) and what the cache reads would have cost
/// as plain input, in hundredths of a cent; and the tokens in no dollars (a model with no price).
#[derive(Clone, Debug, PartialEq)]
pub struct CacheReport {
    pub read: u64,
    pub written: u64,
    pub plain: u64,
    pub cost: [u64; 3],
    pub as_plain: u64,
    pub unpriced: u64,
}

impl CacheReport {
    fn total(&self) -> u64 {
        self.read + self.written + self.plain
    }

    /// The part read from the cache, in whole percent (a half goes up).
    pub fn pct(&self) -> u64 {
        (self.read * 100 + self.total() / 2) / self.total().max(1)
    }

    fn line(&self) -> String {
        let total = self.total();
        let part = if self.read == 0 { "0%".to_string() } else { share(self.read, total) };
        let mut out = format!("  The cache: of the {} tokens your chats read, {} ({part}) came from the prompt cache, {} were written to it and {} were plain input.", human(total), human(self.read), human(self.written), human(self.plain));
        if self.unpriced < total {
            let left = if self.unpriced > 0 { format!("; left out: {} tokens on a model with no list price here", human(self.unpriced)) } else { String::new() };
            // (no tokens of a kind: "$0", not "under $0.01")
            let usd = |units: u64| if units == 0 { "$0".to_string() } else { dollars(units) };
            out.push_str(&format!(
                " At API list prices ({PRICES_AS_OF}), about: {} for the cache reads ({} had they been plain input), {} for the cache writes and {} for the plain input{left}.",
                usd(self.cost[0]),
                usd(self.as_plain),
                usd(self.cost[1]),
                usd(self.cost[2])
            ));
        }
        out.push('\n');
        out
    }

    fn json(&self) -> Json {
        let cents = Json::o(vec![("read", cents_json(self.cost[0])), ("written", cents_json(self.cost[1])), ("plain", cents_json(self.cost[2])), ("readAsPlain", cents_json(self.as_plain))]);
        Json::o(vec![("read", Json::from(self.read)), ("written", Json::from(self.written)), ("plain", Json::from(self.plain)), ("hitPercent", Json::from(self.pct())), ("cents", cents), ("unpriced", Json::from(self.unpriced))])
    }
}

/// The tool search report. `Told`: by the chats' own records: in `chats` of the `of` whose record
/// names their tools, MCP_MANY or more MCP tools load in full at the start, about `tools` a chat,
/// their definitions about `tokens` (characters/4). `Start`: no record names the tools; a new
/// chat starts at this many tokens (the median first reply's prompt), START_LARGE or more.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolsReport {
    Told { chats: u64, of: u64, tools: u64, tokens: u64 },
    Start(u64),
}

impl ToolsReport {
    fn line(&self) -> String {
        match self {
            ToolsReport::Told { chats, of, tools, tokens } => {
                format!("  Tool search: in {chats} of {}, about {tools} MCP tools load in full at the start: about {} tokens that every reply reads again. {TOOL_SEARCH_DOES} {TOOL_SEARCH_ON}\n", words(*of, "chat"), human(*tokens))
            }
            ToolsReport::Start(start) => {
                format!("  Tool search: a new chat starts at {} tokens, and your chats' records do not name the tools it loads. If many MCP tools load there: {TOOL_SEARCH_DOES} {TOOL_SEARCH_ON}\n", group(*start))
            }
        }
    }

    fn json(&self) -> Json {
        match self {
            ToolsReport::Told { chats, of, tools, tokens } => Json::o(vec![("told", Json::Bool(true)), ("chats", Json::from(*chats)), ("of", Json::from(*of)), ("tools", Json::from(*tools)), ("tokens", Json::from(*tokens))]),
            ToolsReport::Start(start) => Json::o(vec![("told", Json::Bool(false)), ("start", Json::from(*start))]),
        }
    }
}

/// The cache-time report: the replies that came after a pause only the 1-hour cache outlasts and
/// their tokens (written again with the 5-minute cache, read with the 1-hour one); the chats' own
/// cache writes and reads with the 5-minute cache and with the 1-hour one, in hundredths of a
/// cent; and which of the two the chats use now (Some(true): the 1-hour cache; None: their
/// records do not say).
#[derive(Clone, Debug, PartialEq)]
pub struct TimeReport {
    pub replies: u64,
    pub tokens: u64,
    pub five: u64,
    pub hour: u64,
    pub now: Option<bool>,
}

impl TimeReport {
    /// Whether the 1-hour cache is the cheaper one.
    pub fn hour_cheaper(&self) -> bool {
        self.hour < self.five
    }

    fn line(&self) -> String {
        let hour = self.hour_cheaper();
        let (cheap, other, ttl) = if hour { ("1-hour", "5-minute", "1h") } else { ("5-minute", "1-hour", "5m") };
        let advice = match self.now {
            Some(now) if now == hour => format!("The {cheap} cache is cheaper for you, and your chats use it now."),
            Some(_) => format!("The {cheap} cache is cheaper for you; your chats use the {other} one now. To switch: \"{CACHE_TTL_KEY}\": \"{ttl}\" in Claude Code's settings.json (Claude Code 2.1.242 or later)."),
            None => format!("The {cheap} cache is cheaper for you: \"{CACHE_TTL_KEY}\": \"{ttl}\" in Claude Code's settings.json sets it (Claude Code 2.1.242 or later)."),
        };
        format!(
            "  Cache time: {} came 5 to 60 minutes after the reply before. By then the 5-minute cache has dropped the chat and writes it again ({} tokens); the 1-hour cache still holds it, and charges more for every write. Your chats' cache writes and reads, at API list prices ({PRICES_AS_OF}): about {} with the 5-minute cache, {} with the 1-hour one. {advice}\n",
            words(self.replies, "reply"),
            human(self.tokens),
            dollars(self.five),
            dollars(self.hour)
        )
    }

    fn json(&self) -> Json {
        let ttl = |hour: bool| if hour { "1h" } else { "5m" };
        let cents = Json::o(vec![("fiveMinutes", cents_json(self.five)), ("oneHour", cents_json(self.hour))]);
        Json::o(vec![("replies", Json::from(self.replies)), ("tokens", Json::from(self.tokens)), ("cents", cents), ("cheaper", ttl(self.hour_cheaper()).into()), ("now", self.now.map_or("", ttl).into())])
    }
}

impl Totals {
    /// The cache report, or None when the replies read no tokens.
    pub fn cache_report(&self) -> Option<CacheReport> {
        let [plain, written, read] = self.cache.tok;
        let c = &self.cache;
        (plain + written + read > 0).then(|| CacheReport { read, written, plain, cost: [units(c.cost[2]), units(c.cost[1]), units(c.cost[0])], as_plain: units(c.as_plain), unpriced: c.unpriced })
    }

    /// The tool search report, or None: no chat's record shows MCP_MANY MCP tools sent whole, and
    /// either one names its tools or shows tools deferred (so it is known), or a new chat starts
    /// under START_LARGE.
    pub fn tools_report(&self) -> Option<ToolsReport> {
        let t = &self.tools;
        if t.many > 0 {
            let each = |n: u64| (n + t.many / 2) / t.many;
            return Some(ToolsReport::Told { chats: t.many, of: t.told, tools: each(t.tools), tokens: each(t.chars / 4) });
        }
        if t.told > 0 || t.deferred > 0 {
            return None;
        }
        // (the median as the token card takes it: "a new chat starts at")
        let mut starts = t.starts.clone();
        starts.sort_unstable();
        starts.get(starts.len() / 2).copied().filter(|&s| s >= START_LARGE).map(ToolsReport::Start)
    }

    /// The cache-time report, or None: no reply came after a pause only the 1-hour cache
    /// outlasts, or the two ways cost the same as they are said.
    pub fn time_report(&self) -> Option<TimeReport> {
        let g = &self.gaps;
        let (five, hour) = (units(g.cost[0]), units(g.cost[1]));
        let now = match g.wrote[1].cmp(&g.wrote[0]) {
            std::cmp::Ordering::Greater => Some(true),
            std::cmp::Ordering::Less => Some(false),
            std::cmp::Ordering::Equal => None,
        };
        (g.replies > 0 && dollars(five) != dollars(hour)).then_some(TimeReport { replies: g.replies, tokens: g.tokens, five, hour, now })
    }

    /// The reports' lines for the summary: those with something to say.
    fn report_lines(&self) -> Vec<String> {
        [self.cache_report().map(|r| r.line()), self.tools_report().map(|r| r.line()), self.time_report().map(|r| r.line())].into_iter().flatten().collect()
    }

    /// The reports' block in the map's data (`cache`, `toolSearch`, `cacheTime`: numbers and ids
    /// only, each only when it has something to say), or None when none has.
    fn reports_json(&self) -> Option<Json> {
        let blocks: Vec<(&str, Json)> = [("cache", self.cache_report().map(|r| r.json())), ("toolSearch", self.tools_report().map(|r| r.json())), ("cacheTime", self.time_report().map(|r| r.json()))]
            .into_iter()
            .filter_map(|(k, v)| v.map(|v| (k, v)))
            .collect();
        (!blocks.is_empty()).then(|| Json::o(blocks))
    }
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

    /// Whether its tokens are by Fewer's own records (the outputs it shortened, each kept whole
    /// in its store with its full size), not estimated from the chats.
    fn recorded(&self) -> bool {
        matches!(self.id, "short-output" | "smaller-chats")
    }
}

/// Each switch as the summary names it.
fn switch_name(id: &str) -> &'static str {
    match id {
        "short-output" => "shorter command output",
        "smaller-chats" => "smaller chats",
        "whole-files" => "whole files in one read",
        "read-ahead" => "read-ahead",
        "web-short" => "short web answers",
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
    /// the switches: those on hold only what Fewer's own records count (the outputs it shortened,
    /// each kept whole in its store with its full size: Switch::recorded); those off, what they
    /// could save
    pub switches: Vec<Switch>,
    /// what Fewer's features that keep no record may have saved, estimated from the chats
    /// (estimates): not counted, so in none of the map's totals (not in what Fewer saved, in no
    /// activity's `before`, in no ring and no percent of the page, in no part of the data); the
    /// summary says them in a line of their own
    pub estimated: Vec<Switch>,
    /// why the chats were not read (Fewer reads them only while it saves them)
    pub not_read: bool,
    /// Fewer is off now, after it was on: what it saved in the window while it was on (the
    /// summary says it; the map's switches are the ones on now)
    pub off_saved: Option<u64>,
    /// for where the model estimate's line goes: the system fewer runs on (std::env::consts::OS;
    /// "windows" has PowerShell's form of it), and Claude Code's folder ("usual" or "set": the
    /// one CLAUDE_CONFIG_DIR names); and what is set already (subagent_set): the model
    /// CLAUDE_CODE_SUBAGENT_MODEL names (an id of PRICES, "other", "" for none), whether
    /// CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on, and where each is set ("settings", "shell" or "")
    pub os: &'static str,
    pub claude_dir: &'static str,
    pub set_model: &'static str,
    pub set_force: bool,
    pub set_model_from: &'static str,
    pub set_force_from: &'static str,
    /// what Fewer saved, counted (saved.rs): the card's number, the switches on take theirs from it
    pub counted: crate::saved::Count,
    /// what each way of making chats small (saved.rs WAYS) would have saved, replayed forward on
    /// the same threads
    pub would: [crate::saved::Would; 3],
    /// where the tokens go (observe.rs): None when there is nothing to say
    pub observe: Option<crate::observe::Observe>,
}

/// Tokens by activity, rounded.
fn rounded(v: &[f64; 8]) -> [u64; 8] {
    v.map(|x| x.max(0.0).round() as u64)
}

impl Map {
    /// What the token card and the line above the prompt say of this map (tokens::Saved): the
    /// tokens Claude read and wrote, about how many Fewer saved and what more could save, by
    /// name. None when the chats were not read, are fewer than MIN_CHATS, or used no tokens.
    pub fn card_saved(&self) -> Option<crate::tokens::Saved> {
        if self.not_read {
            return None;
        }
        let more = self.switches.iter().filter(|s| !s.on && s.total() > 0).map(|s| (switch_name(s.id).to_string(), s.total())).collect();
        let c = &self.counted;
        // (the same two numbers as the page's center: the map's tokens (Claude read and wrote,
        // every session: more than the replies re-read, so a smaller part), and what the switches
        // on saved, which is the count shared among them; while Fewer is off, the count)
        let on = self.switches.iter().any(|s| s.on);
        let saved = if on { self.saved().iter().sum() } else { c.saved.max(0) as u64 };
        Some(crate::tokens::Saved {
            days: self.days,
            used: self.t.total(),
            saved,
            more,
            agents_used: self.t.tokens[HELP],
            agents_saved: c.agents_saved.max(0) as u64,
            lost: c.saved.min(0).unsigned_abs(),
            fresh: c.fresh,
            compact: c.compact,
            handoff: c.handoff,
            short: c.short,
            chats: self.t.chats,
            would: crate::saved::WAYS.into_iter().zip(self.would).collect(),
            would_days: self.days,
            ..Default::default()
        })
    }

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

    /// By activity, whether its tokens without Fewer are known by Fewer's own records alone: no
    /// switch on that only estimates saved any of them (so also where nothing was saved).
    pub fn exact(&self) -> [bool; 8] {
        let mut e = [true; 8];
        for sw in self.switches.iter().filter(|s| s.on && !s.recorded()) {
            for k in 0..8 {
                e[k] &= sw.effect[k] == 0;
            }
        }
        e
    }

    /// The map's data, as the contract says it: the model estimate's block after it, only when
    /// there is one, then the three reports' block (`reports`), only when one of them has
    /// something to say (the contract's version 1 all the same: a page that does not know a block
    /// passes it over).
    /// Each activity with its tokens without Fewer (`before`: its tokens and what was saved in it)
    /// and whether they are exact (`exact`), for the page's rings: a page of before passes them over.
    pub fn json(&self) -> Json {
        let (saved, exact) = (self.saved(), self.exact());
        let acts = (0..8)
            .map(|k| {
                Json::o(vec![
                    ("id", IDS[k].into()),
                    ("tokens", Json::from(self.t.tokens[k])),
                    ("count", Json::from(self.t.count[k])),
                    ("saved", Json::from(saved[k])),
                    ("before", Json::from(self.t.tokens[k] + saved[k])),
                    ("exact", Json::Bool(exact[k])),
                ])
            })
            .collect();
        let switches = self
            .switches
            .iter()
            .map(|s| {
                let effect = (0..8).filter(|&k| s.effect[k] > 0).map(|k| (IDS[k].to_string(), Json::from(s.effect[k]))).collect();
                Json::o(vec![("id", s.id.into()), ("on", Json::Bool(s.on)), ("by", s.by.into()), ("effect", Json::Obj(effect))])
            })
            .collect();
        let mut fields = vec![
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
        ];
        fields.extend(self.observe.as_ref().map(|o| ("observe", o.json())));
        fields.extend(self.t.model_est().map(|e| ("models", models_json(&e, self))));
        fields.extend(self.t.reports_json().map(|r| ("reports", r)));
        // (what Fewer saved, as saved.rs counted it, only when a thread was counted: the tokens the
        // replies re-read, what was saved (below zero: what it cost), what it is counted from, the
        // size after a compaction taken and where from, and where each thread's compaction point
        // without Fewer was taken from)
        let c = &self.counted;
        if !c.threads.is_empty() {
            let from = |f: &str| Json::from(c.threads.iter().filter(|t| t.point.from == f).count());
            fields.push((
                "counted",
                Json::o(vec![
                    ("used", Json::from(c.used)),
                    ("saved", Json::from(c.saved)),
                    ("fresh", Json::from(c.fresh)),
                    ("compact", Json::from(c.compact)),
                    ("handoff", Json::from(c.handoff)),
                    ("short", Json::from(c.short)),
                    ("threads", Json::from(c.threads.len())),
                    ("after", Json::from(c.after)),
                    ("afterFrom", c.after_from.into()),
                    ("points", Json::o(vec![("chat", from("chat")), ("person", from("person")), ("window", from("window"))])),
                ]),
            ));
            // (what each way of making chats small would have saved on the same records, replayed
            // forward: the tokens of the threads it touches, what it would have saved of them
            // (below zero: cost), every thread's tokens, how many times it would have come)
            let ways = crate::saved::WAYS
                .iter()
                .zip(&self.would)
                .map(|(w, x)| Json::o(vec![("id", w.id().into()), ("tokens", Json::from(x.touched)), ("saved", Json::from(x.saved())), ("all", Json::from(x.all)), ("times", Json::from(x.times))]))
                .collect();
            fields.push(("would", Json::Arr(ways)));
        }
        Json::o(fields)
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
    /// Fewer saved, each switch that could save more with its tokens, and apart from them, after a
    /// blank line (no saving of Fewer's), the helpers on another model (the model estimate's line,
    /// when there is one), then the three reports (the cache, tool search, cache time), each a
    /// line when it has something to say.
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
        // (what was not counted: apart, and in no total)
        let guessed: Vec<String> = self.estimated.iter().filter(|s| s.total() > 0).map(|s| format!("{} ({})", switch_name(s.id), s.detail)).collect();
        if !guessed.is_empty() {
            out.push_str(&format!("  Estimated, not counted (in no total): {}\n", and_list(&guessed)));
        }
        let more: Vec<&Switch> = self.switches.iter().filter(|s| !s.on && s.total() > 0).collect();
        if !more.is_empty() {
            out.push_str("  Could save more:\n");
            for s in more {
                out.push_str(&format!("    {}: about {} tokens in {days} ({})\n", switch_name(s.id), human(s.total()), s.detail));
            }
        }
        // (where the tokens go: a few lines of numbers, the largest first)
        if let Some(o) = &self.observe {
            let lines = o.lines();
            if !lines.is_empty() {
                out.push_str("  Where your tokens go:\n");
                for l in lines {
                    out.push_str(&format!("    {l}\n"));
                }
            }
        }
        let (est, reports) = (self.t.model_est(), self.t.report_lines());
        if est.is_some() || !reports.is_empty() {
            out.push('\n');
        }
        if let Some(e) = est {
            out.push_str(&models_line(&e, self.set_model, self.set_force));
        }
        for l in &reports {
            out.push_str(l);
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
pub(crate) fn utc(secs: i64) -> String {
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

/// What Fewer's features that keep no record may have saved, each with its estimate where the
/// chats show it was used (`ahead`: read-ahead is not turned off), in the map's order: estimated,
/// not counted, so in no total of the map (Map::estimated); the summary says them apart, each with
/// "about" and "estimated". (Up to 1.2.20's map, and 1.3's before 2026-12-09, they were switches
/// on, in what Fewer saved, with a fifth: half of the tokens of the agents run as fewer-worker,
/// which nothing had measured, and which was 99.96% of what the founder's own map said Fewer
/// saved. That one is gone: of lean helpers the map says no number.)
fn estimates(chats: &[(String, Vec<PathBuf>)], since: &str, cutoff: SystemTime, ahead: bool) -> Vec<Switch> {
    let e = est_chats(chats, since, cutoff);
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
    // (what Fewer saved, counted (saved.rs): each thread replayed as it would have been without
    // what Fewer did; shared among the shortened outputs' activities and, for the smaller chats,
    // the replies' own. Two switches on now; while Fewer is off, what it saved before is no
    // switch's: an off switch's tokens are what it would save, taken off the tokens in the map's
    // preview, and these were kept out already. The summary says them)
    let threads = std::mem::take(&mut t.threads);
    let counted = crate::saved::count(&threads, &crate::saved::read_marks(home));
    // (what each way of making chats small would have saved, the same threads replayed forward;
    // a compaction leaves the person's own middle size after one, where they have one)
    let compacted = (counted.after_from == "person").then_some(counted.after);
    let would = crate::saved::WAYS.map(|w| crate::saved::would(&threads, Some(w), compacted));
    drop(threads);
    let total = counted.saved.max(0) as u64;
    let parts = crate::saved::shares(&counted.by, total);
    let mut short = [0u64; 8];
    short.copy_from_slice(&parts[..8]);
    let smaller = crate::saved::shares(&t.share, parts[8]);
    t.short = short.map(|x| x as f64);
    t.agent_short = [0.0; 7];
    for tc in &counted.threads {
        t.agent_short[usize::from(tc.kind).min(6)] += tc.saved.max(0) as f64;
    }
    let mut switches = Vec::new();
    if on && short.iter().any(|&x| x > 0) {
        switches.push(Switch { id: "short-output", on: true, by: "fewer", effect: short, detail: words(t.shortened, "output") });
    }
    if on && smaller.iter().any(|&x| x > 0) {
        let detail = format!("{}, {}, {}", words(counted.fresh, "fresh chat"), words(counted.compact, "compaction"), words(counted.handoff, "fresh helper"));
        switches.push(Switch { id: "smaller-chats", on: true, by: "fewer", effect: smaller, detail });
    }
    // (what Fewer's features that keep no record may have saved, estimated: while Fewer is on,
    // each where the chats show it was used; read-ahead while `ahead = off` does not turn it off.
    // Not counted, so no switch of the map's and in none of its totals: said apart)
    let estimated = if on { estimates(&chats, &since, cutoff, config::get(&cfg, "ahead") != Some("off")) } else { Vec::new() };
    let long = rounded(&t.long);
    if !crate::tokens::plugin_installed(places.claude.as_ref().ok().map(PathBuf::as_path)) && long.iter().any(|&x| x > 0) {
        let detail = format!("{} re-read over {} tokens a reply", words(t.long_chats, "chat"), human(LONG));
        switches.push(Switch { id: "clear-reminder", on: false, by: "fewer", effect: long, detail });
    }
    // (a smaller start comes with Fewer: while Fewer is off, `fewer on` brings it, and its record
    // alone would read as Fewer on already to `fewer on` and install)
    if on
        && t.replies > 0
        && !crate::savers::skills_whole(&cfg)
        && let Some((names, tokens)) = start_left(places)
    {
        let effect = rounded(&t.share.map(|x| x * tokens as f64));
        if effect.iter().any(|&x| x > 0) {
            let detail = format!("{} listed by name only", words(names.len() as u64, "skill"));
            switches.push(Switch { id: "smaller-start", on: false, by: "fewer", effect, detail });
        }
    }
    let off_saved = (!on && !periods.is_empty()).then_some(total);
    let claude_dir = claude_dir(&places.claude, crate::defaults::home_var().map(PathBuf::from).filter(|h| h.is_absolute()));
    let (set_model, set_force, set_model_from, set_force_from) = subagent_set(places.claude.as_ref().ok().map(PathBuf::as_path), &|k| std::env::var(k).ok());
    let own_ids: HashSet<String> = own.keys().cloned().collect();
    let observe = if reading { crate::observe::read(&chats, &own_ids, &since, cutoff, now_secs, days) } else { None };
    Map { made: format!("{}Z", utc(now_secs)), days, t, fewer_since: periods.first().map(|(s, _)| with_z(s)), switches, estimated, not_read: !reading, off_saved, os: std::env::consts::OS, claude_dir, set_model, set_force, set_model_from, set_force_from, counted, would, observe }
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
    // (skills = all in the store's config: every skill kept whole)
    if crate::savers::skills_whole(&config::read(home)) {
        return Ok((0, None));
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
        let t = read_chat(&paths, since, UNIX_EPOCH, runs, Whose::Person).unwrap_or_default();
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
    fn the_ends_of_turns_and_the_work_in_the_background() {
        use crate::saved::Step;
        let since = "2026-11-01T00:00:00";
        // (a call's result as Claude Code writes it, with its toolUseResult)
        let ran = |ts: &str, tool: &str, res: Json| {
            let part = Json::o(vec![("type", "tool_result".into()), ("tool_use_id", tool.into()), ("content", "started".into())]);
            line(Json::o(vec![("type", "user".into()), ("timestamp", ts.into()), ("toolUseResult", res), ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![part]))]))]))
        };
        let note = |task: &str, how: &str| format!("<task-notification>\n<task-id>{task}</task-id>\n<status>{how}</status>\n<summary>done</summary>\n</task-notification>");
        let queued = |ts: &str, text: &str| line(Json::o(vec![("type", "queue-operation".into()), ("operation", "enqueue".into()), ("timestamp", ts.into()), ("content", text.into())]));
        let version = |l: String, v: &str| l.replacen("{\"type\"", &format!("{{\"version\":\"{v}\",\"type\""), 1);
        let bg = Json::o(vec![("command", "cargo build".into()), ("run_in_background", Json::Bool(true))]);
        let main = [
            version(said("2026-11-25T10:00:00Z", "fix the parser and build it"), "2.1.0"),
            reply("m1", "2026-11-25T10:00:05Z", false, [1, 10, 0, 1], vec![call("b1", "Bash", bg.clone()), call("w1", "Monitor", Json::o(vec![])), bash("f1", "ls")]),
            ran("2026-11-25T10:00:06Z", "b1", Json::o(vec![("backgroundTaskId", "bt1".into())])),
            ran("2026-11-25T10:00:10Z", "w1", Json::o(vec![("taskId", "mt1".into()), ("timeoutMs", Json::from(60_000u64))])),
            result("2026-11-25T10:00:11Z", "f1", "src"),
            reply("m2", "2026-11-25T10:00:15Z", false, [1, 10, 0, 1], vec![]),
            // (1: typed, both running)
            said("2026-11-25T10:00:20Z", "go on with the next part now"),
            reply("m3", "2026-11-25T10:00:25Z", false, [1, 10, 0, 1], vec![]),
            queued("2026-11-25T10:00:50Z", &note("bt1", "completed")),
            // (2: the command ended, the monitor at its time limit (10:01:10); a short answer)
            said("2026-11-25T10:01:40Z", "yes go"),
            reply("m4", "2026-11-25T10:01:45Z", false, [1, 10, 0, 1], vec![call("w2", "Workflow", Json::o(vec![])), call("h1", "Agent", bg.clone())]),
            ran("2026-11-25T10:01:46Z", "w2", Json::o(vec![("status", "started".into())])),
            ran("2026-11-25T10:01:47Z", "h1", Json::o(vec![("status", "async_launched".into()), ("agentId", "ag1".into())])),
            reply("m5", "2026-11-25T10:01:50Z", false, [1, 10, 0, 1], vec![]),
            // (3: a notice, the helper's (any word ends it); a workflow with no task named runs on)
            said("2026-11-25T10:02:00Z", &note("ag1", "done")),
            reply("m6", "2026-11-25T10:02:05Z", false, [1, 10, 0, 1], vec![]),
            // (4: a picture's message is not moved; still the workflow)
            line(Json::o(vec![("type", "user".into()), ("timestamp", "2026-11-25T10:03:00Z".into()), ("message", Json::o(vec![("role", "user".into()), ("content", Json::Arr(vec![Json::o(vec![("type", "image".into())]), Json::o(vec![("type", "text".into()), ("text", "what is in this picture".into())])]))]))])),
            version(reply("m7", "2026-11-25T10:03:05Z", false, [1, 10, 0, 1], vec![]), "2.1.1"),
            // (5: Claude Code started again: its work ended with it)
            said("2026-11-25T10:04:00Z", "now the tests as well please"),
            reply("m8", "2026-11-25T10:04:05Z", false, [1, 10, 0, 1], vec![]),
        ]
        .concat();
        let t = count("turns", &[main], since, &Runs::default());
        let turns: Vec<(bool, bool)> = t.threads.iter().filter(|t| t.agent.is_empty()).flat_map(|t| t.steps.iter()).filter_map(|s| if let Step::Turn { typed, busy } = s { Some((*typed, *busy)) } else { None }).collect();
        assert_eq!(turns, [(true, true), (false, false), (false, true), (false, true), (true, false)]);
        // (what Fewer's fresh chat moves: four words of the person's own, no slash, ! or # line,
        // no @file)
        let user = |text: &str| json::parse(said("2026-11-25T10:00:00Z", text).trim().as_bytes()).unwrap();
        assert_eq!(["fix the parser please", "fix it", "/review the parser now", "look at @src/main.rs and fix it", "# a note for the memory"].map(|x| moves(&user(x))), [true, false, false, false, false]);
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
        let c = crate::saved::count(&t.threads, &[]);
        // (of the 40,000 bytes, Claude Code would have kept 30,000 characters; in tokens a
        // quarter, rounded down)
        let kept = ((30_000 - view.len()) / 4) as i64;
        assert!(kept > 5_000);
        // (1.3, saved.rs: read again by the next two replies; at the third, 195,000 and what was
        // kept out reach where Claude Code would compact this chat (no record says where: past
        // its largest reply, 195,001), so the chat without Fewer is compacted there, to its start,
        // 11: d = 11 - 195,000; after the compaction, nothing)
        assert_eq!(c.saved, kept * 2 + 11 - 195_000, "{c:?}");
        assert_eq!(c.by[TEST].round() as i64, c.saved);
        assert_eq!((t.shortened, c.short), (1, 1));
        // (kept out of the chat's own replies: the main agent's)
        assert_eq!(c.threads.iter().map(|x| (x.kind, x.agent.as_str())).collect::<Vec<_>>(), [(MAIN as u8, "")]);
        // a helper's lines in the chat's own file (as fewer's saved copy of a chat holds them,
        // mixed with the chat's own): what its shortened output kept out waits for that helper's
        // own next replies, never for the chat's next reply, nor for another helper's
        let of = |text: String, agent: &str| text.replace(r#""isSidechain":true"#, &format!(r#""isSidechain":true,"agentId":"{agent}""#));
        let mixed = [
            said("2026-11-25T10:00:00Z", "fix the test"),
            reply("m1", "2026-11-25T10:00:05Z", false, [1, 10, 0, 1], vec![]),
            of(reply("x1", "2026-11-25T10:00:06Z", true, [1, 10, 0, 1], vec![bash("t1", "fewer run --short -- cargo test")]), "e1"),
            of(result("2026-11-25T10:00:30Z", "t1", view).replace(r#"{"type":"user","#, r#"{"type":"user","isSidechain":true,"#), "e1"),
            reply("m2", "2026-11-25T10:01:00Z", false, [1, 10, 0, 1], vec![]),
            of(reply("y1", "2026-11-25T10:01:30Z", true, [1, 10, 0, 1], vec![]), "e2"),
            reply("m3", "2026-11-25T10:02:00Z", false, [1, 10, 0, 1], vec![]),
            of(reply("x2", "2026-11-25T10:02:30Z", true, [1, 10, 0, 1], vec![]), "e1"),
        ]
        .concat();
        let t = count("short-mixed", &[mixed], since, &runs);
        let c = crate::saved::count(&t.threads, &[]);
        // (once: the helper's one later reply; the fault this was: the chat's two later replies)
        assert!(c.saved == kept && c.by[HELP].round() as i64 == kept && t.shortened == 1, "{c:?}");
        // (a chat past 200K: a window of 1M)
        let big = [
            reply("b1", "2026-11-25T10:00:05Z", false, [1, 10, 300_000, 1], vec![bash("t1", "fewer run --short -- cargo test")]),
            result("2026-11-25T10:00:30Z", "t1", view),
            reply("b2", "2026-11-25T10:01:00Z", false, [1, 10, 310_000, 1], vec![]),
        ]
        .concat();
        assert_eq!(crate::saved::count(&count("short-1m", &[big], since, &runs).threads, &[]).saved, kept);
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
        // (helpers.jsonl names no model: their tokens are not priced; the run kept as a chat is
        // that chat's)
        assert_eq!((t.unpriced, t.model_tokens.iter().sum::<u64>()), (29_000, 0));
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

    #[test]
    fn where_the_tokens_go_is_in_the_data_and_the_summary_only_when_there_is_some() {
        let none = sample();
        assert!(none.observe.is_none());
        assert!(!none.json().to_string().contains("\"observe\""));
        assert!(!none.summary().contains("Where your tokens go"));
        let mut o = crate::observe::Observe { tokens: 100, chat_median: Some(447_000), chat_max: 900_000, replies: 4, n_chats: 1, ..Default::default() };
        o.acc.who[0] = [4, 100];
        o.acc.bands[3] = [4, 100];
        let some = Map { observe: Some(o), ..sample() };
        let keys: Vec<String> = some.json().obj().unwrap().iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(keys.last().map(String::as_str), Some("observe"), "{keys:?}");
        assert_eq!(keys[keys.len() - 2], "agents");
        let s = some.summary();
        assert!(s.contains("  Where your tokens go:\n    your chats' own replies re-read 447K tokens each, the largest 900K\n    100% of your tokens are in replies that re-read over 200K\n"), "{s}");
        assert!(!s.contains("\n\n"), "no blank line of its own: {s}");
    }

    fn sample() -> Map {
        let mut t = Totals { chats: 12, messages: 337, replies: 2190, ..Totals::default() };
        t.tokens = [38_400_000, 30_200_000, 27_500_000, 22_100_000, 11_600_000, 11_000_000, 7_600_000, 5_200_000];
        t.count = [412, 318, 1036, 480, 392, 131, 7, 18];
        let switches = vec![
            Switch { id: "short-output", on: true, by: "fewer", effect: [18_900_000, 0, 0, 0, 0, 5_200_000, 0, 0], detail: "41 outputs".into() },
            Switch { id: "clear-reminder", on: false, by: "fewer", effect: [9_600_000, 8_100_000, 0, 0, 0, 0, 0, 0], detail: "3 chats re-read over 150K tokens a reply".into() },
        ];
        Map { made: "2026-12-01T19:50:00Z".into(), days: 30, t, fewer_since: Some("2026-11-28T15:09:00Z".into()), switches, estimated: Vec::new(), not_read: false, off_saved: None, os: "macos", claude_dir: "usual", set_model: "", set_force: false, set_model_from: "", set_force_from: "", counted: Default::default(), would: Default::default(), observe: None }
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
        // each activity's keys, in the order the page's sample has them
        for a in acts {
            assert_eq!(a.obj().unwrap().iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["id", "tokens", "count", "saved", "before", "exact"]);
        }
        // the tokens without Fewer: with what the shortened outputs kept out, by Fewer's own records
        assert_eq!((acts[0].get("before").and_then(Json::int), acts[0].get("exact")), (Some(57_300_000), Some(&Json::Bool(true))));
        assert_eq!((acts[1].get("before").and_then(Json::int), acts[1].get("exact")), (Some(30_200_000), Some(&Json::Bool(true))));
    }

    #[test]
    fn before_and_after_by_activity() {
        // the tokens without Fewer: each activity's tokens and what the switches on saved in it;
        // exact where all of that is by Fewer's own records (the outputs it shortened, each kept
        // whole), an estimate where any of it is from a feature that keeps no record. (The data's
        // rule, for a map whose switches on hold an estimate's: an earlier fewer's. The map made
        // now holds none there: what_was_estimated_is_in_no_total.)
        let mut m = sample();
        let sw = |id: &'static str, on: bool, effect: [u64; 8]| Switch { id, on, by: "fewer", effect, detail: String::new() };
        m.switches.push(sw("whole-files", true, [0, 3_400_000, 10_200_000, 0, 0, 0, 0, 0]));
        m.switches.push(sw("read-ahead", true, [0, 0, 0, 0, 0, 100_000, 0, 0]));
        m.switches.push(sw("smaller-start", false, [0, 0, 0, 500_000, 200_000, 0, 0, 0]));
        let j = m.json();
        let acts = j.get("activities").and_then(Json::arr).unwrap();
        let n = |k: usize, key: &str| acts[k].get(key).and_then(Json::int).unwrap();
        let (tokens, saved, before): (Vec<i64>, Vec<i64>, Vec<i64>) = ((0..8).map(|k| n(k, "tokens")).collect(), (0..8).map(|k| n(k, "saved")).collect(), (0..8).map(|k| n(k, "before")).collect());
        assert_eq!(saved, [18_900_000, 3_400_000, 10_200_000, 0, 0, 5_300_000, 0, 0]);
        assert_eq!(before, [57_300_000, 33_600_000, 37_700_000, 22_100_000, 11_600_000, 16_300_000, 7_600_000, 5_200_000]);
        assert!((0..8).all(|k| before[k] == tokens[k] + saved[k]));
        // (test: the shortened outputs alone, and a switch that is off saved nothing; fix and read:
        // an estimate; chat and search: nothing saved, only what a switch that is off would;
        // build: shortened outputs and an estimate, so an estimate)
        let exact: Vec<bool> = acts.iter().map(|a| a.get("exact") == Some(&Json::Bool(true))).collect();
        assert_eq!(exact, [true, false, false, true, true, false, true, true]);
        assert_eq!(m.exact().to_vec(), exact);
        // nothing on, or Fewer's own records alone: exact everywhere
        assert_eq!(Map { switches: Vec::new(), ..sample() }.exact(), [true; 8]);
        assert_eq!(sample().exact(), [true; 8]);
        // the page's center says what the token card says: the same two numbers (the tokens used,
        // the tokens saved), so the same part of what the tokens would have been without Fewer
        let c = m.card_saved().unwrap();
        assert_eq!((tokens.iter().sum::<i64>() as u64, saved.iter().sum::<i64>() as u64, before.iter().sum::<i64>() as u64), (c.used, c.saved, c.used + c.saved));
        assert_eq!((c.used, c.saved, c.pct(c.saved)), (153_600_000, 37_800_000, 20));
        // its whole percent, a half going up: the same cases as the page's own tests
        // (checks/map_page/run.js: "the whole percent is the token card's")
        let cases: [(u64, u64, u64); 13] =
            [(153_600_000, 58_400_000, 28), (199, 1, 1), (201, 1, 0), (1, 199, 100), (3, 1, 25), (2, 1, 33), (1, 2, 67), (7, 1, 13), (39, 1, 3), (0, 5, 100), (38_400_000, 18_900_000, 33), (27_500_000, 14_100_000, 34), (7_600_000, 3_200_000, 30)];
        for (used, saved, want) in cases {
            let s = crate::tokens::Saved { days: 30, used, saved, ..Default::default() };
            assert_eq!(s.pct(saved), want, "{saved} of {}", used + saved);
        }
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
        // skills = all in the store's config: no smaller start offered, and none turned on
        config::set(&home2, "skills", "all").unwrap();
        assert!(ids(&analyze(&home2, &places2, 30, now)).is_empty());
        assert_eq!(smaller_start_on(&home2, &places2).map(|(n, _)| n), Ok(0));
        assert!(!d2.join("claude/settings.json").exists() && config::get(&config::read(&home2), "savers.start").is_none());
        config::set(&home2, "skills", "").unwrap();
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
    fn what_was_estimated_is_in_no_total() {
        // a map whose chats show Fewer's features that keep no record: their estimates are kept
        // apart from the switches, and change no number of the map: not what Fewer saved, by
        // activity or in all, no activity's tokens without Fewer, nor whether they are exact; not
        // the token card's percent, nor what it could save more; no agent kind's part; no key and
        // no number of the data, which the page draws its rings and its percent from
        let guess = |id: &'static str, effect: [u64; 8], detail: &str| Switch { id, on: true, by: "fewer", effect, detail: detail.into() };
        let m = Map {
            estimated: vec![
                guess("whole-files", [0, 3_400_000, 10_200_000, 0, 0, 0, 0, 0], "about 13.6M tokens, estimated from 3 fewer reads of long or repeating files"),
                guess("read-ahead", [0, 0, 0, 0, 0, 100_000, 0, 0], "about 100K tokens, estimated from 9 messages answered with what it read ahead"),
                guess("web-short", [0; 8], "about 0 tokens, estimated from 0 fewer web answers"),
            ],
            ..sample()
        };
        assert_eq!((m.saved(), m.exact(), m.card_saved()), (sample().saved(), [true; 8], sample().card_saved()));
        assert_eq!(m.saved().iter().sum::<u64>(), 24_100_000);
        let j = m.json();
        assert_eq!(j, sample().json());
        let text = j.to_string();
        assert!(!text.contains("whole-files") && !text.contains("read-ahead") && !text.contains("estimated") && !text.contains("13600000"), "{text}");
        let acts = j.get("activities").and_then(Json::arr).unwrap();
        assert!(acts.iter().all(|a| a.get("exact") == Some(&Json::Bool(true)) && a.get("before").and_then(Json::int) == Some(a.get("tokens").and_then(Json::int).unwrap() + a.get("saved").and_then(Json::int).unwrap())));
        // the summary says them in a line of their own, after what Fewer saved, which is as it
        // was: each with "about" and "estimated", those of no tokens left out
        let (s, plain) = (m.summary(), sample().summary());
        let line = "  Estimated, not counted (in no total): whole files in one read (about 13.6M tokens, estimated from 3 fewer reads of long or repeating files) and read-ahead (about 100K tokens, estimated from 9 messages answered with what it read ahead)\n";
        assert_eq!(s.replace(line, ""), plain);
        assert!(s.contains(&format!("\n  Fewer saved about 24.1M tokens: shorter command output (41 outputs)\n{line}  Could save more:\n")), "{s}");
        // (no switch of the map's names a lean helper's saving: the rate it had was not measured)
        assert_eq!(switch_name("lean-helpers"), "another switch");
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
        // (estimated, not counted: no switch of the map's, and apart from them. The helper run as
        // fewer-worker gives no number at all: half of its 3,100 tokens was the map's guess once)
        let guessed = |m: &Map| m.estimated.iter().map(|s| s.id).collect::<Vec<_>>();
        assert_eq!((ids(&m), guessed(&m)), (vec!["smaller-start"], vec!["read-ahead", "carry-over"]));
        assert_eq!((m.estimated[0].effect, m.estimated[1].effect), ([0, 0, 1_101, 0, 0, 0, 0, 0], [0, 0, 2_000, 0, 0, 0, 0, 0]));
        // (what was saved: what Fewer's own records count, and these chats have no output it
        // shortened; no activity's tokens without Fewer are more than its tokens, all exact)
        assert_eq!((m.saved(), m.exact()), ([0; 8], [true; 8]));
        let j = m.json();
        let acts = j.get("activities").and_then(Json::arr).unwrap();
        assert!(acts.iter().all(|a| a.get("saved").and_then(Json::int) == Some(0) && a.get("before") == a.get("tokens") && a.get("exact") == Some(&Json::Bool(true))), "{j}");
        assert!(!j.to_string().contains("read-ahead") && !j.to_string().contains("carry-over") && !j.to_string().contains("lean"), "{j}");
        let s = m.summary();
        assert!(
            !s.contains("Fewer saved") && !s.contains("lean") && !s.contains("fewer-worker") && s.contains("\n  Estimated, not counted (in no total): read-ahead (about 1,101 tokens, estimated from 1 message answered with what it read ahead) and the carry-over after /clear (about 2,000 tokens, estimated from 1 /clear with Fewer's handoff)\n"),
            "{s}"
        );
        // read-ahead turned off: not its estimate; Fewer off: none of them
        std::fs::write(home.join("config"), "sessions = on\nsavers.on = 2026-11-20T10:00:00\nahead = off\n").unwrap();
        let m = analyze(&home, &places, 30, now);
        assert_eq!((ids(&m), guessed(&m)), (vec!["smaller-start"], vec!["carry-over"]));
        std::fs::write(home.join("config"), "sessions = on\nsavers.on = 2026-11-20T10:00:00\nsavers.off = 2026-11-30T10:00:00\n").unwrap();
        let m = analyze(&home, &places, 30, now);
        assert!(ids(&m).is_empty() && m.estimated.is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// A reply on a model as Claude Code writes it, `hour` of its cache writes kept an hour (its
    /// usage's cache_creation, by how long).
    fn reply_on(model: &str, id: &str, ts: &str, side: bool, u: [u64; 4], hour: u64) -> String {
        let by_time = Json::o(vec![("ephemeral_5m_input_tokens", Json::from(u[1] - hour)), ("ephemeral_1h_input_tokens", Json::from(hour))]);
        let usage = Json::o(vec![("input_tokens", Json::from(u[0])), ("cache_creation_input_tokens", Json::from(u[1])), ("cache_read_input_tokens", Json::from(u[2])), ("output_tokens", Json::from(u[3])), ("cache_creation", by_time)]);
        let text = Json::o(vec![("type", "text".into()), ("text", "done".into())]);
        line(Json::o(vec![("type", "assistant".into()), ("timestamp", ts.into()), ("isSidechain", Json::Bool(side)), ("message", Json::o(vec![("id", id.into()), ("model", model.into()), ("content", Json::Arr(vec![text])), ("usage", usage)]))]))
    }

    #[test]
    fn prices_from_the_api_guide() {
        // the models the benchmark measured first, dearest first; every id once
        assert_eq!(PRICES[..BENCHED].iter().map(|p| p.id).collect::<Vec<_>>(), ["claude-fable-5-2", "claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"]);
        assert!(PRICES.iter().enumerate().all(|(i, p)| PRICES.iter().position(|q| q.id == p.id) == Some(i)));
        // (models.md: Opus 5.5 $4 in, $20 out, cache reads $0.20; Sonnet 5.5 $2 and $10, reads
        // $0.10; Haiku 5.5 $0.10 and $0.50 to 100K tokens, $0.50 and $2.50 past it; Fable 5.2 $8
        // and $40, reads $0.20, writes $10 for 5 minutes and $16 for an hour)
        let r = |id: &str| PRICES[priced(id).unwrap()].rates;
        assert_eq!(r("claude-opus-5-5"), rates(4.0, 5.0, 8.0, 0.20, 20.0));
        assert_eq!(r("claude-sonnet-5-5"), rates(2.0, 2.5, 4.0, 0.10, 10.0));
        assert_eq!((r("claude-haiku-5-5"), PRICES[3].long), (rates(0.10, 0.125, 0.20, 0.01, 0.50), Some((100_000, rates(0.50, 0.625, 1.0, 0.05, 2.50)))));
        assert_eq!(r("claude-fable-5-2"), rates(8.0, 10.0, 16.0, 0.20, 40.0));
        // a model by its id or its dated id; not another one that begins the same, nor one the
        // table does not know
        assert_eq!((priced("claude-opus-5-5"), priced("claude-opus-5-5-20261201"), priced("claude-opus-5"), priced("claude-fable-5-2"), priced("claude-mythos-5-2")), (Some(1), Some(1), Some(9), Some(0), Some(4)));
        for other in ["claude-opus-5-55", "claude-opus-5-5-x", "claude-opus-5-5-2026120", "claude-haiku-4-5", "claude-haiku-4-5-20251001", "claude-opus-4-7", "<synthetic>", "", "opus"] {
            assert_eq!(priced(other), None, "{other}");
        }
        // a reply as Claude Code's own cost says it (the benchmark's T1 with Fewer, round 1: its
        // costUSD 0.0462708, its cache writes kept an hour)
        assert!((cost(&PRICES[1], [2, 4_387, 12_434, 434], 4_387) - 0.046_270_8).abs() < 1e-12);
        // (an hour's writes no more than the writes; Haiku past 100K tokens of prompt, every kind
        // at its dearer price)
        assert_eq!(cost(&PRICES[1], [0, 1_000, 0, 0], 5_000), cost(&PRICES[1], [0, 1_000, 0, 0], 1_000));
        assert!((cost(&PRICES[3], [1_000, 9_000, 90_000, 3_000], 0) - 0.003_625).abs() < 1e-12);
        assert!((cost(&PRICES[3], [1_000, 9_000, 90_001, 3_000], 0) - 0.018_125_05).abs() < 1e-12);
        // (dollars from hundredths of a cent, to the cent; whole dollars from $100)
        let said: Vec<String> = [0, 49, 50, 8_700, 8_749, 261_700, 999_949, 999_950, 1_004_950, 4_124_949, 4_125_000, 12_345_600].map(dollars).to_vec();
        assert_eq!(said, ["under $0.01", "under $0.01", "$0.01", "$0.87", "$0.87", "$26.17", "$99.99", "$100", "$100", "$412", "$413", "$1,235"]);
        // (the data's cents, to the hundredth, as short as they go)
        let data: Vec<String> = [0, 5, 100, 150, 83_071, 100_000, 100_010].map(|u| cents_json(u).to_string()).to_vec();
        assert_eq!(data, ["0", "0.05", "1", "1.5", "830.71", "1000", "1000.1"]);
    }

    #[test]
    fn the_page_knows_the_priced_models() {
        // (the page's own names of the models, the benchmark's in PRICES' order and the floor: a
        // model the page did not know would be left out of how they ran, its percentages wrong)
        let at = TEMPLATE.find("const MODEL = {").unwrap();
        let table = &TEMPLATE[at..at + TEMPLATE[at..].find("};").unwrap()];
        assert_eq!(table.matches("\": \"").count(), PRICED);
        for p in &PRICES {
            assert!(table.contains(&format!("\"{}\": \"{}\"", p.id, p.name)), "{}", p.id);
        }
        let benched: Vec<String> = PRICES[..BENCHED].iter().map(|p| format!("\"{}\"", p.id)).collect();
        assert_eq!(TEMPLATE.matches(&format!("const BENCHED = [{}];", benched.join(", "))).count(), 1);
        assert_eq!(TEMPLATE.matches(&format!("const MODEL_FLOOR = {};", FLOOR / 100)).count(), 1);
        // (the month of the prices, as the summary says it)
        assert_eq!(TEMPLATE.matches(&format!("list prices for the Claude API (Anthropic's, {PRICES_AS_OF})")).count(), 1);
    }

    #[test]
    fn claude_code_s_folder_for_the_line() {
        let home = || Some(PathBuf::from("/h"));
        assert_eq!(claude_dir(&Ok(PathBuf::from("/h/.claude")), home()), "usual");
        assert_eq!(claude_dir(&Ok(PathBuf::from("/h/.claude/")), home()), "usual");
        assert_eq!(claude_dir(&Ok(PathBuf::from("/h/work/claude")), home()), "set");
        assert_eq!(claude_dir(&Ok(PathBuf::from("/h/.claude")), None), "set");
        assert_eq!(claude_dir(&Err("not known".into()), home()), "usual");
    }

    #[test]
    fn helpers_on_another_model() {
        let since = "2026-11-01T00:00:00";
        let ts = "2026-11-25T10:00:05Z";
        // the chat itself on Opus 5.5: never in the estimate
        let main = [said("2026-11-25T10:00:00Z", "go"), reply_on("claude-opus-5-5", "m1", ts, false, [5, 50_000, 400_000, 2_000], 50_000)].concat();
        // helpers on Opus 5.5 (cache writes for an hour, and for 5 minutes), Sonnet 5.5, Haiku 5.5
        // (a prompt of 100K tokens, and one past it), Fable 5.2; one on a model the table does not
        // know, one naming none, and Claude Code's own row
        let opus = [reply_on("claude-opus-5-5", "e1a", ts, true, [100, 20_000, 80_000, 4_000], 20_000), reply_on("claude-opus-5-5", "e1b", ts, true, [50, 10_000, 100_000, 6_000], 0)].concat();
        let sonnet = reply_on("claude-sonnet-5-5", "w1a", ts, true, [200, 30_000, 150_000, 8_000], 30_000);
        let haiku = [reply_on("claude-haiku-5-5", "g1a", ts, true, [1_000, 9_000, 90_000, 3_000], 0), reply_on("claude-haiku-5-5", "g1b", ts, true, [1_000, 9_000, 90_001, 3_000], 0)].concat();
        let fable = reply_on("claude-fable-5-2", "r1a", ts, true, [10, 5_000, 45_000, 1_000], 5_000);
        let other = [reply_on("claude-opus-4-7", "o1a", ts, true, [7, 700, 7_000, 70], 0), reply_on("", "o1b", ts, true, [1, 2, 3, 4], 0), reply_on("<synthetic>", "o1c", ts, true, [0, 0, 0, 0], 0)].concat();
        let t = count("models", &[main, opus.clone(), sonnet, haiku, fable, other], since, &Runs::default());
        assert_eq!(t.model_tokens[..BENCHED], [51_010, 220_150, 188_200, 206_001]);
        assert_eq!((t.model_tokens[BENCHED..].iter().sum::<u64>(), t.unpriced), (0, 7_787));
        let e = t.model_est().unwrap();
        // (each at its own prices: Opus $0.4466, Sonnet $0.2154, Haiku $0.003625 + $0.01812505,
        // Fable $0.12908; all of them at Fable's, Opus', Sonnet's and Haiku's, each prompt past
        // 100K tokens at Haiku's dearer price: $2.2898802, $1.2004402, $0.6002201, $0.14162605; in
        // hundredths of a cent)
        assert_eq!((e.ran.clone(), e.now, e.unpriced, e.on, e.stays), (vec![(1, 220_150, 4_466), (3, 206_001, 218), (2, 188_200, 2_154), (0, 51_010, 1_291)], 8_129, 7_787, [22_899, 12_004, 6_002, 1_416], 0));
        assert_eq!(e.cheapest(), 3);
        // the map's data: the block last, in cents to the hundredth, with where the line goes and
        // what is set already; the summary's line, after what could save more and a blank line
        let m = Map { t: Totals { model_tokens: t.model_tokens, model_cost: t.model_cost, unpriced: t.unpriced, cost_on: t.cost_on, ..sample().t }, ..sample() };
        let j = m.json();
        assert_eq!(j.obj().unwrap().iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["v", "made", "days", "tokens", "chats", "messages", "replies", "fewerSince", "activities", "switches", "estimate", "agents", "models"]);
        assert_eq!(
            j.get("models").unwrap().to_string(),
            r#"{"ran":[{"id":"claude-opus-5-5","tokens":220150,"cents":44.66},{"id":"claude-haiku-5-5","tokens":206001,"cents":2.18},{"id":"claude-sonnet-5-5","tokens":188200,"cents":21.54},{"id":"claude-fable-5-2","tokens":51010,"cents":12.91}],"unpriced":7787,"stays":0,"on":[{"id":"claude-fable-5-2","cents":228.99},{"id":"claude-opus-5-5","cents":120.04},{"id":"claude-sonnet-5-5","cents":60.02},{"id":"claude-haiku-5-5","cents":14.16}],"os":"macos","claudeDir":"usual","setModel":"","setForce":false,"setModelFrom":"","setForceFrom":""}"#
        );
        let elsewhere = Map { os: "windows", claude_dir: "set", set_model: "claude-haiku-5-5", set_force: true, set_model_from: "settings", set_force_from: "shell", ..m.clone() }.json();
        assert!(elsewhere.get("models").unwrap().to_string().ends_with(r#""os":"windows","claudeDir":"set","setModel":"claude-haiku-5-5","setForce":true,"setModelFrom":"settings","setForceFrom":"shell"}"#));
        let s = m.summary();
        assert!(
            s.ends_with("about 17.7M tokens in 30 days (3 chats re-read over 150K tokens a reply)\n\n  Helpers and workflows on another model, at API list prices (December 2026): about $0.81 as they ran (Opus 5.5, Haiku 5.5, Sonnet 5.5 and Fable 5.2; left out: 7,787 tokens whose model has no list price here or is not recorded), $0.60 on Sonnet 5.5 and $0.14 on Haiku 5.5. Answers may differ. On a Claude plan, a smaller model also uses less of its limits. To try Haiku 5.5: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"claude-haiku-5-5\" and \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json (the second moves Explore, Plan and the helpers given a model of their own too).\n"),
            "{s}"
        );
        // (never in the tokens saved)
        assert_eq!((m.saved(), m.json().get("activities")), (sample().saved(), sample().json().get("activities")));
        // all on one model: the same on it as they ran, so not said again; nothing left out
        let one = count("models-one", &[said("2026-11-25T10:00:00Z", "go"), opus], since, &Runs::default());
        let e = one.model_est().unwrap();
        assert_eq!((e.now, e.on, e.unpriced), (4_466, [8_572, 4_466, 2_233, 603], 0));
        let head = "  Helpers and workflows on another model, at API list prices (December 2026): about $0.45 as they ran (Opus 5.5), $0.22 on Sonnet 5.5 and $0.06 on Haiku 5.5. Answers may differ. On a Claude plan, a smaller model also uses less of its limits. ";
        let to_try = "To try Haiku 5.5: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"claude-haiku-5-5\" and \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json (the second moves Explore, Plan and the helpers given a model of their own too).\n";
        assert_eq!(models_line(&e, "", false), format!("{head}{to_try}"));
        // (CLAUDE_CODE_SUBAGENT_MODEL naming another model: the same two lines; with FORCE on
        // already, the first alone, whatever the model named)
        assert_eq!(models_line(&e, "claude-sonnet-5-5", false), format!("{head}{to_try}"));
        assert_eq!(models_line(&e, "other", false), format!("{head}{to_try}"));
        let model_alone = "To try Haiku 5.5: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"claude-haiku-5-5\" in the \"env\" of Claude Code's settings.json (CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: it moves Explore, Plan and the helpers given a model of their own too).\n";
        for set in ["claude-sonnet-5-5", "other", ""] {
            assert_eq!(models_line(&e, set, true), format!("{head}{model_alone}"), "{set}");
        }
        // (naming the cheapest already: only FORCE is left to say; both set: nothing to add)
        assert_eq!(
            models_line(&e, "claude-haiku-5-5", false),
            format!("{head}CLAUDE_CODE_SUBAGENT_MODEL names Haiku 5.5 already; to move Explore, Plan and the helpers given a model of their own too: \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json.\n")
        );
        assert_eq!(
            models_line(&e, "claude-haiku-5-5", true),
            format!("{head}CLAUDE_CODE_SUBAGENT_MODEL and CLAUDE_CODE_SUBAGENT_MODEL_FORCE put them on Haiku 5.5 already: what ran on another model most likely ran before they were set.\n")
        );
    }

    #[test]
    fn forks_and_a_fewer_workflows_own_session_stay_on_the_chats_model() {
        let since = "2026-11-01T00:00:00";
        let ts = "2026-11-25T10:00:10Z";
        let u = [100, 20_000, 80_000, 4_000];
        // a fork and a general-purpose helper by the calls that started them (f1, f2), on Opus 5.5
        // as the chat; a fork's reply in the chat's own file, by the type its line names
        let side = reply_on("claude-opus-5-5", "x1", ts, true, [10, 0, 1_000, 100], 0).replace(r#""isSidechain":true"#, r#""isSidechain":true,"agentId":"k9","attributionAgent":"fork""#);
        let chat = |second: Option<&str>| {
            [
                said("2026-11-25T10:00:00Z", "go"),
                reply("m1", "2026-11-25T10:00:05Z", false, [1, 0, 99, 0], vec![agent_call("a1", "Agent", Some("fork")), agent_call("a2", "Agent", second)]),
                started("2026-11-25T10:00:06Z", "a1", "f1"),
                started("2026-11-25T10:00:07Z", "a2", "f2"),
                side.clone(),
            ]
            .concat()
        };
        let fork = reply_on("claude-opus-5-5", "k1", ts, true, u, 20_000);
        let general = reply_on("claude-opus-5-5", "g1", ts, true, u, 20_000);
        let t = count("models-fork", &[chat(None), fork.clone(), general], since, &Runs::default());
        assert_eq!((t.model_tokens[1], t.stays, t.agent_tokens[GENERAL]), (2 * 104_100 + 1_110, 104_100 + 1_110, 2 * 104_100 + 1_110));
        // (the forks at Opus 5.5's prices, $0.2564 and $0.00224, on every model; the general helper
        // at each one's: $0.4968, $0.2564, $0.1282, and Haiku's dearer price past 100K tokens of
        // prompt, $0.03405)
        let e = t.model_est().unwrap();
        assert_eq!((e.ran.clone(), e.now, e.on, e.stays), (vec![(1, 209_310, 5_150)], 5_150, [7_554, 5_150, 3_868, 2_927], 105_210));
        let m = Map { t: Totals { model_tokens: t.model_tokens, model_cost: t.model_cost, unpriced: t.unpriced, cost_on: t.cost_on, stays: t.stays, ..sample().t }, ..sample() };
        assert!(m.json().get("models").unwrap().to_string().starts_with(r#"{"ran":[{"id":"claude-opus-5-5","tokens":209310,"cents":51.5}],"unpriced":0,"stays":105210,"on":[{"id":"claude-fable-5-2","cents":75.54},"#));
        assert!(m.summary().contains("about $0.52 as they ran (Opus 5.5), $0.39 on Sonnet 5.5 and $0.29 on Haiku 5.5. Forks of your chats and fewer workflow's own sessions (105K tokens) stay on the chat's model, so each amount has them as they ran. Answers may differ."), "{}", m.summary());
        // all of it forks: no setting would change what it costs, so none of it
        let forks = count("models-forks", &[chat(Some("fork")), fork.clone(), fork.replace("\"k1\"", "\"k2\"")], since, &Runs::default());
        assert_eq!((forks.stays, forks.model_est()), (104_100 * 2 + 1_110, None));
        // a chat Claude Code kept of a `fewer workflow` run: its own session (m1 on Opus 5.5, 1,000
        // tokens at $0.0002038) stays, its agent's reply (on Sonnet 5.5) moves; a fewer helper's
        // own session moves too
        let d = tmp("models-flow");
        let agent = reply_on("claude-sonnet-5-5", "w1", ts, true, [1, 0, 99, 0], 0).replace(r#""isSidechain":true"#, r#""isSidechain":true,"agentId":"w1""#);
        std::fs::write(d.join("flow.jsonl"), [said("2026-11-25T10:00:00Z", "go"), reply_on("claude-opus-5-5", "m1", "2026-11-25T10:00:05Z", false, [1, 0, 999, 0], 0), agent].concat()).unwrap();
        let flow = read_chat(&[d.join("flow.jsonl")], since, UNIX_EPOCH, &Runs::default(), Whose::Workflow).unwrap();
        let helper = read_chat(&[d.join("flow.jsonl")], since, UNIX_EPOCH, &Runs::default(), Whose::Fewer).unwrap();
        assert_eq!((flow.agent_tokens[FEWER], flow.model_tokens[1], flow.model_tokens[2], flow.stays, helper.stays), (1_100, 1_000, 100, 1_000, 0));
        let agent_on = [27.8e-6, 23.8e-6, 11.9e-6, 1.09e-6];
        let session_on = [207.8e-6, 203.8e-6, 101.9e-6, 10.09e-6];
        for j in 0..BENCHED {
            assert!((flow.cost_on[j] - (203.8e-6 + agent_on[j])).abs() < 1e-12, "{j}: {:?}", flow.cost_on);
            assert!((helper.cost_on[j] - (session_on[j] + agent_on[j])).abs() < 1e-12, "{j}: {:?}", helper.cost_on);
        }
        std::fs::remove_dir_all(&d).unwrap();
        // (helpers.jsonl: a workflow run's session, a helper's; none named, none)
        let runs = "{\"kind\":\"workflow\",\"session\":\"s-1\"}\n{\"kind\":\"helper\",\"session\":\"s-2\"}\n{\"kind\":\"web\",\"session\":\"\"}\nnot json\n";
        assert_eq!(own_sessions(runs.as_bytes()), HashMap::from([("s-1".to_string(), Whose::Workflow), ("s-2".to_string(), Whose::Fewer)]));
    }

    #[test]
    fn what_is_set_already() {
        let d = tmp("models-set");
        let put = |text: &str| std::fs::write(d.join("settings.json"), text).unwrap();
        let none = |_: &str| -> Option<String> { None };
        // in settings.json's "env": an alias, the Claude API's model for it; FORCE as Claude Code
        // takes it (1, true, yes or on, in any letter case); each one's setting there, whatever it
        // says (a value there takes the place of a shell's)
        put(r#"{"env":{"CLAUDE_CODE_SUBAGENT_MODEL":"haiku","CLAUDE_CODE_SUBAGENT_MODEL_FORCE":"1"}}"#);
        assert_eq!(subagent_set(Some(d.as_path()),&none), ("claude-haiku-5-5", true, "settings", "settings"));
        for (model, id) in [("sonnet", "claude-sonnet-5-5"), ("Opus", "claude-opus-5-5"), ("best", "claude-opus-5-5"), ("opus[1m]", "claude-opus-5-5"), ("fable", "claude-fable-5-2"), ("claude-sonnet-5-5-20261201", "claude-sonnet-5-5"), (" claude-opus-5 ", "claude-opus-5"), ("claude-haiku-4-5", "other"), ("opusplan", "other"), ("inherit", ""), ("default", ""), ("", "")] {
            put(&format!(r#"{{"env":{{"CLAUDE_CODE_SUBAGENT_MODEL":"{model}"}}}}"#));
            assert_eq!(subagent_set(Some(d.as_path()),&none), (id, false, "settings", ""), "{model}");
        }
        for (force, on) in [("\"true\"", true), ("\" TRUE \"", true), ("1", true), ("\"yes\"", true), ("\"Yes\"", true), ("\"on\"", true), ("\"ON\"", true), ("\"0\"", false), ("\"no\"", false), ("\"off\"", false), ("\"2\"", false), ("\"\"", false)] {
            put(&format!(r#"{{"env":{{"CLAUDE_CODE_SUBAGENT_MODEL":"haiku","CLAUDE_CODE_SUBAGENT_MODEL_FORCE":{force}}}}}"#));
            let (_, got, _, from) = subagent_set(Some(d.as_path()),&none);
            assert_eq!((got, from), (on, "settings"), "{force}");
        }
        // what settings.json does not set, from fewer's own environment; settings.json first
        let shell = |k: &str| match k {
            "CLAUDE_CODE_SUBAGENT_MODEL" => Some("claude-sonnet-5-5".to_string()),
            "CLAUDE_CODE_SUBAGENT_MODEL_FORCE" => Some("1".to_string()),
            _ => None,
        };
        put(r#"{"env":{"CLAUDE_CODE_SUBAGENT_MODEL":"haiku"}}"#);
        assert_eq!(subagent_set(Some(d.as_path()),&shell), ("claude-haiku-5-5", true, "settings", "shell"));
        for text in [r#"{"model":"opus"}"#, "not json", r#"{"env":{"CLAUDE_CODE_SUBAGENT_MODEL":null}}"#] {
            put(text);
            assert_eq!(subagent_set(Some(d.as_path()),&shell), ("claude-sonnet-5-5", true, "shell", "shell"), "{text}");
            assert_eq!(subagent_set(Some(d.as_path()),&none), ("", false, "", ""), "{text}");
        }
        assert_eq!(subagent_set(None, &shell), ("claude-sonnet-5-5", true, "shell", "shell"));
        assert_eq!(subagent_set(Some(d.join("none").as_path()), &none), ("", false, "", ""));
        // (FORCE off in settings.json's "env", on in the environment: settings.json's, off; the
        // model "inherit", "default" or "" there: none named, but set there)
        for force in ["\"no\"", "\"0\"", "\"off\"", "\"false\"", "\"\"", "2"] {
            put(&format!(r#"{{"env":{{"CLAUDE_CODE_SUBAGENT_MODEL_FORCE":{force}}}}}"#));
            assert_eq!(subagent_set(Some(d.as_path()),&shell), ("claude-sonnet-5-5", false, "shell", "settings"), "{force}");
        }
        for model in ["inherit", "default", ""] {
            put(&format!(r#"{{"env":{{"CLAUDE_CODE_SUBAGENT_MODEL":"{model}","CLAUDE_CODE_SUBAGENT_MODEL_FORCE":"no"}}}}"#));
            assert_eq!(subagent_set(Some(d.as_path()),&shell), ("", false, "settings", "settings"), "{model}");
        }
        // (FORCE alone, in the environment: on, no model set)
        for v in ["yes", "On", "TRUE"] {
            assert_eq!(subagent_set(None, &|k: &str| (k == "CLAUDE_CODE_SUBAGENT_MODEL_FORCE").then(|| v.to_string())), ("", true, "", "shell"), "{v}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn helpers_in_a_chats_own_file_and_fewers_own_chats_on_their_models() {
        let since = "2026-11-01T00:00:00";
        // (a helper's reply in the chat's own file, as fewer's saved copy holds it, on a dated id)
        let side = reply_on("claude-sonnet-5-5-20261201", "x1", "2026-11-25T10:00:06Z", true, [1, 0, 99, 0], 0).replace(r#""isSidechain":true"#, r#""isSidechain":true,"agentId":"e1""#);
        let chat = [said("2026-11-25T10:00:00Z", "go"), reply_on("claude-opus-5-5", "m1", "2026-11-25T10:00:05Z", false, [1, 0, 999, 0], 0), side].concat();
        let t = count("models-side", std::slice::from_ref(&chat), since, &Runs::default());
        assert_eq!((t.model_tokens[2], t.model_tokens.iter().sum::<u64>(), t.unpriced), (100, 100, 0));
        // a chat Claude Code kept of one of fewer's own runs: all of it Fewer's helper's work
        let d = tmp("models-own");
        std::fs::write(d.join("own.jsonl"), &chat).unwrap();
        let own = read_chat(&[d.join("own.jsonl")], since, UNIX_EPOCH, &Runs::default(), Whose::Fewer).unwrap();
        assert_eq!((own.model_tokens[1], own.model_tokens[2]), (1_000, 100));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn no_estimate_without_helpers_or_with_all_on_the_cheapest() {
        let since = "2026-11-01T00:00:00";
        let ts = "2026-11-25T10:00:05Z";
        let main = [said("2026-11-25T10:00:00Z", "go"), reply_on("claude-opus-5-5", "m1", ts, false, [5, 50_000, 400_000, 2_000], 0)].concat();
        let big = [100, 20_000, 80_000, 40_001];
        for (name, files) in [
            // the chat alone, however big
            ("no-helpers", vec![main.clone()]),
            // helpers all on Haiku 5.5, the cheapest, also past 100K tokens of prompt
            ("all-haiku", vec![main.clone(), reply_on("claude-haiku-5-5", "h1", ts, true, big, 0), reply_on("claude-haiku-5-5", "h2", ts, true, [9, 9, 9, 9], 0)]),
            // on models the table does not know, or naming none
            ("unpriced", vec![main.clone(), reply_on("claude-haiku-4-5-20251001", "u1", ts, true, big, 0), reply_on("", "u2", ts, true, big, 0)]),
            // on Opus 5.5, but less than a cent anywhere
            ("tiny", vec![main.clone(), reply_on("claude-opus-5-5", "o1", ts, true, [1, 10, 100, 10], 0)]),
            // on Opus 5.5, under the floor: $0.00554 (82% more on Fable 5.2, half on Sonnet 5.5,
            // too little to say so to the cent), and $0.0999
            ("little", vec![main.clone(), reply_on("claude-opus-5-5", "o1", ts, true, [10, 100, 5_000, 200], 0)]),
            ("under-the-floor", vec![main.clone(), reply_on("claude-opus-5-5", "o1", ts, true, [0, 0, 0, 4_995], 0)]),
        ] {
            let t = count(&format!("models-{name}"), &files, since, &Runs::default());
            assert_eq!(t.model_est(), None, "{name}");
            let m = Map { t: Totals { model_tokens: t.model_tokens, model_cost: t.model_cost, unpriced: t.unpriced, cost_on: t.cost_on, ..sample().t }, ..sample() };
            assert!(m.json().get("models").is_none() && !m.summary().contains("another model"), "{name}");
        }
        // (on Haiku 5.5 and some on Sonnet 5.5: Haiku would cost less)
        let mixed = count("models-mixed", &[main.clone(), reply_on("claude-haiku-5-5", "h1", ts, true, big, 0), reply_on("claude-sonnet-5-5", "s1", ts, true, big, 0)], since, &Runs::default());
        assert_eq!(mixed.model_est().map(|e| (e.now, e.on[3])), Some((1_166 + 4_582, 2_331)));
        // (a helper on Opus 5.5 for 4 cents and a fork of the chat on it for 9: 13 cents as they
        // ran, over the floor; the fork's 9 cents on every model, so Haiku 5.5 is 3.9 cents less)
        let forked = [main.clone(), reply("f0", ts, false, [0, 0, 0, 0], vec![agent_call("a1", "Agent", Some("fork"))]), started(ts, "a1", "f2")].concat();
        let some = count("models-some-forked", &[forked, reply_on("claude-opus-5-5", "o1", ts, true, [0, 0, 0, 2_000], 0), reply_on("claude-opus-5-5", "o2", ts, true, [0, 0, 0, 4_500], 0)], since, &Runs::default());
        assert_eq!(some.model_est().map(|e| (e.now, e.on, e.stays)), Some((1_300, [1_700, 1_300, 1_100, 910], 4_500)));
        // (at the floor, 10 cents on Opus 5.5: shown)
        let floor = count("models-floor", &[main, reply_on("claude-opus-5-5", "o1", ts, true, [0, 0, 0, 5_000], 0)], since, &Runs::default());
        assert_eq!(floor.model_est().map(|e| (e.now, e.on)), Some((FLOOR, [2_000, 1_000, 500, 25])));
    }

    // ------------------------------------------------------------------------ the three reports

    const SINCE: &str = "2026-11-01T00:00:00";

    #[test]
    fn the_cache_in_tokens_and_dollars() {
        // the chat on Opus 5.5: its start written to the cache for an hour, then a reply that
        // reads it; a reply on a model the table does not know; a helper on Sonnet 5.5
        let main = [
            said("2026-11-25T10:00:00Z", "go"),
            reply_on("claude-opus-5-5", "m1", "2026-11-25T10:00:05Z", false, [1_000, 40_000, 0, 500], 40_000),
            reply_on("claude-opus-5-5", "m2", "2026-11-25T10:00:15Z", false, [2_000, 10_000, 400_000, 300], 0),
            reply_on("claude-opus-4-7", "m3", "2026-11-25T10:00:25Z", false, [100, 200, 300, 400], 0),
        ]
        .concat();
        let helper = reply_on("claude-sonnet-5-5", "h1", "2026-11-25T10:00:10Z", true, [500, 20_000, 100_000, 100], 0);
        let t = count("cache", &[main, helper], SINCE, &Runs::default());
        // (plain input, written, read; with the replies' output they are the map's tokens)
        assert_eq!((t.cache.tok, t.cache.unpriced), ([3_600, 70_200, 500_300], 600));
        assert_eq!(t.cache.tok.iter().sum::<u64>() + 500 + 300 + 400 + 100, t.total());
        // (Opus 5.5: $4 a million tokens in, $8 written for an hour, $5 for 5 minutes, $0.20
        // read; Sonnet 5.5: $2, $2.50 and $0.10. The reads: $0.08 + $0.01, and as plain input
        // $1.60 + $0.20; the writes: $0.32 + $0.05 + $0.05; the plain input: $0.012 + $0.001; in
        // hundredths of a cent)
        let r = t.cache_report().unwrap();
        assert_eq!(r, CacheReport { read: 500_300, written: 70_200, plain: 3_600, cost: [900, 4_200, 130], as_plain: 18_000, unpriced: 600 });
        assert_eq!(r.pct(), 87);
        assert_eq!(
            r.line(),
            "  The cache: of the 574K tokens your chats read, 500K (87%) came from the prompt cache, 70K were written to it and 3,600 were plain input. At API list prices (December 2026), about: $0.09 for the cache reads ($1.80 had they been plain input), $0.42 for the cache writes and $0.01 for the plain input; left out: 600 tokens on a model with no list price here.\n"
        );
        assert_eq!(r.json().to_string(), r#"{"read":500300,"written":70200,"plain":3600,"hitPercent":87,"cents":{"read":9,"written":42,"plain":1.3,"readAsPlain":180},"unpriced":600}"#);
        // nothing read: no report
        assert_eq!(Totals::default().cache_report(), None);
        // no cache at all: said so, "$0" for what has no tokens; nothing left out, not said
        let plain = count("cache-plain", &[reply_on("claude-opus-5-5", "p1", "2026-11-25T10:00:05Z", false, [5_000, 0, 0, 100], 0)], SINCE, &Runs::default());
        assert_eq!(
            plain.cache_report().unwrap().line(),
            "  The cache: of the 5,000 tokens your chats read, 0 (0%) came from the prompt cache, 0 were written to it and 5,000 were plain input. At API list prices (December 2026), about: $0 for the cache reads ($0 had they been plain input), $0 for the cache writes and $0.02 for the plain input.\n"
        );
        // a little from the cache: "<1%", 0 in the data
        let little = count("cache-little", &[reply_on("claude-opus-5-5", "p1", "2026-11-25T10:00:05Z", false, [9_000, 960, 40, 100], 0)], SINCE, &Runs::default());
        let r = little.cache_report().unwrap();
        assert!(r.line().starts_with("  The cache: of the 10K tokens your chats read, 40 (<1%) came from the prompt cache, 960 were written to it and 9,000 were plain input. "), "{}", r.line());
        assert_eq!(r.pct(), 0);
        // every reply on a model with no list price: the tokens alone
        let other = count("cache-other", &[reply_on("claude-opus-4-7", "o1", "2026-11-25T10:00:05Z", false, [100, 200, 700, 5], 0)], SINCE, &Runs::default());
        let r = other.cache_report().unwrap();
        assert_eq!(r.line(), "  The cache: of the 1,000 tokens your chats read, 700 (70%) came from the prompt cache, 200 were written to it and 100 were plain input.\n");
        assert_eq!(r.json().to_string(), r#"{"read":700,"written":200,"plain":100,"hitPercent":70,"cents":{"read":0,"written":0,"plain":0,"readAsPlain":0},"unpriced":1000}"#);
        // a prompt past Haiku 5.5's 100K tokens: every kind at its dearer price there
        let long = count("cache-long", &[reply_on("claude-haiku-5-5", "l1", "2026-11-25T10:00:05Z", false, [1_000, 9_000, 90_001, 3_000], 0)], SINCE, &Runs::default());
        assert!((long.cache.cost[0] - 0.000_5).abs() < 1e-12 && (long.cache.cost[1] - 0.005_625).abs() < 1e-12 && (long.cache.cost[2] - 0.004_500_05).abs() < 1e-12 && (long.cache.as_plain - 0.045_000_5).abs() < 1e-12, "{:?}", long.cache);
        // a reply from before the window is not counted
        let old = count("cache-old", &[reply_on("claude-opus-5-5", "x1", "2026-10-25T10:00:05Z", false, [5_000, 0, 0, 100], 0)], SINCE, &Runs::default());
        assert_eq!(old.cache_report(), None);
    }

    /// The tools a request sent whole, as Claude Code 2.1.332 writes them into a chat's own file.
    fn shape(ts: &str, tools: &[Json]) -> String {
        let shape = Json::o(vec![("system", Json::Arr(Vec::new())), ("tools", Json::Arr(tools.to_vec()))]);
        line(Json::o(vec![("type", "api-request-shape".into()), ("sessionId", "s".into()), ("shapeHash", "h".into()), ("timestamp", ts.into()), ("version", "2.1.332".into()), ("shape", shape)]))
    }

    /// One tool's definition as that line holds it (117 characters for a name of 19).
    fn tool_def(name: &str) -> Json {
        Json::o(vec![("name", name.into()), ("description", "It does a made-up thing for the test.".into()), ("input_schema", Json::o(vec![("type", "object".into())]))])
    }

    /// Tools deferred, as Claude Code writes them into a chat's own file while tool search works.
    fn deferred(ts: &str, names: &[&str]) -> String {
        let delta = Json::o(vec![("type", "deferred_tools_delta".into()), ("addedNames", Json::Arr(names.iter().map(|n| (*n).into()).collect()))]);
        line(Json::o(vec![("type", "attachment".into()), ("timestamp", ts.into()), ("isSidechain", Json::Bool(false)), ("attachment", delta)]))
    }

    #[test]
    fn tool_search_when_many_mcp_tools_load() {
        let ts = "2026-11-25T10:00:00Z";
        // a chat that starts at `n` tokens (its first reply's prompt), then one more reply
        let chat = |n: u64| [said(ts, "go"), reply("m1", "2026-11-25T10:00:05Z", false, [10, n - 10, 0, 50], vec![]), reply("m2", "2026-11-25T10:00:15Z", false, [10, 100, n - 10, 50], vec![])].concat();
        let own = [tool_def("Bash"), tool_def("Read")];
        let mcp: Vec<Json> = (1..=12).map(|i| tool_def(&format!("mcp__probe__tool_{i:02}"))).collect();
        let with = |tools: &[Json]| [own.to_vec(), tools.to_vec()].concat();
        let one = |name: &str, files: &[String]| count(&format!("tools-{name}"), files, SINCE, &Runs::default());
        // no MCP tools: the record names the tools, none of an MCP server; no report
        let none = one("none", &[[shape(ts, &own), chat(40_000)].concat()]);
        assert_eq!(none.tools, ToolsLoaded { told: 1, ..ToolsLoaded::default() });
        assert_eq!(none.tools_report(), None);
        // a few MCP tools (3, as a server's alwaysLoad keeps): not many
        let few = one("few", &[[shape(ts, &with(&mcp[..3])), chat(40_000)].concat()]);
        assert_eq!((few.tools.clone(), few.tools_report()), (ToolsLoaded { told: 1, ..ToolsLoaded::default() }, None));
        // 12 MCP tools sent whole with the first request: their definitions' 1,404 characters,
        // about 351 tokens
        let many = one("many", &[[shape(ts, &with(&mcp)), chat(40_000)].concat()]);
        assert_eq!(many.tools, ToolsLoaded { told: 1, many: 1, tools: 12, chars: 12 * 117, ..ToolsLoaded::default() });
        let r = many.tools_report().unwrap();
        assert_eq!(r, ToolsReport::Told { chats: 1, of: 1, tools: 12, tokens: 351 });
        let does = "Claude Code's tool search would keep them out of the start, loading a tool only when it is needed. To turn it on: \"ENABLE_TOOL_SEARCH\": \"true\" in the \"env\" of Claude Code's settings.json (it stays off while CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS is set, ToolSearch is denied, or a server has alwaysLoad).\n";
        assert_eq!(r.line(), format!("  Tool search: in 1 of 1 chat, about 12 MCP tools load in full at the start: about 351 tokens that every reply reads again. {does}"));
        assert_eq!(r.json().to_string(), r#"{"told":true,"chats":1,"of":1,"tools":12,"tokens":351}"#);
        // among other chats: in how many of those whose record names their tools; a chat whose
        // record names none is not one of them
        let untold = one("untold", &[chat(45_000)]);
        assert_eq!(untold.tools, ToolsLoaded { starts: vec![45_000], ..ToolsLoaded::default() });
        let mut all = Totals::default();
        for t in [&none, &few, &many, &untold] {
            all.add(t);
        }
        assert_eq!(all.tools, ToolsLoaded { told: 3, many: 1, tools: 12, chars: 1_404, deferred: 0, starts: vec![45_000] });
        assert_eq!(all.tools_report().unwrap().line(), format!("  Tool search: in 1 of 3 chats, about 12 MCP tools load in full at the start: about 351 tokens that every reply reads again. {does}"));
        // two such chats, 12 and 20 tools: a chat's average
        let more: Vec<Json> = (1..=20).map(|i| tool_def(&format!("mcp__other__tool_{i:02}"))).collect();
        let mut two = one("more", &[[shape(ts, &with(&more)), chat(60_000)].concat()]);
        two.add(&many);
        assert_eq!(two.tools_report(), Some(ToolsReport::Told { chats: 2, of: 2, tools: 16, tokens: 468 }));
        // the first request's tools: one that tool search loaded later is not the start's
        let later = one("later", &[[shape(ts, &own), chat(40_000), shape("2026-11-25T10:01:00Z", &with(&mcp))].concat()]);
        assert_eq!((later.tools.told, later.tools.many), (1, 0));
        // (a line that names no tool is passed over; a tool marked deferred is not sent whole)
        let empty = one("empty", &[[shape(ts, &[]), shape(ts, &with(&mcp)), chat(40_000)].concat()]);
        assert_eq!((empty.tools.told, empty.tools.many, empty.tools.tools), (1, 1, 12));
        let marked: Vec<Json> = mcp.iter().map(|t| Json::o(vec![("name", t.get("name").unwrap().clone()), ("defer_loading", Json::Bool(true))])).collect();
        let waits = one("marked", &[[shape(ts, &with(&marked)), chat(40_000)].concat()]);
        assert_eq!((waits.tools.told, waits.tools.many), (1, 0));
        // a helper's own file is not the chat's: its tools are not counted
        let helper = one("helper", &[chat(45_000), [shape(ts, &with(&mcp)), reply("h1", "2026-11-25T10:00:07Z", true, [1, 2, 3, 4], vec![])].concat()]);
        assert_eq!(helper.tools, ToolsLoaded { starts: vec![45_000], ..ToolsLoaded::default() });
        // no record names the tools: the advice on the size of the start alone, said so; the
        // median chat's start, as the token card takes it, of 30,000 tokens or more
        let r = untold.tools_report().unwrap();
        assert_eq!(r, ToolsReport::Start(45_000));
        assert_eq!(r.line(), format!("  Tool search: a new chat starts at 45,000 tokens, and your chats' records do not name the tools it loads. If many MCP tools load there: {does}"));
        assert_eq!(r.json().to_string(), r#"{"told":false,"start":45000}"#);
        let small = one("small", &[chat(20_000)]);
        assert_eq!(small.tools_report(), None);
        let mut three = one("big", &[chat(50_000)]);
        three.add(&small);
        three.add(&untold);
        assert_eq!(three.tools_report(), Some(ToolsReport::Start(45_000)));
        assert_eq!(one("at", &[chat(START_LARGE)]).tools_report(), Some(ToolsReport::Start(30_000)));
        assert_eq!(one("under", &[chat(START_LARGE - 1)]).tools_report(), None);
        // a record that shows tools deferred: tool search is at work, nothing to say, whatever
        // the starts; nor when another chat's record names its tools
        let works = one("deferred", &[[deferred(ts, &["WebFetch", "mcp__probe__tool_01"]), chat(45_000)].concat()]);
        assert_eq!(works.tools, ToolsLoaded { deferred: 1, ..ToolsLoaded::default() });
        let mut mixed = untold.clone();
        mixed.add(&works);
        assert_eq!(mixed.tools_report(), None);
        let mut known = untold.clone();
        known.add(&none);
        assert_eq!(known.tools_report(), None);
        // a chat begun before the window: its start is not one of the window's
        let old = [said("2026-10-25T10:00:00Z", "go"), reply("m1", "2026-10-25T10:00:05Z", false, [10, 44_990, 0, 50], vec![]), reply("m2", "2026-11-25T10:00:15Z", false, [10, 100, 44_990, 50], vec![])].concat();
        assert_eq!(one("old", &[old]).tools, ToolsLoaded::default());
    }

    #[test]
    fn cache_time_by_the_persons_own_pauses() {
        let opus = "claude-opus-5-5";
        let at = |t: &str| format!("2026-11-25T{t}Z");
        let one = |name: &str, files: &[String]| count(&format!("time-{name}"), files, SINCE, &Runs::default());
        // a person on the 5-minute cache who comes back every 10 minutes: each reply writes the
        // whole chat to the cache again (Opus 5.5: $5 a million tokens written for 5 minutes, $8
        // for an hour, $0.20 read)
        let five = [
            said(&at("10:00:00"), "go"),
            reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 0),
            reply_on(opus, "m2", &at("10:10:00"), false, [10, 31_000, 0, 100], 0),
            reply_on(opus, "m3", &at("10:20:00"), false, [10, 32_000, 0, 100], 0),
            reply_on(opus, "m4", &at("10:30:00"), false, [10, 33_000, 0, 100], 0),
        ]
        .concat();
        let t = one("five", &[five]);
        // (as recorded, the 5-minute way: 126,000 tokens written, $0.63; with the 1-hour cache
        // 33,000 written, $0.264, and the 93,000 the replies before had left there read, $0.0186)
        assert_eq!(t.gaps.replies, 3);
        assert_eq!(t.gaps.tokens, 30_000 + 31_000 + 32_000);
        assert!((t.gaps.cost[0] - 0.63).abs() < 1e-12 && (t.gaps.cost[1] - 0.2826).abs() < 1e-12, "{:?}", t.gaps);
        assert_eq!(t.gaps.wrote, [96_000, 0]);
        let r = t.time_report().unwrap();
        assert_eq!(r, TimeReport { replies: 3, tokens: 93_000, five: 6_300, hour: 2_826, now: Some(false) });
        let said_so = |replies: &str, tokens: &str, amounts: &str, advice: &str| {
            format!("  Cache time: {replies} came 5 to 60 minutes after the reply before. By then the 5-minute cache has dropped the chat and writes it again ({tokens} tokens); the 1-hour cache still holds it, and charges more for every write. Your chats' cache writes and reads, at API list prices (December 2026): about {amounts}. {advice}\n")
        };
        assert_eq!(
            r.line(),
            said_so("3 replies", "93K", "$0.63 with the 5-minute cache, $0.28 with the 1-hour one", "The 1-hour cache is cheaper for you; your chats use the 5-minute one now. To switch: \"promptCacheTtl\": \"1h\" in Claude Code's settings.json (Claude Code 2.1.242 or later).")
        );
        assert_eq!(r.json().to_string(), r#"{"replies":3,"tokens":93000,"cents":{"fiveMinutes":63,"oneHour":28.26},"cheaper":"1h","now":"5m"}"#);
        // the same person on the 1-hour cache: each reply reads the chat; the same two amounts,
        // the record now the 1-hour way
        let hour = [
            said(&at("10:00:00"), "go"),
            reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 30_000),
            reply_on(opus, "m2", &at("10:10:00"), false, [10, 1_000, 30_000, 100], 1_000),
            reply_on(opus, "m3", &at("10:20:00"), false, [10, 1_000, 31_000, 100], 1_000),
            reply_on(opus, "m4", &at("10:30:00"), false, [10, 1_000, 32_000, 100], 1_000),
        ]
        .concat();
        let t = one("hour", &[hour]);
        let r = t.time_report().unwrap();
        assert_eq!(r, TimeReport { replies: 3, tokens: 93_000, five: 6_300, hour: 2_826, now: Some(true) });
        assert_eq!(r.line(), said_so("3 replies", "93K", "$0.63 with the 5-minute cache, $0.28 with the 1-hour one", "The 1-hour cache is cheaper for you, and your chats use it now."));
        assert_eq!(r.json().get("now").and_then(Json::str), Some("1h"));
        // a person for whom the 1-hour cache costs more: one pause of 20 minutes in a chat that
        // writes much (each write $8 a million tokens instead of $5), on the 1-hour cache now
        let dear = |kept: bool| {
            let k = |n: u64| if kept { n } else { 0 };
            let back = if kept { reply_on(opus, "m3", &at("10:21:00"), false, [10, 2_000, 32_000, 100], 2_000) } else { reply_on(opus, "m3", &at("10:21:00"), false, [10, 34_000, 0, 100], 0) };
            [
                said(&at("10:00:00"), "go"),
                reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], k(30_000)),
                reply_on(opus, "m2", &at("10:01:00"), false, [10, 2_000, 30_000, 100], k(2_000)),
                back,
                reply_on(opus, "m4", &at("10:22:00"), false, [10, 1_000, 34_000, 100], k(1_000)),
                // (after more than an hour: written again either way)
                reply_on(opus, "m5", &at("12:00:00"), false, [10, 35_000, 0, 100], k(35_000)),
            ]
            .concat()
        };
        let t = one("dear-hour", &[dear(true)]);
        // (the 1-hour way, as recorded: 70,000 written, $0.56, and 96,000 read, $0.0192; with
        // the 5-minute cache 102,000 written, $0.51, and 64,000 read, $0.0128)
        let r = t.time_report().unwrap();
        assert_eq!(r, TimeReport { replies: 1, tokens: 32_000, five: 5_228, hour: 5_792, now: Some(true) });
        assert!(!r.hour_cheaper());
        assert_eq!(
            r.line(),
            said_so("1 reply", "32K", "$0.52 with the 5-minute cache, $0.58 with the 1-hour one", "The 5-minute cache is cheaper for you; your chats use the 1-hour one now. To switch: \"promptCacheTtl\": \"5m\" in Claude Code's settings.json (Claude Code 2.1.242 or later).")
        );
        assert_eq!(r.json().to_string(), r#"{"replies":1,"tokens":32000,"cents":{"fiveMinutes":52.28,"oneHour":57.92},"cheaper":"5m","now":"1h"}"#);
        // (the same person on the 5-minute cache: the same two amounts, nothing to change)
        let r = one("dear-five", &[dear(false)]).time_report().unwrap();
        assert_eq!(r, TimeReport { replies: 1, tokens: 32_000, five: 5_228, hour: 5_792, now: Some(false) });
        assert!(r.line().ends_with("The 5-minute cache is cheaper for you, and your chats use it now.\n"), "{}", r.line());
        // no long gaps: replies a minute apart, or only a pause of more than an hour: no report
        let quick = [reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 0), reply_on(opus, "m2", &at("10:01:00"), false, [10, 1_000, 30_000, 100], 0), reply_on(opus, "m3", &at("12:00:00"), false, [10, 32_000, 0, 100], 0)].concat();
        let t = one("quick", &[quick]);
        assert_eq!((t.gaps.replies, t.gaps.tokens, t.time_report()), (0, 0, None));
        assert!(t.gaps.cost[0] > 0.0 && t.gaps.wrote == [33_000, 0]);
        assert_eq!(Totals::default().time_report(), None);
        // more than 5 minutes, and no more than an hour
        let pause = |name: &str, second: &str| one(name, &[[reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 0), reply_on(opus, "m2", &at(second), false, [10, 31_000, 0, 100], 0)].concat()]).gaps.replies;
        assert_eq!((pause("p300", "10:05:00"), pause("p301", "10:05:01"), pause("p3600", "11:00:00"), pause("p3601", "11:00:01")), (0, 1, 1, 0));
        // a compaction in the pause, or another model after it: the cache starts over either way
        let pair = |second: String, between: String| [reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 0), between, second].concat();
        let after = || reply_on(opus, "m2", &at("10:10:00"), false, [10, 31_000, 0, 100], 0);
        assert_eq!(one("plain", &[pair(after(), String::new())]).gaps.replies, 1);
        assert_eq!(one("compacted", &[pair(after(), compacted(&at("10:09:00")))]).gaps.replies, 0);
        assert_eq!(one("model", &[pair(reply_on("claude-sonnet-5-5", "m2", &at("10:10:00"), false, [10, 31_000, 0, 100], 0), String::new())]).gaps.replies, 0);
        // a model with no list price: not counted, in no dollars
        let other = one("other", &[[reply_on("claude-opus-4-7", "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 0), reply_on("claude-opus-4-7", "m2", &at("10:10:00"), false, [10, 31_000, 0, 100], 0)].concat()]);
        assert_eq!((other.gaps.replies, other.gaps.cost), (0, [0.0, 0.0]));
        // a helper's own pauses are not the chat's (its lifetime has a setting of its own)
        let helper = [reply_on(opus, "h1", &at("10:00:00"), true, [10, 30_000, 0, 100], 0), reply_on(opus, "h2", &at("10:10:00"), true, [10, 31_000, 0, 100], 0)].concat();
        let t = one("helper", &[said(&at("10:00:00"), "go"), helper]);
        assert_eq!((t.replies, t.gaps.clone()), (2, CacheTime::default()));
        // the reply before may be from before the window: the pause is known all the same, and
        // only the reply in the window is counted ($0.155 written again; $0.008 and $0.006)
        let t = count("time-window", &[pair(after(), String::new())], "2026-11-25T10:05:00", &Runs::default());
        assert_eq!((t.replies, t.gaps.replies, t.gaps.tokens), (1, 1, 30_000));
        assert!((t.gaps.cost[0] - 0.155).abs() < 1e-12 && (t.gaps.cost[1] - 0.014).abs() < 1e-12, "{:?}", t.gaps);
        // the cache held, though no reply says for how long its writes are kept: it read all the
        // reply before had left; which the chats use now is not said, the setting is
        let reads = [reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 30_000), reply_on(opus, "m2", &at("10:10:00"), false, [10, 0, 30_000, 100], 0)].concat();
        let r = one("reads", &[reads]).time_report().unwrap();
        assert_eq!(r, TimeReport { replies: 1, tokens: 30_000, five: 3_000, hour: 2_460, now: None });
        assert!(r.line().ends_with("The 1-hour cache is cheaper for you: \"promptCacheTtl\": \"1h\" in Claude Code's settings.json sets it (Claude Code 2.1.242 or later).\n"), "{}", r.line());
        assert_eq!(r.json().get("now").and_then(Json::str), Some(""));
        // on the 1-hour cache, a reply that read nothing after a pause: the cache was dropped
        // for another reason than the time, so it is written again either way
        let missed = [
            reply_on(opus, "m1", &at("10:00:00"), false, [10, 30_000, 0, 100], 30_000),
            reply_on(opus, "m2", &at("10:01:00"), false, [10, 1_000, 30_000, 100], 1_000),
            reply_on(opus, "m3", &at("10:11:00"), false, [10, 32_000, 0, 100], 32_000),
        ]
        .concat();
        let t = one("missed", &[missed]);
        assert_eq!((t.gaps.replies, t.gaps.tokens, t.time_report()), (0, 0, None));
        // the two ways the same to the cent: nothing to say
        let tiny = [reply_on(opus, "m1", &at("10:00:00"), false, [0, 10, 0, 0], 0), reply_on(opus, "m2", &at("10:10:00"), false, [0, 11, 0, 0], 0)].concat();
        let t = one("tiny", &[tiny]);
        assert_eq!((t.gaps.replies, t.time_report()), (1, None));
        // on the 5-minute cache, a reply that writes the dropped chat again keeps its start an
        // hour (20,000 of its 52,000 tokens) and reads that part after the next pause: the
        // 5-minute way all the same, as its record shows it; only what it did not read moves
        let start = [
            reply_on(opus, "m1", &at("10:00:00"), false, [10, 50_000, 0, 100], 20_000),
            reply_on(opus, "m2", &at("10:10:00"), false, [10, 32_000, 20_000, 100], 0),
            reply_on(opus, "m3", &at("10:20:00"), false, [10, 34_000, 20_000, 100], 20_000),
            reply_on(opus, "m4", &at("10:30:00"), false, [10, 36_000, 20_000, 100], 0),
        ]
        .concat();
        let t = one("start", &[start]);
        assert_eq!((t.gaps.replies, t.gaps.tokens, t.gaps.wrote), (3, 30_000 + 32_000 + 34_000, [32_000 + 34_000 + 36_000, 0]));
        assert_eq!(t.time_report().map(|r| (r.now, r.hour_cheaper())), Some((Some(false), true)));
    }

    #[test]
    fn the_three_reports_in_the_summary_and_the_data() {
        // none of them: the summary and the data's keys as before
        assert_eq!(sample().t.report_lines(), Vec::<String>::new());
        assert_eq!(sample().t.reports_json(), None);
        assert!(sample().json().get("reports").is_none());
        // a chat with 12 MCP tools sent whole and pauses of 10 minutes on the 5-minute cache
        let opus = "claude-opus-5-5";
        let mcp: Vec<Json> = (1..=12).map(|i| tool_def(&format!("mcp__probe__tool_{i:02}"))).collect();
        let chat = [
            shape("2026-11-25T10:00:00Z", &mcp),
            said("2026-11-25T10:00:00Z", "go"),
            reply_on(opus, "m1", "2026-11-25T10:00:00Z", false, [10, 30_000, 0, 100], 0),
            reply_on(opus, "m2", "2026-11-25T10:10:00Z", false, [10, 31_000, 0, 100], 0),
            reply_on(opus, "m3", "2026-11-25T10:20:00Z", false, [10, 32_000, 0, 100], 0),
            reply_on(opus, "m4", "2026-11-25T10:30:00Z", false, [10, 33_000, 0, 100], 0),
        ]
        .concat();
        let t = count("reports", &[chat], SINCE, &Runs::default());
        let m = Map { t: Totals { cache: t.cache.clone(), tools: t.tools.clone(), gaps: t.gaps.clone(), ..sample().t }, ..sample() };
        // the summary: after what could save more and a blank line, a line each
        let lines = m.t.report_lines();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("  The cache: of the 126K tokens your chats read, 0 (0%) came from the prompt cache, 126K were written to it and 40 were plain input. At API list prices (December 2026), about: $0 for the cache reads ($0 had they been plain input), $0.63 for the cache writes and under $0.01 for the plain input.\n"), "{}", lines[0]);
        assert!(lines[1].starts_with("  Tool search: in 1 of 1 chat, about 12 MCP tools load in full at the start: about 351 tokens that every reply reads again. "), "{}", lines[1]);
        assert!(lines[2].starts_with("  Cache time: 3 replies came 5 to 60 minutes after the reply before. By then "), "{}", lines[2]);
        assert!(lines.iter().all(|l| l.ends_with(".\n") && l.matches('\n').count() == 1));
        assert_eq!(m.summary(), format!("{}\n{}", sample().summary(), lines.concat()));
        // the data: the block last, a part for each, numbers and ids only
        let j = m.json();
        assert_eq!(j.obj().unwrap().iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["v", "made", "days", "tokens", "chats", "messages", "replies", "fewerSince", "activities", "switches", "estimate", "agents", "reports"]);
        assert_eq!(
            j.get("reports").unwrap().to_string(),
            r#"{"cache":{"read":0,"written":126000,"plain":40,"hitPercent":0,"cents":{"read":0,"written":63,"plain":0.02,"readAsPlain":0},"unpriced":0},"toolSearch":{"told":true,"chats":1,"of":1,"tools":12,"tokens":351},"cacheTime":{"replies":3,"tokens":93000,"cents":{"fiveMinutes":63,"oneHour":28.26},"cheaper":"1h","now":"5m"}}"#
        );
        // (never in the tokens saved, nor in the rest of the data)
        assert_eq!((m.saved(), m.json().get("activities"), m.card_saved()), (sample().saved(), sample().json().get("activities"), sample().card_saved()));
        // only those with something to say: the cache alone
        let alone = Map { t: Totals { cache: t.cache.clone(), ..sample().t }, ..sample() };
        assert_eq!(alone.json().get("reports").unwrap().obj().unwrap().iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["cache"]);
        assert_eq!(alone.summary(), format!("{}\n{}", sample().summary(), lines[0]));
        // with the helpers on another model: its line first after the blank line, its block
        // before the reports'
        let helpers = count("reports-models", &[said("2026-11-25T10:00:00Z", "go"), reply_on(opus, "e1", "2026-11-25T10:00:05Z", true, [100, 20_000, 80_000, 4_000], 20_000)], SINCE, &Runs::default());
        let both = Map { t: Totals { model_tokens: helpers.model_tokens, model_cost: helpers.model_cost, cost_on: helpers.cost_on, ..m.t.clone() }, ..sample() };
        let s = both.summary();
        let model = s.find("\n\n  Helpers and workflows on another model, ").unwrap();
        assert!(model < s.find("\n  The cache: ").unwrap() && s.ends_with(&lines.concat()) && s.matches("\n\n").count() == 1, "{s}");
        assert_eq!(both.json().obj().unwrap().iter().map(|(k, _)| k.as_str()).skip(11).collect::<Vec<_>>(), ["agents", "models", "reports"]);
    }
}
