//! Features on demand with fewer on: helpers, workflows and skills keep working, with any number of
//! agents, and load only when a job needs them. The lean agent has one tool, Bash; these commands
//! give it the rest, at no cost until one is used:
//!   fewer skill NAME          a skill's instructions (its SKILL.md), found by its name
//!   fewer helper "JOB"        a helper: a Claude Code session of its own does JOB and its
//!                                    answer is printed (lean with fewer on, whose `agent` setting
//!                                    covers every session); as many at once as wanted
//!   fewer workflow "JOB"      a workflow: a session of fewer's workflow agent (the lean
//!                                    rules and the Workflow tool, turned on for it alone) runs
//!                                    one, every agent of it of the lean type
//! A helper runs `claude -p JOB --output-format json` in this folder, with this environment and
//! Claude Code's own settings (its permissions too); claude as install finds it (none on PATH:
//! the one that comes with a code editor's Claude Code extension); while fewer is in
//! development, claude only from FEWER_CLAUDE_BIN. FEWER_HELPER_SETTINGS (a file or JSON, as
//! claude's --settings takes them) is given to every helper and workflow session: scripts and
//! tests that give their main session settings with --settings (permission rules, say) give
//! their helpers the same ones. Its tokens (every model's, its workflow agents' included) go into
//! helpers.jsonl in the store, one line a run, when a store is set, with the session that started
//! it: this is where a report finds them. (Claude Code leaves unsaved an interactive session
//! started from inside one of its own, CLAUDE_CODE_CHILD_SESSION, but 2.1.333 saves a `claude -p`
//! one, as a helper's and a workflow's are: the token card counts such a session as the run, not
//! a chat, tokens.rs runs_of.)
//! A helper, a workflow's session, `look` and `web` run on the chat's model (chat_model: from the
//! chat's transcript), or on CLAUDE_CODE_SUBAGENT_MODEL when it names one (helper_model).

use std::collections::HashSet;
use std::ffi::OsString;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::json::{self, Json};

pub const SKILL_HELP: &str = "\
fewer skill NAME [\"THE JOB\"] [--all] - print a skill's instructions (its SKILL.md)

Looks for the skill named NAME (its SKILL.md's `name:`, else its folder's name) in Claude Code's
skills folder (FEWER_CLAUDE_DIR/skills), the project's .claude/skills folders (from this folder
up to the project's root) and the plugins' skills (FEWER_CLAUDE_DIR/plugins; PLUGIN:NAME names
one plugin's). Prints the file's path, then the file. Given the job, a long skill (over 6,000
bytes) is printed in part: its start (to the end of its first section; past 4,000 bytes cut, said)
and its sections that match the job's words, whole; --all prints all of it. Claude Code's own built-in skills are not
files: type /NAME in Claude Code to use one.";

/// A skill longer than this (bytes) is printed in part when the job is given.
const SKILL_ALL: usize = 6_000;
/// How much of a long skill's sections past its start are printed for a job (bytes).
const SKILL_PART: usize = 3_000;
/// The most of a long skill's start printed (bytes).
const SKILL_START: usize = 4_000;

/// A long skill's parts for a job (a procedure's steps seldom repeat the
/// job's words, so a section is shown whole or not at all): its start (the text before its first
/// `## ` section, and that first section, most often its core rules; each cut at a line past
/// SKILL_START, said) and the sections after it that hold the most of the job's words, whole (the
/// best one whatever its length, the others up to SKILL_PART), with the other sections that hold
/// some of its words named (their headings and sizes). A `## ` line inside a fenced block (a
/// template in the skill) is not a section. None when no section after the first holds a word of
/// the job, or when the part would be most of the skill (then all of it is printed).
fn skill_part(text: &str, job: &str) -> Option<(String, Vec<String>)> {
    // the "## " lines outside fenced blocks
    let mut heads: Vec<usize> = Vec::new();
    let mut fence: Option<&str> = None;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        match fence {
            Some(f) if t.starts_with(f) => fence = None,
            Some(_) => {}
            None if t.starts_with("```") || t.starts_with("~~~") => fence = Some(&t[..3]),
            None if line.starts_with("## ") && at > 0 => heads.push(at),
            None => {}
        }
        at += line.len();
    }
    if heads.len() < 2 {
        return None;
    }
    let cut = |t: &str| -> String {
        let (c, was) = crate::clean::cut_at(t, SKILL_START);
        if was { format!("{}\n… (cut here: all of it with --all)\n", c.trim_end()) } else { t.to_string() }
    };
    let start = format!("{}{}", cut(&text[..heads[0]]), cut(&text[heads[0]..heads[1]]));
    // the sections after the first, by how many of the job's words each holds (a word also
    // matching another's start, both of 4 letters or more: "report" in "reports")
    let words = crate::clean::words_of(job);
    let secs: Vec<&str> = (1..heads.len()).map(|k| &text[heads[k]..heads.get(k + 1).copied().unwrap_or(text.len())]).collect();
    let score = |sec: &str| {
        let low = sec.to_lowercase();
        let toks: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).collect();
        words.iter().filter(|w| toks.iter().any(|t| t == w || (t.len().min(w.len()) >= 4 && (t.starts_with(w.as_str()) || w.starts_with(*t))))).count()
    };
    let mut ranked: Vec<(usize, usize)> = secs.iter().enumerate().map(|(i, sec)| (score(sec), i)).filter(|(sc, _)| *sc > 0).collect();
    if ranked.is_empty() {
        return None;
    }
    ranked.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.cmp(&y.1)));
    // the best whatever its length; the others about as good (60% of its words or more) up to
    // SKILL_PART after it; any other that holds some of the job's words named
    let floor = (ranked[0].0 * 3).div_ceil(5).max(1);
    let mut chosen: Vec<usize> = vec![ranked[0].1];
    let mut used = 0;
    let mut named: Vec<usize> = Vec::new();
    for &(sc, i) in &ranked[1..] {
        if sc >= floor && used + secs[i].len() <= SKILL_PART {
            used += secs[i].len();
            chosen.push(i);
        } else {
            named.push(i);
        }
    }
    chosen.sort();
    // (the others named: the SKILL_NAMED with the most of the job's words, in their order, then
    // how many more: 200 sections named in one line cost as much as
    // the whole skill)
    // (and at most SKILL_NAMES_CHARS of names: eight long headings could still be many times the
    // part)
    let all = named.len();
    named.truncate(SKILL_NAMED);
    let name_of = |i: usize| format!("{} ({} bytes)", secs[i].lines().next().unwrap_or("").trim().chars().take(120).collect::<String>(), secs[i].len());
    let mut size = 0;
    named.retain(|&i| {
        size += name_of(i).len() + 2;
        size <= SKILL_NAMES_CHARS
    });
    let more = all - named.len();
    named.sort();
    let part = format!("{}…\n{}", start.trim_end().to_string() + "\n", chosen.iter().map(|&i| secs[i].trim_end()).collect::<Vec<_>>().join("\n…\n") + "\n");
    let mut others: Vec<String> = named.iter().map(|&i| name_of(i)).collect();
    if more > 0 {
        others.push(format!("and {more} more"));
    }
    // (most of it anyway, the names counted: all of it, which says the most)
    let listed: usize = others.iter().map(|o| o.len() + 2).sum();
    ((part.len() + listed) * 4 < text.len() * 3).then_some((part, others))
}

/// The most other sections a skill's part names, and the most characters of their names.
const SKILL_NAMED: usize = 8;
const SKILL_NAMES_CHARS: usize = 1_200;

pub const HELPER_HELP: &str = "\
fewer helper \"JOB\" [\"JOB\" ...] - helpers: a Claude Code session of its own for each job

Runs `claude -p JOB --output-format json` in this folder for each job, all at once, and prints
their answers in order (under a heading each when there are several). Each argument is a job
when every one holds a space; otherwise all the words are one job. With fewer on each helper is
fewer's worker (--agent fewer-worker: the lean rules for one job). A helper starts with your
CLAUDE.md files, as Claude Code's own helpers do; fewer claude-md off starts helpers without
them, which makes each step smaller: the job is then all it gets, so write any rule it must keep
into the job.
Each runs on your chat's model (or CLAUDE_CODE_SUBAGENT_MODEL, when you set it to a model). Their
tokens are added to helpers.jsonl in the store (FEWER_HOME), for the tokens report.
FEWER_HELPER_SETTINGS (a file or JSON) is given to each as --settings. claude is
FEWER_CLAUDE_BIN, else the claude on PATH, else the one that comes with the Claude Code
extension of VS Code, Cursor, Windsurf or VSCodium.";

pub const WORKFLOW_HELP: &str = "\
fewer workflow \"JOB\" - a workflow, every agent of it lean

Runs a Claude Code session of fewer's workflow agent (fewer-lean-workflow: the lean rules and
the Workflow tool, turned on and allowed for this session alone: your yes to this command is
the yes to the workflow, and its agents' own steps still go through your permission rules)
that writes and runs one workflow for JOB, giving every workflow agent fewer's lean type, and
prints its answer. The workflow's session and its agents start with your CLAUDE.md files, as
Claude Code's own do; fewer claude-md off starts them without, which makes each step smaller:
the job is then all they get, so write any rule they must keep into the job. Its session runs on
your chat's model. Its tokens, its workflow agents' included, are added to helpers.jsonl in the
store (FEWER_HOME). claude is
FEWER_CLAUDE_BIN, else the claude on PATH, else the one that comes with the Claude Code
extension of VS Code, Cursor, Windsurf or VSCodium.";

// ---------------------------------------------------------------------------- skills

/// A skill's name in its SKILL.md (`name:`), else its folder's name.
fn skill_name(file: &Path) -> Option<String> {
    let text = std::fs::read_to_string(file).ok()?;
    let front = text.strip_prefix("---\n").and_then(|r| r.split("\n---").next()).unwrap_or("");
    let named = front.lines().find_map(|l| l.strip_prefix("name:").map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string())).filter(|n| !n.is_empty());
    named.or_else(|| file.parent()?.file_name().map(|n| n.to_string_lossy().into_owned()))
}

/// Every SKILL.md under `dir`, at most `depth` folders down, in name order (hidden folders and
/// links passed over).
fn skill_files(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let Ok(t) = e.file_type() else { continue };
        let p = e.path();
        if t.is_dir() && depth > 0 && !e.file_name().to_string_lossy().starts_with('.') {
            skill_files(&p, depth - 1, out);
        } else if t.is_file() && e.file_name() == "SKILL.md" {
            out.push(p);
        }
    }
}

/// The skill's file: the user's own first, then the project's, then the plugins' (`plugin:name`
/// names one plugin's: a folder of its path above `skills` is named so).
pub fn find_skill(name: &str, claude_dir: Option<&Path>, project_folders: &[PathBuf]) -> Option<PathBuf> {
    let (plugin, bare) = match name.split_once(':') {
        Some((p, n)) => (Some(p), n),
        None => (None, name),
    };
    let matches = |f: &Path| skill_name(f).is_some_and(|n| n == bare || n == name);
    if plugin.is_none() {
        let mut places = Vec::new();
        places.extend(claude_dir.map(|d| d.join("skills")));
        places.extend(project_folders.iter().map(|f| f.join(".claude").join("skills")));
        for place in places {
            let mut files = Vec::new();
            skill_files(&place, 4, &mut files);
            if let Some(f) = files.into_iter().find(|f| matches(f)) {
                return Some(f);
            }
        }
    }
    let mut files = Vec::new();
    skill_files(&claude_dir?.join("plugins"), 8, &mut files);
    files.into_iter().find(|f| {
        // .../<plugin>[/<version>]/skills/<skill>/SKILL.md
        let parts: Vec<String> = f.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        let Some(k) = parts.iter().rposition(|p| p == "skills") else { return false };
        let in_plugin = plugin.is_none_or(|p| parts[..k].iter().rev().take(3).any(|x| x == p));
        in_plugin && matches(f)
    })
}

pub fn cmd_skill(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    if matches!(words.as_slice(), [h] if h == "-h" || h == "--help") {
        println!("{SKILL_HELP}");
        return 0;
    }
    let all = words.iter().any(|w| w == "--all");
    let rest: Vec<&String> = words.iter().filter(|w| *w != "--all").collect();
    let (name, job) = match rest.as_slice() {
        [n] if !n.starts_with('-') => ((*n).clone(), None),
        [n, j] if !n.starts_with('-') => ((*n).clone(), Some((*j).clone())),
        _ => {
            eprintln!("usage: fewer skill NAME [\"THE JOB\"] [--all]");
            return 2;
        }
    };
    let claude_dir = crate::defaults::setting("FEWER_CLAUDE_DIR").map(PathBuf::from);
    let cwd = std::env::current_dir().unwrap_or_default();
    let root = crate::store::project_root(&cwd);
    let mut folders = vec![cwd.clone()];
    if cwd.starts_with(&root) {
        folders.extend(cwd.ancestors().skip(1).take_while(|a| a.starts_with(&root)).map(Path::to_path_buf));
    }
    match find_skill(&name, claude_dir.as_deref(), &folders) {
        Some(f) => match std::fs::read_to_string(&f) {
            Ok(text) => {
                println!("skill {name}: {} (its other files are in that folder)", f.display());
                if let Some((part, others)) = job.filter(|_| !all && text.len() > SKILL_ALL).and_then(|j| skill_part(&text, &j)) {
                    let also = if others.is_empty() { String::new() } else { format!("; other sections with some of the job's words, not shown: {}", others.join(", ")) };
                    println!("(its start and the parts for this job: {} of {} bytes{also}; all of it: {} skill {name} --all)", part.len(), text.len(), crate::savers::me());
                    print!("{part}");
                    return 0;
                }
                print!("{text}");
                if !text.ends_with('\n') {
                    println!();
                }
                0
            }
            Err(e) => {
                eprintln!("fewer skill: {}: {e}", f.display());
                1
            }
        },
        // (Claude Code's own guide for writing workflows, built in, not a file: Fewer's card for
        // it; --all, the whole guide as Fewer's plugin saved it when Claude Code showed it)
        None if name == "workflow-authoring" => {
            let saved = crate::store::home().ok().map(|h| h.join("builtin-skills").join("workflow-authoring.md")).and_then(|p| std::fs::read_to_string(p).ok());
            match (all, saved) {
                (true, Some(text)) => print!("{text}"),
                (true, None) => println!("The whole guide is Claude Code's own (built in, not a file): load it with the Skill tool, skill workflow-authoring. Fewer's card:\n\n{}", workflow_card()),
                (false, _) => println!("{}", workflow_card()),
            }
            0
        }
        None => {
            let where_ = if claude_dir.is_some() { "" } else { " (FEWER_CLAUDE_DIR is not set, so only the project's skills were looked in)" };
            eprintln!("fewer skill: no skill named {name}{where_}. Claude Code's own built-in skills are not files: type /{name} in Claude Code to use one.");
            1
        }
    }
}

/// The usual shape of a Workflow script, fan out and combine: WORKFLOW_CARD's, and read-ahead's
/// card for a message that asks for a workflow (WORKFLOW_AHEAD), written once for both.
macro_rules! fan_out {
    () => {
        "  export const meta = { name: 'review', description: 'Agents review parts, one list back' }
  const parts = [['ledger/l01.py', 'ledger/l02.py'], ['ledger/l03.py', 'ledger/l04.py']]
  const reports = await parallel(parts.map((files, i) => () => agent(
    'Read ' + files.join(', ') + ' whole. Report only the facts asked, one line each: ...',
    { label: 'part ' + (i + 1), agentType: 'fewer-worker' })))
  return reports.filter(Boolean).join('\\n\\n')"
    };
}

/// WORKFLOW_CARD with the agent type the store's config gives a Workflow script's agents
/// (card_window: fewer-flow with `helper_window = N` once its file is there; else fewer-worker,
/// the card byte for byte as before the type).
fn workflow_card() -> String {
    flow_card(card_window())
}

/// What the cards (WORKFLOW_CARD, read-ahead's) name a Workflow script's agents' type by: the
/// store's config's helper_window (savers::Window), but Window::Default (fewer-worker) while
/// fewer-flow's file is not where Claude Code finds it (agent_found): a card reads the config each
/// time it is shown, while only `fewer on`, install and update write the file, and Claude Code
/// (2.1.332) starts no agent of a type it cannot find.
pub fn card_window() -> crate::savers::Window {
    let window = crate::store::home().ok().and_then(|h| crate::savers::helper_window(&crate::config::text(&h)).ok()).unwrap_or_default();
    found_window(window, || agent_found(crate::savers::FLOW_AGENT))
}

/// `window` when its type's file is there (`found`, asked only for fewer-flow), else the default.
fn found_window(window: crate::savers::Window, found: impl FnOnce() -> bool) -> crate::savers::Window {
    if window.flow().is_some() && !found() { crate::savers::Window::Default } else { window }
}

/// WORKFLOW_CARD naming `window`'s type for a Workflow script's agents.
fn flow_card(window: crate::savers::Window) -> String {
    WORKFLOW_CARD.replace("'fewer-worker'", &format!("'{}'", window.flow_type()))
}

/// Read-ahead's card (`card`: WORKFLOW_AHEAD, or none) naming `window`'s type for a Workflow
/// script's agents, as flow_card: without a number in helper_window, or any other card, as it is.
pub fn flow_ahead(card: &'static str, window: crate::savers::Window) -> &'static str {
    static FLOW: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if card != WORKFLOW_AHEAD || window.flow_type() == crate::savers::WORKER_AGENT {
        return card;
    }
    FLOW.get_or_init(|| WORKFLOW_AHEAD.replace("'fewer-worker'", &format!("'{}'", crate::savers::FLOW_AGENT)))
}

/// Fewer's card for Claude Code's built-in workflow-authoring guide (1.2.19): what the common job
/// (split the work across agents, then combine) needs, in place of the whole guide that every
/// later step of the main chat re-reads (bench M2: the main chat ~113K of ~320K tokens). `fewer
/// skill workflow-authoring` prints it; Fewer's plugin gives it when the Skill tool loads the
/// guide, saving the guide for `--all`.
pub const WORKFLOW_CARD: &str = concat!("Fewer's card for Claude Code's Workflow tool: the common job, split the work across agents, then combine. The whole guide: `fewer skill workflow-authoring --all`.

A script is plain JavaScript (no TypeScript types), passed inline as the Workflow tool's `script`. It starts with a meta that is a pure literal (no variables, calls or template interpolation in it):
  export const meta = { name: 'review-ledger', description: 'Four agents review five modules each', phases: [{ title: 'Review' }] }
Then the body, async (await works at the top level):
  agent(prompt, opts?): the agent's final text; with opts.schema (a JSON Schema whose root is type object) a validated object. opts: label, phase (a meta.phases title), schema, model, effort, agentType, isolation: 'worktree' (only when agents edit the same files at once).
  parallel([() => agent(...), ...]): every result, a failed one null (so .filter(Boolean)); waits for all.
  pipeline(items, stage1, stage2, ...): each item through the stages, no wait between stages; a stage gets (previous result, item, index).
  phase(title), log(message); args: the Workflow tool's args, as given; return: the script's result.
Not there: Date.now(), Math.random(), new Date() with no arguments (they break resume), files, Node.js.

The usual shape, fan out and combine:
", fan_out!(), "

Fewer's way, fewer tokens:
- agentType 'fewer-worker' for every agent(): a lean helper (Bash, Read, Edit, Write), so the start each of its steps re-reads is much smaller.
- Name each agent's files in its prompt: Fewer reads them for it up front.
- Ask each agent for a short report, only the facts asked, one line each.
- Return one combined text from the script, then answer from it.");

/// Read-ahead's card for a message that asks for a workflow (ahead.rs workflow_asked, 1.3): the
/// shape of a plain fan-out script (WORKFLOW_CARD's), enough to write it in the first reply. Bench
/// M2, 2026-12-08, 8 runs: in 6 Fewer's main chat first ran `fewer skill workflow-authoring`, a
/// step of about 20K tokens (each step re-reads the whole chat), and in some it checked the
/// agents' files itself after their reports. Under 1,200 characters: every later step of the
/// chat re-reads it. It keeps no check from the main chat: each fact comes from one agent, so a
/// report that may be wrong is checked. `workflow_card = off` turns it off; `ahead = off`, with
/// the rest of read-ahead.
pub const WORKFLOW_AHEAD: &str = concat!(
    "fewer, before your first reply: your message asks for a workflow. A plain fan-out script for Claude Code's Workflow tool:\n",
    fan_out!(),
    "\n- The script begins with export const meta = { name, description }, a pure literal (no variables or calls).\n",
    "- agent(prompt, { agentType: 'fewer-worker', label }) for every agent, no schema.\n",
    "- parallel([...]) for agents at the same time.\n",
    "- Each agent's prompt: the facts it must find, its files named (Fewer reads them for it up front).\n",
    "- return the reports.\n",
    "Write the script now; this card is all a plain fan-out needs (for more: fewer skill workflow-authoring).\n",
    "When the reports are back, answer from them; check a file yourself where a report is missing, unsure or may be wrong."
);

// ---------------------------------------------------------------------------- helpers

/// Every token a run's result counts: (all input read and written, output), over every model it
/// used (its workflow agents' and side calls' included: `modelUsage`).
pub fn tokens_of(r: &Json) -> (u64, u64) {
    let (mut input, mut output) = (0u64, 0u64);
    if let Some(Json::Obj(models)) = r.get("modelUsage") {
        for (_, m) in models {
            let n = |k: &str| m.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
            input += n("inputTokens") + n("cacheReadInputTokens") + n("cacheCreationInputTokens");
            output += n("outputTokens");
        }
    }
    (input, output)
}

/// A run's input tokens by kind, over every model it used: (input, cache writes, cache reads).
fn input_split(r: &Json) -> (u64, u64, u64) {
    let (mut i, mut w, mut c) = (0u64, 0u64, 0u64);
    if let Some(Json::Obj(models)) = r.get("modelUsage") {
        for (_, m) in models {
            let n = |k: &str| m.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
            i += n("inputTokens");
            w += n("cacheCreationInputTokens");
            c += n("cacheReadInputTokens");
        }
    }
    (i, w, c)
}

/// The id of the Claude Code session whose command started this run (CLAUDE_CODE_SESSION_ID,
/// which Claude Code gives its commands); "" outside one.
pub fn parent_session() -> String {
    std::env::var("CLAUDE_CODE_SESSION_ID").ok().filter(|i| !i.is_empty() && i.len() <= 100 && i.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')).unwrap_or_default()
}

// ---------------------------------------------------------------------------- the chat's model

/// How long the chat's transcript is looked at for the reply that ran this command, and how often
/// (Claude Code writes it a few ms after the command starts: 1-49 ms in every call measured on
/// 2.1.332).
const CHAT_MODEL_WAIT: Duration = Duration::from_millis(1_000);
const CHAT_MODEL_EVERY: Duration = Duration::from_millis(10);
/// How much of a transcript's end is read first (bytes): its newest rows; and the most, when that
/// holds no reply of the main thread (one followed by big rows, such as the results of parallel
/// calls that read an image or a long file): four times as much each time, up to CHAT_TAIL_MOST.
const CHAT_TAIL: u64 = 512 * 1024;
const CHAT_TAIL_MOST: u64 = 32 * 1024 * 1024;

/// The model of the chat whose command started this run, as its transcript says it: nothing in a
/// command's environment names it, and settings.json's model is not the chat's once /model,
/// --model or ANTHROPIC_MODEL chose another (measured on Claude Code 2.1.332: settings.json was
/// right in 4 of 16 calls, the transcript in all). The transcript is projects/*/SESSION.jsonl in
/// Claude Code's folder (FEWER_CLAUDE_DIR), SESSION this command's CLAUDE_CODE_SESSION_ID; the
/// model is the one of the newest main-thread reply holding a tool call no result answers yet (the
/// command that runs this one), looked for every CHAT_MODEL_EVERY for CHAT_MODEL_WAIT; with none by
/// then (a command in the background, a `!` command), the newest main-thread reply's, or the
/// model of a request still being answered (Claude Code writes each request before its reply). A
/// reply's model: the one Claude Code asked for (`requestedModel`), else the one that answered
/// (`message.model`: a gateway may give it a name of its own); "<synthetic>" is Claude Code's own
/// row, a side-chain row a helper's. In read-ahead (AHEAD_VAR), whose hook runs before Claude
/// replies, no command of the chat's runs: the newest reply's model at once. None when it cannot
/// be known: no session, no transcript (--no-session-persistence, CLAUDE_CODE_SKIP_PROMPT_HISTORY,
/// another config folder).
pub fn chat_model() -> Option<String> {
    let id = parent_session();
    if id.is_empty() {
        return None;
    }
    let dir = PathBuf::from(crate::defaults::setting("FEWER_CLAUDE_DIR")?);
    if std::env::var_os(AHEAD_VAR).is_some_and(|v| !v.is_empty()) {
        return newest_in_transcript(&dir, &id);
    }
    model_in_transcript(&dir, &id, CHAT_MODEL_WAIT)
}

/// Set (to 1) for the `fewer web` that read-ahead runs from Claude Code's UserPromptSubmit hook:
/// Claude has not replied to the message yet, so no call of the chat's can be running, and
/// chat_model does not wait for one (it would wait CHAT_MODEL_WAIT before Claude starts).
pub const AHEAD_VAR: &str = "FEWER_AHEAD";

/// CLAUDE_CODE_SUBAGENT_MODEL, when it names a model: the one the user chose for Claude Code's own
/// helpers (an alias such as haiku, or a full name; "inherit" and "default" name none).
fn subagent_model() -> Option<String> {
    let v = std::env::var("CLAUDE_CODE_SUBAGENT_MODEL").ok()?;
    let m = v.trim();
    (model_name_ok(m) && !m.eq_ignore_ascii_case("inherit") && !m.eq_ignore_ascii_case("default")).then(|| m.to_string())
}

/// The model a helper runs on (`helper`, `look`, `web`): CLAUDE_CODE_SUBAGENT_MODEL when it names
/// one, else the chat's (chat_model); None when neither is known.
pub fn helper_model() -> Option<String> {
    subagent_model().or_else(chat_model)
}

/// For a helper started without the settings files (`look`, `web`) when helper_model knows no
/// model: the model in Claude Code's settings.json (FEWER_CLAUDE_DIR), but none when
/// ANTHROPIC_MODEL is set (it comes before the settings for the chat, and the helper gets it too).
pub fn settings_model() -> Option<String> {
    if std::env::var_os("ANTHROPIC_MODEL").is_some_and(|v| !v.is_empty()) {
        return None;
    }
    let d = crate::defaults::setting("FEWER_CLAUDE_DIR")?;
    let j = json::parse(&std::fs::read(Path::new(&d).join("settings.json")).ok()?).ok()?;
    j.get("model").and_then(Json::str).map(str::to_string)
}

/// Whether a model's name can be given to claude: no space or control character, not an option,
/// not one of Claude Code's own marks ("<synthetic>").
fn model_name_ok(m: &str) -> bool {
    !m.is_empty() && m.len() <= 200 && !m.starts_with(['-', '<']) && !m.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// A main-thread row of a transcript that says something of the chat's model.
#[derive(Debug, PartialEq)]
enum ModelRow {
    /// a reply: its model (None: none it can be given by) and the ids of its tool calls
    Reply(Option<String>, Vec<String>),
    /// the ids of the calls a user row's results answer
    Results(Vec<String>),
    /// a request sent to the model from the main thread: its model
    Request(String),
    /// a message the person sent (tokens.rs sent): a call older than it is not theirs now
    Sent,
}

/// A transcript's line as a ModelRow; None for a line that says nothing of it (a helper's too).
fn model_row(line: &[u8]) -> Option<ModelRow> {
    let s = std::str::from_utf8(line).ok()?;
    // (only a line that can matter is parsed)
    if !["\"assistant\"", "\"user\"", "\"api-request\""].iter().any(|k| s.contains(k)) {
        return None;
    }
    let o = json::parse(s.trim().as_bytes()).ok()?;
    if o.get("isSidechain").and_then(Json::bool) == Some(true) {
        return None;
    }
    let ids = |kind: &str, key: &str| -> Vec<String> {
        let blocks = o.get("message").and_then(|m| m.get("content")).and_then(Json::arr).unwrap_or(&[]);
        blocks.iter().filter(|b| b.get("type").and_then(Json::str) == Some(kind)).filter_map(|b| b.get(key).and_then(Json::str)).map(str::to_string).collect()
    };
    let usable = |v: Option<&Json>| v.and_then(Json::str).filter(|m| model_name_ok(m)).map(str::to_string);
    match o.get("type").and_then(Json::str)? {
        "assistant" => Some(ModelRow::Reply(usable(o.get("requestedModel")).or_else(|| usable(o.get("message").and_then(|m| m.get("model")))), ids("tool_use", "id"))),
        "user" => match ids("tool_result", "tool_use_id") {
            answers if !answers.is_empty() => Some(ModelRow::Results(answers)),
            _ => crate::tokens::sent(&o).then_some(ModelRow::Sent),
        },
        // (the main thread's requests: `claude -p` and the SDK's, an interactive session's)
        "api-request" => {
            let from = o.get("querySource").and_then(Json::str).unwrap_or("");
            if from == "sdk" || from.starts_with("repl_main_thread") { usable(o.get("params").and_then(|p| p.get("model"))).map(ModelRow::Request) } else { None }
        }
        _ => None,
    }
}

/// The model of the newest reply with a tool call no result answers yet, since the person's newest
/// message (a call left without a result before it, by a session stopped mid-call, is not the one
/// running now).
fn pending_model(rows: &[ModelRow]) -> Option<&str> {
    let mut answered: HashSet<&str> = HashSet::new();
    for r in rows.iter().rev() {
        match r {
            ModelRow::Sent => return None,
            ModelRow::Results(ids) => answered.extend(ids.iter().map(String::as_str)),
            ModelRow::Reply(Some(m), calls) if calls.iter().any(|c| !answered.contains(c.as_str())) => return Some(m.as_str()),
            _ => {}
        }
    }
    None
}

/// The model of the newest reply, or of a request still being answered (newer than any reply).
fn newest_model(rows: &[ModelRow]) -> Option<&str> {
    rows.iter().rev().find_map(|r| match r {
        ModelRow::Reply(Some(m), _) | ModelRow::Request(m) => Some(m.as_str()),
        _ => None,
    })
}

/// The chat's transcript in Claude Code's folder: projects/*/ID.jsonl (the newest, should there be
/// two).
fn transcript(claude_dir: &Path, id: &str) -> Option<PathBuf> {
    let name = format!("{id}.jsonl");
    let rd = std::fs::read_dir(claude_dir.join("projects")).ok()?;
    let found = rd.flatten().map(|e| e.path().join(&name)).filter_map(|p| {
        let m = std::fs::metadata(&p).ok().filter(std::fs::Metadata::is_file)?;
        Some((m.modified().unwrap_or(std::time::UNIX_EPOCH), p))
    });
    found.max().map(|(_, p)| p)
}

/// A transcript read as it grows: the rows of its end that say something of the chat's model.
#[derive(Default)]
struct Tail {
    path: Option<PathBuf>,
    /// whether its end was read (from then on, only what is added to it); how far it is read; the
    /// start of a line not ended yet; whether the line read into is cut at its start (passed over
    /// up to its end)
    begun: bool,
    at: u64,
    part: Vec<u8>,
    skip: bool,
    rows: Vec<ModelRow>,
}

impl Tail {
    /// The lines added since the last look, the rows read before kept. The first time (or when the
    /// file was written anew, or grew by more than CHAT_TAIL_MOST at once): its end, from the first
    /// line that starts in its last CHAT_TAIL bytes, or in more of them while those hold no reply
    /// of the main thread.
    fn read_on(&mut self) {
        let Some(p) = &self.path else { return };
        let Ok(mut f) = std::fs::File::open(p) else { return };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if self.begun && (len < self.at || len - self.at > CHAT_TAIL_MOST) {
            (self.begun, self.part, self.skip, self.rows) = (false, Vec::new(), false, Vec::new());
        }
        if self.begun {
            let Some(buf) = read_part(&mut f, self.at, len) else { return };
            self.at += buf.len() as u64;
            let mut data = &buf[..];
            if self.skip {
                let Some(k) = data.iter().position(|&b| b == b'\n') else { return };
                data = &data[k + 1..];
                self.skip = false;
            }
            self.rows.extend(lines_in(&mut self.part, data));
            return;
        }
        let mut size = CHAT_TAIL;
        loop {
            // (from the byte before the end's start: a line that starts right there is read whole,
            // one it cuts passed over up to its end)
            let from = len.saturating_sub(size).saturating_sub(1);
            let Some(buf) = read_part(&mut f, from, len) else { return };
            let (mut part, mut data, mut skip) = (Vec::new(), &buf[..], false);
            if from > 0 {
                match buf.iter().position(|&b| b == b'\n') {
                    Some(k) => data = &buf[k + 1..],
                    None => (data, skip) = (&[], true),
                }
            }
            let rows = lines_in(&mut part, data);
            if from == 0 || size >= CHAT_TAIL_MOST || rows.iter().any(|r| matches!(r, ModelRow::Reply(Some(_), _))) {
                *self = Tail { path: self.path.take(), begun: true, at: from + buf.len() as u64, part, skip, rows };
                return;
            }
            size *= 4;
        }
    }
}

/// A file's bytes from `from` to `to`; None when they cannot be read.
fn read_part(f: &mut std::fs::File, from: u64, to: u64) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    f.seek(SeekFrom::Start(from)).ok()?;
    f.take(to.saturating_sub(from)).read_to_end(&mut buf).ok()?;
    Some(buf)
}

/// The rows of the lines `data` ends, `part` holding the start of the first (and then the end of
/// `data` after its last line: a line not ended yet).
fn lines_in(part: &mut Vec<u8>, data: &[u8]) -> Vec<ModelRow> {
    part.extend_from_slice(data);
    let mut rows = Vec::new();
    let mut start = 0;
    while let Some(k) = part[start..].iter().position(|&b| b == b'\n') {
        rows.extend(model_row(&part[start..start + k]));
        start += k + 1;
    }
    part.drain(..start);
    rows
}

/// The chat's model from its transcript in `claude_dir` when no call of it is running (chat_model
/// in read-ahead): its newest reply's, or a request's still being answered, at once.
fn newest_in_transcript(claude_dir: &Path, id: &str) -> Option<String> {
    let mut tail = Tail { path: transcript(claude_dir, id), ..Tail::default() };
    tail.read_on();
    newest_model(&tail.rows).map(str::to_string)
}

/// The chat's model from its transcript in `claude_dir` (chat_model), looked for during `wait`.
fn model_in_transcript(claude_dir: &Path, id: &str, wait: Duration) -> Option<String> {
    let start = Instant::now();
    let mut tail = Tail::default();
    loop {
        if tail.path.is_none() {
            tail.path = transcript(claude_dir, id);
        }
        tail.read_on();
        if let Some(m) = pending_model(&tail.rows) {
            return Some(m.to_string());
        }
        if start.elapsed() >= wait {
            return newest_model(&tail.rows).map(str::to_string);
        }
        std::thread::sleep(CHAT_MODEL_EVERY);
    }
}

/// The line helpers.jsonl gets for one run (the token card counts it: tokens.rs). The input's
/// split by kind, the run's own session and the session that started it (`parent`) came last
/// (2026-11-26): older lines have `tokens` alone. (A run started outside Claude Code is saved by
/// it as a session of its own, which the card counts as a chat, leaving out its line; a run
/// started from a session counts by its line with that session, its own session no chat, saved
/// or not.)
pub fn usage_line(kind: &str, r: &Json, ok: bool, parent: &str) -> String {
    let (input, output) = tokens_of(r);
    let (fresh, written, read) = input_split(r);
    let num = |k: &str| r.get(k).filter(|v| matches!(v, Json::Num(_))).cloned().unwrap_or(Json::from(0i64));
    let (y, mo, d, h, mi, s) = crate::times::civil(crate::times::now_ms().div_euclid(1000));
    Json::o(vec![
        ("time", format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}").into()),
        ("kind", kind.into()),
        ("ok", Json::Bool(ok)),
        ("turns", num("num_turns")),
        ("tokens", Json::from(input)),
        ("output", Json::from(output)),
        ("cost_usd", num("total_cost_usd")),
        ("cwd", std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default().into()),
        ("input", Json::from(fresh)),
        ("cache_write", Json::from(written)),
        ("cache_read", Json::from(read)),
        ("session", r.get("session_id").and_then(Json::str).unwrap_or("").into()),
        ("parent", parent.into()),
    ])
    .to_string()
}

pub(crate) fn log_usage(line: &str) {
    let Ok(home) = crate::store::home() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(home.join("helpers.jsonl")) {
        let _ = f.write_all(format!("{line}\n").as_bytes());
    }
}

/// claude: FEWER_CLAUDE_BIN, else `claude` on PATH, else the one that comes with a code editor's
/// Claude Code extension, as install finds it (install::locate_claude; in development only the
/// variable).
pub(crate) fn claude() -> Result<PathBuf, String> {
    match crate::defaults::setting("FEWER_CLAUDE_BIN") {
        Some(v) => crate::install::locate_claude(&v).map(|(p, _)| p),
        None => Err("FEWER_CLAUDE_BIN is not set: in development (FEWER_DEV), fewer runs Claude Code's claude only from it".into()),
    }
}

/// The settings every helper and workflow session gets (FEWER_HELPER_SETTINGS: a file, or
/// JSON), as a JSON object, merged with `more` (whose keys win, env merged key by key).
pub fn helper_settings(given: Option<&str>, more: Option<&Json>) -> Result<Option<Json>, String> {
    let mut base = match given.map(str::trim).filter(|v| !v.is_empty()) {
        None => None,
        Some(v) => {
            let text = if v.starts_with('{') { v.as_bytes().to_vec() } else { std::fs::read(v).map_err(|e| format!("FEWER_HELPER_SETTINGS {v}: {e}"))? };
            let j = json::parse(&text).map_err(|e| format!("FEWER_HELPER_SETTINGS is not JSON ({e})"))?;
            if !matches!(j, Json::Obj(_)) {
                return Err("FEWER_HELPER_SETTINGS is not a JSON object".into());
            }
            Some(j)
        }
    };
    if let Some(Json::Obj(m)) = more {
        let b = base.get_or_insert_with(|| Json::Obj(Vec::new()));
        for (k, v) in m {
            match (b.get(k).cloned(), v) {
                (Some(Json::Obj(mut old)), Json::Obj(new)) if k == "env" => {
                    for (nk, nv) in new {
                        old.retain(|(ok, _)| ok != nk);
                        old.push((nk.clone(), nv.clone()));
                    }
                    b.set(k, Json::Obj(old));
                }
                _ => b.set(k, v.clone()),
            }
        }
    }
    Ok(base)
}

/// One helper's end: whether it did the job, what it answered, and why it failed (for stderr).
struct Done {
    ok: bool,
    answer: String,
    why: Option<String>,
}

/// Run one helper session to its end (its tokens logged).
/// What a helper's or a workflow's own session leaves out (read from Claude Code 2.1.287 and
/// measured, 2026-11-24): its title (a side call of ~900 tokens), the commit lines' note (moved
/// into the Bash tool's text), the token countdown, and the CLAUDE.md files (~450 tokens a step:
/// the main session writes the job, fewer's worker rules carry what it needs), the last only with
/// `claude_md = off` (session_env; on by default since 1.3). Background tasks stay on: a long command still goes
/// on when it passes its time. `fewer look` (look.rs) has all of it, the CLAUDE.md files left out
/// whatever the switch says: it only tells the main session what a picture shows, with no tools,
/// in the store's folder.
pub const SESSION_ENV: [(&str, &str); 4] = [
    ("CLAUDE_CODE_DISABLE_TERMINAL_TITLE", "1"),
    ("CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT", "0"),
    ("CLAUDE_CODE_TOTAL_TOKENS_REMINDER", "off"),
    ("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1"),
];
/// A helper also leaves out the notes Claude Code adds to each step for an interactive session
/// (IDE context, add-ons' instructions, reminders); a workflow's session keeps them, as its
/// agents' results come to it, and so does a helper unless `claude_md = off` (session_env).
pub const HELPER_ENV: [(&str, &str); 1] = [("CLAUDE_CODE_DISABLE_ATTACHMENTS", "1")];

/// The environment of a helper's (`kind` "helper") or a workflow's own session: SESSION_ENV, and
/// HELPER_ENV for a helper. With `claude_md` (savers::CLAUDE_MD_SWITCH on in the store's config,
/// the default since 1.3) the CLAUDE.md files are not turned off: the session loads them as
/// Claude Code does, and a workflow's agents get them from it (fewer-worker without omitClaudeMd).
/// A helper then keeps Claude Code's notes too (no HELPER_ENV), as a workflow's session does: a
/// subfolder's CLAUDE.md comes as one of them when the helper reads a file there (2.1.332:
/// CLAUDE_CODE_DISABLE_ATTACHMENTS leaves out every note, that one included; no setting leaves out
/// the others alone). Those notes cost a helper's every step even with no CLAUDE.md anywhere: a
/// `fewer helper` session's first request, 48,845 bytes with the switch on against 42,090 with
/// `claude_md = off` (2.1.332 against a made-up API, 2026-12-09; an Agent tool's fewer-worker in
/// the same project: the same bytes either way), so a helper with no CLAUDE.md to load
/// (claude_md_near) is given `claude_md` false by its caller (run).
pub fn session_env(kind: &str, claude_md: bool) -> Vec<(&'static str, &'static str)> {
    let helper: &[(&'static str, &'static str)] = if kind == "helper" && !claude_md { &HELPER_ENV } else { &[] };
    SESSION_ENV.iter().chain(helper).filter(|(k, _)| !(claude_md && *k == "CLAUDE_CODE_DISABLE_CLAUDE_MDS")).copied().collect()
}

/// The names Claude Code loads its CLAUDE.md files by, in a folder (2.1.332): the project's, the
/// person's own beside it, and the one in its `.claude` folder; `.claude/rules` holds more.
const CLAUDE_MD_NAMES: [&str; 4] = ["CLAUDE.md", "CLAUDE.local.md", ".claude/CLAUDE.md", ".claude/rules"];
/// The folder's entries a helper's look for a CLAUDE.md goes through at most (claude_md_found):
/// past it, one is taken to be there.
const CLAUDE_MD_LOOK: usize = 20_000;

/// Whether a helper started in `cwd` may load a CLAUDE.md file (the review of 2026-12-09: with
/// the switch on, the default since 1.3, a helper keeps Claude Code's notes, HELPER_ENV, 6.7 KB a
/// step, only for them): one in `cwd`, a folder below it (a note when the helper reads a file
/// there) or above it, the person's own (CLAUDE_CONFIG_DIR's, else ~/.claude's) or the computer's
/// (managed). With none there a helper starts as with `claude_md = off`, byte for byte, which
/// loses nothing. When it cannot tell (a folder it cannot read, more than CLAUDE_MD_LOOK
/// entries), true: the switch as it is.
pub fn claude_md_near(cwd: &Path) -> bool {
    let mut outer: Vec<PathBuf> = cwd.ancestors().skip(1).flat_map(|a| CLAUDE_MD_NAMES.map(|n| a.join(n))).collect();
    let own = std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).or_else(|| std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(|h| PathBuf::from(h).join(".claude")));
    match own {
        Some(o) => outer.extend([o.join("CLAUDE.md"), o.join("rules")]),
        None => return true,
    }
    let managed: &[&str] = if cfg!(windows) {
        &["C:\\Program Files\\ClaudeCode\\CLAUDE.md", "C:\\ProgramData\\ClaudeCode\\CLAUDE.md"]
    } else if cfg!(target_os = "macos") {
        &["/Library/Application Support/ClaudeCode/CLAUDE.md"]
    } else {
        &["/etc/claude-code/CLAUDE.md"]
    };
    outer.extend(managed.iter().map(PathBuf::from));
    claude_md_found(cwd, &outer)
}

/// Whether `cwd` or a folder below it (but `.git`) holds one of CLAUDE_MD_NAMES, or a path of
/// `outer` is there (a `rules` folder: with anything in it); true when it cannot tell.
fn claude_md_found(cwd: &Path, outer: &[PathBuf]) -> bool {
    let there = |p: &Path| match std::fs::metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p).map_or(true, |mut r| r.next().is_some()),
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    };
    if outer.iter().any(|p| there(p)) {
        return true;
    }
    let (mut todo, mut seen) = (vec![cwd.to_path_buf()], 0usize);
    while let Some(dir) = todo.pop() {
        if CLAUDE_MD_NAMES.iter().any(|n| there(&dir.join(n))) {
            return true;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { return true };
        for e in entries {
            let Ok(e) = e else { return true };
            seen += 1;
            if seen > CLAUDE_MD_LOOK {
                return true;
            }
            if e.file_type().is_ok_and(|t| t.is_dir()) && e.file_name() != ".git" {
                todo.push(e.path());
            }
        }
    }
    false
}

fn run_one(kind: &str, claude: &Path, job: &str, extra: &[&str], settings: Option<&Json>, env: &[(&str, &str)]) -> Done {
    let mut cmd = Command::new(claude);
    cmd.arg("-p").arg(job).args(["--output-format", "json"]).args(extra);
    cmd.envs(env.iter().copied());
    if let Some(s) = settings {
        cmd.arg("--settings").arg(s.to_string());
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return Done { ok: false, answer: String::new(), why: Some(format!("cannot run {}: {e}", claude.display())) },
    };
    let mut err_pipe = child.stderr.take();
    let errs = std::thread::spawn(move || {
        let mut b = Vec::new();
        if let Some(e) = err_pipe.as_mut() {
            let _ = e.read_to_end(&mut b);
        }
        b
    });
    let mut out = Vec::new();
    if let Some(mut o) = child.stdout.take() {
        let _ = o.read_to_end(&mut out);
    }
    let status = child.wait();
    let errs = errs.join().unwrap_or_default();
    let ok_exit = status.as_ref().is_ok_and(|s| s.success());
    // the result: the whole output, else its last line that is a JSON object
    let text = String::from_utf8_lossy(&out);
    let r = json::parse(text.trim().as_bytes()).ok().or_else(|| text.lines().rev().find_map(|l| json::parse(l.trim().as_bytes()).ok().filter(|v| v.get("type").is_some())));
    let Some(r) = r else {
        let said: String = String::from_utf8_lossy(&errs).lines().chain(text.lines()).filter(|l| !l.trim().is_empty()).take(8).collect::<Vec<_>>().join(" | ");
        let how = if ok_exit { "no result" } else { "it failed" };
        return Done { ok: false, answer: String::new(), why: Some(format!("the {kind} gave no answer ({how}){}", if said.is_empty() { String::new() } else { format!(": {said}") })) };
    };
    let failed = r.get("is_error").and_then(Json::bool) == Some(true) || !ok_exit;
    log_usage(&usage_line(kind, &r, !failed, &parent_session()));
    let answer = r.get("result").and_then(Json::str).unwrap_or("").to_string();
    let why = failed.then(|| format!("the {kind} ended with an error ({})", r.get("subtype").and_then(Json::str).unwrap_or("error")));
    Done { ok: !failed, answer, why }
}

/// Run the jobs, one session each, all at once, on the model `model` gives (none: claude's own
/// choice, as before); print their answers in order (each under a heading when there are
/// several); the exit status (0 when every one did its job).
fn run(kind: &str, jobs: &[String], extra: &[&str], more: Option<&Json>, model: fn() -> Option<String>) -> i32 {
    let claude = match claude() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("fewer {kind}: {e}");
            return 1;
        }
    };
    let settings = match helper_settings(std::env::var("FEWER_HELPER_SETTINGS").ok().as_deref(), more) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("fewer {kind}: {e}");
            return 1;
        }
    };
    // (looked for once for all the jobs, now that they can start)
    let model = model();
    let mut extra = extra.to_vec();
    if let Some(m) = &model {
        extra.extend(["--model", m.as_str()]);
    }
    // (the CLAUDE.md files as the store's config says now: on unless claude_md = off; with no
    // store known, the default)
    let claude_md = crate::store::home().ok().is_none_or(|h| crate::savers::claude_md_on(&crate::config::text(&h)));
    // (a helper with no CLAUDE.md to load: the environment of the switch off, Claude Code's notes
    // left out, as before 1.3: claude_md_near)
    let claude_md = claude_md && (kind != "helper" || std::env::current_dir().map_or(true, |d| claude_md_near(&d)));
    let env = session_env(kind, claude_md);
    let done: Vec<Done> = std::thread::scope(|sc| {
        let handles: Vec<_> = jobs.iter().map(|job| sc.spawn(|| run_one(kind, &claude, job, &extra, settings.as_ref(), &env))).collect();
        handles.into_iter().map(|h| h.join().unwrap_or(Done { ok: false, answer: String::new(), why: Some("it stopped".into()) })).collect()
    });
    let several = jobs.len() > 1;
    for (i, d) in done.iter().enumerate() {
        if several {
            println!("== {kind} {} of {}{} ==", i + 1, jobs.len(), if d.ok { "" } else { " (failed)" });
        }
        if !d.answer.is_empty() || !several {
            println!("{}", d.answer);
        }
        if let Some(w) = &d.why {
            eprintln!("fewer {kind}{}: {w}", if several { format!(" {}", i + 1) } else { String::new() });
        }
    }
    if done.iter().all(|d| d.ok) { 0 } else { 1 }
}

/// The jobs given: each argument is a job when every one holds a space (`helper "job 1" "job
/// 2"`), else all the words are one job (`helper review the code`).
pub fn jobs_of(words: &[String]) -> Vec<String> {
    if words.len() > 1 && words.iter().all(|w| w.trim().contains(char::is_whitespace)) {
        words.iter().map(|w| w.trim().to_string()).collect()
    } else {
        vec![words.join(" ")]
    }
}

fn job_args(kind: &str, args: &[OsString], help: &str) -> Result<Vec<String>, i32> {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    match words.as_slice() {
        [h] if h == "-h" || h == "--help" => {
            println!("{help}");
            Err(0)
        }
        [] => {
            eprintln!("usage: fewer {kind} \"<the job>\"{}", if kind == "helper" { " [\"<another job>\" ...]" } else { "" });
            Err(2)
        }
        w => Ok(w.to_vec()),
    }
}

/// Whether an agent's file of this name is there for a session started here: in Claude Code's
/// folder (FEWER_CLAUDE_DIR) or a project's .claude/agents, from this folder up to its root
/// (claude stops with an error at an --agent it does not find).
fn agent_found(name: &str) -> bool {
    let file = format!("{name}.md");
    if crate::defaults::setting("FEWER_CLAUDE_DIR").is_some_and(|d| Path::new(&d).join("agents").join(&file).is_file()) {
        return true;
    }
    // both resolved (git names the root by its real path: /private/tmp for /tmp on macOS)
    let real = |p: PathBuf| std::fs::canonicalize(&p).unwrap_or(p);
    let cwd = real(std::env::current_dir().unwrap_or_default());
    let root = real(crate::store::project_root(&cwd));
    cwd.ancestors().take_while(|a| a.starts_with(&root) || *a == cwd.as_path()).any(|a| a.join(".claude").join("agents").join(&file).is_file())
}

pub fn cmd_helper(args: Vec<OsString>) -> i32 {
    match job_args("helper", &args, HELPER_HELP) {
        // a helper is fewer's worker when fewer is on (the lean rules for one job, no add-ons:
        // their instructions would be re-read at every step of every helper); else the session's
        // own agent, with what it has
        Ok(words) => {
            let worker = agent_found(crate::savers::WORKER_AGENT);
            let extra: &[&str] = if worker { &["--agent", crate::savers::WORKER_AGENT, "--strict-mcp-config"] } else { &[] };
            run("helper", &jobs_of(&words), extra, None, helper_model)
        }
        Err(code) => code,
    }
}

pub fn cmd_workflow(args: Vec<OsString>) -> i32 {
    match job_args("workflow", &args, WORKFLOW_HELP) {
        // the Workflow tool, turned on for this session alone (fewer turns it off in the
        // settings: its description would be re-read at every step of every session)
        Ok(words) => {
            if !agent_found(crate::savers::WORKFLOW_AGENT) {
                eprintln!("fewer workflow: a workflow needs fewer's workflow agent ({}.md), which is not there: fewer on", crate::savers::WORKFLOW_AGENT);
                return 1;
            }
            let on = json::parse(br#"{"env":{"CLAUDE_CODE_DISABLE_WORKFLOWS":"0"}}"#).unwrap_or(Json::Null);
            // the Workflow tool allowed in it: a session started with -p cannot show the script
            // for review, and the yes to `fewer workflow` is the yes to the workflow (its
            // agents' own steps still go through the developer's permission rules)
            // (no add-ons in a workflow's session either: its agents are fewer's workers)
            // (its session on the chat's model; its agents get CLAUDE_CODE_SUBAGENT_MODEL from
            // Claude Code itself)
            run("workflow", &[words.join(" ")], &["--agent", crate::savers::WORKFLOW_AGENT, "--allowedTools", "Workflow", "--strict-mcp-config"], Some(&on), chat_model)
        }
        Err(code) => code,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workflow_card_holds_what_a_fan_out_needs_in_a_page() {
        // (the plugin gives it only when it starts so; a page, not the guide's ~20K; the script's
        // rules a fan-out breaks without; Fewer's three ways; where the whole guide is)
        assert!(WORKFLOW_CARD.starts_with("Fewer's card") && WORKFLOW_CARD.len() < 2_500, "{}", WORKFLOW_CARD.len());
        for must in ["export const meta = {", "pure literal", "agent(prompt, opts?)", "parallel([", "pipeline(items", "Date.now()", "no TypeScript", ".filter(Boolean)", "agentType: 'fewer-worker'", "one line each", "`fewer skill workflow-authoring --all`"] {
            assert!(WORKFLOW_CARD.contains(must), "{must}");
        }
        // (1.3: the card names a Workflow script's agents' type as the config gives it: fewer-flow
        // with `helper_window = N`; with no line or `helper_window = off`, fewer-worker, the card
        // as before)
        use crate::savers::Window;
        let flow = flow_card(Window::Own(150_000));
        assert!(flow.contains("agentType: 'fewer-flow' })))") && flow.contains("- agentType 'fewer-flow' for every agent():") && !flow.contains("fewer-worker"), "{flow}");
        assert_eq!((flow_card(Window::Default), flow_card(Window::Off)), (WORKFLOW_CARD.to_string(), WORKFLOW_CARD.to_string()));
        // (and read-ahead's card for a message that asks for a workflow, the same way)
        let ahead = flow_ahead(WORKFLOW_AHEAD, Window::Own(150_000));
        assert!(ahead.matches("agentType: 'fewer-flow'").count() == 2 && !ahead.contains("fewer-worker") && ahead.len() < WORKFLOW_AHEAD.len(), "{ahead}");
        assert_eq!((flow_ahead(WORKFLOW_AHEAD, Window::Default), flow_ahead(WORKFLOW_AHEAD, Window::Off), flow_ahead("", Window::Own(150_000))), (WORKFLOW_AHEAD, WORKFLOW_AHEAD, ""));
        // (a number in the config but no fewer-flow file yet: the config is read each time a card
        // is shown, the file written only by `fewer on`, install and update; the cards then name
        // fewer-worker, a type Claude Code finds)
        assert_eq!((found_window(Window::Own(150_000), || false), found_window(Window::Own(150_000), || true), found_window(Window::Off, || true)), (Window::Default, Window::Own(150_000), Window::Off));
        assert_eq!(flow_card(found_window(Window::Own(150_000), || false)), WORKFLOW_CARD);
    }

    #[test]
    fn long_skill_in_part() {
        let mut t = String::from("---\nname: reports\ndescription: house style\n---\n\n# Reports\n\nEvery report is Markdown under out/.\n\n## General rules\n\n- The first line is a level-2 heading.\n- One blank line between blocks.\n");
        for (title, word) in [("Invoices", "invoice"), ("Log summaries", "log"), ("Incident reports", "incident"), ("Release notes", "release"), ("Sales by region", "region"), ("Customer lists", "customer"), ("Weekly status", "status")] {
            t += &format!("\n## {title}\n\n");
            for i in 0..12 {
                t += &format!("- Rule {i} of the {word} report: write the {word} lines in the order given, one per line, and so on.\n");
            }
        }
        assert!(t.len() > SKILL_ALL, "{}", t.len());
        let (p, _) = skill_part(&t, "write the sales by region report for data/sales.csv").unwrap();
        assert!(p.starts_with("---\nname: reports\n") && p.contains("## General rules\n\n- The first line is a level-2 heading.\n- One blank line between blocks.\n…\n## Sales by region"), "{p}");
        assert!(p.contains("- Rule 11 of the region report") && !p.contains("## Invoices") && !p.contains("## Customer lists"), "{p}");
        // nothing past the start matches: all of it is printed
        assert!(skill_part(&t, "zebra").is_none());
        // a procedure whose steps do not repeat the job's words: its sections whole
        let mut r = String::from("---\nname: ship\n---\n\n# Ship\n\n## Rules\n\nAlways ask first.\n");
        for title in ["Release", "Rollback", "Hotfix", "Audit", "Archive", "Backup"] {
            r += &format!("\n## {title}\n\n");
            for i in 0..20 {
                r += &format!("{i}. Step {i}: run the tool with the flags given here, then check it.\n");
            }
        }
        let (p, _) = skill_part(&r, "how do I do a release and a rollback").unwrap();
        assert!(p.contains("## Rules\n\nAlways ask first.") && p.contains("19. Step 19") && p.contains("## Release") && p.contains("## Rollback") && !p.contains("## Hotfix"), "{p}");
        assert_eq!(p.matches("19. Step 19").count(), 2, "{p}");
        // a first section past 4,000 bytes: cut at a line, said, never left out
        let mut big = String::from("# Big\n\n## Instructions\n\n");
        big += &"Follow this rule — always, in every report you write.\n".repeat(120);
        big += "\n## Zebra appendix\n\nThe zebra lines go last.\n";
        big += &"\n## Filler\n\nNothing here at all for anyone.\n".repeat(40);
        let (p, _) = skill_part(&big, "the zebra appendix").unwrap();
        assert!(p.contains("## Instructions") && p.contains("(cut here: all of it with --all)") && p.contains("The zebra lines go last."), "{}", &p[..300]);
        // (no slice inside a character: an em dash at byte 4,000)
        let mut dash = "x".repeat(3_999) + "—";
        dash += &"\n## A\n\nalpha\n".repeat(400);
        let _ = skill_part(&format!("## First\n{dash}"), "alpha");
        // a "## " inside a fenced template is not a section; a best section of 3,000 bytes
        // or more leaves room for the others, and the matching ones left out are named
        let mut f = String::from("# Reports\n\n## Rules\n\nKeep it short.\n\n## Weekly status\n\nUse this template for the weekly status:\n\n```markdown\n## Status\n\nWhat moved this week.\n\n## Risks\n\nWhat could slip.\n```\n\nEnd every weekly status with a date.\n");
        f += &"\n## Filler\n\nNothing at all for anyone here, just text to make it long.\n".repeat(60);
        f += &format!("\n## Long procedure\n\n{}", "Step: run the weekly tool, then check the weekly output.\n".repeat(70));
        f += "\n## Charts\n\nA weekly chart is a table, never an image.\n";
        let (p, others) = skill_part(&f, "write the weekly status").unwrap();
        assert!(p.contains("## Weekly status\n\nUse this template") && p.contains("## Risks\n\nWhat could slip.\n```\n\nEnd every weekly status with a date."), "{p}");
        assert!(!others.is_empty() || p.contains("## Long procedure"), "{others:?}");
        let (_, others) = skill_part(&f, "the weekly chart procedure").unwrap();
        assert!(others.iter().all(|o| o.starts_with("## ")), "{others:?}");
        // 200 sections with the job's words: 8 named and how many more, the names counted in what
        // is shown
        let mut big = String::from("# Reports\n\n## Start\n\nRead this first.\n");
        for k in 0..200 {
            big += &format!("\n## A section about the weekly report, part number {k}\n\nSee the wiki.\n");
        }
        let (p, others) = skill_part(&big, "write the weekly report").unwrap();
        assert!(others.len() == SKILL_NAMED + 1 && others.last().is_some_and(|o| o.starts_with("and ") && o.ends_with(" more")), "{others:?}");
        assert!((p.len() + others.iter().map(|o| o.len() + 2).sum::<usize>()) * 4 < big.len() * 3);
    }

    #[test]
    fn skills_found_by_name() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-skills", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let put = |rel: &str, text: &str| {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        put("claude/skills/gstack/verify/SKILL.md", "---\nname: verify\ndescription: checks\n---\nrun the checks\n");
        put("claude/skills/plain/SKILL.md", "no front matter\n");
        put("claude/plugins/cache/mkt/anthropic-skills/1.0/skills/docx/SKILL.md", "---\nname: docx\n---\nword files\n");
        put("claude/plugins/cache/mkt/other/2.0/skills/docx/SKILL.md", "---\nname: docx\n---\nother docx\n");
        put("repo/.claude/skills/deploy/SKILL.md", "---\nname: deploy\n---\nship it\n");
        put("repo/.claude/skills/verify/SKILL.md", "---\nname: verify\n---\nthe project's verify\n");
        let claude = d.join("claude");
        let folders = [d.join("repo").join("sub"), d.join("repo")];
        let found = |n: &str| find_skill(n, Some(&claude), &folders).map(|p| p.strip_prefix(&d).unwrap().display().to_string().replace('\\', "/"));
        // the user's own first
        assert_eq!(found("verify").as_deref(), Some("claude/skills/gstack/verify/SKILL.md"));
        assert_eq!(found("plain").as_deref(), Some("claude/skills/plain/SKILL.md"));
        assert_eq!(found("deploy").as_deref(), Some("repo/.claude/skills/deploy/SKILL.md"));
        assert_eq!(found("anthropic-skills:docx").as_deref(), Some("claude/plugins/cache/mkt/anthropic-skills/1.0/skills/docx/SKILL.md"));
        assert_eq!(found("other:docx").as_deref(), Some("claude/plugins/cache/mkt/other/2.0/skills/docx/SKILL.md"));
        assert_eq!(found("nope:docx"), None);
        assert_eq!(found("claude-api"), None);
        // without Claude Code's folder: only the project's
        assert_eq!(find_skill("verify", None, &folders).map(|p| p.ends_with("repo/.claude/skills/verify/SKILL.md")), Some(true));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn helpers_get_the_settings_they_are_given() {
        let on = json::parse(br#"{"env":{"CLAUDE_CODE_DISABLE_WORKFLOWS":"0"}}"#).unwrap();
        assert_eq!(helper_settings(None, None), Ok(None));
        assert_eq!(helper_settings(Some("  "), Some(&on)).unwrap().unwrap().to_string(), r#"{"env":{"CLAUDE_CODE_DISABLE_WORKFLOWS":"0"}}"#);
        let given = r#"{"permissions":{"allow":["Bash(python3:*)"]},"env":{"A":"1","CLAUDE_CODE_DISABLE_WORKFLOWS":"1"}}"#;
        assert_eq!(helper_settings(Some(given), Some(&on)).unwrap().unwrap().to_string(), r#"{"permissions":{"allow":["Bash(python3:*)"]},"env":{"A":"1","CLAUDE_CODE_DISABLE_WORKFLOWS":"0"}}"#);
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-hs.json", std::process::id()));
        std::fs::create_dir_all(d.parent().unwrap()).unwrap();
        std::fs::write(&d, given).unwrap();
        assert_eq!(helper_settings(d.to_str(), None).unwrap().unwrap().to_string(), json::parse(given.as_bytes()).unwrap().to_string());
        std::fs::remove_file(&d).unwrap();
        assert!(helper_settings(Some("/no/such/file"), None).unwrap_err().contains("FEWER_HELPER_SETTINGS /no/such/file"));
        assert!(helper_settings(Some("[1]"), None).unwrap_err().contains("not JSON") || helper_settings(Some("{]"), None).is_err());
    }

    #[test]
    fn the_claude_md_files_only_with_the_switch() {
        // (GitHub issue #1) off (claude_md = off): a helper's and a workflow's session start
        // without the CLAUDE.md files; on (the default since 1.3), with them, and a helper keeps
        // Claude Code's notes
        // (a subfolder's CLAUDE.md comes as one), as a workflow's session does; nothing else
        // changes
        let set = |v: Vec<(&str, &str)>| v.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>();
        let base = ["CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1", "CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT=0", "CLAUDE_CODE_TOTAL_TOKENS_REMINDER=off"];
        let no_md = "CLAUDE_CODE_DISABLE_CLAUDE_MDS=1";
        let notes = "CLAUDE_CODE_DISABLE_ATTACHMENTS=1";
        assert_eq!(set(session_env("helper", false)), [&base[..], &[no_md, notes][..]].concat());
        assert_eq!(set(session_env("workflow", false)), [&base[..], &[no_md][..]].concat());
        assert_eq!(set(session_env("helper", true)), base);
        assert_eq!(set(session_env("workflow", true)), base);
        // (the review of 2026-12-09) a helper keeps Claude Code's notes only with a CLAUDE.md it
        // may load: none in its folder, below it or in the places outside it, the switch off's
        // environment (run's claude_md); one anywhere of those, or a folder it cannot read, the
        // switch's
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-claude-md-near", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (cwd, out) = (d.join("project"), d.join("outside"));
        std::fs::create_dir_all(cwd.join("src").join(".git").join("x")).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        std::fs::write(cwd.join("src").join(".git").join("x").join("CLAUDE.md"), "not one").unwrap();
        let places = [out.join("CLAUDE.md"), out.join("rules")];
        assert!(!claude_md_found(&cwd, &places));
        std::fs::create_dir_all(out.join("rules")).unwrap();
        assert!(!claude_md_found(&cwd, &places));
        std::fs::write(out.join("rules").join("a.md"), "rule").unwrap();
        assert!(claude_md_found(&cwd, &places));
        std::fs::remove_dir_all(out.join("rules")).unwrap();
        for (at, name) in [(cwd.clone(), "CLAUDE.md"), (cwd.join("src").join("deep"), "CLAUDE.md"), (cwd.join("src"), "CLAUDE.local.md"), (cwd.join("src").join(".claude"), "CLAUDE.md"), (out.clone(), "CLAUDE.md")] {
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join(name), "rule").unwrap();
            assert!(claude_md_found(&cwd, &places), "{}", at.join(name).display());
            std::fs::remove_file(at.join(name)).unwrap();
            assert!(!claude_md_found(&cwd, &places), "{}", at.join(name).display());
        }
        assert!(claude_md_found(&d.join("no-such-folder"), &places));
        std::fs::remove_dir_all(&d).unwrap();
        // (fewer look keeps them out whatever the switch says: it takes SESSION_ENV as it is)
        assert!(SESSION_ENV.contains(&("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1")));
        // the help texts: they start with the files (the default since 1.3), the switch's command
        // starts them without, and then the rules go into the job
        for help in [HELPER_HELP, WORKFLOW_HELP] {
            let flat = help.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(flat.contains("start with your CLAUDE.md files, as Claude Code's own") || flat.contains("starts with your CLAUDE.md files, as Claude Code's own"), "{flat}");
            assert!(flat.contains("; fewer claude-md off starts") && flat.contains("which makes each step smaller: the job is then all") && flat.contains("must keep into the job."), "{flat}");
        }
    }

    #[test]
    fn jobs_split_only_when_each_is_a_sentence() {
        let w = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(jobs_of(&w(&["review n01-n10", "review n11-n20"])), ["review n01-n10", "review n11-n20"]);
        assert_eq!(jobs_of(&w(&["review", "the", "code"])), ["review the code"]);
        assert_eq!(jobs_of(&w(&["review the code"])), ["review the code"]);
        assert_eq!(jobs_of(&w(&["review all", "now"])), ["review all now"]);
    }

    #[test]
    fn a_runs_tokens() {
        let r = json::parse(br#"{"type":"result","num_turns":3,"total_cost_usd":0.05,"session_id":"s-1","modelUsage":{"a":{"inputTokens":4,"outputTokens":100,"cacheReadInputTokens":5000,"cacheCreationInputTokens":2000},"b":{"inputTokens":900,"outputTokens":10}}}"#).unwrap();
        assert_eq!(tokens_of(&r), (7904, 110));
        let line = usage_line("helper", &r, true, "p-1");
        assert!(line.contains(r#""kind":"helper","ok":true,"turns":3,"tokens":7904,"output":110,"cost_usd":0.05"#), "{line}");
        // the input by kind, over every model, at the end of the line (904 + 2,000 + 5,000), and the
        // run's session
        assert!(line.ends_with(r#","input":904,"cache_write":2000,"cache_read":5000,"session":"s-1","parent":"p-1"}"#), "{line}");
    }

    // (a made-up transcript's rows, as Claude Code 2.1.332 writes them, cut to what counts)
    fn said(text: &str) -> String {
        format!(r#"{{"type":"user","isSidechain":false,"message":{{"role":"user","content":"{text}"}}}}"#)
    }

    /// A reply: the model asked for (requestedModel) and the one that answered, its calls' ids.
    fn reply(asked: Option<&str>, served: &str, calls: &[&str], side: bool) -> String {
        let blocks: Vec<String> = std::iter::once(r#"{"type":"text","text":"x"}"#.to_string()).chain(calls.iter().map(|c| format!(r#"{{"type":"tool_use","id":"{c}","name":"Bash","input":{{"command":"fewer helper \"x\""}}}}"#))).collect();
        let asked = asked.map(|a| format!(r#""requestedModel":"{a}","#)).unwrap_or_default();
        format!(r#"{{"type":"assistant","isSidechain":{side},{asked}"message":{{"model":"{served}","content":[{}]}}}}"#, blocks.join(","))
    }

    fn result(call: &str, side: bool) -> String {
        format!(r#"{{"type":"user","isSidechain":{side},"message":{{"content":[{{"type":"tool_result","tool_use_id":"{call}","content":"ok"}}]}}}}"#)
    }

    fn request(model: &str, from: &str) -> String {
        format!(r#"{{"type":"api-request","querySource":"{from}","params":{{"model":"{model}"}}}}"#)
    }

    #[test]
    fn the_chats_model_by_its_rows() {
        let rows = |lines: &[String]| lines.iter().filter_map(|l| model_row(l.as_bytes())).collect::<Vec<_>>();
        // the reply whose call has no result yet: its model, the one asked for before the one that
        // answered (a gateway's own name)
        let chat = [said("go"), reply(Some("claude-opus-5-5"), "claude-opus-5-5", &["t1"], false), result("t1", false), reply(Some("claude-sonnet-5-5"), "gw-claude-sonnet-5-5", &["t2"], false), "not json".into()];
        assert_eq!(pending_model(&rows(&chat)), Some("claude-sonnet-5-5"));
        assert_eq!(pending_model(&rows(&[reply(None, "claude-fable-5-2", &["t1"], false)])), Some("claude-fable-5-2"));
        // a helper's rows (side chain) passed over: its pending call, and a result of its own for
        // an id the main thread's call has
        let side = [reply(Some("claude-opus-5-5"), "claude-opus-5-5", &["t1"], false), reply(Some("claude-haiku-5-5"), "claude-haiku-5-5", &["h1"], true), result("t1", true)];
        assert_eq!(pending_model(&rows(&side)), Some("claude-opus-5-5"));
        // every call answered (a command in the background, a `!` command): none pending; the
        // newest reply's model, past Claude Code's own "<synthetic>"; a request still being
        // answered when it is newer (the main thread's: not a compaction's)
        let done = [reply(None, "claude-haiku-5-5", &["t1"], false), result("t1", false), reply(None, "<synthetic>", &[], false)];
        assert_eq!((pending_model(&rows(&done)), newest_model(&rows(&done))), (None, Some("claude-haiku-5-5")));
        let asking = [done.to_vec(), vec![request("claude-fable-5-2", "sdk"), request("claude-haiku-5-5", "compact")]].concat();
        assert_eq!(newest_model(&rows(&asking)), Some("claude-fable-5-2"));
        assert_eq!(newest_model(&rows(&[request("claude-opus-5-5", "repl_main_thread:outputStyle:x")])), Some("claude-opus-5-5"));
        // a "<synthetic>" row with a call, and names no command line can take: no model
        assert_eq!(pending_model(&rows(&[reply(None, "<synthetic>", &["s1"], false), reply(Some("-x"), "two words", &["s2"], false)])), None);
        assert_eq!(newest_model(&rows(&[said("go")])), None);
        // a call left without a result before the person's newest message (a session stopped
        // mid-call, then resumed): not the one running now, though the reply that runs this
        // command is not written yet
        let stale = [reply(None, "claude-opus-5-5", &["dead"], false), said("and now?"), reply(None, "claude-sonnet-5-5", &["c1"], false), result("c1", false)];
        assert_eq!((pending_model(&rows(&stale)), newest_model(&rows(&stale))), (None, Some("claude-sonnet-5-5")));
        let now = [stale.to_vec(), vec![reply(None, "claude-sonnet-5-5", &["c2"], false)]].concat();
        assert_eq!(pending_model(&rows(&now)), Some("claude-sonnet-5-5"));
        // (Claude Code's notices and tool results are no message of the person's)
        let notice = [reply(None, "claude-opus-5-5", &["t9"], false), said("<task-notification><task-id>b1</task-id></task-notification>")];
        assert_eq!(pending_model(&rows(&notice)), Some("claude-opus-5-5"));
    }

    #[test]
    fn the_chats_model_as_its_transcript_is_written() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-chat-model", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let proj = d.join("projects").join("-w-app");
        std::fs::create_dir_all(&proj).unwrap();
        let file = |id: &str| proj.join(format!("{id}.jsonl"));
        let write = |id: &str, lines: &[String]| std::fs::write(file(id), lines.join("\n") + "\n").unwrap();
        let wait = Duration::from_millis(300);
        // a call with no result yet: found at once
        write("s1", &[said("go"), reply(Some("claude-opus-5-5"), "claude-opus-5-5", &["t1"], false)]);
        let t = Instant::now();
        assert_eq!(model_in_transcript(&d, "s1", wait).as_deref(), Some("claude-opus-5-5"));
        assert!(t.elapsed() < wait, "{:?}", t.elapsed());
        // no transcript (none kept, another config folder): none, after the wait
        let t = Instant::now();
        assert_eq!(model_in_transcript(&d, "s0", wait), None);
        assert!(t.elapsed() >= wait);
        assert_eq!(model_in_transcript(&d.join("elsewhere"), "s1", Duration::ZERO), None);
        // every call answered (a command in the background): the newest reply's, after the wait
        write("s2", &[said("go"), reply(None, "claude-haiku-5-5", &["t1"], false), result("t1", false), reply(None, "<synthetic>", &[], false)]);
        assert_eq!(model_in_transcript(&d, "s2", wait).as_deref(), Some("claude-haiku-5-5"));
        // in read-ahead (its hook runs before Claude replies): the newest reply's at once, past a
        // call left without a result; none with no transcript
        write("s7", &[said("go"), reply(None, "claude-opus-5-5", &["dead"], false), said("and now?"), reply(None, "claude-haiku-5-5", &["t1"], false), result("t1", false)]);
        let t = Instant::now();
        assert_eq!((newest_in_transcript(&d, "s7").as_deref(), newest_in_transcript(&d, "s0")), (Some("claude-haiku-5-5"), None));
        assert!(t.elapsed() < wait, "{:?}", t.elapsed());
        // none yet, then one: no file when the command starts (a chat's first), the reply written
        // a little later, its line in two writes
        let late = file("s3");
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&late).unwrap();
            f.write_all(format!("{}\n", said("go")).as_bytes()).unwrap();
            let r = reply(Some("claude-sonnet-5-5"), "claude-sonnet-5-5", &["t1"], false);
            f.write_all(&r.as_bytes()[..30]).unwrap();
            f.flush().unwrap();
            std::thread::sleep(Duration::from_millis(40));
            f.write_all(format!("{}\n", &r[30..]).as_bytes()).unwrap();
        });
        let t = Instant::now();
        assert_eq!(model_in_transcript(&d, "s3", Duration::from_secs(5)).as_deref(), Some("claude-sonnet-5-5"));
        assert!(t.elapsed() < Duration::from_secs(2), "{:?}", t.elapsed());
        writer.join().unwrap();
        // a long transcript: only its end read, from a line's start (a call left without a result
        // far back is not this command's); then a reply added with a call: found
        let mut long = vec![reply(None, "claude-haiku-5-5", &["old"], false)];
        long.extend((0..4_000).flat_map(|k| [reply(None, "claude-opus-5-5", &[&format!("c{k}")], false), result(&format!("c{k}"), false)]));
        write("s4", &long);
        assert!(std::fs::metadata(file("s4")).unwrap().len() > 2 * CHAT_TAIL);
        assert_eq!(model_in_transcript(&d, "s4", wait).as_deref(), Some("claude-opus-5-5"));
        long.push(reply(None, "claude-fable-5-2", &["now"], false));
        write("s4", &long);
        assert_eq!(model_in_transcript(&d, "s4", wait).as_deref(), Some("claude-fable-5-2"));
        // the reply followed by more than CHAT_TAIL (a parallel call's big result, such as an image
        // it read): more of the end read, the reply found at once; and the same written all at
        // once while the transcript is looked at (the rows read before kept)
        let big = format!(r#"{{"type":"user","isSidechain":false,"message":{{"content":[{{"type":"tool_result","tool_use_id":"img","content":"{}"}}]}}}}"#, "z".repeat(CHAT_TAIL as usize + 100_000));
        write("s5", &[said("go"), reply(Some("claude-sonnet-5-5"), "claude-sonnet-5-5", &["img", "t1"], false), big.clone()]);
        let t = Instant::now();
        assert_eq!(model_in_transcript(&d, "s5", wait).as_deref(), Some("claude-sonnet-5-5"));
        assert!(t.elapsed() < wait, "{:?}", t.elapsed());
        write("s6", &[said("go"), reply(None, "claude-haiku-5-5", &["t1"], false), result("t1", false)]);
        let (grows, more) = (file("s6"), [reply(Some("claude-sonnet-5-5"), "claude-sonnet-5-5", &["img", "t2"], false), big].join("\n") + "\n");
        let writer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            std::fs::OpenOptions::new().append(true).open(&grows).unwrap().write_all(more.as_bytes()).unwrap();
        });
        assert_eq!(model_in_transcript(&d, "s6", Duration::from_secs(5)).as_deref(), Some("claude-sonnet-5-5"));
        writer.join().unwrap();
        std::fs::remove_dir_all(&d).unwrap();
    }
}
