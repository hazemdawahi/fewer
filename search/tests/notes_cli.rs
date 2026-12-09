//! The smaller main chat end to end through the program (`short_report = on` in fewer's config):
//! `fewer hook agent-job` asks a helper for its notes and a short report, `fewer hook agent-done`
//! keeps the notes of its reply and answers with the Agent tool's own result without them, and
//! `fewer notes KEY [FILE...]` prints what was taken out. The rules of what is kept and what
//! stays are the unit tests' (src/remember.rs, src/hook.rs); that a real Claude Code takes the
//! hook's answer for the Agent tool is checked by hand (checks/short_report_check.py). A helper
//! in the background reports past PostToolUse: fewer's Claude Code plugin passes its report to
//! the same hook (plugin/hooks/fewer.mjs, shortReport), in the input checked here.
//!
//! The store, the project and the chats live in the target folder's tmp/ (CARGO_TARGET_TMPDIR),
//! never the home folder; each command gets an environment built from nothing, with HOME a
//! folder there.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");
const ASKED: &str = "Have a helper review a.py and b.py and report each RATE.";
const JOB: &str = "Review a.py and b.py, reading each one whole, and report each RATE.";
const USED: &str = "<tools-used-before-summary>Read</tools-used-before-summary>\n";
const REPLY: &str = "RATE is 1 in both.\n\nNotes per file:\n- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.";
/// The line the main chat gets where the two notes were, up to the job's key.
const LINE: &str = "fewer: this helper's notes on 2 files are in fewer's store, not shown here: `fewer notes ";

/// A text as a JSON string's inside.
fn q(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// The inside of the JSON string after `"key":"` in `json`, as written (still escaped).
fn raw_str<'a>(json: &'a str, key: &str) -> &'a str {
    let lead = format!("\"{key}\":\"");
    let rest = &json[json.find(&lead).unwrap_or_else(|| panic!("no {key} in {json}")) + lead.len()..];
    let mut escaped = false;
    for (i, c) in rest.char_indices() {
        match c {
            '\\' if !escaped => escaped = true,
            '"' if !escaped => return &rest[..i],
            _ => escaped = false,
        }
    }
    panic!("an open string in {json}")
}

/// A made-up store, project (a.py, b.py) and main chat, whose person asked ASKED.
struct Case {
    base: PathBuf,
}

impl Case {
    fn new(name: &str) -> Case {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("notes-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for sub in ["store", "proj", "fakehome", "main/subagents"] {
            fs::create_dir_all(base.join(sub)).unwrap();
        }
        let c = Case { base: fs::canonicalize(&base).unwrap() };
        for f in ["a.py", "b.py"] {
            fs::write(c.proj().join(f), "RATE = 1\n").unwrap();
        }
        fs::write(c.main(), format!("{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"{}\"}}}}\n", q(ASKED))).unwrap();
        c
    }

    fn proj(&self) -> PathBuf {
        self.base.join("proj")
    }

    fn main(&self) -> PathBuf {
        self.base.join("main.jsonl")
    }

    fn config(&self, text: &str) {
        fs::write(self.base.join("store").join("config"), text).unwrap();
    }

    /// `fewer ARGS` in the project, `stdin` given to it.
    fn run(&self, args: &[&str], stdin: &str) -> Output {
        let keep: Vec<(&str, std::ffi::OsString)> = if cfg!(windows) { ["SystemRoot", "TEMP", "TMP"].iter().filter_map(|k| std::env::var_os(k).map(|v| (*k, v))).collect() } else { Vec::new() };
        let path: std::ffi::OsString = if cfg!(windows) { std::env::var_os("PATH").unwrap_or_default() } else { "/usr/bin:/bin".into() };
        let mut child = Command::new(BIN)
            .args(args)
            .env_clear()
            .envs(keep)
            .env("FEWER_DEV", "1")
            .env("PATH", path)
            .env("HOME", self.base.join("fakehome"))
            .env("FEWER_HOME", self.base.join("store"))
            .env("FEWER_PROJECT", self.proj())
            .current_dir(self.proj())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    }

    /// The head of a hook's input for the Agent tool in the main chat.
    fn call(&self, event: &str) -> String {
        let path = |p: &Path| q(&p.to_string_lossy());
        format!(
            "\"hook_event_name\":\"{event}\",\"tool_name\":\"Agent\",\"permission_mode\":\"default\",\"transcript_path\":\"{}\",\"cwd\":\"{}\",\"tool_input\":{{\"description\":\"a review\",\"prompt\":\"{}\",\"subagent_type\":\"general-purpose\"}}",
            path(&self.main()),
            path(&self.proj()),
            q(JOB)
        )
    }

    /// The helper's job as `fewer hook agent-job` makes it (the inside of its JSON string, as
    /// written), or none when the hook says nothing.
    fn job(&self) -> Option<String> {
        let out = self.run(&["hook", "agent-job"], &format!("{{{}}}", self.call("PreToolUse")));
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        (!text.trim().is_empty()).then(|| raw_str(&text, "prompt").to_string())
    }

    /// The helper `id` ran with `job` (as job gives it) and read both files: its own chat.
    fn ran(&self, id: &str, job: &str) {
        let read = |f: &str| format!("{{\"type\":\"assistant\",\"isSidechain\":true,\"message\":{{\"content\":[{{\"type\":\"tool_use\",\"id\":\"t1\",\"name\":\"Read\",\"input\":{{\"file_path\":\"{}\"}}}}]}}}}", q(&self.proj().join(f).to_string_lossy()));
        let first = format!("{{\"type\":\"user\",\"isSidechain\":true,\"message\":{{\"role\":\"user\",\"content\":\"{job}\"}}}}");
        fs::write(self.base.join("main").join("subagents").join(format!("agent-{id}.jsonl")), format!("{first}\n{}\n{}\n", read("a.py"), read("b.py"))).unwrap();
    }

    /// The helper `id` ran with `job` in the background (ran), and its report passes `fewer hook
    /// agent-done` as fewer's Claude Code plugin gives it (plugin/hooks/fewer.mjs shortReport:
    /// PostToolUse's input for the Agent tool with the main chat's transcript, its folder, and a
    /// result of the helper's id and its text alone): what the hook printed.
    fn behind(&self, id: &str, job: &str) -> String {
        self.ran(id, job);
        let path = |p: &Path| q(&p.to_string_lossy());
        let input = format!(
            "{{\"hook_event_name\":\"PostToolUse\",\"tool_name\":\"Agent\",\"transcript_path\":\"{}\",\"cwd\":\"{}\",\"tool_response\":{{\"status\":\"completed\",\"agentId\":\"{id}\",\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}]}}}}",
            path(&self.main()),
            path(&self.proj()),
            q(REPLY)
        );
        let out = self.run(&["hook", "agent-done"], &input);
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The helper `id` ran with `job` (ran); then its reply passes `fewer hook agent-done`: what
    /// the hook printed.
    fn done(&self, id: &str, job: &str) -> String {
        self.ran(id, job);
        let resp = format!(
            "\"tool_response\":{{\"status\":\"completed\",\"agentId\":\"{id}\",\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}},{{\"type\":\"text\",\"text\":\"{}\"}}],\"totalTokens\":2}}",
            q(USED),
            q(REPLY)
        );
        let out = self.run(&["hook", "agent-done"], &format!("{{{},{resp}}}", self.call("PostToolUse")));
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

#[test]
fn a_helpers_notes_are_kept_and_the_main_chat_gets_its_reply_without_them() {
    let c = Case::new("on");
    c.config("short_report = on\n");
    // the helper is asked for its notes, then for a short report, under the job's key
    let job = c.job().unwrap();
    assert!(job.starts_with(&q(JOB)) && job.contains("end your reply with the line `Notes per file:`") && job.contains("The main chat is given only what your reply says above that line"), "{job}");
    let key = job.split("(fewer's name for this job: ").nth(1).unwrap().split(')').next().unwrap().to_string();
    // its reply passing: the Agent tool's own result, Claude Code's own part as it was, the
    // reply's part without the two notes and with the command that prints them
    let out = c.done("a1", &job);
    let said = format!("{}{LINE}{key}` prints them (with FILE... after it: those files' only).", q("RATE is 1 in both.\n\nNotes per file:\n"));
    assert!(out.starts_with("{\"hookSpecificOutput\":{\"hookEventName\":\"PostToolUse\",\"updatedToolOutput\":{\"status\":\"completed\",\"agentId\":\"a1\",\"content\":[{\"type\":\"text\",\"text\":\""), "{out}");
    assert!(out.contains(&format!("\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}},{{\"type\":\"text\",\"text\":\"{said}\"}}],\"totalTokens\":2}}", q(USED))), "{out}");
    assert!(!out.contains("- a.py") && !out.contains("- b.py"), "{out}");
    // nothing lost: `fewer notes KEY` prints the lines taken out, word for word
    let notes = c.run(&["notes", &key], "");
    assert_eq!((notes.status.code(), String::from_utf8_lossy(&notes.stdout).as_ref()), (Some(0), "- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.\n"), "{notes:?}");
    let one = c.run(&["notes", &key, "b.py"], "");
    assert_eq!((one.status.code(), String::from_utf8_lossy(&one.stdout).as_ref()), (Some(0), "- b.py: RATE 1, line 1.\n"), "{one:?}");
    // a key or a file with no note, no key, the help
    for (args, code, err) in [(vec!["notes", "00000000000000000000000000000000-1"], 1, "fewer notes: no notes kept under 00000000000000000000000000000000-1 in this project"), (vec!["notes", &key, "c.py"], 1, "for those files in this project"), (vec!["notes"], 2, "usage: fewer notes KEY [FILE...]")] {
        let out = c.run(&args, "");
        assert!(out.status.code() == Some(code) && out.stdout.is_empty() && String::from_utf8_lossy(&out.stderr).contains(err), "{args:?}: {out:?}");
    }
    let help = c.run(&["notes", "--help"], "");
    assert!(help.status.code() == Some(0) && String::from_utf8_lossy(&help.stdout).starts_with("usage: fewer notes KEY [FILE...]\n"), "{help:?}");
    assert!(String::from_utf8_lossy(&c.run(&["--help", "all"], "").stdout).contains("\n  fewer notes KEY [FILE...]       the notes helpers wrote on a job's files"));
    // the check run by hand with a real Claude Code looks for this very line in the main chat
    let check = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("search/checks/short_report_check.py")).unwrap();
    assert!(check.contains(LINE) && check.contains(&q(REPLY)), "checks/short_report_check.py does not look for the line fewer writes");
}

#[test]
fn a_background_helpers_report_as_the_plugin_gives_it_is_answered_without_its_kept_notes() {
    let c = Case::new("behind");
    c.config("short_report = on\n");
    let job = c.job().unwrap();
    let key = job.split("(fewer's name for this job: ").nth(1).unwrap().split(')').next().unwrap().to_string();
    // the report as fewer's plugin passes it (agent.report: a background helper's report never
    // reaches PostToolUse): the result it gave, its one text without the two notes and with the
    // command that prints them
    let out = c.behind("a1", &job);
    let said = format!("{}{LINE}{key}` prints them (with FILE... after it: those files' only).", q("RATE is 1 in both.\n\nNotes per file:\n"));
    assert_eq!(out.trim_end(), format!("{{\"hookSpecificOutput\":{{\"hookEventName\":\"PostToolUse\",\"updatedToolOutput\":{{\"status\":\"completed\",\"agentId\":\"a1\",\"content\":[{{\"type\":\"text\",\"text\":\"{said}\"}}]}}}}}}"));
    // nothing lost: `fewer notes KEY` prints the lines taken out, word for word
    let notes = c.run(&["notes", &key], "");
    assert_eq!((notes.status.code(), String::from_utf8_lossy(&notes.stdout).as_ref()), (Some(0), "- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.\n"), "{notes:?}");
    // with the switch not set: nothing said, as for a helper in the foreground
    c.config("");
    assert_eq!(c.behind("a2", &job), "");
    // the plugin builds that very input and reads that very answer
    let plugin = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("plugin/hooks/fewer.mjs")).unwrap();
    for words in [
        "{ hook_event_name: 'PostToolUse', tool_name: 'Agent', transcript_path: transcript, cwd: folder, tool_response: { status: 'completed', agentId: e.agentId, content: [{ type: 'text', text: result.text }] } }",
        "$.process.run([bin, 'hook', 'agent-done'], { stdin: JSON.stringify(input), cwd: folder, timeoutMs: SHORT_MS })",
        "JSON.parse(stdout)?.hookSpecificOutput?.updatedToolOutput?.content?.[0]?.text",
    ] {
        assert!(plugin.contains(words), "plugin/hooks/fewer.mjs: {words}");
    }
}

#[test]
fn with_the_switch_not_set_a_helpers_job_and_reply_are_left_as_they_are() {
    let c = Case::new("off");
    // a job with the ask in it, as a helper got it while the switch was on
    c.config("short_report = on\n");
    let asked = c.job().unwrap();
    for off in ["", "short_report = off\n"] {
        c.config(off);
        // the job: fewer's recipe and what it read ahead as always, no ask
        let job = c.job().unwrap();
        assert!(job.starts_with(&q(JOB)) && job.contains("fewer's recipe for fewer steps") && !job.contains("Notes per file") && !job.contains("The main chat is given only"), "{off:?}: {job}");
        // the reply: nothing said, nothing kept
        assert_eq!(c.done("a1", &asked), "", "{off:?}");
        assert!(!c.base.join("store").join("notes").exists(), "{off:?}");
    }
}
