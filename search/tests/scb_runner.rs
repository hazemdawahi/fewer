//! The SCBench runner (bench/scb and its workflow, .github/workflows/scbench.yml), as far as it
//! can be tried without the benchmark itself: no Docker, no harness, no Claude Code, no login.
//! The starter that runs Claude Code with Fewer in the container, with made-up `fewer` and
//! `claude` programs (each setup's switches, Claude Code's exit, the plugin's log moved to where
//! the harness copies it out); what run.sh refuses before it removes or fetches anything; its
//! Python parts and the workflow's, which cuts the login token out of the results, on made-up
//! results (the system's python3); and what the files say to each other.
//!
//! Everything is made in the target folder's tmp/ (CARGO_TARGET_TMPDIR); each program gets an
//! environment built from nothing, with HOME a folder there.
//!
//! (Mac and Linux: shell scripts, which GitHub's Linux machines run.)
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SYSTEM_PATH: &str = "/usr/bin:/bin";
// the runner's files, each by its path from the repository's root
const WORKFLOW: &str = ".github/workflows/scbench.yml";
const RUN_SH: &str = "bench/scb/run.sh";
const STARTER: &str = "bench/scb/base/claude-fewer";
const DOCKERFILE: &str = "bench/scb/base/Dockerfile";
const AGENT_ALONE: &str = "bench/scb/agents/claude-alone.yaml";
const AGENT_FEWER: &str = "bench/scb/agents/claude-fewer.yaml";
const ENVIRONMENT: &str = "bench/scb/environments/scb-base.yaml";
const MODEL: &str = "bench/scb/models/opus-5.5.yaml";
/// Where the image keeps the name of its setup, as the starter reads it.
const SETUP_FILE: &str = "/opt/fewer-setup";
/// Claude Code's arguments as the harness gives them (its task last, here with two spaces in it).
const ARGS: [&str; 12] = ["--output-format", "stream-json", "--verbose", "--model", "claude-opus-5-5", "--max-turns", "100", "--permission-mode", "bypassPermissions", "--print", "--", "a task of  two spaces"];
/// A made-up login (no token of anyone's).
const LOGIN: &str = "made-up-login-of-this-test-0123";
/// What run.sh's gather looks for in the plugin's logs, in Fewer's plugin's own words: the main
/// chat's edit added to a request, the API refusing it, the API taking deep-thinking's old-thinking
/// edit, the API refusing that one.
const NOTED: [&str; 4] = [
    "elephant memory: the main chat: the edit added (",
    "elephant memory: the API refused the edit (400)",
    "elephant memory: the main chat: the API took the old-thinking edit",
    "elephant memory: the API refused the old-thinking edit (400)",
];
/// Made-up notes of the plugin's log, as the plugin words them.
const SEEN: &str = "elephant memory: the main chat: seen (~1200 tokens a request)";
const ADDED: &str = "elephant memory: the main chat: the edit added (~41000 tokens, point 40000, keep 3 of 4, beta added: yes)";
const ADDED_THINKING: &str = "elephant memory: the main chat: the edit added (~52000 tokens, point 40000, keep 5 of 6, beta added: yes, thinking turns kept: 1)";
const TOOK: &str = "elephant memory: the main chat: the API took the old-thinking edit (status 200)";
const REFUSED: &str = "elephant memory: the API refused the edit (400), none added again this session: a made-up reason";
const THINKING_REFUSED: &str = "elephant memory: the API refused the old-thinking edit (400), the main chat's thinking kept from now on this session: a made-up reason";

/// A plugin's log as Fewer's plugin writes it (plugin-log.json): one entry a note.
fn log(notes: &[&str]) -> String {
    let entries: Vec<String> = notes.iter().enumerate().map(|(i, n)| format!("{{\"at\": {i}, \"what\": \"{n}\"}}")).collect();
    format!("[{}]", entries.join(", "))
}

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)
}

fn read(path: &str) -> String {
    fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// A new folder of one test's own in the target folder's tmp/.
fn scratch(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("scb-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    base
}

fn put(path: &Path, content: &[u8], mode: u32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

/// A folder's names, in order.
fn names(folder: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

/// The Python parts of a script: the text between each `<<'EOF'` and its `EOF`.
fn heredocs(script: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = script;
    while let Some(i) = rest.find("<<'EOF'\n") {
        let body = &rest[i + "<<'EOF'\n".len()..];
        let end = body.find("\nEOF\n").expect("a part's end");
        out.push(format!("{}\n", &body[..end]));
        rest = &body[end..];
    }
    out
}

const MADE_UP_FEWER: &str = "#!/bin/sh\necho \"made-up fewer: $*\"\necho \"fewer $*\" >>\"$RECORD\"\n";
/// A made-up Claude Code: it notes how it was started, answers its last argument (the task) and,
/// started with a plugin, leaves a plugin's log in Fewer's store as Fewer's plugin does.
const MADE_UP_CLAUDE: &str = r#"#!/bin/sh
echo "claude threads=${CLAUDE_CODE_TETHER_LIVE-unset} args: $*" >>"$RECORD"
for a in "$@"; do last=$a; done
echo "answer to: $last"
case "$*" in *--plugin-dir*) printf '[{"at": %s}]' "$NOTE" >"$HOME/.fewer/plugin-log.json" ;; esac
exit "${CLAUDE_EXIT:-0}"
"#;

/// A made-up container: the two made-up programs, and the homes the starter is run in.
struct Container {
    base: PathBuf,
}

impl Container {
    fn new(name: &str) -> Container {
        let base = scratch(name);
        put(&base.join("bin").join("fewer"), MADE_UP_FEWER.as_bytes(), 0o755);
        put(&base.join("bin").join("claude"), MADE_UP_CLAUDE.as_bytes(), 0o755);
        Container { base }
    }

    /// One run of the starter in the made-up home `home`, the image's setup file saying `setup`
    /// (None: no such file), the made-up Claude Code noting `note` and ending with `exit`: what
    /// the starter gave back, and what the two programs noted in this run. (The starter is run
    /// from a copy whose only change is where that file is: /opt is the image's.)
    fn start(&self, setup: Option<&str>, home: &str, note: u32, exit: i32) -> (Output, Vec<String>) {
        let starter = read(STARTER);
        assert!(starter.contains(&format!("[ -r {SETUP_FILE} ] && read -r setup <{SETUP_FILE}\n")), "the starter reads {SETUP_FILE}");
        let file = self.base.join(format!("setup-of-{home}"));
        let _ = fs::remove_file(&file);
        if let Some(s) = setup {
            fs::write(&file, format!("{s}\n")).unwrap();
        }
        let copy = self.base.join(format!("claude-fewer-{home}"));
        fs::write(&copy, starter.replace(SETUP_FILE, &format!("'{}'", file.display()))).unwrap();
        let home = self.base.join(home);
        fs::create_dir_all(&home).unwrap();
        let record = home.join("record");
        let _ = fs::remove_file(&record);
        let o = Command::new("/bin/sh")
            .arg(&copy)
            .args(ARGS)
            .env_clear()
            .env("PATH", format!("{}:{SYSTEM_PATH}", self.base.join("bin").display()))
            .env("HOME", &home)
            .env("RECORD", &record)
            .env("NOTE", note.to_string())
            .env("CLAUDE_EXIT", exit.to_string())
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let noted = fs::read_to_string(&record).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default();
        (o, noted)
    }
}

#[test]
fn the_starter_runs_the_setup_the_image_was_built_for() {
    let c = Container::new("starter");
    let asked = ARGS.join(" ");
    let answer = "answer to: a task of  two spaces\n".to_string();
    // default: as an install leaves Fewer: turned on, the lines `fewer install` writes into
    // Fewer's config (`sessions = on`, every other agent's chats off: install.rs step 6) and
    // nothing more, then Claude Code with Fewer's plugin before the harness's own arguments;
    // message threads as Claude Code has them (nothing of deep mode); its output and its exit
    // pass through; the plugin's log moved out of the store as deep's is
    let installed = "sessions = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n";
    let install = read("search/src/install.rs");
    assert!(install.contains("config::set(home, \"sessions\", \"on\")") && install.contains("r = config::set(home, &key, \"off\");"), "install.rs still writes the lines the default setup copies");
    let (o, noted) = c.start(Some("default"), "default", 1, 0);
    assert_eq!(noted, ["fewer on".to_string(), format!("claude threads=unset args: --plugin-dir /opt/fewer-plugin {asked}")]);
    assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(0), answer.clone(), String::new()));
    let home = c.base.join("default");
    assert_eq!(fs::read_to_string(home.join(".fewer").join("scb-on.log")).unwrap(), "made-up fewer: on\n");
    assert_eq!(fs::read_to_string(home.join(".fewer").join("config")).unwrap(), installed);
    assert!(!home.join(".fewer").join("plugin-log.json").exists());
    assert_eq!(names(&home.join(".claude").join("projects").join("-workspace").join("fewer-plugin-log")), ["plugin-log-1.json"]);
    let _ = fs::remove_file(home.join(".fewer").join("config"));
    let (o, _) = c.start(Some("default"), "default", 2, 7);
    assert_eq!(o.status.code(), Some(7));
    assert_eq!(fs::read_to_string(home.join(".fewer").join("config")).unwrap(), installed);
    // cli: what default was before it loaded the plugin, as it was: Fewer turned on, then Claude
    // Code with the harness's own arguments and nothing more; its output and its exit pass
    // through; no plugin, so no log and nothing moved
    let (o, noted) = c.start(Some("cli"), "cli", 1, 0);
    assert_eq!(noted, ["fewer on".to_string(), format!("claude threads=unset args: {asked}")]);
    assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(0), answer.clone(), String::new()));
    let home = c.base.join("cli");
    assert_eq!(fs::read_to_string(home.join(".fewer").join("scb-on.log")).unwrap(), "made-up fewer: on\n");
    assert!(!home.join(".fewer").join("config").exists() && !home.join(".claude").exists());
    let (o, _) = c.start(Some("cli"), "cli", 1, 7);
    assert_eq!(o.status.code(), Some(7));
    assert!(!home.join(".fewer").join("config").exists() && !home.join(".claude").exists());
    // deep: `main_memory = on` in Fewer's config and `main_memory_beta = on` (the harness turns
    // Claude Code's experimental betas off: the plugin adds the context-management beta itself,
    // the yes choosing this setup gives), message threads off, the plugin before the
    // harness's arguments; the plugin's log moved out of the store, into Claude Code's own
    // folder for /workspace (the one folder the harness copies out after a checkpoint)
    let (o, noted) = c.start(Some("deep"), "deep", 1, 0);
    assert_eq!(noted, ["fewer on".to_string(), format!("claude threads=0 args: --plugin-dir /opt/fewer-plugin {asked}")]);
    assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(0), answer.clone(), String::new()));
    let home = c.base.join("deep");
    assert_eq!(fs::read_to_string(home.join(".fewer").join("config")).unwrap(), "main_memory = on\nmain_memory_beta = on\n");
    let logs = home.join(".claude").join("projects").join("-workspace").join("fewer-plugin-log");
    assert!(!home.join(".fewer").join("plugin-log.json").exists());
    assert_eq!(names(&logs), ["plugin-log-1.json"]);
    // the next run of Claude Code (the next checkpoint, or the harness's retry): its own log
    // under the next number, the first one as it was; a failing exit passes through
    let (o, _) = c.start(Some("deep"), "deep", 2, 3);
    assert_eq!((o.status.code(), text(&o.stdout)), (Some(3), answer.clone()));
    assert_eq!(names(&logs), ["plugin-log-1.json", "plugin-log-2.json"]);
    assert_eq!(fs::read_to_string(logs.join("plugin-log-1.json")).unwrap(), "[{\"at\": 1}]");
    assert_eq!(fs::read_to_string(logs.join("plugin-log-2.json")).unwrap(), "[{\"at\": 2}]");
    // deep-thinking: deep mode's lines and `main_thinking = 1` after them; the rest as deep's
    let (o, noted) = c.start(Some("deep-thinking"), "deep-thinking", 1, 0);
    assert_eq!(noted, ["fewer on".to_string(), format!("claude threads=0 args: --plugin-dir /opt/fewer-plugin {asked}")]);
    assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(0), answer, String::new()));
    let home = c.base.join("deep-thinking");
    assert_eq!(fs::read_to_string(home.join(".fewer").join("config")).unwrap(), "main_memory = on\nmain_memory_beta = on\nmain_thinking = 1\n");
    assert!(!home.join(".fewer").join("plugin-log.json").exists());
    assert_eq!(names(&home.join(".claude").join("projects").join("-workspace").join("fewer-plugin-log")), ["plugin-log-1.json"]);
    // no setup named, an empty name, a name it does not know: refused, with nothing started
    // (never the default in place of what was asked for)
    for (i, setup) in [None, Some(""), Some("plugin"), Some("thinking"), Some("deep-thinking-1"), Some("CLI"), Some("cli-1"), Some("cli default"), Some("Default")].into_iter().enumerate() {
        let home = format!("refused-{i}");
        let (o, noted) = c.start(setup, &home, 1, 0);
        assert_eq!((o.status.code(), noted.len(), text(&o.stdout)), (Some(2), 0, String::new()), "{setup:?}");
        assert!(text(&o.stderr).contains("must say default, cli, deep or deep-thinking") && !c.base.join(&home).join(".fewer").exists(), "{setup:?}: {}", text(&o.stderr));
    }
    let _ = fs::remove_dir_all(&c.base);
}

#[test]
fn the_starter_carries_fewers_own_model_runs_out_for_the_count() {
    // With an API key `fewer look`, `fewer web`, a helper's and a workflow's runs log in and spend:
    // each writes a line into the store's helpers.jsonl, which bench/scb/count.py adds to the Fewer
    // side from the folder the harness copies out after a checkpoint
    let c = Container::new("own-runs");
    let home = c.base.join("cli");
    let store = home.join(".fewer").join("helpers.jsonl");
    let projects = home.join(".claude").join("projects").join("-workspace");
    let out = projects.join("fewer-helpers-log");
    put(&store, b"{\"kind\":\"look\"}\n", 0o644);
    let (o, _) = c.start(Some("cli"), "cli", 1, 0);
    assert_eq!(o.status.code(), Some(0));
    assert!(!store.exists());
    assert_eq!(names(&out), ["helpers-1.log"]);
    // the next run of Claude Code: its own lines under the next number, the first file as it
    // was; a failing exit passes through
    put(&store, b"{\"kind\":\"web\"}\n", 0o644);
    let (o, _) = c.start(Some("cli"), "cli", 2, 5);
    assert_eq!(o.status.code(), Some(5));
    assert_eq!(names(&out), ["helpers-1.log", "helpers-2.log"]);
    assert_eq!(fs::read_to_string(out.join("helpers-1.log")).unwrap(), "{\"kind\":\"look\"}\n");
    assert_eq!(fs::read_to_string(out.join("helpers-2.log")).unwrap(), "{\"kind\":\"web\"}\n");
    // (run.sh takes every file of a folder fewer-plugin-log for a plugin's log: these are in none,
    // and no name of theirs ends as a chat's does)
    assert_eq!(names(&projects), ["fewer-helpers-log"]);
    assert!(read("bench/scb/count.py").contains("RUNS = \"fewer-helpers-log\"\n"), "count.py reads the folder the starter fills");
    // a run that wrote no such line: nothing moved, no folder made
    let (o, _) = c.start(Some("cli"), "plain", 1, 0);
    assert_eq!(o.status.code(), Some(0));
    assert!(!c.base.join("plain").join(".claude").exists());
}

#[test]
fn run_sh_refuses_before_it_removes_or_fetches_anything() {
    let base = scratch("refusals");
    // (run.sh empties its work folder when it starts: this one must stay as it is)
    let work = base.join("work");
    put(&work.join("stays"), b"x", 0o644);
    let run = |args: &[&str], more: &[(&str, &str)]| {
        let mut c = Command::new("/bin/bash");
        c.arg(repo(RUN_SH)).args(args).env_clear().env("PATH", SYSTEM_PATH).env("HOME", base.join("home")).env("WORK", &work).stdin(Stdio::null());
        for (k, v) in more {
            c.env(k, v);
        }
        c.output().unwrap()
    };
    let refused = |o: &Output, said: &str| !o.status.success() && o.stdout.is_empty() && text(&o.stderr).contains(said) && names(&work) == ["stays"];
    let cases: [(&[&str], &str); 10] = [
        (&[], "alone or fewer"),
        (&["both"], "side: alone or fewer"),
        (&["fewer", "0"], "checkpoints: 1 to 8"),
        (&["fewer", "9"], "checkpoints: 1 to 8"),
        (&["fewer", "12"], "checkpoints: 1 to 8"),
        (&["fewer", "all"], "checkpoints: 1 to 8"),
        (&["fewer", "8", "plugin"], "setup: default, cli, deep or deep-thinking"),
        (&["fewer", "8", "thinking"], "setup: default, cli, deep or deep-thinking"),
        (&["fewer", "8", "CLI"], "setup: default, cli, deep or deep-thinking"),
        (&["fewer", "8", "cli-1"], "setup: default, cli, deep or deep-thinking"),
    ];
    for (args, said) in cases {
        let o = run(args, &[]);
        assert!(refused(&o, said), "{args:?}: {:?} {}", o.status, text(&o.stderr));
    }
    // what it could run, but without Fewer's programs, then without a login: stopped at each
    // (the two are never given together here: with both it would go on to fetch the harness)
    for setup in ["default", "cli", "deep", "deep-thinking"] {
        let o = run(&["fewer", "8", setup], &[]);
        assert!(refused(&o, "FEWER_BIN"), "{setup}: {:?} {}", o.status, text(&o.stderr));
    }
    let o = run(&["alone", "8", "default"], &[("FEWER_BIN", base.to_str().unwrap())]);
    assert!(refused(&o, "CLAUDE_CODE_OAUTH_TOKEN"), "{:?} {}", o.status, text(&o.stderr));
    // the login asked for by its name (SCB_LOGIN): a key's run without a key, a name that is
    // neither, and both logins at once (a run uses one, never both): each stopped before anything
    // is removed, and no login is said
    let bin = ("FEWER_BIN", base.to_str().unwrap());
    for (more, said) in [
        (vec![bin, ("SCB_LOGIN", "key")], "ANTHROPIC_API_KEY"),
        (vec![bin, ("SCB_LOGIN", "both")], "login (SCB_LOGIN): token or key"),
        (vec![bin, ("SCB_LOGIN", "key"), ("CLAUDE_CODE_OAUTH_TOKEN", LOGIN)], "never both"),
        (vec![bin, ("SCB_LOGIN", "key"), ("ANTHROPIC_API_KEY", "made-up-key-of-this-test"), ("CLAUDE_CODE_OAUTH_TOKEN", LOGIN)], "never both"),
        (vec![bin, ("ANTHROPIC_API_KEY", "made-up-key-of-this-test"), ("CLAUDE_CODE_OAUTH_TOKEN", LOGIN)], "never both"),
    ] {
        let o = run(&["alone", "8", "default"], &more);
        assert!(refused(&o, said) && !text(&o.stderr).contains(LOGIN) && !text(&o.stderr).contains("made-up-key"), "{said}: {:?} {}", o.status, text(&o.stderr));
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_files_agree_with_each_other() {
    let (run_sh, docker) = (read(RUN_SH), read(DOCKERFILE));
    // the image's folder: what run.sh puts there is what the Dockerfile copies (and itself)
    let mut given: Vec<String> = Vec::new();
    for line in run_sh.lines().filter(|l| !l.starts_with('#')) {
        if let Some(sources) = line.strip_suffix(" ctx/") {
            given.extend(sources.split(' ').skip(1).map(|p| p.trim_matches('"').rsplit('/').next().unwrap().to_string()));
        } else if let Some((_, name)) = line.split_once("ctx/") {
            given.push(name.to_string());
        }
    }
    given.sort();
    let mut copied: Vec<String> = docker.lines().filter_map(|l| l.strip_prefix("COPY ")).flat_map(|l| l.rsplit_once(' ').unwrap().0.split(' ').map(str::to_string).collect::<Vec<_>>()).collect();
    copied.push("Dockerfile".to_string());
    copied.sort();
    assert_eq!(given, copied);
    assert_eq!(given, ["Dockerfile", "claude-fewer", "fewer", "fewer-pack", "fewer-plugin", "fewer-setup"]);
    // the starter finds the setup's name and the plugin where the image has them
    let starter = read(STARTER);
    assert!(docker.contains(&format!("\nCOPY fewer-setup {SETUP_FILE}\n")) && docker.contains("\nCOPY fewer-plugin /opt/fewer-plugin\n") && starter.contains("set -- --plugin-dir /opt/fewer-plugin \"$@\"\n"));
    assert!(run_sh.contains("printf '%s\\n' \"$setup\" >ctx/fewer-setup\n") && run_sh.contains("case \"$setup\" in default | cli | deep | deep-thinking) ;;") && starter.contains("\ndefault | cli | deep | deep-thinking) ;;\n"));
    // (the plugin for every setup but cli; deep mode's lines for the two deep setups alone)
    assert!(starter.contains("\nif [ \"$setup\" != cli ]; then\n  set -- --plugin-dir /opt/fewer-plugin \"$@\"\nfi\n") && starter.contains("\nif [ \"$setup\" = deep ] || [ \"$setup\" = deep-thinking ]; then\n  printf 'main_memory = on\\nmain_memory_beta = on\\n'"));
    // what run.sh's gather looks for in the plugin's logs: the plugin's own words, each as the
    // made-up notes of the tests word it
    let plugin = read("plugin/hooks/fewer.mjs");
    for said in NOTED {
        assert!(run_sh.contains(&format!("\"{said}\"")) && plugin.contains(said), "{said}");
    }
    assert!(ADDED.starts_with(NOTED[0]) && ADDED_THINKING.starts_with(NOTED[0]) && REFUSED.starts_with(NOTED[1]) && TOOK.starts_with(NOTED[2]) && THINKING_REFUSED.starts_with(NOTED[3]));
    assert!(plugin.contains("thinking turns kept: ${plan.thinking}") &&plugin.contains("the API took the old-thinking edit (status ${status})"));
    // the two sides: one agent file each, alike but for the program that starts Claude Code
    let settings = |path: &str| -> Vec<String> { read(path).lines().filter(|l| !l.trim_start().starts_with('#') && !l.starts_with("binary: ")).map(str::to_string).collect() };
    assert_eq!(settings(AGENT_ALONE), settings(AGENT_FEWER));
    assert!(read(AGENT_ALONE).contains("\nbinary: claude\n") && read(AGENT_FEWER).contains("\nbinary: claude-fewer\n"));
    assert!(read(AGENT_ALONE).contains("\nversion: 2.1.332\n") && read(AGENT_ALONE).contains("\n  net_cost_limit: 7\n"));
    assert!(run_sh.contains("--agent \"$here/agents/claude-$side.yaml\"") && run_sh.contains("case \"$side\" in alone | fewer) ;;"));
    // the image run.sh builds is the environment's; the model it names is the model file's
    assert!(run_sh.contains("\ndocker build -q -t scb-base:local ctx\n") && read(ENVIRONMENT).contains("\n  image: scb-base:local\n") && run_sh.contains("--environment \"$here/environments/scb-base.yaml\""));
    // (the harness's provider before the model's name: claude_code_oauth for the plan's token, as
    // before, anthropic for an API key)
    assert!(run_sh.contains("--model \"$provider/opus-5.5\" ") && run_sh.contains("\ntoken)\n  provider=claude_code_oauth\n") && run_sh.contains("\nkey)\n  provider=anthropic\n") && run_sh.contains("\nlogin=${SCB_LOGIN:-token}\n") && read(MODEL).contains("\n  - opus-5.5\n") && run_sh.contains("cp \"$here/models/opus-5.5.yaml\" slop-code-bench/configs/models/\n"));
    // the harness and the problems: each at a commit, never a branch that moves
    for name in ["harness_commit", "problems_commit"] {
        let value = run_sh.lines().find_map(|l| l.strip_prefix(&format!("{name}="))).unwrap_or_else(|| panic!("{name}"));
        assert!(value.len() >= 7 && value.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)), "{name}={value}");
        assert!(run_sh.contains(&format!("checkout -q \"${name}\"\n")), "{name}");
    }
}

#[test]
fn the_workflow_runs_by_hand_and_uploads_only_checked_results() {
    let flow = read(WORKFLOW);
    // by hand only: nothing pushed to the repository starts a run that spends
    let on: Vec<&str> = flow.lines().skip_while(|l| *l != "on:").skip(1).take_while(|l| l.starts_with(' ')).filter(|l| !l.starts_with("   ")).collect();
    assert_eq!(on, ["  workflow_dispatch:"]);
    // its two inputs; the setups are the starter's four
    let head = flow.split("\npermissions:\n").next().unwrap();
    let inputs: Vec<&str> = head.lines().filter(|l| l.starts_with("      ") && !l.starts_with("       ") && l.ends_with(':')).map(str::trim).collect();
    assert_eq!(inputs, ["setup:", "checkpoints:", "login:"]);
    assert!(head.contains("\n        type: choice\n        options:\n          - default\n          - cli\n          - deep\n          - deep-thinking\n        default: default\n") && head.contains("\n        default: \"8\"\n      login:\n"));
    // the login: the plan's token unless a key is asked for
    assert!(head.ends_with("\n        type: choice\n        options:\n          - token\n          - key\n        default: token"));
    assert!(flow.contains("\n          case \"$SCB_SETUP\" in default | cli | deep | deep-thinking) ;; *) echo \"::error::setup must be default, cli, deep or deep-thinking\"; exit 1 ;; esac\n"));
    // both sides, at the same hour
    assert!(flow.contains("\n        side: [alone, fewer]\n"));
    // the login: in two steps' own settings (the run, the clean step), only the one asked for,
    // never the whole job's or the workflow's; its check gets only whether each secret is set
    let login: Vec<&str> = flow.lines().filter(|l| l.contains("secrets.")).map(str::trim).collect();
    let key = "ANTHROPIC_API_KEY: ${{ inputs.login == 'key' && secrets.SKB_ANTHROPIC_API_KEY || '' }}";
    let token = "CLAUDE_CODE_OAUTH_TOKEN: ${{ inputs.login == 'token' && secrets.CLAUDE_CODE_OAUTH_TOKEN || '' }}";
    assert_eq!(login, ["SCB_KEY_SET: ${{ secrets.SKB_ANTHROPIC_API_KEY != '' }}", "SCB_TOKEN_SET: ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN != '' }}", key, token, key, token]);
    // (the clean step: the run's login, the key too now that the first step lets a key's run
    // through; the two are held together in bench_login.rs)
    assert!(!flow.lines().any(|l| l == "env:" || l == "    env:"));
    // nothing GitHub fills in is written into a script: each such value is a step's variable,
    // a step's name or the upload's
    for line in flow.lines().filter(|l| l.contains("${{")) {
        let l = line.trim_start();
        assert!(["CLAUDE_CODE_OAUTH_TOKEN: ", "ANTHROPIC_API_KEY: ", "SCB_LOGIN: ", "SCB_KEY_SET: ", "SCB_TOKEN_SET: ", "SCB_SETUP: ", "SCB_CHECKPOINTS: ", "SCB_SIDE: ", "FEWER_BIN: ", "- name: ", "name: ", "path: "].iter().any(|p| l.starts_with(p)), "{line}");
    }
    assert!(flow.contains("\n        run: bash bench/scb/run.sh \"$SCB_SIDE\" \"$SCB_CHECKPOINTS\" \"$SCB_SETUP\"\n"));
    // one upload, after the clean step and only when that step went through (also after a run
    // that failed or was stopped)
    let at = |what: &str| flow.find(what).unwrap_or_else(|| panic!("{what}"));
    let (run_at, clean_at, upload_at) = (at("bash bench/scb/run.sh"), at("\n        id: clean\n        if: always()\n"), at("\n      - uses: actions/upload-artifact@v4\n        if: always() && steps.clean.outcome == 'success'\n"));
    assert!(run_at < clean_at && clean_at < upload_at);
    assert_eq!((flow.matches("upload-artifact").count(), flow.matches("id: clean").count()), (1, 1));
    // the folder run.sh writes is the one the clean step reads and the upload takes
    assert!(read(RUN_SH).contains("\nwork=${WORK:-${RUNNER_TEMP:-/tmp}/scb}\n") && flow.contains("python3 -I -S - \"$RUNNER_TEMP/scb/out\" <<'EOF'\n") && flow.contains("\n          path: ${{ runner.temp }}/scb/out\n"));
}

fn python3() -> Option<&'static str> {
    ["/usr/bin/python3", "/bin/python3"].into_iter().find(|p| Path::new(p).exists())
}

/// A Python part run as its script runs it (the login only where `login` gives one).
fn python(part: &Path, args: &[&str], login: Option<&str>) -> Output {
    let mut c = Command::new(python3().unwrap());
    c.arg("-I").arg(part).args(args).env_clear().env("PATH", SYSTEM_PATH).stdin(Stdio::null());
    if let Some(l) = login {
        c.env("CLAUDE_CODE_OAUTH_TOKEN", l);
    }
    c.output().unwrap()
}

#[test]
fn the_python_parts_cut_the_problem_gather_the_logs_and_clean_the_results() {
    if python3().is_none() {
        eprintln!("no python3 in /usr/bin or /bin: the SCBench runner's Python parts not run");
        return;
    }
    let base = scratch("python");
    let of_run_sh = heredocs(&read(RUN_SH));
    // (the workflow's step is a block of its file, ten spaces in)
    let flow: String = read(WORKFLOW).lines().map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l))).collect();
    let of_flow = heredocs(&flow);
    assert_eq!((of_run_sh.len(), of_flow.len()), (2, 1));
    let (cut, gather, clean) = (base.join("cut.py"), base.join("gather.py"), base.join("clean.py"));
    for (file, part) in [(&cut, &of_run_sh[0]), (&gather, &of_run_sh[1]), (&clean, &of_flow[0])] {
        fs::write(file, part).unwrap();
    }

    // run.sh's cut: the problem's first checkpoints kept (a made-up file laid out as circuit_eval's)
    let config = |n: u32| "version: 1\nname: made_up\ncheckpoints:\n".to_string() + &(1..=n).map(|i| format!("  checkpoint_{i}:\n    order: {i}\n")).collect::<String>();
    for keep in 1..=8 {
        let file = base.join("config.yaml");
        fs::write(&file, config(8)).unwrap();
        let o = python(&cut, &[file.to_str().unwrap(), &keep.to_string()], None);
        assert!(o.status.success(), "{keep}: {}", text(&o.stderr));
        assert_eq!(fs::read_to_string(&file).unwrap(), config(keep), "{keep}");
    }

    // run.sh's gather: each run's plugin log, from where the harness put it with its checkpoint's
    // files, into out/plugin-log under its checkpoint's name
    let out = base.join("scb").join("out");
    let run = out.join("outputs").join("opus-5.5").join("claude_code-just-solve_none_20261209T1500").join("circuit_eval");
    let logs_of = |checkpoint: &str| run.join(checkpoint).join("agent").join("workspace").join("projects").join("-workspace").join("fewer-plugin-log");
    put(&logs_of("checkpoint_1").join("plugin-log-1.json"), log(&[SEEN]).as_bytes(), 0o644);
    put(&logs_of("checkpoint_2").join("plugin-log-2.json"), log(&[SEEN, ADDED]).as_bytes(), 0o644);
    put(&logs_of("checkpoint_2").join("plugin-log-3.json"), log(&[SEEN, ADDED_THINKING, TOOK, ADDED_THINKING]).as_bytes(), 0o644);
    put(&run.join("checkpoint_3").join("agent").join("stdout.jsonl"), b"{}\n", 0o644);
    let gathered = |where_: &Path, side: &str, setup: &str, status: &str| python(&gather, &[where_.to_str().unwrap(), side, setup, status], None);
    // (deep and deep-thinking: what the logs show of the edits said too; the others as before)
    let cleared = "plugin logs saved: 3\nthe main chat's clearing edit: added to 3 requests, refused by the API 0 times\n";
    // (deep-thinking: "taken" said for what it is, the API's answer without a refusal; that any
    // thinking was cleared is not seen, and the log says so)
    let thought = "the main chat's old-thinking edit: taken by the API in 1 runs of Claude Code, refused 0 times\n(taken: the API answered without refusing it; how many thinking turns it cleared is not seen, so this run does not show that any old thinking was cleared: Claude Code streams the answer, a plugin gets a streamed answer without its body, and Claude Code keeps the API's own count of what it cleared only for an edit Claude Code made itself)\n";
    for (side, setup, said) in [("fewer", "deep", cleared.to_string()), ("fewer", "deep-thinking", format!("{cleared}{thought}")), ("fewer", "default", "plugin logs saved: 3\n".to_string()), ("fewer", "cli", "plugin logs saved: 3\n".to_string()), ("alone", "deep-thinking", "plugin logs saved: 3\n".to_string())] {
        let o = gathered(&out, side, setup, "0");
        assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(0), said, String::new()), "{side} {setup}");
    }
    assert_eq!(names(&out.join("plugin-log")), ["checkpoint_1-plugin-log-1.json", "checkpoint_2-plugin-log-2.json", "checkpoint_2-plugin-log-3.json"]);
    assert_eq!(fs::read_to_string(out.join("plugin-log").join("checkpoint_2-plugin-log-3.json")).unwrap(), log(&[SEEN, ADDED_THINKING, TOOK, ADDED_THINKING]));
    // what a deep run's logs must show, each checkpoint's log in turn: then whether deep and
    // deep-thinking go through (a file that is not a plugin's log shows nothing)
    let cases: [(&str, Vec<String>, bool, bool); 6] = [
        ("seen", vec![log(&[SEEN])], false, false),
        ("refused", vec![log(&[SEEN, ADDED, REFUSED]), log(&[ADDED])], false, false),
        ("cleared", vec![log(&[ADDED])], true, false),
        ("thinking-refused", vec![log(&[ADDED_THINKING, THINKING_REFUSED, ADDED]), log(&[ADDED_THINKING, TOOK])], true, false),
        ("thinking", vec![log(&[SEEN]), log(&[ADDED_THINKING, TOOK])], true, true),
        ("not-a-log", vec!["not json".to_string(), "{\"what\": 1}".to_string(), "7".to_string(), format!("[1, \"{ADDED}\"]")], false, false),
    ];
    for (name, logs, deep_ok, thinking_ok) in cases {
        let at = base.join(format!("case-{name}")).join("out");
        for (i, l) in logs.iter().enumerate() {
            let folder = at.join("outputs").join("x").join("circuit_eval").join(format!("checkpoint_{}", i + 1)).join("agent").join("workspace").join("projects").join("-workspace").join("fewer-plugin-log");
            put(&folder.join("plugin-log-1.json"), l.as_bytes(), 0o644);
        }
        let saved = format!("plugin logs saved: {}\n", logs.len());
        let thinking_said = if deep_ok { "no old-thinking edit the API took" } else { "show no clearing of the main chat" };
        for (setup, ok, said) in [("deep", deep_ok, "show no clearing of the main chat"), ("deep-thinking", deep_ok && thinking_ok, thinking_said)] {
            let o = gathered(&at, "fewer", setup, "0");
            assert_eq!(o.status.code(), Some(if ok { 0 } else { 1 }), "{name} {setup}: {}", text(&o.stderr));
            assert_eq!(text(&o.stderr).contains(said), !ok, "{name} {setup}: {}", text(&o.stderr));
            assert!(text(&o.stdout).starts_with(&format!("{saved}the main chat's clearing edit: added to ")), "{name} {setup}: {}", text(&o.stdout));
            // (a run that failed by itself: the same said, not judged)
            let o = gathered(&at, "fewer", setup, "1");
            assert_eq!((o.status.code(), text(&o.stderr)), (Some(0), String::new()), "{name} {setup}");
        }
        // the default and cli setups and Claude Code alone: not judged, nothing more said
        for (side, setup) in [("fewer", "default"), ("fewer", "cli"), ("alone", "deep"), ("alone", "deep-thinking")] {
            let o = gathered(&at, side, setup, "0");
            assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(0), saved.clone(), String::new()), "{name} {side} {setup}");
        }
    }
    // no log anywhere: a deep run that went through fails (nothing shows deep mode was on); a
    // run that failed by itself, the default setup and Claude Code alone are not judged by it
    let none = base.join("none").join("out");
    put(&none.join("outputs").join("x").join("circuit_eval").join("checkpoint_1").join("agent").join("stdout.jsonl"), b"{}\n", 0o644);
    for (side, setup, status, code) in [("fewer", "deep", "0", 1), ("fewer", "deep-thinking", "0", 1), ("fewer", "deep", "1", 0), ("fewer", "deep-thinking", "1", 0), ("fewer", "default", "0", 0), ("fewer", "cli", "0", 0), ("alone", "deep", "0", 0)] {
        let o = gathered(&none, side, setup, status);
        assert_eq!((o.status.code(), text(&o.stdout)), (Some(code), "plugin logs saved: 0\n".to_string()), "{side} {setup} {status}");
        assert_eq!(text(&o.stderr).contains("nothing shows that deep mode was on"), code == 1, "{side} {setup} {status}");
    }
    assert!(!none.join("plugin-log").exists());

    // the workflow's clean step: the login cut out of every file of the results, as text or as
    // bytes; a link that points outside them taken away (the upload would follow it)
    let twice = format!("the end of the log: {LOGIN} and {LOGIN}\n");
    put(&out.join("run.log"), twice.as_bytes(), 0o644);
    put(&out.join("run.txt"), b"side: fewer\n", 0o644);
    put(&out.join("bytes.bin"), &[&[0u8, 255][..], LOGIN.as_bytes(), &[254u8, 0][..]].concat(), 0o644);
    put(&run.join("checkpoint_3").join("agent").join("stdout.jsonl"), format!("{{\"env\":\"CLAUDE_CODE_OAUTH_TOKEN={LOGIN}\"}}\n").as_bytes(), 0o644);
    let outside = base.join("outside.txt");
    put(&outside, format!("not a result: {LOGIN}\n").as_bytes(), 0o644);
    put(&base.join("outside").join("file"), b"x", 0o644);
    std::os::unix::fs::symlink(&outside, out.join("link-out")).unwrap();
    std::os::unix::fs::symlink(base.join("outside"), out.join("link-folder-out")).unwrap();
    std::os::unix::fs::symlink(out.join("run.txt"), out.join("link-in")).unwrap();
    std::os::unix::fs::symlink(out.join("nothing-here"), out.join("link-to-nothing")).unwrap();
    let o = python(&clean, &[out.to_str().unwrap()], Some(LOGIN));
    let said = text(&o.stdout);
    assert!(o.status.success(), "{}", text(&o.stderr));
    // (the step's words are skillsbench.yml's since the login can be a key too: "the login")
    assert!(said.contains("::warning::the login was in 3 of the results' files") && said.contains("::warning::2 of the results' files could not be checked") && !said.contains(LOGIN) && !text(&o.stderr).contains(LOGIN), "{said}");
    assert_eq!(fs::read_to_string(out.join("run.log")).unwrap(), "the end of the log: (the login) and (the login)\n");
    assert_eq!(fs::read(out.join("bytes.bin")).unwrap(), [&[0u8, 255][..], &b"(the login)"[..], &[254u8, 0][..]].concat());
    assert_eq!(fs::read_to_string(run.join("checkpoint_3").join("agent").join("stdout.jsonl")).unwrap(), "{\"env\":\"CLAUDE_CODE_OAUTH_TOKEN=(the login)\"}\n");
    assert_eq!(names(&out), ["bytes.bin", "link-in", "link-to-nothing", "outputs", "plugin-log", "run.log", "run.txt"]);
    // (what the links pointed at outside is as it was, and so is a file without the login)
    assert!(fs::read_to_string(&outside).unwrap().contains(LOGIN) && base.join("outside").join("file").exists());
    assert_eq!(fs::read_to_string(out.join("plugin-log").join("checkpoint_1-plugin-log-1.json")).unwrap(), log(&[SEEN]));
    // a second pass finds nothing left; no results folder at all (run.sh never started) and no
    // login set both pass
    for (folder, login) in [(out.clone(), Some(LOGIN)), (base.join("no-such-folder"), Some(LOGIN)), (out.clone(), None)] {
        let o = python(&clean, &[folder.to_str().unwrap()], login);
        assert!(o.status.success() && !text(&o.stdout).contains("::warning::"), "{}: {} {}", folder.display(), text(&o.stdout), text(&o.stderr));
    }
    let _ = fs::remove_dir_all(&base);
}
