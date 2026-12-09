//! The start of a chat is written once: a chat's tools and system prompt come back from the
//! API's prompt cache only while their bytes are the same in every chat, so what fewer puts
//! there is the same whenever and wherever it is written, and what is a chat's own (the start
//! card) goes into the messages. checks/start_check.py checks that on a real Claude Code's
//! requests, by hand, against a made-up API. Here, without Claude Code, the program is held to
//! what that check names:
//! - the agents' files (the system prompts of the main chat, of a workflow and of a helper) are
//!   the same bytes from two installs a day and a minute apart, in two homes with two stores;
//! - every line `fewer hook start` gives a new chat begins with words the check names as a
//!   chat's own (its OWN), whatever the store holds: nothing, a run that fails, one that passes
//!   again;
//! - an agent's own compaction (a helper's or a workflow's agent: `agent_id` in the hook's input)
//!   gets nothing from `fewer hook start` and `fewer hook precompact`; the main chat's compaction
//!   gets the carry-over and the card as before, the same bytes when it was started with --agent;
//! - the words the check looks for in a request are the ones fewer writes: the lean agent's
//!   mark, the card's heading, read-ahead for a message and for a helper's job, the recipe, the
//!   tool lines of a helper of Claude Code's own kind.
//!
//! claude is the stub (tests/data/claude-stub); everything is made in the target folder's tmp/
//! (CARGO_TARGET_TMPDIR), and each command gets an environment built from nothing, with HOME a
//! folder there, checked to stay empty.
//!
//! (Mac and Linux: the stub and the commands run here are shell scripts.)
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");
const STUB: &str = include_str!("data/claude-stub");
const SYSTEM_PATH: &str = "/usr/bin:/bin";
/// The check, by its path from the repository's root.
const CHECK: &str = "search/checks/start_check.py";
/// A made-up time (FEWER_NOW, Unix milliseconds: a morning in November 2026), a day and a minute.
const NOW: i64 = 1_794_996_902_000;
const DAY: i64 = 86_400_000;
const MINUTE: i64 = 60_000;
/// fewer's words in a request, as the check names them: `NAME = "words"` there.
const LEAN: &str = "<!-- fewer's lean mode: written by fewer install; uninstall removes it -->";
const CARD: &str = "fewer's start card (this project's memory; history, search, outline and the other fewer tools give more):";
const AHEAD: &str = "fewer, before your first reply: what your message names, read and run just now in this folder";
const AHEAD_JOB: &str = "fewer, before you started: what your job names, read and run just now in this folder";
const RECIPE: &str = "fewer's recipe for fewer steps";
const JOB_KEY: &str = "fewer's name for this job: ";
const AGENT_LINES: &str = "fewer is on here. With Bash: read with one `";
/// The lines of a chat's own, each by the words it begins with, as the check names them (its
/// OWN, in its order; the first is CARD there).
const OWN: [&str; 11] = [CARD, "history of ", "failing now", "passing again:", "last runs: ", "last session: ", "  ", "more: history with ", "all shown", "… (more: fewer history)", "this folder"];

/// A text as a JSON string's inside.
fn q(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// The JSON string after `"key":"` in `json`, as it reads.
fn str_of(json: &str, key: &str) -> String {
    let lead = format!("\"{key}\":\"");
    let rest = &json[json.find(&lead).unwrap_or_else(|| panic!("no {key} in {json}")) + lead.len()..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return out,
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    out.push(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32).unwrap_or_else(|| panic!("\\u{hex} in {json}")));
                }
                Some(other) => out.push(other),
                None => break,
            },
            c => out.push(c),
        }
    }
    panic!("an open string in {json}")
}

fn check_text() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(CHECK)).unwrap()
}

/// A made-up home, store, Claude Code folder and project (rate.py), and the stub as claude.
struct Case {
    base: PathBuf,
}

impl Case {
    fn new(name: &str) -> Case {
        // the real claude must not be on the PATH the program gets
        for d in SYSTEM_PATH.split(':') {
            assert!(!Path::new(d).join("claude").exists(), "{d}/claude exists: these tests would find it");
        }
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("start-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for sub in ["store", "proj", "fakehome", "stub"] {
            fs::create_dir_all(base.join(sub)).unwrap();
        }
        let c = Case { base: fs::canonicalize(&base).unwrap() };
        fs::write(c.proj().join("rate.py"), "RATE = 7\n").unwrap();
        fs::write(c.base.join("stub").join("claude"), STUB).unwrap();
        fs::set_permissions(c.base.join("stub").join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
        c
    }

    fn proj(&self) -> PathBuf {
        self.base.join("proj")
    }

    /// Claude Code's folder.
    fn claude(&self) -> PathBuf {
        self.base.join("claude")
    }

    /// `fewer ARGS` in the project at the made-up time `now`, with a clean environment.
    fn cmd(&self, args: &[&str], now: i64) -> Command {
        let mut c = Command::new(BIN);
        c.args(args)
            .env_clear()
            .env("FEWER_DEV", "1")
            .env("PATH", SYSTEM_PATH)
            .env("HOME", self.base.join("fakehome"))
            .env("FEWER_HOME", self.base.join("store"))
            .env("FEWER_CLAUDE_DIR", self.claude())
            .env("FEWER_CLAUDE_BIN", self.base.join("stub").join("claude"))
            .env("FEWER_NOW", now.to_string())
            .current_dir(self.proj())
            .stdin(Stdio::null());
        c
    }

    /// What `fewer hook WHICH` prints for an input with these fields (after the chat's own).
    fn hook(&self, which: &str, fields: &str) -> String {
        let path = |p: &Path| q(&p.to_string_lossy());
        let input = format!("{{\"session_id\":\"start-cli\",\"transcript_path\":\"{}\",\"cwd\":\"{}\",{fields}}}", path(&self.base.join("chat.jsonl")), path(&self.proj()));
        let mut child = self.cmd(&["hook", which], NOW).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "hook {which}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The context `fewer hook start` gives a new chat of the project.
    fn start(&self) -> String {
        str_of(&self.hook("start", "\"hook_event_name\":\"SessionStart\",\"source\":\"startup\""), "additionalContext")
    }

    /// What `fewer hook start` prints for a SessionStart of `source` under a claude started with
    /// `args` (a shell script of that name, the hook its child, as the process list shows Claude
    /// Code), in a session (CLAUDECODE=1) whose entry point is `entry` (none when empty).
    fn start_under(&self, args: &[&str], entry: &str, source: &str) -> String {
        let path = |p: &Path| q(&p.to_string_lossy());
        let input = self.base.join("start-input.json");
        fs::write(&input, format!("{{\"session_id\":\"start-cli\",\"transcript_path\":\"{}\",\"cwd\":\"{}\",\"hook_event_name\":\"SessionStart\",\"source\":\"{source}\"}}", path(&self.base.join("chat.jsonl")), path(&self.proj()))).unwrap();
        let claude = self.base.join("driver").join("claude");
        fs::create_dir_all(claude.parent().unwrap()).unwrap();
        // (the hook a child, never exec'd in the script's place: a line after it)
        fs::write(&claude, format!("#!/bin/sh\n'{BIN}' hook start < '{}'\nexit $?\n", input.display())).unwrap();
        fs::set_permissions(&claude, fs::Permissions::from_mode(0o755)).unwrap();
        // (the environment `fewer` gets in the other tests, and CLAUDECODE)
        let like = self.cmd(&[], NOW);
        let mut c = Command::new(&claude);
        c.args(args).env_clear().env("CLAUDECODE", "1").current_dir(self.proj()).stdin(Stdio::null());
        for (k, v) in like.get_envs() {
            if let Some(v) = v {
                c.env(k, v);
            }
        }
        if !entry.is_empty() {
            c.env("CLAUDE_CODE_ENTRYPOINT", entry);
        }
        let out = c.output().unwrap();
        assert!(out.status.success(), "start under claude {args:?}: {}", text(&out));
        String::from_utf8(out.stdout).unwrap()
    }

    fn done(self) {
        // the program never wrote into HOME
        assert_eq!(fs::read_dir(self.base.join("fakehome")).unwrap().count(), 0);
        fs::remove_dir_all(&self.base).unwrap();
    }
}

fn text(o: &Output) -> String {
    format!("{:?}\n{}\n{}", o.status, String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

#[test]
fn the_agents_files_are_the_same_bytes_a_day_later_and_in_another_home() {
    let files = ["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md", "fewer-flow.md"];
    let written: Vec<Vec<String>> = [("first", NOW), ("a-day-on", NOW + DAY + MINUTE)]
        .iter()
        .map(|(name, now)| {
            let c = Case::new(name);
            let out = c.cmd(&["install", "claude", "--yes", "--no-plugin"], *now).output().unwrap();
            assert!(out.status.success(), "{}", text(&out));
            let texts: Vec<String> = files.iter().map(|f| fs::read_to_string(c.claude().join("agents").join(f)).unwrap_or_else(|e| panic!("{f}: {e}\n{}", text(&out)))).collect();
            c.done();
            texts
        })
        .collect();
    // no time, no home and no store in them: the main chat's system prompt, a workflow's and a
    // helper's are the same bytes in every install of this fewer
    for (f, (a, b)) in files.iter().zip(written[0].iter().zip(&written[1])) {
        assert!(a == b, "{f} differs between two installs:\n{a}\n----\n{b}");
        // (its rules begin with fewer's mark, which the check looks for at the start of the
        // system prompt's last block)
        assert!(a.contains(&format!("\n---\n{LEAN}\n")), "{f}: {a}");
    }
    assert!(check_text().contains(&format!("\nLEAN = \"{LEAN}\"\n")), "{CHECK} does not look for the mark fewer writes");
}

#[test]
fn every_line_the_start_hook_gives_a_new_chat_is_one_the_check_names() {
    // the check's list of a chat's own lines is this test's, in its order
    let check = check_text();
    let block = check.split("\nOWN = [\n").nth(1).and_then(|rest| rest.split("\n]\n").next()).unwrap_or_else(|| panic!("{CHECK} has no OWN list"));
    let listed: Vec<&str> = block.lines().collect();
    assert_eq!(listed.len(), OWN.len(), "{CHECK} names {} lines, this test {}: {listed:?}", listed.len(), OWN.len());
    assert!(check.contains(&format!("\nCARD = \"{CARD}\"\n")), "{CHECK} does not name the card's heading as fewer writes it");
    for (line, start) in listed.iter().zip(OWN) {
        let named = if start == CARD { ", CARD),".to_string() } else { format!(", \"{start}\"),") };
        assert!(line.starts_with("    (\"") && line.ends_with(&named), "{CHECK} names {line:?} where this test has {start:?}");
    }
    let c = Case::new("card");
    let named = |context: &str| {
        for line in context.lines() {
            assert!(OWN.iter().any(|start| line.starts_with(start)), "a line of the start's context that {CHECK} does not name: {line:?} in\n{context}");
        }
    };
    // a project fewer holds nothing of: the folder at a glance alone
    let context = c.start();
    assert!(context.starts_with("this folder (1 entries): rate.py 9 B") && context.lines().count() == 1, "{context}");
    named(&context);
    // with runs: one that fails, one that failed and passes again
    let run = |command: &str| c.cmd(&["run", "--short", "--", "sh", "-c", command], NOW).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
    run("exit 3");
    run("test -f flag");
    fs::write(c.proj().join("flag"), "").unwrap();
    run("test -f flag");
    let context = c.start();
    let lines: Vec<&str> = context.lines().collect();
    assert_eq!(lines[0], CARD, "{context}");
    for start in ["history of ", "failing now (1):", "  sh -c exit 3: ", "passing again:", "  sh -c test -f flag: ok at ", "last runs: ", "more: history with ", "all shown", "this folder (2 entries): "] {
        assert!(lines.iter().any(|l| l.starts_with(start)), "no line begins with {start:?} in\n{context}");
    }
    named(&context);
    c.done();
}

/// `fewer web` refuses a session a program drives (it cannot see the program's permission
/// callback): such a session hears it once at its start, new, resumed, cleared or compacted; a
/// session where `fewer web` runs, or that it refuses for another reason, gets the start's bytes
/// as before.
#[test]
fn a_session_a_program_drives_hears_at_its_start_that_fewer_web_cannot_run_there() {
    const WEB: &str = " web` cannot run (a program drives this session and answers its own permission questions): for the web use WebFetch and WebSearch directly.";
    let c = Case::new("driven");
    let plain = c.hook("start", "\"hook_event_name\":\"SessionStart\",\"source\":\"startup\"");
    let glance = str_of(&plain, "additionalContext");
    assert!(glance.starts_with("this folder (1 entries): rate.py 9 B") && glance.lines().count() == 1, "{plain}");
    assert_eq!(plain, format!("{{\"hookSpecificOutput\":{{\"hookEventName\":\"SessionStart\",\"additionalContext\":\"{}\"}}}}\n", q(&glance)));
    let runs: [(&[&str], &str); 4] = [(&["-p"], ""), (&["-p", "--output-format", "stream-json"], "sdk-cli"), (&[], "cli"), (&["--plugin-dir", "/p"], "")];
    let driven: [(&[&str], &str); 4] = [
        // (the VS Code extension's command line, as measured)
        (&["--output-format", "stream-json", "--verbose", "--input-format", "stream-json", "--permission-prompt-tool", "stdio"], "claude-vscode"),
        (&["-p", "--permission-prompt-tool=mcp__p__ask"], ""),
        (&["-p", "--input-format=stream-json"], ""),
        (&["-p"], "sdk-ts"),
    ];
    for source in ["startup", "resume", "clear", "compact"] {
        for (args, entry) in runs {
            assert_eq!(c.start_under(args, entry, source), plain, "{source} {args:?} {entry}");
        }
        for (args, entry) in driven {
            let out = c.start_under(args, entry, source);
            let context = str_of(&out, "additionalContext");
            let lines: Vec<&str> = context.lines().collect();
            assert!(lines.len() == 2 && lines[0] == glance && lines[1].starts_with("Here `") && lines[1].ends_with(WEB), "{source} {args:?} {entry}: {out}");
        }
    }
    c.done();
}

#[test]
fn the_words_the_check_looks_for_are_the_ones_the_hooks_write() {
    let c = Case::new("words");
    let check = check_text();
    // read-ahead for the person's message
    let ahead = str_of(&c.hook("ahead", "\"hook_event_name\":\"UserPromptSubmit\",\"prompt\":\"what is RATE in rate.py?\""), "additionalContext");
    assert!(ahead.starts_with(AHEAD) && ahead.contains("\n1 RATE = 7\n"), "{ahead}");
    // a helper's job: the job, the recipe, then what the job names read ahead
    let job = str_of(&c.hook("agent-job", "\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Agent\",\"permission_mode\":\"default\",\"tool_input\":{\"description\":\"a look\",\"prompt\":\"read rate.py and say what RATE is.\",\"subagent_type\":\"general-purpose\"}"), "prompt");
    let (at_recipe, at_ahead) = (job.find(RECIPE), job.find(AHEAD_JOB));
    assert!(job.starts_with("read rate.py and say what RATE is.\n\n") && at_recipe.is_some() && at_recipe < at_ahead && job.contains("\n1 RATE = 7\n") && !job.contains(JOB_KEY), "{job}");
    // a helper of Claude Code's own kind: fewer's tool lines
    let lines = str_of(&c.hook("subagent-start", "\"hook_event_name\":\"SubagentStart\",\"agent_type\":\"general-purpose\""), "additionalContext");
    assert!(lines.starts_with(AGENT_LINES), "{lines}");
    // with short_report on, a job about two files is asked for the helper's notes, with the job's
    // key (from the person's message, in the chat's file): in the job too, after the recipe
    fs::write(c.proj().join("tax.py"), "TAX = 3\n").unwrap();
    fs::write(c.base.join("chat.jsonl"), "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"have a helper say what RATE and TAX are in rate.py and tax.py\"}}\n").unwrap();
    fs::write(c.base.join("store").join("config"), "short_report = on\n").unwrap();
    let job = str_of(&c.hook("agent-job", "\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Agent\",\"permission_mode\":\"default\",\"tool_input\":{\"description\":\"a look\",\"prompt\":\"read rate.py and tax.py and say what RATE and TAX are.\",\"subagent_type\":\"general-purpose\"}"), "prompt");
    assert!(job.find(RECIPE) < job.find(JOB_KEY) && job.find(JOB_KEY) < job.find(AHEAD_JOB), "{job}");
    for (name, words) in [("AHEAD", AHEAD), ("AHEAD_JOB", AHEAD_JOB), ("RECIPE", RECIPE), ("JOB_KEY", JOB_KEY), ("AGENT_LINES", AGENT_LINES)] {
        assert!(check.contains(&format!("\n{name} = \"{words}\"\n")), "{CHECK} does not look for {name} as fewer writes it: {words}");
    }
    c.done();
}

#[test]
fn an_agents_own_compaction_gets_nothing_of_the_main_chats() {
    let c = Case::new("agent-compact");
    // the main chat's file (the hook's transcript_path, for the main chat and its agents alike):
    // the person's message and Claude's reply; and a run that fails, for the card
    let said = "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"fix the rate in rate.py: it must be 8\"}}";
    let reply = "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"content\":[{\"type\":\"text\",\"text\":\"Done: RATE is 8 in rate.py now.\"}]}}";
    fs::write(c.base.join("chat.jsonl"), format!("{said}\n{reply}\n")).unwrap();
    c.cmd(&["run", "--short", "--", "sh", "-c", "exit 3"], NOW).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
    // (Claude Code 2.1.332's fields for an agent's hooks)
    let agent = "\"agent_id\":\"a636423358c4c74e3\",\"agent_type\":\"fewer-worker\",\"prompt_id\":\"p1\"";
    let compact = "\"hook_event_name\":\"SessionStart\",\"source\":\"compact\",\"model\":\"claude-opus-5-5\"";
    // the main chat's compaction: the carry-over, then the card and the folder
    let main = c.hook("start", compact);
    let context = str_of(&main, "additionalContext");
    assert!(context.starts_with("Carried over from the chat before this compaction: where the person was.") && context.contains("fix the rate in rate.py") && context.contains(&format!("\n{CARD}\n")) && context.contains("\nthis folder ("), "{context}");
    // started with --agent (its agent_type given, no agent_id): the same bytes
    assert_eq!(c.hook("start", &format!("{compact},\"agent_type\":\"fewer-lean\"")), main);
    // an agent's own compaction: nothing at all
    assert_eq!(c.hook("start", &format!("{compact},{agent}")), "");
    // an agent at its start, were the hook run there (Claude Code runs SubagentStart instead): as
    // the main chat's start
    let startup = "\"hook_event_name\":\"SessionStart\",\"source\":\"startup\"";
    assert_eq!(c.hook("start", &format!("{startup},{agent}")), c.hook("start", startup));
    // the agent's PreCompact with the sessions saved: not the short summary's instructions (they
    // promise the main chat's card), Claude Code's own summary
    fs::create_dir_all(c.claude()).unwrap();
    fs::write(c.base.join("store").join("config"), "sessions = on\n").unwrap();
    assert_eq!(c.hook("precompact", &format!("\"hook_event_name\":\"PreCompact\",\"trigger\":\"auto\",\"custom_instructions\":\"\",{agent}")), "");
    c.done();
}
