//! Learn once end to end through the program (`learn = on` in fewer's config): `fewer hook
//! agent-done` keeps the python3 program a helper ran with success, `fewer hook agent-job` offers
//! it to the next helper started by the same message, in a fresh chat too, and `fewer memory
//! clear` deletes it. With the switch off both hooks print byte for byte what they print without
//! it, a kept program in the store or not. The rules of what a program is and what a kind of job
//! is are the unit tests' (src/learn.rs, src/hook.rs).
//!
//! The store, the project and the chats live in the target folder's tmp/ (CARGO_TARGET_TMPDIR),
//! never the home folder; each command gets an environment built from nothing, with HOME a
//! folder there.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");
const ASKED: &str = "Have a helper print the RATE of a.py and b.py with a program.";
const JOB: &str = "Print the RATE of a.py and b.py with one python3 program.";
/// The program the helper ran, as `python3 - a.py b.py` with this text on its standard input.
const PROGRAM: &str = "import sys\nrates = dict()\nfor name in sys.argv[1:]:\n    for line in open(name):\n        if line.startswith(\"RATE\"):\n            rates[name] = line.split(\"=\")[1].strip()\nfor name in sorted(rates):\n    print(name, rates[name])\nprint(len(rates), \"files\")\n";
/// The first words of the line a helper is offered a program in.
const MARK: &str = "fewer learned this job: an earlier helper started by this same message of the person's ran a python3 program of 9 lines with success in this folder (as `python3 - a.py b.py`, its text on standard input); its helper's words for it: \\\"Print each RATE\\\".";
const HANDOFF: &str = "HANDOFF: not finished.\nDone: a.py. Next: b.py.";

/// A text as a JSON string's inside.
fn q(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// A made-up store, project (a.py, b.py) and two chats (`main`, `next`) whose person asked ASKED.
struct Case {
    base: PathBuf,
}

impl Case {
    fn new(name: &str) -> Case {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("learn-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for sub in ["store", "proj", "fakehome", "main/subagents", "next/subagents"] {
            fs::create_dir_all(base.join(sub)).unwrap();
        }
        let c = Case { base: fs::canonicalize(&base).unwrap() };
        for f in ["a.py", "b.py"] {
            fs::write(c.proj().join(f), "RATE = 1\n").unwrap();
        }
        for chat in ["main", "next"] {
            fs::write(c.chat(chat), format!("{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"{}\"}}}}\n", q(ASKED))).unwrap();
        }
        c
    }

    fn proj(&self) -> PathBuf {
        self.base.join("proj")
    }

    fn chat(&self, chat: &str) -> PathBuf {
        self.base.join(format!("{chat}.jsonl"))
    }

    fn learned(&self) -> PathBuf {
        self.base.join("store").join("learned")
    }

    fn config(&self, text: &str) {
        fs::write(self.base.join("store").join("config"), text).unwrap();
    }

    /// The programs in the store: each file's text.
    fn programs(&self) -> Vec<String> {
        let Ok(dirs) = fs::read_dir(self.learned()) else { return Vec::new() };
        dirs.flatten().filter(|d| d.path().is_dir()).flat_map(|d| fs::read_dir(d.path()).unwrap().flatten().map(|e| fs::read_to_string(e.path()).unwrap())).collect()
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

    /// The head of a hook's input for the Agent tool in the chat `chat`.
    fn call(&self, event: &str, chat: &str) -> String {
        let path = |p: &Path| q(&p.to_string_lossy());
        format!(
            "\"hook_event_name\":\"{event}\",\"tool_name\":\"Agent\",\"permission_mode\":\"default\",\"transcript_path\":\"{}\",\"cwd\":\"{}\",\"tool_input\":{{\"description\":\"the rates\",\"prompt\":\"{}\",\"subagent_type\":\"general-purpose\"}}",
            path(&self.chat(chat)),
            path(&self.proj()),
            q(JOB)
        )
    }

    /// What `fewer hook agent-job` prints for a helper started in `chat`.
    fn job(&self, chat: &str) -> String {
        let out = self.run(&["hook", "agent-job"], &format!("{{{}}}", self.call("PreToolUse", chat)));
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The helper `id` of `chat` ran PROGRAM with success in its own chat; then its result
    /// `reply` passes `fewer hook agent-done`: what the hook printed.
    fn done(&self, chat: &str, id: &str, reply: &str) -> String {
        let first = format!("{{\"type\":\"user\",\"isSidechain\":true,\"message\":{{\"role\":\"user\",\"content\":\"{}\"}}}}", q(JOB));
        let ran = format!(
            "{{\"type\":\"assistant\",\"isSidechain\":true,\"message\":{{\"content\":[{{\"type\":\"tool_use\",\"id\":\"t1\",\"name\":\"Bash\",\"input\":{{\"command\":\"{}\",\"description\":\"Print each RATE\"}}}}]}}}}",
            q(&format!("python3 - a.py b.py <<'EOF'\n{PROGRAM}EOF"))
        );
        let result = "{\"type\":\"user\",\"isSidechain\":true,\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"tool_result\",\"tool_use_id\":\"t1\",\"content\":\"a.py 1\"}]},\"toolUseResult\":{\"stdout\":\"a.py 1\",\"stderr\":\"\",\"interrupted\":false}}";
        fs::write(self.base.join(chat).join("subagents").join(format!("agent-{id}.jsonl")), format!("{first}\n{ran}\n{result}\n")).unwrap();
        let resp = format!("\"tool_response\":{{\"status\":\"completed\",\"agentId\":\"{id}\",\"content\":[{{\"type\":\"text\",\"text\":\"{}\"}}],\"totalTokens\":2}}", q(reply));
        let out = self.run(&["hook", "agent-done"], &format!("{{{},{resp}}}", self.call("PostToolUse", chat)));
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
fn a_helpers_program_is_kept_offered_to_the_next_helper_and_deleted_by_memory_clear() {
    let c = Case::new("on");
    c.config("learn = on\n");
    // no program kept yet: a helper's job as without the switch
    let plain = c.job("main");
    assert!(plain.contains("fewer's recipe for fewer steps") && !plain.contains("fewer learned"), "{plain}");
    // the helper ends: nothing is said, its program is in the store byte for byte
    assert_eq!(c.done("main", "h1", "RATE is 1 in both."), "");
    assert_eq!(c.programs(), vec![PROGRAM.to_string()]);
    // the same message in a fresh chat: its helper is offered the program, where it is and what
    // it did, in one line; nothing ran it
    let offered = c.job("next");
    let at = offered.find(MARK).unwrap_or_else(|| panic!("{offered}"));
    let line = offered[at..].split("\\n").next().unwrap();
    let file = fs::read_dir(fs::read_dir(c.learned()).unwrap().flatten().find(|d| d.path().is_dir()).unwrap().path()).unwrap().flatten().next().unwrap().path();
    assert!(line.contains(&format!("`python3 {} a.py b.py`", q(&file.to_string_lossy()))) || line.contains(&format!("`python3 '{}' a.py b.py`", q(&file.to_string_lossy()))), "{line}");
    assert!(line.contains("fewer kept it as it ran and offers it, not run and not checked: read it,") && line.contains("rather than write it again."), "{line}");
    assert_eq!(offered.matches("fewer learned this job").count(), 1, "{offered}");
    assert_eq!(c.job("next"), offered, "the same store, the same bytes");
    assert_eq!(offered.replace(&format!("\\n\\n{line}"), ""), plain, "the job as without it, but for the line");
    // the chat that made it too: its next helper (as after a handoff) is offered it
    assert!(c.job("main").contains(MARK));
    // a second message in the chat: the job leans on the chat, nothing is offered
    fs::write(c.chat("next"), format!("{}{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"and the OWNER too\"}}}}\n", fs::read_to_string(c.chat("next")).unwrap())).unwrap();
    assert_eq!(c.job("next"), plain);
    // `fewer memory clear` deletes the programs, and says so
    let out = c.run(&["memory", "clear", "--yes"], "");
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("learned: the python3 programs helpers ran"), "{out:?}");
    assert!(!c.learned().exists());
    assert_eq!(c.job("main"), plain);
}

#[test]
fn with_learn_off_both_hooks_answer_byte_for_byte_as_without_it() {
    let c = Case::new("off");
    // what each hook prints with no config at all: the measure
    let plain = c.job("main");
    let handed = c.done("main", "h0", HANDOFF);
    assert!(handed.contains("the helper above handed off"), "{handed}");
    assert_eq!(c.done("main", "h0", "RATE is 1 in both."), "");
    for off in ["learn = off\n", "learn = no\n", "remember = off\n"] {
        c.config(off);
        assert_eq!(c.job("main"), plain, "{off:?}");
        assert_eq!(c.done("main", "h1", "RATE is 1 in both."), "", "{off:?}");
        assert_eq!(c.done("main", "h1", HANDOFF), handed, "{off:?}");
    }
    assert!(!c.learned().exists(), "nothing is kept with the switch off");
    // on: a helper that hands off says the same to the main chat, and its program is kept
    c.config("learn = on\n");
    assert_eq!(c.done("main", "h2", HANDOFF), handed);
    assert_eq!(c.programs(), vec![PROGRAM.to_string()]);
    assert!(c.job("main").contains("fewer learned this job"));
    // off again, the program still in the store: as without it
    for off in ["", "learn = off\n"] {
        c.config(off);
        assert_eq!(c.job("main"), plain, "{off:?}");
        assert_eq!(c.done("main", "h3", HANDOFF), handed, "{off:?}");
    }
    assert_eq!(c.programs(), vec![PROGRAM.to_string()]);
}
