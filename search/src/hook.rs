//! Claude Code hooks: the tool doing the work by itself. Each reads the hook's JSON on
//! stdin and prints JSON for Claude Code, or nothing; on any trouble it prints nothing and exits
//! 0, so Claude Code goes on as without it.
//!
//! - `fewer hook post-bash` (PostToolUse, matcher Bash): after a command has run, as it
//!   always runs (the user's own approvals untouched: nothing here decides whether a command
//!   runs). Only a command that succeeds: for one that fails Claude Code calls PostToolUseFailure,
//!   which cannot replace the output, so failing runs are shortened by
//!   `fewer run --short` instead. A long output (over 40 lines or 4,000 bytes) is saved as a run of the project, its
//!   secrets hidden, and replaced for Claude by `run --short`'s view (`updatedToolOutput`: the
//!   tool's own result with its stdout replaced, its other fields as they were). A short output
//!   is left alone. So is an output the command's own filter cut (`| grep`, `| sed`, `| head`),
//!   unless a build, test, lint or install run's is still long after a `| tail`: then the view
//!   names that filter (cut_down; `short_filtered = off` leaves it whole).
//! - `fewer hook start` (SessionStart): the start card (history with no input) added to
//!   a new, resumed, cleared or compacted session (`additionalContext`); nothing in a folder
//!   with no memory. It also starts, in the background, the save of Claude Code's chats and,
//!   when Fewer's Claude Code plugin is installed, at most every 10 minutes a new count of the
//!   line the plugin shows above the prompt (tokens::refresh_line); it waits for neither. It notes
//!   the rules on Claude Code's command line for the session's commands, which Claude Code's
//!   sandbox keeps from reading it (web::note_session_line), and in WSL the Windows host's policy
//!   as reg.exe gives it (perms::note_windows_policy). An agent's own compaction (a helper's or a
//!   workflow's agent: the input's `agent_id`) gets nothing and starts nothing: the carry-over and
//!   the card are the main chat's.
//! - `fewer hook precompact` (PreCompact): when fewer saves
//!   Claude Code's sessions (`sessions = on`), it asks for a short summary (Claude Code adds a
//!   PreCompact hook's output to its summary's instructions): the whole session is kept by fewer,
//!   and the card after the compaction gives back its commands, edits and last errors exactly.
//!   When sessions are not saved it prints nothing, and the summary is Claude Code's own; for an
//!   agent's own compaction too (the card after it is the main chat's alone).
//! - `fewer hook ahead` (UserPromptSubmit): read-ahead (ahead.rs), what the message names read
//!   and run before Claude's first reply (`additionalContext`); nothing when it names nothing. In
//!   WSL it also asks reg.exe again when the answer noted is 30 minutes old, or a minute old when
//!   reg.exe gave none (perms::note_windows_policy).
//! - `fewer hook subagent-start` (SubagentStart): a helper of Claude Code's own kinds (Explore,
//!   general-purpose, Plan, a plugin's or a workflow's agents with no type of ours) gets fewer's few
//!   tool lines (`additionalContext`, AGENT_LINES); fewer's own agents, whose files carry the rules,
//!   get nothing.
//! - `fewer hook agent-size` (PostToolUse, every tool): a helper's handoff. Claude Code does not
//!   compact a helper's chat while it works (2.1.332), and every step re-reads all of it; past
//!   its handoff point (HANDOFF_AT tokens, or HANDOFF_ROOM past its own start where that is more;
//!   `handoff_at` in fewer's config: a number of tokens for every helper, or off), once, the
//!   helper is asked to end its job with a handoff note that tells the main chat to start a fresh
//!   helper with it. Only a helper the main chat started; outside one it ends at once.
//! - `fewer hook agent-done` (PostToolUse, the Agent tool): a helper's result that is a handoff
//!   (its first line) gets fewer's own note to the main chat: start the fresh helper. Any other
//!   result, only with `short_report = on` in fewer's config (1.3, off unless set): the helper's
//!   notes on files are kept in fewer's store and the main chat gets the result without them,
//!   with the command that prints them (`updatedToolOutput`: the tool's own result with its text
//!   replaced, its other fields as they were; remember.rs short_reply). Only with `learn = on`
//!   (1.3, off unless set): the python3 programs the helper ran with success are kept in fewer's
//!   store, whatever its result, and nothing is said; `fewer hook agent-job` offers them, a line
//!   each, to the next helper of the same kind of job (learn.rs).
//! - `fewer hook web-short` (run by Fewer's Claude Code plugin, no hook of the settings): a long
//!   WebFetch or WebSearch answer in short, the whole kept in the store (web::web_short).

use std::ffi::OsString;
use std::io::Read;

use crate::json::{self, Json};

/// The most of a hook's input read.
const INPUT_MAX: u64 = 256 << 20;
/// An output this small is left as it is (run --short shows it whole too).
const WHOLE_LINES: usize = 40;
const WHOLE_BYTES: usize = 4_000;

pub fn cmd_hook(args: Vec<OsString>) -> i32 {
    let which = args.first().and_then(|a| a.to_str()).unwrap_or("");
    let mut input = Vec::new();
    if which == "subagent-start" {
        // (read for a while only: a hook that waited on a stdin left open would hold up every
        // helper's start; without its input the lines are given anyway)
        input = input_within(std::time::Duration::from_secs(STDIN_SECS));
    } else if std::io::stdin().take(INPUT_MAX).read_to_end(&mut input).is_err() {
        return 0;
    }
    let out = match which {
        "post-bash" => post_bash(&input),
        "subagent-start" => subagent_start(&input),
        "agent-size" => agent_size(&input),
        "agent-done" => agent_done(&input),
        "agent-job" => agent_job(&input),
        "web-short" => crate::web::web_short(&input),
        "start" => start(&input),
        "precompact" => precompact(&input),
        "ahead" => ahead(&input),
        "end" => end(&input),
        // (read-ahead's next parts: the whole of a long file the message names, ahead.rs MORE)
        w if w.strip_prefix("ahead-").and_then(|k| k.parse::<usize>().ok()).is_some_and(|k| (2..=crate::ahead::MORE + 1).contains(&k)) => {
            ahead_more(&input, w["ahead-".len()..].parse().unwrap_or(0))
        }
        _ => {
            eprintln!("usage: fewer hook post-bash|start|precompact|ahead|ahead-2..ahead-5|end|subagent-start|agent-size|agent-done|agent-job|web-short  (the hook's JSON on stdin)");
            return 2;
        }
    };
    if let Some(o) = out {
        println!("{o}");
    }
    0
}

/// The hook's input, and its folder made the current one (the project is the folder's).
fn input(b: &[u8]) -> Option<Json> {
    let j = json::parse(b).ok()?;
    if let Some(cwd) = j.get("cwd").and_then(Json::str) {
        std::env::set_current_dir(cwd).ok()?;
    }
    Some(j)
}

/// PostToolUse on Bash: a long output saved and replaced by its short view.
fn post_bash(b: &[u8]) -> Option<String> {
    let j = input(b)?;
    if j.get("tool_name").and_then(Json::str) != Some("Bash") {
        return None;
    }
    // (decided on the command as it was written; its secrets hidden before it is saved or
    // shown, as the output's are: a marker would read as the program's name)
    let raw = j.get("tool_input").and_then(|i| i.get("command")).and_then(Json::str)?;
    let Json::Obj(resp) = j.get("tool_response")? else { return None };
    let field = |k: &str| resp.iter().find(|(n, _)| n == k).and_then(|(_, v)| v.str()).unwrap_or("");
    let (stdout, stderr) = (field("stdout"), field("stderr"));
    // (an output past Claude Code's limit (30,000 characters, 2.1.287): its stdout holds only the
    // start, and the whole output is in the file Claude Code names; read from there, so that what
    // is saved and summed up is all of it, not its first 30,000 characters)
    let whole = persisted(field("persistedOutputPath"));
    let mut text = whole.unwrap_or_else(|| stdout.to_string());
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(stderr);
    }
    // (a test or build run and then fewer reading files, in one call, as Claude may chain them
    // to save a step: the run's part shortened, the files' view kept whole after it)
    let (text, reads) = match run_then_reads(raw, &text) {
        Some((run, reads)) => (run.to_string(), Some(reads.to_string())),
        None => (text, None),
    };
    if text.lines().count() <= WHOLE_LINES && text.len() <= WHOLE_BYTES {
        return None;
    }
    // (a run's output still long after the command's own `| tail`: the short view too, which
    // names the tail, unless `short_filtered = off` in Fewer's config: cut_down)
    let mut cut = None;
    if reads.is_none() && !worth_shortening(raw, text.as_bytes()) {
        let on = || crate::store::home().ok().is_none_or(|h| crate::config::get(&crate::config::read(&h), "short_filtered") != Some("off"));
        cut = Some(cut_down(raw, text.as_bytes()).filter(|_| on())?);
    }
    let extras = crate::secrets::store_extras();
    let command = crate::secrets::hide_str(raw, &extras);
    let cut = cut.map(|c| crate::short::Cut { filter: crate::secrets::hide_str(&c.filter, &extras) });
    // (an exit code, when the tool's result gives one)
    let exit = ["exitCode", "exit_code", "returnCode"].iter().find_map(|k| resp.iter().find(|(n, _)| n == k).and_then(|(_, v)| v.int()));
    let argv = vec![OsString::from("sh"), OsString::from("-c"), OsString::from(&command)];
    let (id, saved) = crate::run::save_output(&argv, text.as_bytes(), exit).ok()??;
    let status = match exit {
        Some(0) => "exit 0".to_string(),
        Some(e) => format!("exit {e}"),
        None => "done".to_string(),
    };
    let now = crate::times::now_ms();
    let tags = crate::catalog::Tags { name: command.clone(), file_ms: Some(now), zone: None, arrivals: None, errs: Vec::new(), files: Vec::new() };
    let mut view = crate::short::view_cut(&command, &format!("r{id}"), &status, None, &saved, &tags, now, cut.as_ref());
    if let Some(reads) = reads {
        if !view.ends_with('\n') {
            view.push('\n');
        }
        view.push_str(&reads);
    }
    // the tool's own result, its stdout the view and its stderr empty (the view holds both)
    let mut out = resp.clone();
    for (k, v) in out.iter_mut() {
        match k.as_str() {
            "stdout" => *v = Json::Str(view.clone()),
            "stderr" => *v = Json::Str(String::new()),
            _ => {}
        }
    }
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "PostToolUse".into()), ("updatedToolOutput", Json::Obj(out))]))]).to_string())
}

/// Programs whose output is a run's: any use of them builds, tests, lints or installs.
const RUNNERS: [&str; 44] = [
    "make", "gmake", "ninja", "cmake", "ctest", "meson", "pytest", "py.test", "tox", "nox", "jest", "vitest", "mocha", "tsc", "eslint", "ruff", "mypy", "pylint",
    "flake8", "rubocop", "rspec", "phpunit", "xcodebuild", "gradle", "gradlew", "mvn", "mvnw", "sbt", "ant", "rake", "bazel", "bazelisk", "playwright", "cypress",
    "journalctl", "ansible-playbook", "shellcheck", "golangci-lint", "swiftlint", "ktlint", "hadolint", "tflint", "docker-compose", "nextest",
];

/// Programs whose output is a run's with these subcommands (the first word not a flag).
const RUN_WITH: [(&[&str], &[&str]); 18] = [
    (&["cargo"], &["test", "build", "check", "clippy", "bench", "nextest", "install", "doc", "fmt", "update", "fetch"]),
    (&["npm", "pnpm", "yarn", "bun"], &["test", "t", "run", "run-script", "install", "i", "ci", "build", "lint", "add", "audit"]),
    (&["npx", "bunx", "pnpx"], &["jest", "vitest", "tsc", "eslint", "playwright", "prettier", "mocha", "cypress", "next", "vite", "webpack", "turbo", "nx"]),
    (&["go"], &["test", "build", "vet", "install", "generate", "mod"]),
    (&["swift"], &["build", "test"]),
    (&["dotnet"], &["build", "test", "restore", "publish"]),
    (&["mix"], &["test", "compile", "deps.get"]),
    (&["zig"], &["build", "test"]),
    (&["deno"], &["test", "lint", "check"]),
    (&["pip", "pip3", "uv", "poetry", "pipenv", "conda", "mamba"], &["install", "sync", "lock", "add", "update", "create"]),
    (&["python", "python3"], &["pytest", "unittest", "pip", "tox", "mypy", "ruff", "pylint", "flake8", "build", "compileall"]),
    (&["brew"], &["install", "upgrade", "update", "reinstall", "bundle"]),
    (&["apt", "apt-get", "dnf", "yum", "apk"], &["install", "update", "upgrade", "add"]),
    (&["docker", "podman"], &["build", "compose", "logs", "pull", "push", "buildx"]),
    (&["kubectl"], &["logs", "apply", "rollout"]),
    (&["terraform", "tofu"], &["plan", "apply", "init", "validate", "destroy"]),
    (&["helm", "bundle", "composer"], &["install", "upgrade", "lint", "update", "exec", "test"]),
    (&["stack", "cabal", "flutter", "dart", "lein", "rebar3"], &["build", "test", "install", "analyze", "pub", "compile"]),
];

/// Programs that cut an output down: after a `|`, the output is already what was asked for.
const FILTERS: [&str; 16] = ["head", "tail", "grep", "egrep", "rg", "sed", "awk", "cut", "sort", "uniq", "wc", "jq", "less", "more", "tr", "column"];

/// Words before the program itself: `sudo -E`, `time`, `env A=1`, `timeout 600`, `nice`.
const WRAPPERS: [&str; 7] = ["sudo", "time", "env", "nice", "nohup", "command", "exec"];

/// The command's pipelines, each a list of stages, each its words: quotes and backslashes are
/// read as the shell reads them; `;`, `&&`, `||`, `&` and new lines end a pipeline, `|` a stage.
pub(crate) fn pipelines(command: &str) -> Vec<Vec<Vec<String>>> {
    let (mut all, mut pipe, mut stage, mut word) = (Vec::new(), Vec::new(), Vec::new(), String::new());
    let mut quoted = false; // (a word started, even an empty one: '')
    let mut cs = command.chars().peekable();
    let end_word = |stage: &mut Vec<String>, word: &mut String, quoted: &mut bool| {
        if !word.is_empty() || *quoted {
            stage.push(std::mem::take(word));
        }
        *quoted = false;
    };
    while let Some(c) = cs.next() {
        match c {
            '\'' => {
                quoted = true;
                for d in cs.by_ref() {
                    if d == '\'' {
                        break;
                    }
                    word.push(d);
                }
            }
            '"' => {
                quoted = true;
                while let Some(d) = cs.next() {
                    match d {
                        '"' => break,
                        '\\' => word.extend(cs.next()),
                        _ => word.push(d),
                    }
                }
            }
            '\\' => word.extend(cs.next()),
            ' ' | '\t' => end_word(&mut stage, &mut word, &mut quoted),
            // `2>&1` and `&>`: a redirection, not the end of a pipeline
            '&' if word.ends_with('>') || cs.peek() == Some(&'>') => word.push(c),
            '|' | ';' | '&' | '\n' => {
                end_word(&mut stage, &mut word, &mut quoted);
                let twice = (c == '|' || c == '&') && cs.peek() == Some(&c);
                if twice {
                    cs.next();
                }
                pipe.push(std::mem::take(&mut stage));
                if c != '|' || twice {
                    all.push(std::mem::take(&mut pipe));
                }
            }
            _ => word.push(c),
        }
    }
    end_word(&mut stage, &mut word, &mut quoted);
    pipe.push(stage);
    all.push(pipe);
    for p in &mut all {
        p.retain(|s| !s.is_empty());
    }
    all.retain(|p| !p.is_empty());
    all
}

/// A stage's program (its file name) and the words after it, past `A=1` settings and wrappers.
pub(crate) fn program(stage: &[String]) -> Option<(&str, &[String])> {
    let mut i = 0;
    while i < stage.len() {
        let w = stage[i].as_str();
        let name = w.rsplit('/').next().unwrap_or(w);
        let setting = w.split_once('=').is_some_and(|(k, _)| !k.is_empty() && k.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'));
        if setting || w.starts_with('-') && i > 0 || WRAPPERS.contains(&name) {
            i += 1;
        } else if name == "timeout" {
            i += 2;
        } else {
            return Some((name, &stage[i + 1..]));
        }
    }
    None
}

/// Whether a stage runs a build, test, lint or install.
fn runs(stage: &[String]) -> bool {
    let Some((prog, rest)) = program(stage) else { return false };
    let prog = prog.strip_suffix(".exe").unwrap_or(prog);
    if RUNNERS.contains(&prog) {
        return true;
    }
    // the subcommand: the first word not a flag (`cargo +nightly test`, `npm --prefix x test`
    // reads x as it; good enough), or the module after python's -m
    let sub = if prog.starts_with("python") {
        rest.iter().position(|w| w == "-m").and_then(|i| rest.get(i + 1))
    } else {
        rest.iter().find(|w| !w.starts_with('-') && !w.starts_with('+'))
    };
    let prog = if prog.starts_with("python3.") { "python3" } else { prog };
    sub.is_some_and(|s| RUN_WITH.iter().any(|(ps, subs)| ps.contains(&prog) && subs.contains(&s.as_str())))
}

/// Whether most lines read as a log's: a time near the start (12:34:56) or a level word
/// (INFO, WARN, ERROR, DEBUG, ...) in the first 80 bytes; over the first 400 lines that are
/// not empty, at least 3 in 5.
fn log_like(text: &[u8]) -> bool {
    const LEVELS: [&[u8]; 10] = [b"INFO", b"WARN", b"WARNING", b"ERROR", b"DEBUG", b"TRACE", b"FATAL", b"CRITICAL", b"NOTICE", b"ERR"];
    let word_at = |l: &[u8], i: usize, w: &[u8]| {
        l[i..].starts_with(w) && (i == 0 || !l[i - 1].is_ascii_alphanumeric()) && l.get(i + w.len()).is_none_or(|c| !c.is_ascii_alphanumeric())
    };
    let (mut seen, mut like) = (0, 0);
    for l in text.split(|&c| c == b'\n').filter(|l| !l.trim_ascii().is_empty()).take(400) {
        seen += 1;
        let head = &l[..l.len().min(80)];
        let time = head.windows(8).take(32).any(|w| w[2] == b':' && w[5] == b':' && [0, 1, 3, 4, 6, 7].iter().all(|&i| w[i].is_ascii_digit()));
        let level = (0..head.len()).any(|i| LEVELS.iter().any(|w| word_at(head, i, w)));
        like += usize::from(time || level);
    }
    seen > 0 && like * 5 >= seen * 3
}

/// The whole output of a Bash call that Claude Code saved to a file of its own (a tool result
/// past its limit: `persistedOutputPath`, in a session's tool-results/ folder), when it can be
/// read as text and is not larger than fewer saves at once.
fn persisted(path: &str) -> Option<String> {
    const MAX: u64 = 1 << 30;
    let p = std::path::Path::new(path);
    if path.is_empty() || !p.is_absolute() || p.parent()?.file_name()? != "tool-results" {
        return None;
    }
    std::fs::metadata(p).ok().filter(|m| m.is_file() && m.len() <= MAX)?;
    let b = std::fs::read(p).ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}

/// Whether a long output is one the short view serves: a build, test, lint or install run (the
/// view keeps its problems, warnings, summary lines and end, and every line stays one call
/// away), or a log. Left whole, as Claude Code shows it: a file, a diff, search results, any
/// output already cut down by a filter after `|` (unless cut_down finds a run's output still
/// long after a tail), fewer's own output, and any command with FEWER_FULL=1 in it.
pub fn worth_shortening(command: &str, text: &[u8]) -> bool {
    worth(&pipelines(command), text)
}

/// A long output the command's own filter had cut already, as `mvn test 2>&1 | tail -100` (in
/// the JetBrains-style trials two Maven logs came whole so, 24,633 and 17,850 characters): the
/// filter it came through, when the short view serves it too. That is when it is still long after
/// the filter (past WHOLE_LINES lines or WHOLE_BYTES bytes, as any output), is a build, test, lint
/// or install run's (runs: a stage of its pipeline is one), and the filter is a `tail`, the last
/// stage of its pipeline and that pipeline's only filter: the end was asked for, which the view
/// keeps anyway. None, the output left whole as before: after a head (the view would show only
/// the first lines of what it asked for); after any other filter (after `| grep X` every line is
/// a match that was asked for, and the view would leave some out; sed, awk, sort, jq and the like
/// give what was asked in a shape of their own); a search's name anywhere in the pipeline
/// (`zgrep`, `xargs grep`, `rg`: search results); a pipeline that starts with a filter, git or
/// diff; no run in the pipeline (a log, a file's or a query's rows, a diff: rows with clock
/// times read as a log's, and the view would hide rows that were asked for); a command with
/// another filtered pipeline or another run in it (the note would not hold for all of its
/// output); fewer's own output; FEWER_FULL=1. post_bash asks it only of an output
/// worth_shortening leaves whole, and never with `short_filtered = off`.
pub(crate) fn cut_down(command: &str, text: &[u8]) -> Option<crate::short::Cut> {
    fn is(stage: &[String], names: &[&str]) -> bool {
        program(stage).is_some_and(|(p, _)| names.contains(&p))
    }
    // (a search's name as any word of a stage: `zgrep`, `xargs grep`, `git grep`, `rg`)
    fn search(stage: &[String]) -> bool {
        stage.iter().any(|w| {
            let w = w.rsplit(['/', '\\']).next().unwrap_or(w);
            let w = w.strip_suffix(".exe").unwrap_or(w);
            w.ends_with("grep") || ["rg", "ag", "ack"].contains(&w)
        })
    }
    let all = pipelines(command);
    if all.iter().flatten().flatten().any(|w| w == "FEWER_FULL=1") || all.iter().flatten().any(|s| is(s, &["fewer", "fewer-pack"])) {
        return None;
    }
    let mut filtered = all.iter().filter(|p| p.iter().skip(1).any(|s| is(s, &FILTERS)));
    let (Some(pipe), None) = (filtered.next(), filtered.next()) else { return None };
    let last = pipe.last()?;
    if !is(last, &["tail"]) || pipe[1..pipe.len() - 1].iter().any(|s| is(s, &FILTERS)) || is(&pipe[0], &FILTERS) || is(&pipe[0], &["git", "diff", "fgrep", "ag", "ack"]) || pipe.iter().any(|s| search(s)) {
        return None;
    }
    let other_run = all.iter().filter(|p| !std::ptr::eq(*p, pipe)).flatten().any(|s| runs(s));
    let long = String::from_utf8_lossy(text).lines().count() > WHOLE_LINES || text.len() > WHOLE_BYTES;
    (long && !other_run && pipe.iter().any(|s| runs(s))).then(|| crate::short::Cut { filter: last.join(" ") })
}

/// worth_shortening, for a command's pipelines.
fn worth(all: &[Vec<Vec<String>>], text: &[u8]) -> bool {
    let words = || all.iter().flatten().flatten();
    if words().any(|w| w == "FEWER_FULL=1") {
        return false;
    }
    if all.iter().flatten().any(|s| program(s).is_some_and(|(p, _)| p == "fewer-pack" || p == "fewer")) {
        return false;
    }
    if all.iter().any(|p| p.iter().skip(1).any(|s| program(s).is_some_and(|(p, _)| FILTERS.contains(&p)))) {
        return false;
    }
    all.iter().flatten().any(|s| runs(s)) || log_like(text)
}

/// A command whose last pipelines are fewer reading files (`fewer read`, `fewer table`) after
/// a build or test run that is worth shortening (`python3 -m pytest 2>&1 || true; fewer read
/// a.py b.py`): its output split where fewer's first file header ("== FILE", a file the read
/// names) starts a line: (the run's part, fewer's part). None for any other command.
pub fn run_then_reads<'a>(command: &str, text: &'a str) -> Option<(&'a str, &'a str)> {
    let all = pipelines(command);
    let is_read = |p: &Vec<Vec<String>>| {
        p.len() == 1 && program(&p[0]).is_some_and(|(prog, rest)| prog == "fewer" && rest.first().is_some_and(|s| s == "read" || s == "table"))
    };
    let k = all.iter().rposition(|p| !is_read(p))? + 1;
    if k >= all.len() {
        return None;
    }
    let (_, rest) = program(&all[k][0])?;
    for f in rest.iter().skip(1).filter(|w| !w.starts_with('-')) {
        let head = format!("== {f}");
        let at = if text.starts_with(&head) { Some(0) } else { text.find(&format!("\n{head}")).map(|i| i + 1) };
        if let Some(i) = at {
            let (run, reads) = text.split_at(i);
            return worth(&all[..k], run.as_bytes()).then_some((run, reads));
        }
    }
    None
}

/// What a compaction is asked to keep when fewer has the whole session.
pub const SHORT_SUMMARY: &str = "Keep this summary short, about 1,500 tokens: the task and what was asked, the decisions made and why, what is done and what is next, and the exact names needed to go on (files, functions, commands, error messages, ids). Leave out file contents and long outputs: fewer keeps this whole session word for word, its card after the compaction gives back the person's last messages, the end of the last reply, the files changed, the commands run (failed or passed) and the last errors exactly, and fewer's history and search tools find anything else.";

/// UserPromptSubmit: read-ahead (ahead.rs), in the message's folder; and when a chat re-reads
/// one of handoff::NUDGE's sizes a reply for the first time, the hint Claude Code shows the
/// person (systemMessage).
fn ahead(b: &[u8]) -> Option<String> {
    let j = input(b)?;
    // (in WSL, the Windows host's policy asked again when the answer noted is 30 minutes old, or a
    // minute old when reg.exe gave none, as Claude Code asks again: for the commands of a session
    // in Claude Code's sandbox, which take the note as it is)
    crate::perms::note_windows_policy(false);
    note_first_mark(&j);
    let out = crate::ahead::ahead(&j);
    let hint = crate::store::home().ok().and_then(|home| {
        let id = j.get("session_id").and_then(Json::str)?;
        let t = j.get("transcript_path").and_then(Json::str)?;
        crate::handoff::nudge(&home, id, std::path::Path::new(t))
    });
    match (out, hint) {
        (out, None) => out,
        (None, Some(h)) => Some(Json::o(vec![("systemMessage", h.into())]).to_string()),
        (Some(o), Some(h)) => {
            let mut v = json::parse(o.as_bytes()).ok()?;
            v.set("systemMessage", h.into());
            Some(v.to_string())
        }
    }
}

/// The plugin's first mark (plugin/hooks/fewer.mjs, firstMark): a message of the main chat that
/// surely asks for a change in the project (ahead::first_mark_of), so that a second request
/// follows the chat's first, is noted for its session (FIRST_MARK_DIR/<session id>, an empty
/// file); any other message takes the note away, so it always says the session's last message.
/// Not with `first_mark = off` in Fewer's config (the note taken away), nor for an agent's own
/// prompt; notes a day old go.
fn note_first_mark(j: &Json) {
    let Some(id) = j.get("session_id").and_then(Json::str).filter(|i| !i.is_empty() && i.len() <= 100 && i.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) else { return };
    let Ok(home) = crate::store::home() else { return };
    let dir = home.join(FIRST_MARK_DIR);
    let off = crate::config::get(&crate::config::read(&home), "first_mark") == Some("off");
    if off || agents_own(j) || !crate::ahead::first_mark_of(j) {
        let _ = std::fs::remove_file(dir.join(id));
        return;
    }
    if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(dir.join(id), "").is_ok() {
        let old = std::time::SystemTime::now().checked_sub(std::time::Duration::from_secs(86_400));
        if let (Ok(rd), Some(old)) = (std::fs::read_dir(&dir), old) {
            for e in rd.filter_map(Result::ok) {
                if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < old) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
}

/// The folder of the first mark's notes in Fewer's store (note_first_mark; the plugin's
/// FIRST_MARK_DIR).
pub const FIRST_MARK_DIR: &str = "first-mark";

/// UserPromptSubmit, read-ahead's part k (2 and on): the whole of a long file the message names
/// (ahead.rs MORE), in the message's folder.
fn ahead_more(b: &[u8], k: usize) -> Option<String> {
    crate::ahead::ahead_more(&input(b)?, k)
}

/// SessionEnd: the chat that ended noted for its project (handoff.rs), so the card after a /clear
/// carries over that chat, not another one running in the same folder. Prints nothing.
fn end(b: &[u8]) -> Option<String> {
    let j = input(b)?;
    let t = j.get("transcript_path").and_then(Json::str)?;
    let home = crate::store::home().ok()?;
    let root = crate::store::project_root(&std::env::current_dir().ok()?);
    crate::handoff::note_end(&home, &crate::store::pid_for(&home, &root).0, t, j.get("reason").and_then(Json::str).unwrap_or(""));
    None
}

/// PreCompact: the short summary's instructions, when fewer saves the sessions. Not for an
/// agent's own compaction (agents_own): they promise the card after it, which is the main chat's.
fn precompact(b: &[u8]) -> Option<String> {
    if agents_own(&json::parse(b).ok()?) {
        return None;
    }
    input(b)?;
    let home = crate::store::home().ok()?;
    let cfg = crate::config::read(&home);
    // (saved only when sessions are on for Claude Code and its folder is known: saved now, in the
    // background)
    let on = crate::sessions::agents_on(&cfg, &mut Vec::new()).contains(&"claude") && crate::sessions::Places::from_env().claude.is_ok();
    if on {
        let _ = crate::sessions::sync_detached();
    }
    on.then(|| SHORT_SUMMARY.to_string())
}

/// Where each session started, by its id (store/sessions-where/<id>): Claude Code reads a
/// project's settings in the folder a session starts in, and tells the commands it runs only the
/// session's id (CLAUDE_CODE_SESSION_ID), so `web`'s helper finds the session's own rules and hooks here.
pub fn note_session_folder(j: &Json) {
    let Some(id) = j.get("session_id").and_then(Json::str).filter(|i| !i.is_empty() && i.len() <= 100 && i.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) else { return };
    // (the project's folder Claude Code gives its hooks, else the session's folder)
    let Some(folder) = std::env::var("CLAUDE_PROJECT_DIR").ok().filter(|d| !d.is_empty()).or_else(|| j.get("cwd").and_then(Json::str).map(str::to_string)) else { return };
    let Ok(home) = crate::store::home() else { return };
    let dir = home.join("sessions-where");
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(dir.join(id), folder);
        // (sessions noted more than 30 days ago: gone)
        let old = std::time::SystemTime::now().checked_sub(std::time::Duration::from_secs(SESSIONS_KEPT_DAYS * 86_400));
        if let (Ok(rd), Some(old)) = (std::fs::read_dir(&dir), old) {
            for e in rd.filter_map(Result::ok) {
                if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < old) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }
}

/// How long a session's folder stays noted (days).
const SESSIONS_KEPT_DAYS: u64 = 30;

/// Whether a hook's input is of an agent's own chat, not the main chat's: Claude Code (2.1.332)
/// gives `agent_id` to the hooks it runs for a helper or a workflow's agent, PreCompact and
/// SessionStart (source compact) at the agent's own compaction among them; the main chat's input
/// has none, even when it was started with --agent (whose agent_type it gives).
fn agents_own(j: &Json) -> bool {
    j.get("agent_id").and_then(Json::str).is_some_and(|id| !id.is_empty())
}

/// Whether a SessionStart's input is of an agent's own compaction (agents_own): the start hook
/// gives it nothing. Claude Code's summary of the agent's own chat keeps its job; the carry-over
/// (from the main chat's file, its transcript_path) and the start card are the main chat's.
fn agents_compaction(j: &Json) -> bool {
    agents_own(j) && j.get("source").and_then(Json::str) == Some("compact")
}

/// SessionStart: the start card as context for the new session; nothing for an agent's own
/// compaction (agents_compaction).
fn start(b: &[u8]) -> Option<String> {
    if agents_compaction(&json::parse(b).ok()?) {
        return None;
    }
    let j = input(b)?;
    note_session_folder(&j);
    // (the rules on the session's command line, for its commands that cannot read it: a hook runs
    // outside Claude Code's sandbox, its commands inside; in WSL, the Windows host's policy as
    // reg.exe gives it, asked as the session starts, as Claude Code asks it)
    crate::web::note_session_line(&j);
    crate::perms::note_windows_policy(true);
    // (Claude Code's chats saved in the background when sessions are on: the last session's whole
    // chat, for the token card and this card)
    if let Ok(home) = crate::store::home() {
        if crate::sessions::agents_on(&crate::config::read(&home), &mut Vec::new()).contains(&"claude") {
            let _ = crate::sessions::sync_detached();
        }
        // (the line Fewer's plugin shows above the prompt, when the plugin is installed: counted
        // again in the background at most every 10 minutes, after that save; never waited for)
        crate::tokens::refresh_line(&home);
    }
    let ctx = crate::tools::Ctx::new();
    // (after a compaction or a /clear: the handoff from the chat before, first)
    let handoff = crate::store::home().ok().and_then(|home| {
        let now = j.get("transcript_path").and_then(Json::str).unwrap_or("");
        let (path, what) = match j.get("source").and_then(Json::str) {
            Some("compact") if !now.is_empty() => (std::path::PathBuf::from(now), "the chat before this compaction"),
            Some("clear") => {
                let root = crate::store::project_root(&std::env::current_dir().ok()?);
                (crate::handoff::noted(&home, &crate::store::pid_for(&home, &root).0, now)?, "your chat before /clear")
            }
            _ => return None,
        };
        crate::handoff::card(&crate::handoff::tail_for_card(&path, &home)?, what, &std::env::current_dir().ok()?)
    });
    let card = match crate::tools::call(&ctx, "history", &Json::Obj(Vec::new()), &std::sync::atomic::AtomicBool::new(false)) {
        Ok((card, false)) => Some(card),
        _ => None,
    };
    let mut context = handoff.map(|h| h + "\n").unwrap_or_default();
    if let Some(card) = card {
        context.push_str(&format!("fewer's start card (this project's memory; history, search, outline and the other fewer tools give more):\n{card}"));
    }
    // (the folder at a glance, so that a chat's first step is the work, not an `ls`)
    if let Ok(cwd) = std::env::current_dir() {
        let python = python_wanted(&cwd).then(python_version).flatten();
        if let Some(glance) = folder_glance(&cwd, python.as_deref()) {
            if !context.is_empty() && !context.ends_with('\n') {
                context.push('\n');
            }
            context.push_str(&glance);
        }
    }
    // (a session a program drives, as the VS Code extension and the Agent SDK start Claude Code:
    // `fewer web` refuses there, so the chat hears it once here, not from a refused call)
    let line = crate::web::program_drives().then(|| web_line(&crate::savers::me()));
    start_output(context, line.as_deref())
}

/// The line a session a program drives gets at its start (`me`: how the rules name fewer).
fn web_line(me: &str) -> String {
    format!("Here `{me} web` cannot run (a program drives this session and answers its own permission questions): for the web use WebFetch and WebSearch directly.")
}

/// SessionStart's output: the context, cut to START_ROOM, then the line if there is one (never
/// cut; alone when the context is empty). With no line, the bytes the start gave before the line
/// was written. None when there is nothing to give.
fn start_output(mut context: String, line: Option<&str>) -> Option<String> {
    // (Claude Code files a context of 10,000 characters or more away, in place of showing it)
    if context.chars().count() > START_ROOM {
        context = context.chars().take(START_ROOM - 40).collect::<String>() + "\n… (more: fewer history)";
    }
    if let Some(line) = line {
        if !context.is_empty() && !context.ends_with('\n') {
            context.push('\n');
        }
        context.push_str(line);
    }
    if context.is_empty() {
        return None;
    }
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "SessionStart".into()), ("additionalContext", context.into())]))]).to_string())
}

/// The most of the start's context (characters): Claude Code shows a hook's context up to 10,000.
const START_ROOM: usize = 9_000;

/// The most entries of the folder named at the start.
const GLANCE_ENTRIES: usize = 30;

/// The folder at a glance, for the start (1.2.16): its entries (folders first, then files with
/// their sizes; hidden ones and .git left out; at most GLANCE_ENTRIES, then how many more), and
/// Python's version when `python` gives it. A chat's first step was most often an `ls` (bench
/// SlopCodeBench, 2026-12-03: `ls -a && python3 --version` began a stage of 25-30K tokens). None
/// when the folder cannot be read.
fn folder_glance(dir: &std::path::Path, python: Option<&str>) -> Option<String> {
    let mut dirs: Vec<String> = Vec::new();
    let mut files: Vec<(String, u64)> = Vec::new();
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        match e.metadata() {
            Ok(m) if m.is_dir() => dirs.push(format!("{name}/")),
            Ok(m) => files.push((name, m.len())),
            Err(_) => {}
        }
    }
    dirs.sort();
    files.sort();
    let size = |n: u64| if n < 1_000 { format!("{n} B") } else if n < 1_000_000 { format!("{:.1} KB", n as f64 / 1_000.0) } else { format!("{:.1} MB", n as f64 / 1_000_000.0) };
    let all: Vec<String> = dirs.into_iter().chain(files.into_iter().map(|(n, s)| format!("{n} {}", size(s)))).collect();
    let python = python.map(|v| format!("; {v}")).unwrap_or_default();
    if all.is_empty() {
        return Some(format!("this folder: empty{python}"));
    }
    let more = all.len().saturating_sub(GLANCE_ENTRIES);
    let shown = all.iter().take(GLANCE_ENTRIES).cloned().collect::<Vec<_>>().join(", ");
    let more = if more > 0 { format!(", and {more} more") } else { String::new() };
    Some(format!("this folder ({} entries): {shown}{more}{python}", all.len()))
}

/// Whether the folder is one where Python's version helps: empty, or with Python in it.
fn python_wanted(dir: &std::path::Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    let names: Vec<String> = rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect();
    names.is_empty() || names.iter().any(|n| n.ends_with(".py") || n == "requirements.txt" || n == "pyproject.toml" || n == "setup.py")
}

/// `python3 --version`'s answer ("Python 3.12.12"), None when there is no python3.
fn python_version() -> Option<String> {
    let out = std::process::Command::new("python3").arg("--version").stdin(std::process::Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(if out.stdout.is_empty() { &out.stderr } else { &out.stdout }).trim().to_string();
    (out.status.success() && text.starts_with("Python ")).then_some(text)
}

/// How long `subagent-start` waits for its input (seconds).
const STDIN_SECS: u64 = 3;

/// Standard input, read for at most `wait`: what came by then (nothing when it came too late).
fn input_within(wait: std::time::Duration) -> Vec<u8> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = std::io::stdin().take(INPUT_MAX).read_to_end(&mut v);
        let _ = tx.send(v);
    });
    rx.recv_timeout(wait).unwrap_or_default()
}

/// Whether an agent type is one of fewer's own (its file carries fewer's rules): by its name, or a
/// plugin's name for it (`plugin:fewer-worker`).
fn ours(kind: &str) -> bool {
    [crate::savers::WORKER_AGENT, crate::savers::LEAN_AGENT, crate::savers::WORKFLOW_AGENT, crate::savers::FLOW_AGENT].iter().any(|a| kind == *a || kind.ends_with(&format!(":{a}")))
}

/// fewer's few tool lines for a helper of Claude Code's own kinds: every step of it re-reads
/// them, so they stay short (under 600 characters).
pub fn agent_lines(c: &str) -> String {
    // (with Bash only: a helper with no Bash in its tools would spend a step trying)
    format!(
        "fewer is on here. With Bash: read with one `{c} read FILE...`; when its output lists commands to send together, send them all in one message; \
run a test or build as the command itself ending in ` 2>&1 || true` (a long output comes back short, all of it saved: `{c} tool lines` reads more). \
Report only the facts found, briefly."
    )
}

/// `fewer hook subagent-start`: fewer's tool lines for a helper not of fewer's own kinds.
fn subagent_start(b: &[u8]) -> Option<String> {
    let kind = json::parse(b).ok().and_then(|j| j.get("agent_type").and_then(Json::str).map(str::to_string)).unwrap_or_default();
    if ours(&kind) {
        return None;
    }
    let lines = agent_lines(&crate::savers::me());
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "SubagentStart".into()), ("additionalContext", lines.into())]))]).to_string())
}

/// A helper's chat size (tokens) past which it is asked for a handoff, where its own start does
/// not move the point (handoff_rule): each step re-reads the whole chat, and one person's workflow
/// agents read a median of 219K a step over 62 steps. 100,000 before 1.3: one long helper (bench
/// task A2, twice each, all 12 facts found in every run) read 1.63M and 1.80M tokens at 60K
/// ($2.21, $2.07) against 2.52M and 2.50M at 100K ($2.09 twice).
const HANDOFF_AT: u64 = 60_000;

/// The room a helper has past its own start before its handoff, where that is more than
/// HANDOFF_AT (tokens): a helper that starts big (many tools, a long job) is not stopped before it
/// has done any work, to have a fresh one, starting as big, redo it (bench task A1: a fresh
/// helper redoing work cost 770,142 tokens against 166,709).
const HANDOFF_ROOM: u64 = 40_000;

/// The lowest handoff point `handoff_at` may set (tokens): a lower one would hand off before a
/// helper does any work.
const HANDOFF_MIN: u64 = 30_000;

/// What `handoff_at` in fewer's config says of the handoff point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HandoffAt {
    /// `off`: no helper is asked for a handoff.
    Off,
    /// A number of HANDOFF_MIN or more: that many tokens for every helper, whatever its start
    /// (`handoff_at = 100000`: as before 1.3).
    Tokens(u64),
    /// Not set, or anything else: fewer's rule (handoff_rule).
    Rule,
}

/// `handoff_at` in the store's config, read. `store`: the store's folder.
fn handoff_at(store: &std::path::Path) -> HandoffAt {
    let settings = crate::config::read(store);
    let Some(v) = crate::config::get(&settings, "handoff_at").map(|v| v.split('#').next().unwrap_or("").trim()) else {
        return HandoffAt::Rule;
    };
    if v.eq_ignore_ascii_case("off") {
        return HandoffAt::Off;
    }
    match v.replace(['_', ','], "").parse::<u64>() {
        Ok(n) if n >= HANDOFF_MIN => HandoffAt::Tokens(n),
        _ => HandoffAt::Rule,
    }
}

/// fewer's rule for a helper whose chat started at `start` tokens: its handoff point is
/// HANDOFF_AT, or HANDOFF_ROOM past its start where that is more.
fn handoff_rule(start: u64) -> u64 {
    HANDOFF_AT.max(start.saturating_add(HANDOFF_ROOM))
}

/// A helper's own chat file: `<the main chat's file, without .jsonl>/subagents/agent-<id>.jsonl`
/// (Claude Code 2.1.332); a workflow's agent lives under `subagents/workflows/<run>/` instead and
/// has none here.
pub(crate) fn helper_chat(main: &str, id: &str) -> Option<std::path::PathBuf> {
    if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        return None;
    }
    let f = std::path::Path::new(main.strip_suffix(".jsonl")?).join("subagents").join(format!("agent-{id}.jsonl"));
    f.is_file().then_some(f)
}

/// The most parts of one helper's chat helper_parts follows (one a /clear of the main chat).
const HELPER_PARTS: usize = 8;

/// A helper's chat in its parts, the first to the last. A /clear of the main chat splits a
/// background helper's chat that goes on through it (Claude Code 2.1.332, plugin_check.py's
/// SPLIT-AGENT case): its job and the lines before the /clear stay under the chat it started in,
/// every line after goes to the same file name under the fresh chat, whose first line names as
/// its parent (parentUuid) the last line of the part before, and the helper's hooks are given the
/// fresh chat's transcript_path. So from the part under `main` (helper_chat, the chat a hook is
/// given): while the first part's first line names a parent, the part of the same helper under
/// another chat of the same project folder that holds that line goes before it. A helper never
/// split: its one file, as helper_chat finds it; none under `main`: none.
pub(crate) fn helper_parts(main: &str, id: &str) -> Vec<std::path::PathBuf> {
    let Some(last) = helper_chat(main, id) else { return Vec::new() };
    let mut parts = vec![last];
    let project = std::path::Path::new(main).parent();
    while parts.len() < HELPER_PARTS {
        let Some(parent) = first_parent(&parts[0]) else { break };
        let line = format!("\"uuid\":\"{parent}\"");
        let before = project
            .and_then(|p| std::fs::read_dir(p).ok())
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path().join("subagents").join(format!("agent-{id}.jsonl")))
            .find(|f| !parts.contains(f) && f.is_file() && std::fs::read(f).is_ok_and(|b| b.windows(line.len()).any(|w| w == line.as_bytes())));
        match before {
            Some(f) => parts.insert(0, f),
            None => break,
        }
    }
    parts
}

/// The parent (parentUuid) the first line of a chat file names, from the line's head (Claude
/// Code writes the key first); None for a line that names none (a chat's own start).
fn first_parent(file: &std::path::Path) -> Option<String> {
    let mut b = Vec::new();
    std::fs::File::open(file).ok()?.take(4096).read_to_end(&mut b).ok()?;
    let line = b.split(|&c| c == b'\n').next()?;
    let key = b"\"parentUuid\":\"";
    let at = line.windows(key.len()).position(|w| w == key)? + key.len();
    let id = std::str::from_utf8(&line[at..at + line[at..].iter().position(|&c| c == b'"')?]).ok()?;
    (!id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')).then(|| id.to_string())
}

/// The size of a chat (tokens) as its last reply read it: that reply's input, cache read and
/// cache written tokens, from the file's end (read in growing tails, a long tool result being
/// the line before it).
fn last_size(file: &std::path::Path) -> Option<u64> {
    use std::io::{Seek, SeekFrom};
    let mut f = std::fs::File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    for tail in [64u64 << 10, 1 << 20, 16 << 20] {
        let from = len.saturating_sub(tail);
        f.seek(SeekFrom::Start(from)).ok()?;
        let mut b = Vec::new();
        f.by_ref().take(tail).read_to_end(&mut b).ok()?;
        // (a line cut by the tail's start is not read)
        let body = if from > 0 { &b[b.iter().position(|&c| c == b'\n').map_or(b.len(), |p| p + 1)..] } else { &b[..] };
        if let Some(n) = body.split(|&c| c == b'\n').rev().find_map(reply_size) {
            return Some(n);
        }
        if from == 0 {
            break;
        }
    }
    None
}

/// The size of a chat (tokens) as the reply on one line of its file read it: that reply's input,
/// cache read and cache written tokens. A line that is no reply: none.
fn reply_size(line: &[u8]) -> Option<u64> {
    if !line.windows(7).any(|w| w == b"\"usage\"") {
        return None;
    }
    let j = json::parse(line).ok()?;
    let u = j.get("message")?.get("usage")?;
    let n = |k: &str| u.get(k).and_then(Json::int).unwrap_or(0).max(0) as u64;
    Some(n("input_tokens") + n("cache_read_input_tokens") + n("cache_creation_input_tokens"))
}

/// A chat's start (tokens): its size as its first reply read it (a helper's rules, its tools and
/// its job), from the file's head (read in growing heads, a long job being the line before that
/// reply). A reply that read nothing (an error written in a reply's place) is not the first.
fn first_size(file: &std::path::Path) -> Option<u64> {
    let mut f = std::fs::File::open(file).ok()?;
    let mut b = Vec::new();
    for head in [64u64 << 10, 1 << 20, 16 << 20] {
        // (each head goes on from the one before it)
        let more = head - b.len() as u64;
        let whole = (f.by_ref().take(more).read_to_end(&mut b).ok()? as u64) < more;
        // (a line cut by the head's end is not read)
        let end = if whole { b.len() } else { b.iter().rposition(|&c| c == b'\n').map_or(0, |p| p + 1) };
        if let Some(n) = b[..end].split(|&c| c == b'\n').find_map(|line| reply_size(line).filter(|&n| n > 0)) {
            return Some(n);
        }
        if whole {
            break;
        }
    }
    None
}

/// The note a helper past its handoff point gets, once: end the job with a handoff the main chat
/// acts on (the line for it is in the note itself, so the main chat's rules need none).
fn handoff_note(size: u64, kind: &str) -> String {
    format!(
        "fewer: this helper's chat is now about {}K tokens, and every step re-reads all of it. Finish the step you are on, then end your job at once with a handoff note, \
so a fresh helper goes on from it at a small start. Its first line: \"{HANDOFF_LINE} Do not send this helper more (its chat is full): start a new {kind} helper with the Agent tool, giving it the original job and this note.\" \
Then DONE: what is finished, with every file you changed and how; OPEN: what is left of the job; FACTS: every fact found so far that the final answer needs, exactly; NEXT: the next step.",
        size / 1000
    )
}

/// `fewer hook agent-size`: a helper past its handoff point asked, once, for its handoff (its mark
/// kept in the store's handoffs/ folder). Outside a helper, in a workflow's agent, under the
/// point, or with `handoff_at = off` in fewer's config: nothing.
fn agent_size(b: &[u8]) -> Option<String> {
    // (the main chat's tool calls run this too: out before any parsing there)
    if !b.windows(10).any(|w| w == b"\"agent_id\"") {
        return None;
    }
    handoff(b, &crate::store::home().ok()?.join("handoffs"))
}

/// `fewer hook agent-done` (PostToolUse, the Agent tool): a helper's result that is a handoff
/// gets fewer's note to the main chat (handed_off); any other result: nothing, before parsing,
/// unless fewer's config says `short_report = on` (short_done). With `learn = on` the helper's
/// programs are kept first, and with `remember = on` its notes, whatever its result (learn.rs,
/// remember.rs keep_reply).
fn agent_done(b: &[u8]) -> Option<String> {
    done_for(b, crate::store::home().ok().as_deref(), crate::times::now_ms())
}

/// agent_done's answer for its input `b`, fewer's store being the folder `store` (None: no store,
/// so no switch is on), at the time `now` (ms).
fn done_for(b: &[u8], store: Option<&std::path::Path>, now: i64) -> Option<String> {
    // (LEARN ONCE, only with `learn = on` in fewer's config: the python3 programs the helper ran
    // with success kept for the same job asked again, learn.rs keep_from, those of a helper
    // that handed off too; nothing is said)
    if let Some(home) = store
        && crate::learn::on(home)
        && let Ok(j) = json::parse(b)
    {
        crate::learn::keep_from(&j, home, now);
    }
    // (a handoff is the helper's own reply, handoff_reply. Its words anywhere else in the hook's
    // input are none: the job of the fresh helper that goes on from a handoff note holds them,
    // as the main chat passes the note on, and that helper's notes are kept as any other's. The
    // bytes first: a result without the words is no handoff, before any parsing)
    let handoff = b.windows(HANDOFF_LINE.len()).any(|w| w == HANDOFF_LINE.as_bytes()) && json::parse(b).is_ok_and(|j| j.get("tool_response").is_some_and(handoff_reply));
    // (REPORT SMALL, only with `short_report = on` in fewer's config: the notes of a helper's
    // reply kept, and the main chat given the reply without them, short_done. A handoff goes to
    // the main chat as it is: the fresh helper is given its note)
    if !handoff
        && let Some(home) = store
        && crate::remember::short_on(home)
    {
        return short_done(&json::parse(b).ok()?, home, now);
    }
    // (REMEMBER, only with `remember = on` in fewer's config: the notes of a helper's reply kept
    // for the same message asked again, remember.rs keep_reply; nothing is said. Those of a
    // helper that handed off too, as learn keeps its programs: a note is about its file, kept
    // while the file's bytes are as they were, however the helper ended)
    if let Some(home) = store
        && crate::remember::on(home)
        && let Ok(j) = json::parse(b)
    {
        crate::remember::keep_reply(&j, home, now);
    }
    if handoff { handed_off(b) } else { None }
}

/// Whether a helper's result (`resp`: the Agent tool's tool_response) is a handoff: one of its
/// texts begins with the handoff line (its first line that is not empty) once Claude Code's own
/// parts before the reply are passed over (reply_part), each text by itself, as with_texts takes
/// them (Claude Code 2.1.332 puts its own note of the tools the helper used in a part before the
/// helper's reply). The line quoted further down in a reply is none. handed_off reads a result
/// the same way, so the main chat is told of every handoff whose notes this sees.
fn handoff_reply(resp: &Json) -> bool {
    let begins = |text: &str| reply_part(text).lines().map(str::trim).find(|l| !l.is_empty()).is_some_and(|l| l.starts_with(HANDOFF_LINE));
    match resp {
        Json::Str(s) => begins(s),
        _ => match resp.get("content") {
            Some(Json::Arr(parts)) => parts.iter().filter_map(|p| p.get("text").and_then(Json::str)).any(begins),
            Some(c) => c.str().is_some_and(begins),
            None => false,
        },
    }
}

/// A text of a helper's result from where the helper's own words begin: past the blocks of
/// Claude Code's own that stand at its start, each `<NAME ...>` up to its `</NAME ...>`, NAME two
/// words or more of a to z joined by hyphens (as `<tools-used-before-summary>`, the note of the
/// tools a helper used, which 2.1.332 puts in a part of its own before the reply, and
/// `<system-reminder>`, with an id too), and the white space between them. A block that is not
/// closed, or a tag of another form (as a helper's own `<result>`), ends the passing over.
fn reply_part(text: &str) -> &str {
    let mut rest = text;
    loop {
        let Some(after) = rest.trim_start().strip_prefix('<') else { return rest };
        let name = &after[..after.find(|c: char| !(c.is_ascii_lowercase() || c == '-')).unwrap_or(after.len())];
        let own = name.split('-').count() >= 2 && name.split('-').all(|w| !w.is_empty());
        if !own || !after[name.len()..].starts_with(['>', ' ']) {
            return rest;
        }
        let close = format!("</{name}");
        let Some(at) = after.match_indices(&close).map(|(i, _)| i + close.len()).find(|&i| after[i..].starts_with(['>', ' '])) else { return rest };
        let Some(end) = after[at..].find('>') else { return rest };
        rest = &after[at + end + 1..];
    }
}

/// agent_done's answer with `short_report = on` (`j`: its input, `home` the store): the Agent
/// tool's own result (`updatedToolOutput`, which Claude Code takes only in the tool's own shape:
/// with_texts) with each text of the helper's reply as remember.rs short_reply gives it to the
/// main chat, its notes kept in the store. None: a reply that is left as it is.
fn short_done(j: &Json, home: &std::path::Path, now: i64) -> Option<String> {
    let out = with_texts(j.get("tool_response")?, |text| crate::remember::short_reply(j, text, home, now))?;
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "PostToolUse".into()), ("updatedToolOutput", out)]))]).to_string())
}

/// A helper's result `resp` with each of its texts as `short` gives it (None: as it is): the
/// text parts of its content, each by itself (Claude Code 2.1.332 puts its own note of the tools
/// the helper used in a part before the helper's reply, and frames only the reply as a helper's
/// words: no text moves from one part to another), or the content or the result itself where
/// that is a text. Every other field and part as it was. None: no text changed.
fn with_texts(resp: &Json, mut short: impl FnMut(&str) -> Option<String>) -> Option<Json> {
    let mut out = resp.clone();
    let mut changed = false;
    let mut put = |v: &mut Json| {
        if let Json::Str(s) = v
            && let Some(new) = short(s)
        {
            *s = new;
            changed = true;
        }
    };
    if let Json::Obj(fields) = &mut out {
        match fields.iter_mut().find(|(k, _)| k == "content").map(|(_, v)| v) {
            Some(Json::Arr(parts)) => {
                for p in parts.iter_mut() {
                    if let Json::Obj(part) = p
                        && let Some((_, text)) = part.iter_mut().find(|(k, _)| k == "text")
                    {
                        put(text);
                    }
                }
            }
            Some(text) => put(text),
            None => {}
        }
    } else {
        put(&mut out);
    }
    changed.then_some(out)
}

/// The first words of a helper's handoff note (handoff_note).
const HANDOFF_LINE: &str = "HANDOFF: not finished.";

/// The first words of fewer's recipe in a helper's job (agent_job): a job that holds them already
/// is left as it is.
const RECIPE_MARK: &str = "fewer's recipe for fewer steps";

/// fewer's recipe, added to every helper's job (agent_job). Each step of a helper re-reads its
/// whole chat, so the steps are what a long job costs (bench A1, 2026-12-03: the runs whose helper
/// checked the 40 files with one python3 program each took 314-384K tokens, those that read one
/// file a step 1.3-2.1M, every answer right both ways). A job's own words come first.
const RECIPE: &str = "fewer's recipe for fewer steps (each step re-reads your whole chat), unless the job asks otherwise: the same facts from many files: one python3 program that reads each file whole and prints only those facts, not one file a step; failing tests: run them once, read every failing spot in one step, make all the edits in one step (several tool calls in one message), then run them once more.";

/// `fewer hook agent-job` (PreToolUse, the Agent tool, 1.2.16): a helper's job, before it starts,
/// with fewer's RECIPE added, and read-ahead's view of what the job names (ahead::helper_ahead: a
/// test run, a commit, a table, a few small files); 1.3: and for a fresh helper whose job holds a
/// stopped helper's handoff note, fewer's own record of that helper (job_for, earlier_helper), so
/// it does not do again what was done. Claude Code gives the helper the job so changed
/// (updatedInput) while the main chat keeps its own words, so the main chat never pays for what is
/// added (2.1.332, S/probes/preread_probe2.py). No permission decision: the person's permission
/// rules decide as they do without it. Every other field of the call is kept as it is.
fn agent_job(b: &[u8]) -> Option<String> {
    job_for(&input(b)?, crate::store::home().ok().as_deref(), crate::ahead::helper_ahead)
}

/// agent_job's answer for its input `j`, fewer's store being the folder `store`: with_recipe's,
/// and for a job that holds a stopped helper's handoff note, fewer's own record of that helper
/// (earlier_helper) after the recipe, before read-ahead's view.
fn job_for(j: &Json, store: Option<&std::path::Path>, ahead: impl FnOnce(&str, &str, &str) -> Option<String>) -> Option<String> {
    with_recipe(j, |job, mode, kind| {
        let earlier = store.and_then(|s| earlier_helper(j, job, s));
        // (LEARN ONCE, only with `learn = on` in fewer's config: the programs an earlier helper
        // ran with success for this same kind of job, offered in a line each, never run)
        let learned = store.and_then(|s| crate::learn::for_helper(j, s));
        // (REMEMBER, only with `remember = on` in fewer's config: an earlier helper's notes on the
        // job's files in place of the files, before read-ahead's view, which leaves those files out)
        let (notes, view) = match store.and_then(|s| crate::remember::for_helper(j, job, s)) {
            Some((text, noted)) => (Some(text), crate::remember::with_noted(noted, || ahead(job, mode, kind))),
            None => (None, ahead(job, mode, kind)),
        };
        let parts: Vec<String> = [earlier, learned, notes, view].into_iter().flatten().collect();
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    })
}

/// The helpers of a chat looked at for a fresh helper's job: the newest that were asked for a
/// handoff (their marks in the store's handoffs/ folder).
const EARLIER_HELPERS: usize = 8;
/// A line of a helper's handoff note counts for the link from this many characters on, and a job
/// holds the note when it holds half of those lines' characters, NOTE_HELD at least (a job that
/// only shares a command or a path with an old note holds no note).
const NOTE_LINE: usize = 24;
const NOTE_HELD: usize = 80;

/// For the job of a fresh helper (agent_job's input `j`, its words `job`): fewer's record of the
/// helper it goes on from, when the job holds that helper's handoff note. The helper is told by
/// the note itself: among this chat's helpers asked for a handoff (handoffs/ in `store`, written
/// for background helpers as for the others), the one whose last reply is a handoff note that the
/// job holds (note_held), and holds more of than of any other's. No such helper, two that tie,
/// or `handoff_at = off`: none, never another helper's record.
fn earlier_helper(j: &Json, job: &str, store: &std::path::Path) -> Option<String> {
    if job.contains(crate::handoff::RECORD_MARK) {
        return None;
    }
    // (no helper asked for a handoff yet, as in most chats: out before anything else is read)
    let marks = std::fs::read_dir(store.join("handoffs")).ok()?;
    if handoff_at(store) == HandoffAt::Off {
        return None;
    }
    let main = j.get("transcript_path").and_then(Json::str)?;
    let mut asked: Vec<_> = marks
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_str()?.to_string();
            let chat = Some(helper_parts(main, &id)).filter(|p| !p.is_empty())?;
            Some((e.metadata().ok()?.modified().ok()?, id, chat))
        })
        .collect();
    asked.sort_by(|a, b| b.0.cmp(&a.0));
    asked.truncate(EARLIER_HELPERS);
    let job = job.split_whitespace().collect::<Vec<_>>().join(" ");
    let (mut best, mut most, mut tie) = (None, 0, false);
    for (_, id, chat) in asked {
        let Some(t) = crate::handoff::helper_tail_of(&chat) else { continue };
        let held = note_held(&t.reply, &job);
        if held > most {
            (best, most, tie) = (Some((id, chat, t)), held, false);
        } else if held == most {
            tie = true;
        }
    }
    let (id, chat, t) = best.filter(|_| !tie)?;
    Some(crate::handoff::helper_record(&id, &chat, &t, std::path::Path::new(j.get("cwd").and_then(Json::str).unwrap_or(""))))
}

/// How much of a helper's handoff note `note` (its last reply) the job `job` (its white space
/// made single spaces) holds, in bytes of the note's lines of NOTE_LINE characters or more, the
/// note's fixed first sentence left out (every helper's is the same); 0 for a reply that is no
/// handoff note, and for a job that does not hold the note (NOTE_HELD).
fn note_held(note: &str, job: &str) -> usize {
    if !note.lines().any(|l| l.trim_start().starts_with(HANDOFF_LINE)) {
        return 0;
    }
    let (mut all, mut held) = (0, 0);
    for l in note.lines() {
        let l = l.split_whitespace().collect::<Vec<_>>().join(" ");
        let own = match l.strip_prefix(HANDOFF_LINE) {
            Some(rest) => rest.split_once("this note.").map_or("", |(_, more)| more).trim(),
            None => l.as_str(),
        };
        if own.chars().count() < NOTE_LINE {
            continue;
        }
        all += own.len();
        if job.contains(own) {
            held += own.len();
        }
    }
    if held >= NOTE_HELD && held * 2 >= all { held } else { 0 }
}

/// agent_job's answer for its input `j`, read-ahead done by `ahead` (the job, the permission mode,
/// the helper's kind: its subagent_type).
fn with_recipe(j: &Json, ahead: impl FnOnce(&str, &str, &str) -> Option<String>) -> Option<String> {
    if !matches!(j.get("tool_name").and_then(Json::str), Some("Agent" | "Task")) {
        return None;
    }
    let Some(Json::Obj(mut fields)) = j.get("tool_input").cloned() else { return None };
    let at = fields.iter().position(|(k, v)| k == "prompt" && v.str().is_some())?;
    let job = fields[at].1.str().unwrap_or_default().to_string();
    if job.contains(RECIPE_MARK) {
        return None;
    }
    let mode = j.get("permission_mode").and_then(Json::str).unwrap_or("default");
    let kind = fields.iter().find(|(k, _)| k == "subagent_type").and_then(|(_, v)| v.str()).unwrap_or("").to_string();
    let read = ahead(&job, mode, &kind).map(|a| format!("\n\n{a}")).unwrap_or_default();
    fields[at].1 = Json::from(format!("{job}\n\n{RECIPE}{read}"));
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "PreToolUse".into()), ("updatedInput", Json::Obj(fields))]))]).to_string())
}

/// The text of a helper's result (`resp`: the Agent tool's tool_response in PostToolUse's input).
pub(crate) fn result_text(resp: &Json) -> String {
    match resp {
        Json::Str(s) => s.clone(),
        _ => match resp.get("content") {
            Some(Json::Arr(parts)) => parts.iter().filter_map(|p| p.get("text").and_then(Json::str)).collect::<Vec<_>>().join("\n"),
            Some(c) => c.str().unwrap_or("").to_string(),
            None => String::new(),
        },
    }
}

/// The main chat, as a helper's result comes back as a handoff: told by fewer itself (a hook's
/// context, not the helper's own words, which Claude Code may hand on as a finding) to start the
/// fresh helper the note asks for.
fn handed_off(b: &[u8]) -> Option<String> {
    let j = json::parse(b).ok()?;
    if !matches!(j.get("tool_name").and_then(Json::str), Some("Agent" | "Task")) {
        return None;
    }
    // (a handoff only when the helper's reply starts with its line, Claude Code's own parts before
    // it passed over: handoff_reply. A helper working on fewer's own text may quote it anywhere
    // else)
    if !handoff_reply(j.get("tool_response")?) {
        return None;
    }
    let kind = j.get("tool_input").and_then(|i| i.get("subagent_type")).and_then(Json::str).filter(|k| !k.is_empty()).unwrap_or("general-purpose");
    let note = format!(
        "fewer: the helper above handed off (its chat had grown long), so its result is not the answer. Do not send that helper more: start a new {kind} helper now with the Agent tool, giving it the original job and its handoff note, and go on until a helper ends without one."
    );
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "PostToolUse".into()), ("additionalContext", note.into())]))]).to_string())
}

/// Handoff marks older than this are pruned when a new one is written (seconds).
const MARKS_KEPT: u64 = 7 * 24 * 3600;

/// agent_size's work, its marks kept in `marks`.
fn handoff(b: &[u8], marks: &std::path::Path) -> Option<String> {
    let j = json::parse(b).ok()?;
    let id = j.get("agent_id").and_then(Json::str)?;
    // (a chat a /clear split: its size now from its last part, its start from its first)
    let parts = helper_parts(j.get("transcript_path").and_then(Json::str)?, id);
    let (start, file) = (parts.first()?, parts.last()?);
    let at = match marks.parent().map_or(HandoffAt::Rule, handoff_at) {
        HandoffAt::Off => return None,
        HandoffAt::Tokens(n) => Some(n),
        HandoffAt::Rule => None,
    };
    let size = last_size(file)?;
    // (by the rule no helper is due under HANDOFF_AT, whatever its start: the file's head is read
    // only past it)
    if size < at.unwrap_or(HANDOFF_AT) || (at.is_none() && size < handoff_rule(first_size(start).unwrap_or(0))) {
        return None;
    }
    let mark = marks.join(id);
    if mark.exists() || std::fs::create_dir_all(marks).is_err() || std::fs::write(&mark, size.to_string()).is_err() {
        return None;
    }
    // (the marks of helpers long done, pruned now and then: one file a helper otherwise forever)
    if let Ok(list) = std::fs::read_dir(marks) {
        let now = std::time::SystemTime::now();
        for e in list.flatten() {
            let old = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| now.duration_since(t).ok()).is_some_and(|age| age.as_secs() > MARKS_KEPT);
            if old {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let kind = j.get("agent_type").and_then(Json::str).filter(|k| !k.is_empty()).unwrap_or("general-purpose");
    Some(Json::o(vec![("hookSpecificOutput", Json::o(vec![("hookEventName", "PostToolUse".into()), ("additionalContext", handoff_note(size, kind).into())]))]).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_gives_the_web_line_only_where_fewer_web_cannot_run() {
        let line = web_line("fewer");
        assert_eq!(line, "Here `fewer web` cannot run (a program drives this session and answers its own permission questions): for the web use WebFetch and WebSearch directly.");
        let context = |out: Option<String>| crate::json::parse(out.unwrap().as_bytes()).unwrap().get("hookSpecificOutput").and_then(|h| h.get("additionalContext")).and_then(Json::str).unwrap().to_string();
        // a session where `fewer web` runs: the bytes of the start before this line was written
        assert_eq!(start_output("this folder (1 entries): rate.py 9 B".into(), None).as_deref(), Some(r#"{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"this folder (1 entries): rate.py 9 B"}}"#));
        assert_eq!(start_output(String::new(), None), None);
        let long = "x".repeat(START_ROOM + 500);
        let cut = context(start_output(long.clone(), None));
        assert_eq!(cut, "x".repeat(START_ROOM - 40) + "\n… (more: fewer history)");
        // a session a program drives: the line after the context, alone when there is none
        assert_eq!(context(start_output("this folder (1 entries): rate.py 9 B".into(), Some(&line))), format!("this folder (1 entries): rate.py 9 B\n{line}"));
        assert_eq!(context(start_output("handoff\n".into(), Some(&line))), format!("handoff\n{line}"));
        assert_eq!(context(start_output(String::new(), Some(&line))), line);
        // never cut, and the whole under Claude Code's 10,000 characters
        let both = context(start_output(long, Some(&line)));
        assert!(both == format!("{cut}\n{line}") && both.chars().count() < 10_000, "{}", both.chars().count());
    }

    #[test]
    fn the_folder_at_a_glance() {
        let d = std::env::temp_dir().join(format!("fewer-glance-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        // (empty: said so, with Python's version when given)
        assert_eq!(folder_glance(&d, Some("Python 3.12.12")).as_deref(), Some("this folder: empty; Python 3.12.12"));
        assert!(python_wanted(&d));
        // (folders first, then files with their sizes; hidden ones and .git left out)
        std::fs::create_dir_all(d.join("tests")).unwrap();
        std::fs::create_dir_all(d.join(".git")).unwrap();
        std::fs::write(d.join(".env"), "SECRET=1").unwrap();
        std::fs::write(d.join("circopt.py"), "x".repeat(17_944)).unwrap();
        std::fs::write(d.join("requirements.txt"), "").unwrap();
        assert_eq!(folder_glance(&d, None).as_deref(), Some("this folder (3 entries): tests/, circopt.py 17.9 KB, requirements.txt 0 B"));
        assert!(python_wanted(&d));
        // (at most GLANCE_ENTRIES, then how many more; no Python wanted without it)
        let e = d.join("many");
        std::fs::create_dir_all(&e).unwrap();
        for i in 0..35 {
            std::fs::write(e.join(format!("f{i:02}.txt")), "abc").unwrap();
        }
        let g = folder_glance(&e, None).unwrap();
        assert!(g.starts_with("this folder (35 entries): f00.txt 3 B, ") && g.ends_with("f29.txt 3 B, and 5 more") && !python_wanted(&e), "{g}");
        assert_eq!(folder_glance(&d.join("not-there"), None), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_helpers_job_gets_the_recipe_and_keeps_the_call() {
        let call = |input: &str| json::parse(format!(r#"{{"tool_name":"Agent","permission_mode":"acceptEdits","tool_input":{input}}}"#).as_bytes()).unwrap();
        let j = call(r#"{"description":"fix","prompt":"Fix the tests.","subagent_type":"fewer-worker","run_in_background":true}"#);
        // (the recipe after the job's own words, then read-ahead's view, read under the call's
        // permission mode; every other field as it was; no permission decision of fewer's)
        let mut seen = None;
        let out = json::parse(with_recipe(&j, |job, mode, kind| {
            assert_eq!(kind, "fewer-worker");
            seen = Some((job.to_string(), mode.to_string()));
            Some("fewer, before you started: VIEW".into())
        })
        .unwrap()
        .as_bytes())
        .unwrap();
        assert_eq!(seen, Some(("Fix the tests.".to_string(), "acceptEdits".to_string())));
        let h = out.get("hookSpecificOutput").unwrap();
        assert_eq!(h.get("hookEventName").and_then(Json::str), Some("PreToolUse"));
        assert!(h.get("permissionDecision").is_none() && h.get("additionalContext").is_none(), "{out}");
        let u = h.get("updatedInput").unwrap();
        assert_eq!(u.get("prompt").and_then(Json::str), Some(format!("Fix the tests.\n\n{RECIPE}\n\nfewer, before you started: VIEW").as_str()));
        assert_eq!((u.get("description").and_then(Json::str), u.get("subagent_type").and_then(Json::str), u.get("run_in_background")), (Some("fix"), Some("fewer-worker"), Some(&Json::from(true))));
        // (nothing read ahead: the recipe alone)
        let out = with_recipe(&j, |_, _, _| None).unwrap();
        assert!(out.contains(&format!(r#""prompt":"Fix the tests.\n\n{RECIPE}""#)), "{out}");
        // (short: every step of the helper re-reads it)
        assert!(RECIPE.len() < 420 && RECIPE.starts_with(RECIPE_MARK) && RECIPE.contains("unless the job asks otherwise"), "{}", RECIPE.len());
        // not twice (a job the main chat wrote again from one that had it), not for another
        // tool, not without a job
        assert_eq!(with_recipe(&call(&format!(r#"{{"prompt":"Again. {RECIPE_MARK}: ..."}}"#)), |_, _, _| panic!("read ahead")), None);
        let bash = json::parse(br#"{"tool_name":"Bash","tool_input":{"prompt":"x","command":"ls"}}"#).unwrap();
        assert_eq!(with_recipe(&bash, |_, _, _| panic!("read ahead")), None);
        assert_eq!(with_recipe(&call(r#"{"description":"no job"}"#), |_, _, _| panic!("read ahead")), None);
        assert_eq!(with_recipe(&call(r#"{"prompt":7}"#), |_, _, _| panic!("read ahead")), None);
    }

    #[test]
    fn an_agents_own_compaction_gets_nothing_of_the_main_chats() {
        let input = |fields: &str| json::parse(format!(r#"{{"session_id":"s1","transcript_path":"/p/s1.jsonl","cwd":"/p",{fields}}}"#).as_bytes()).unwrap();
        // (the agent's own compaction, as Claude Code 2.1.332 runs the hooks for it)
        let agent = r#""agent_id":"a636423358c4c74e3","agent_type":"fewer-worker","prompt_id":"p1""#;
        assert!(agents_compaction(&input(&format!(r#""hook_event_name":"SessionStart","source":"compact","model":"claude-opus-5-5",{agent}"#))));
        assert!(agents_own(&input(&format!(r#""hook_event_name":"PreCompact","trigger":"auto","custom_instructions":"",{agent}"#))));
        assert!(agents_compaction(&input(r#""source":"compact","agent_id":"a1""#)));
        // the main chat's start and compaction, also started with --agent (its agent_type given):
        // as they were
        for source in ["startup", "resume", "clear", "compact"] {
            for kind in ["", r#","agent_type":"fewer-lean""#] {
                let j = input(&format!(r#""hook_event_name":"SessionStart","source":"{source}"{kind}"#));
                assert!(!agents_compaction(&j) && !agents_own(&j), "{source}{kind}");
            }
        }
        for trigger in ["auto", "manual"] {
            assert!(!agents_own(&input(&format!(r#""hook_event_name":"PreCompact","trigger":"{trigger}","custom_instructions":"""#))));
        }
        // an agent at its start, were the hook run there: as it was; an empty or a non-text id is
        // no agent's
        assert!(!agents_compaction(&input(&format!(r#""source":"startup",{agent}"#))));
        assert!(!agents_compaction(&input(r#""source":"compact","agent_id":"""#)) && !agents_compaction(&input(r#""source":"compact","agent_id":7"#)));
        // (the hooks' own outputs, the main chat's byte for byte, in a made-up home and store:
        // tests/start_cli.rs)
    }

    #[test]
    fn helpers_of_claude_codes_kinds_get_fewers_lines_fewers_own_none() {
        for own in ["fewer-worker", "fewer-lean", "fewer-lean-workflow", "fewer:fewer-worker", "fewer-flow", "fewer:fewer-flow"] {
            assert_eq!(subagent_start(format!(r#"{{"agent_type":"{own}"}}"#).as_bytes()), None, "{own}");
        }
        // (every step of such a helper re-reads them: short)
        let lines = agent_lines("fewer");
        assert!(lines.len() < 600 && lines.contains("With Bash: read with one `fewer read FILE...`; when its output lists commands to send together, send them all in one message;"), "{} {lines}", lines.len());
        for kind in ["Explore", "general-purpose", "Plan", "my-plugin:reviewer", ""] {
            let out = subagent_start(format!(r#"{{"agent_type":"{kind}","agent_id":"a1"}}"#).as_bytes()).unwrap();
            let j = json::parse(out.as_bytes()).unwrap();
            let h = j.get("hookSpecificOutput").unwrap();
            assert_eq!(h.get("hookEventName").and_then(Json::str), Some("SubagentStart"));
            assert!(h.get("additionalContext").and_then(Json::str).unwrap().contains("when its output lists commands to send together"), "{out}");
        }
        // (no input, as when it came too late: the lines anyway)
        assert!(subagent_start(b"").is_some());
    }

    #[test]
    fn a_helper_past_its_size_is_asked_once_for_a_handoff() {
        let d = std::path::PathBuf::from("target").join("test-tmp").join(format!("handoff-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let main = d.join("proj").join("s1.jsonl");
        let helpers = d.join("proj").join("s1").join("subagents");
        std::fs::create_dir_all(helpers.join("workflows").join("wf_1")).unwrap();
        std::fs::write(&main, "{}\n").unwrap();
        let reply = |read: u64| format!(r#"{{"type":"assistant","message":{{"id":"m","usage":{{"input_tokens":3,"cache_read_input_tokens":{read},"cache_creation_input_tokens":200,"output_tokens":9}}}}}}"#);
        // (a helper's chat: replies, a long tool result after the last of them)
        let chat = |read: u64| format!("{}\n{}\n{{\"type\":\"user\",\"message\":{{\"content\":\"{}\"}}}}\n", reply(1_000), reply(read), "x".repeat(200_000));
        std::fs::write(helpers.join("agent-small.jsonl"), chat(50_000)).unwrap();
        std::fs::write(helpers.join("agent-big.jsonl"), chat(120_000)).unwrap();
        std::fs::write(helpers.join("workflows").join("wf_1").join("agent-wf.jsonl"), chat(120_000)).unwrap();
        assert_eq!(last_size(&helpers.join("agent-big.jsonl")), Some(120_203));
        let marks = d.join("store").join("handoffs");
        let input = |id: &str| format!(r#"{{"agent_id":"{id}","agent_type":"fewer-worker","tool_name":"Read","transcript_path":"{}"}}"#, main.to_string_lossy().replace('\\', "\\\\"));
        // under the size, a workflow's agent, an id that is not a name: nothing
        assert_eq!(handoff(input("small").as_bytes(), &marks), None);
        assert_eq!(handoff(input("wf").as_bytes(), &marks), None);
        assert_eq!(handoff(input("../big").as_bytes(), &marks), None);
        // past it: the note once, naming the helper's kind; then nothing
        let out = handoff(input("big").as_bytes(), &marks).unwrap();
        let note = json::parse(out.as_bytes()).unwrap().get("hookSpecificOutput").unwrap().get("additionalContext").and_then(Json::str).unwrap().to_string();
        assert!(note.contains("about 120K tokens") && note.contains("HANDOFF: not finished. Do not send this helper more (its chat is full): start a new fewer-worker helper with the Agent tool, giving it the original job and this note.") && note.contains("every file you changed"), "{note}");
        assert_eq!(handoff(input("big").as_bytes(), &marks), None);
        // marks of helpers long done pruned when a new one is written
        let old = marks.join("old1");
        std::fs::write(&old, "1").unwrap();
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(MARKS_KEPT + 60)).unwrap();
        std::fs::write(helpers.join("agent-big2.jsonl"), chat(130_000)).unwrap();
        assert!(handoff(input("big2").as_bytes(), &marks).is_some());
        assert!(!old.exists() && marks.join("big").exists() && marks.join("big2").exists());
        // the store's config moves the point: at 100,000 (as before 1.3) a 70K helper is not
        // asked; by fewer's rule (these helpers start at 1.2K: at 60K) it is, a 50K one not
        std::fs::write(helpers.join("agent-mid.jsonl"), chat(70_000)).unwrap();
        std::fs::write(d.join("store").join("config"), "handoff_at = 100_000 # mine\n").unwrap();
        assert_eq!(handoff_at(&d.join("store")), HandoffAt::Tokens(100_000));
        assert_eq!(handoff(input("mid").as_bytes(), &marks), None);
        std::fs::remove_file(d.join("store").join("config")).unwrap();
        assert_eq!(handoff_at(&d.join("store")), HandoffAt::Rule);
        assert_eq!(handoff(input("small").as_bytes(), &marks), None);
        assert!(handoff(input("mid").as_bytes(), &marks).unwrap().contains("about 70K tokens"));
        // the main chat's own tool calls: out before parsing
        assert_eq!(agent_size(br#"{"tool_name":"Read","transcript_path":"/x/s.jsonl"}"#), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A made-up main chat, its helpers' chats under it and a store beside it, for the handoff.
    struct HandoffCase(std::path::PathBuf);

    impl HandoffCase {
        fn new(name: &str) -> HandoffCase {
            let d = std::path::PathBuf::from("target").join("test-tmp").join(format!("{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(d.join("proj").join("s1").join("subagents")).unwrap();
            std::fs::create_dir_all(d.join("store")).unwrap();
            std::fs::write(d.join("proj").join("s1.jsonl"), "{}\n").unwrap();
            HandoffCase(d)
        }

        /// The chat file of the helper `id`.
        fn chat(&self, id: &str) -> std::path::PathBuf {
            self.0.join("proj").join("s1").join("subagents").join(format!("agent-{id}.jsonl"))
        }

        /// The helper `id`'s next tool call, its chat being `lines` and a long tool result after
        /// them: what the handoff says.
        fn step(&self, id: &str, lines: &[String]) -> Option<String> {
            std::fs::write(self.chat(id), format!("{}\n{}\n", lines.join("\n"), user_line(200_000))).unwrap();
            let main = self.0.join("proj").join("s1.jsonl").to_string_lossy().replace('\\', "\\\\");
            let input = format!(r#"{{"agent_id":"{id}","agent_type":"Explore","tool_name":"Read","transcript_path":"{main}"}}"#);
            handoff(input.as_bytes(), &self.0.join("store").join("handoffs"))
        }

        /// What `handoff_at` says with `text` as fewer's config in the store.
        fn config(&self, text: &str) -> HandoffAt {
            std::fs::write(self.0.join("store").join("config"), text).unwrap();
            handoff_at(&self.0.join("store"))
        }
    }

    impl Drop for HandoffCase {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A chat's line of a reply that read `size` tokens in all.
    fn reply_line(size: u64) -> String {
        format!(r#"{{"type":"assistant","message":{{"id":"m","usage":{{"input_tokens":3,"cache_read_input_tokens":{},"cache_creation_input_tokens":200,"output_tokens":9}}}}}}"#, size - 203)
    }

    /// A chat's line of the user's side (a job, a tool's result), its text `len` characters long.
    fn user_line(len: usize) -> String {
        format!("{{\"type\":\"user\",\"message\":{{\"content\":\"{}\"}}}}", "x".repeat(len))
    }

    #[test]
    fn a_helpers_handoff_point_is_60k_or_40k_past_its_own_start() {
        assert_eq!((HANDOFF_AT, HANDOFF_ROOM), (60_000, 40_000));
        for (start, at) in [(0, 60_000), (19_999, 60_000), (20_000, 60_000), (20_001, 60_001), (85_000, 125_000), (u64::MAX, u64::MAX)] {
            assert_eq!(handoff_rule(start), at, "{start}");
        }
        let h = HandoffCase::new("handoff-rule");
        let chat = |start: u64, now: u64| [user_line(500), reply_line(start), reply_line(now)];
        // a small start (about 20K on GitHub's clean machine): asked at 60K, not under it
        assert_eq!(h.step("clean59", &chat(20_000, 59_999)), None);
        assert!(h.step("clean60", &chat(20_000, 60_000)).unwrap().contains("about 60K tokens"));
        assert_eq!(first_size(&h.chat("clean60")), Some(20_000));
        // a big start (85K: many tools, a long job): not at its first tool call, and not at 100K,
        // 15K of work in, where it was asked before 1.3; at 40K past its start
        assert_eq!(h.step("first", &[user_line(500), reply_line(85_000)]), None);
        assert_eq!((first_size(&h.chat("first")), last_size(&h.chat("first"))), (Some(85_000), Some(85_000)));
        assert_eq!(h.step("big100", &chat(85_000, 100_000)), None);
        assert_eq!(h.step("big124", &chat(85_000, 124_999)), None);
        assert!(h.step("big125", &chat(85_000, 125_000)).unwrap().contains("about 125K tokens"));
        // the start is the first reply's, from the file's head: after a job longer than the first
        // head read, when that head cuts the reply's line, and after a reply that read nothing
        // (an error written in a reply's place)
        assert!(user_line(65_450).len() < 64 << 10 && user_line(65_450).len() + reply_line(85_000).len() > 64 << 10);
        for (id, job) in [("job300k", 300_000), ("cut", 65_450), ("job2m", 2_000_000)] {
            assert_eq!(h.step(id, &[user_line(job), reply_line(85_000), reply_line(110_000)]), None, "{id}");
            assert_eq!(first_size(&h.chat(id)), Some(85_000), "{id}");
        }
        let nothing = r#"{"type":"assistant","message":{"id":"e","usage":{"input_tokens":0,"output_tokens":0}}}"#.to_string();
        assert_eq!(h.step("error", &[user_line(500), nothing, reply_line(85_000), reply_line(110_000)]), None);
        assert_eq!(first_size(&h.chat("error")), Some(85_000));
        // no reply in the chat yet: no start, no size, nobody asked
        assert_eq!(h.step("new", &[user_line(500)]), None);
        assert_eq!((first_size(&h.chat("new")), last_size(&h.chat("new"))), (None, None));
        assert_eq!(first_size(&h.chat("none")), None);
    }

    #[test]
    fn a_helpers_chat_split_by_a_clear_is_read_in_its_parts() {
        let h = HandoffCase::new("split-parts");
        let proj = h.0.join("proj");
        std::fs::create_dir_all(proj.join("s2").join("subagents")).unwrap();
        std::fs::write(proj.join("s2.jsonl"), "{}\n").unwrap();
        // (a line of Claude Code's: its parent and its own id first)
        let line = |l: String, parent: &str, uuid: &str| format!(r#"{{"parentUuid":{parent},"isSidechain":true,"uuid":"{uuid}",{}"#, &l[1..]);
        let (old, new) = (h.chat("sp1"), proj.join("s2").join("subagents").join("agent-sp1.jsonl"));
        let main = |s: &str| proj.join(format!("{s}.jsonl")).to_string_lossy().to_string();
        std::fs::write(&old, format!("{}\n{}\n", line(user_line(500), "null", "a1"), line(reply_line(20_000), "\"a1\"", "a2"))).unwrap();
        let after = |now: u64| std::fs::write(&new, format!("{}\n{}\n{}\n", line(user_line(300), "\"a2\"", "b1"), line(reply_line(now), "\"b1\"", "b2"), user_line(200_000))).unwrap();
        after(59_999);
        // from the fresh chat, where the helper's hooks are after the /clear: both parts, in order;
        // from the chat it started in: that part alone (no caller asks there after a /clear)
        assert_eq!(helper_parts(&main("s2"), "sp1"), vec![old.clone(), new.clone()]);
        assert_eq!(helper_parts(&main("s1"), "sp1"), vec![old.clone()]);
        // a helper never split: its one file, as helper_chat; none: none
        std::fs::write(h.chat("one"), format!("{}\n", line(user_line(500), "null", "c1"))).unwrap();
        assert_eq!(helper_parts(&main("s1"), "one"), vec![h.chat("one")]);
        assert_eq!(helper_parts(&main("s2"), "one"), Vec::<std::path::PathBuf>::new());
        // its handoff: its size from the last part, its start (20K) from the first, so asked at 60K
        // (the fresh part alone would make 60K its start, and ask it at 100K)
        let ask = || handoff(format!(r#"{{"agent_id":"sp1","agent_type":"Explore","tool_name":"Read","transcript_path":"{}"}}"#, main("s2").replace('\\', "\\\\")).as_bytes(), &h.0.join("store").join("handoffs"));
        assert_eq!(ask(), None);
        after(60_000);
        assert!(ask().unwrap().contains("about 60K tokens"));
        assert_eq!(first_size(&new), Some(60_000));
        // the part before gone: the fresh part alone
        std::fs::remove_file(&old).unwrap();
        assert_eq!(helper_parts(&main("s2"), "sp1"), vec![new.clone()]);
        // a helper's tail read across its parts, as one: what it read in the first, what it
        // changed in the last, its size from the last reply; no part: none
        let read = line(call_line("Read", "file_path", "/w/p/docs/limits.md"), "null", "a1");
        std::fs::write(&old, format!("{read}\n{}\n", line(reply_line(20_000), "\"a1\"", "a2"))).unwrap();
        std::fs::write(&new, format!("{}\n{}\n", line(call_line("Edit", "file_path", "/w/p/src/a.rs"), "\"a2\"", "b1"), line(reply_line(61_000), "\"b1\"", "b2"))).unwrap();
        let t = crate::handoff::helper_tail_of(&helper_parts(&main("s2"), "sp1")).unwrap();
        assert_eq!((t.reads, t.files, t.context), (vec!["/w/p/docs/limits.md".to_string()], vec!["/w/p/src/a.rs".to_string()], 61_000));
        let t = crate::handoff::helper_tail_of(&[new.clone()]).unwrap();
        assert_eq!((t.reads, t.files), (Vec::<String>::new(), vec!["/w/p/src/a.rs".to_string()]));
        assert!(crate::handoff::helper_tail_of(&[]).is_none());
    }

    #[test]
    fn handoff_at_off_in_the_config_turns_the_handoff_off() {
        let h = HandoffCase::new("handoff-off");
        let long = [user_line(500), reply_line(20_000), reply_line(900_000)];
        for off in ["handoff_at = off\n", "handoff_at = OFF  # no handoffs here\n", "ahead = on\nhandoff_at = off\n"] {
            assert_eq!(h.config(off), HandoffAt::Off, "{off}");
            assert_eq!(h.step("long", &long), None, "{off}");
        }
        // (no mark is left: with the switch taken out the helper is asked, by the rule)
        assert!(!h.0.join("store").join("handoffs").exists());
        assert_eq!(h.config(""), HandoffAt::Rule);
        assert!(h.step("long", &long).unwrap().contains("about 900K tokens"));
    }

    #[test]
    fn a_number_in_handoff_at_is_taken_as_it_is() {
        let h = HandoffCase::new("handoff-number");
        let chat = |start: u64, now: u64| [user_line(500), reply_line(start), reply_line(now)];
        // as before 1.3: 100,000 for every helper, whatever its start (the rule would ask the
        // first of these at 60K and the second at 125K)
        assert_eq!(h.config("handoff_at = 100000\n"), HandoffAt::Tokens(100_000));
        assert_eq!(h.step("small99", &chat(20_000, 99_999)), None);
        assert!(h.step("small100", &chat(20_000, 100_000)).unwrap().contains("about 100K tokens"));
        assert_eq!(h.step("big99", &chat(85_000, 99_999)), None);
        assert!(h.step("big100", &chat(85_000, 100_000)).is_some());
        // written with _ or , and a comment after it; HANDOFF_MIN the lowest taken
        for (text, n) in [("handoff_at = 100_000 # as before\n", 100_000), ("handoff_at = 250,000\n", 250_000), ("handoff_at = 30000\n", HANDOFF_MIN)] {
            assert_eq!(h.config(text), HandoffAt::Tokens(n), "{text}");
        }
        assert_eq!(h.step("min29", &chat(20_000, 29_999)), None);
        assert!(h.step("min30", &chat(20_000, 30_000)).unwrap().contains("about 30K tokens"));
        // anything else is not taken: fewer's rule
        for bad in ["handoff_at = 29999\n", "handoff_at = 5000\n", "handoff_at = 0\n", "handoff_at = -60000\n", "handoff_at = 60K\n", "handoff_at = lots\n", "handoff_at = on\n", "other = 1\n", ""] {
            assert_eq!(h.config(bad), HandoffAt::Rule, "{bad}");
        }
        assert_eq!(h.step("rule59", &chat(20_000, 59_999)), None);
        assert!(h.step("rule60", &chat(20_000, 60_000)).is_some());
    }

    #[test]
    fn the_main_chat_is_told_by_fewer_to_go_on_from_a_handoff() {
        // a helper's result that is a handoff: fewer's own note to the main chat, naming its kind
        let result = |tool: &str, text: &str| format!(r#"{{"session_id":"s","tool_name":"{tool}","tool_input":{{"description":"x","prompt":"job","subagent_type":"fewer-worker"}},"tool_response":{{"content":[{{"type":"text","text":"{text}"}}]}}}}"#);
        let out = agent_done(result("Agent", "HANDOFF: not finished. Start a fresh fewer-worker helper with the original job and this note. DONE: ...").as_bytes()).unwrap();
        let note = json::parse(out.as_bytes()).unwrap().get("hookSpecificOutput").unwrap().get("additionalContext").and_then(Json::str).unwrap().to_string();
        assert!(note.starts_with("fewer: the helper above handed off") && note.contains("start a new fewer-worker helper now with the Agent tool, giving it the original job and its handoff note"), "{note}");
        // (its first line after empty ones; the result given as one string too)
        assert!(agent_done(result("Agent", "\\n  HANDOFF: not finished. Start a fresh fewer-worker helper").as_bytes()).is_some());
        let plain = r#"{"tool_name":"Task","tool_input":{"subagent_type":"Explore"},"tool_response":"HANDOFF: not finished. Start a fresh Explore helper"}"#;
        assert!(agent_done(plain.as_bytes()).unwrap().contains("start a new Explore helper now with the Agent tool"));
        // not a helper's result, no handoff in it, or the line only quoted later on: nothing
        assert_eq!(agent_done(result("Bash", "HANDOFF: not finished. echo").as_bytes()), None);
        assert_eq!(agent_done(result("Agent", "all done: 4 findings").as_bytes()), None);
        assert_eq!(agent_done(result("Agent", "Changed hook.rs: the note's first line is \\\"HANDOFF: not finished.\\\" as before").as_bytes()), None);
        // behind Claude Code's own parts (each a block of a tag of two words or more joined by
        // hyphens, closed, an id in it or not), in a part of their own or in the reply's text:
        // the same note, byte for byte
        let alone = agent_done(result("Agent", "HANDOFF: not finished. Start a fresh fewer-worker helper").as_bytes()).unwrap();
        let used = "<tools-used-before-summary>Read, Bash</tools-used-before-summary>\\n";
        let reminder = "<system-reminder id=\\\"0123456789abcdef\\\">\\nnote\\n</system-reminder id=\\\"0123456789abcdef\\\">\\n";
        let parts = |a: &str, b: &str| format!(r#"{{"tool_name":"Agent","tool_input":{{"subagent_type":"fewer-worker"}},"tool_response":{{"content":[{{"type":"text","text":"{a}"}},{{"type":"text","text":"{b}"}}]}}}}"#);
        for before in [used.to_string(), reminder.to_string(), format!("{used}\\n{reminder}")] {
            assert_eq!(agent_done(parts(&before, "HANDOFF: not finished. Start a fresh fewer-worker helper").as_bytes()).as_deref(), Some(alone.as_str()), "{before}");
            assert_eq!(agent_done(result("Agent", &format!("{before}HANDOFF: not finished. Start a fresh fewer-worker helper")).as_bytes()).as_deref(), Some(alone.as_str()), "{before}");
        }
        // (a block not closed, a tag of another form, words before the line: no handoff)
        for text in ["<tools-used-before-summary>Read\\nHANDOFF: not finished. Start", "<result>x</result>\\nHANDOFF: not finished. Start", "<tools-used-before-summary>Read</tools-used-before-summary>\\nSee: HANDOFF: not finished."] {
            assert_eq!(agent_done(result("Agent", text).as_bytes()), None, "{text}");
            assert_eq!(agent_done(parts(used, text).as_bytes()), None, "{text}");
        }
        assert_eq!(reply_part("<tools-used-before-summary>Read</tools-used-before-summary>\n\nDONE."), "\n\nDONE.");
        assert_eq!(reply_part("<a-b>x</a-b > <c-d e=\"1\">y</c-d e=\"1\">DONE."), "DONE.");
        for same in ["DONE.", "<a>x</a>DONE.", "<a-b>x DONE.", "<-a>x</-a>DONE.", "<a-b>x</a-bc>DONE.", ""] {
            assert_eq!(reply_part(same), same);
        }
        // (agent-size leaves the main chat alone, a handoff in its result or not)
        assert_eq!(agent_size(result("Agent", "HANDOFF: not finished. Start a fresh fewer-worker helper").as_bytes()), None);
    }

    /// A line of a helper's own chat: a reply whose one part is `part`.
    fn helper_line(part: Json) -> String {
        Json::o(vec![("type", "assistant".into()), ("isSidechain", true.into()), ("message", Json::o(vec![("content", Json::Arr(vec![part]))]))]).to_string()
    }

    /// A helper's words, and its call of the tool `name` (its input's `key` being `value`).
    fn said_line(text: &str) -> String {
        helper_line(Json::o(vec![("type", "text".into()), ("text", text.into())]))
    }

    fn call_line(name: &str, key: &str, value: &str) -> String {
        helper_line(Json::o(vec![("type", "tool_use".into()), ("id", "t1".into()), ("name", name.into()), ("input", Json::o(vec![(key, value.into())]))]))
    }

    #[test]
    fn remember_is_off_unless_set_and_then_asks_a_helper_for_its_notes() {
        let d = std::env::temp_dir().join(format!("fewer-hook-remember-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for sub in ["proj/.git", "store"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        for f in ["a.py", "b.py"] {
            std::fs::write(d.join("proj").join(f), "RATE = 1\n").unwrap();
        }
        let said = Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", "Have a helper review a.py and b.py.".into())]))]);
        std::fs::write(d.join("main.jsonl"), said.to_string() + "\n").unwrap();
        let path = |p: &str| -> Json { d.join(p).to_string_lossy().as_ref().into() };
        let job = vec![("prompt", "Review a.py and b.py.".into()), ("subagent_type", "Explore".into())];
        let j = Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", path("main.jsonl")), ("cwd", path("proj")), ("tool_input", Json::o(job))]);
        let store = d.join("store");
        let made = |view: Option<&str>| job_for(&j, Some(&store), |_, _, _| view.map(str::to_string));
        // off unless set: a helper's job byte for byte as without REMEMBER, and no notes folder
        for off in ["", "remember = off\n"] {
            std::fs::write(store.join("config"), off).unwrap();
            for view in [None, Some("fewer, before you started: ...")] {
                assert_eq!(made(view), with_recipe(&j, |_, _, _| view.map(str::to_string)), "{off:?}");
            }
        }
        assert!(!store.join(crate::remember::DIR).exists());
        // on: the ask after the recipe and before read-ahead's view; the same input, the same bytes
        std::fs::write(store.join("config"), "remember = on\n").unwrap();
        let out = made(Some("VIEW")).unwrap();
        let (recipe, ask, view) = (out.find(RECIPE_MARK).unwrap(), out.find(crate::remember::ASK).unwrap(), out.find("VIEW").unwrap());
        assert!(recipe < ask && ask < view, "{out}");
        assert_eq!(made(Some("VIEW")).unwrap(), out);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_fresh_helper_that_goes_on_from_a_handoff_note_has_its_notes_kept_and_a_handoff_none() {
        let d = std::env::temp_dir().join(format!("fewer-hook-handoff-notes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for sub in ["proj/.git", "store", "main/subagents"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        for f in ["a.py", "b.py"] {
            std::fs::write(d.join("proj").join(f), "RATE = 1\n").unwrap();
        }
        let said = Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", "Have a helper review a.py and b.py.".into())]))]);
        std::fs::write(d.join("main.jsonl"), said.to_string() + "\n").unwrap();
        let path = |p: &str| -> Json { d.join(p).to_string_lossy().as_ref().into() };
        let store = d.join("store");
        let call = |prompt: &str| Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", path("main.jsonl")), ("cwd", path("proj")), ("tool_input", Json::o(vec![("prompt", prompt.into()), ("subagent_type", "Explore".into())]))]);
        // a helper the main chat starts with the words `prompt`: its job as it gets it (agent-job:
        // the recipe and the ask for notes after those words) heads its own chat, which shows that
        // it read the file `read`
        let starts = |id: &str, prompt: &str, read: &str| -> String {
            let out = json::parse(job_for(&call(prompt), Some(&store), |_, _, _| None).unwrap().as_bytes()).unwrap();
            let job = out.get("hookSpecificOutput").and_then(|h| h.get("updatedInput")).and_then(|i| i.get("prompt")).and_then(Json::str).unwrap().to_string();
            assert!(job.starts_with(prompt) && job.contains(crate::remember::ASK), "{job}");
            let first = Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", job.as_str().into())]))]).to_string();
            std::fs::write(d.join(format!("main/subagents/agent-{id}.jsonl")), format!("{first}\n{}\n", call_line("Read", "file_path", &d.join("proj").join(read).to_string_lossy()))).unwrap();
            job
        };
        // its reply passing (agent-done), its result's texts being `texts`: the reply alone, or
        // Claude Code's own note of the tools the helper used and then the reply (2.1.332)
        let done = |id: &str, job: &str, texts: &[&str]| {
            let parts = texts.iter().map(|t| Json::o(vec![("type", "text".into()), ("text", (*t).into())])).collect();
            let mut j = call(job);
            j.set("tool_response", Json::o(vec![("status", "completed".into()), ("agentId", id.into()), ("content", Json::Arr(parts))]));
            done_for(j.to_string().as_bytes(), Some(&store), 1_000)
        };
        // the notes in fewer's store: each one's file and words
        let kept = || -> Vec<(String, String)> {
            let Ok(dir) = std::fs::read_dir(store.join(crate::remember::DIR)) else { return Vec::new() };
            let text: String = dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "jsonl")).map(|p| std::fs::read_to_string(p).unwrap()).collect();
            let field = |n: &Json, k: &str| n.get(k).and_then(Json::str).unwrap().to_string();
            text.lines().map(|l| json::parse(l.as_bytes()).unwrap()).map(|n| (field(&n, "path"), field(&n, "note"))).collect()
        };
        let used = "<tools-used-before-summary>Read</tools-used-before-summary>\n";
        let first = "HANDOFF: not finished. Do not send this helper more (its chat is full): start a new Explore helper with the Agent tool, giving it the original job and this note.";
        let handoff = format!("{first}\nDONE: a.py is reviewed.\nOPEN: b.py.\nFACTS: the RATE of a.py is 1.\nNEXT: read b.py.\n\nNotes per file:\n- a.py: RATE 1, line 1.");
        let reply = "RATE is 1 in both.\n\nNotes per file:\n- a.py: RATE 1, as the note says.\n- b.py: RATE 1, line 1.";
        // two helpers asked for their notes (`remember = on`). The first read a.py and hands off,
        // its notes under its note; the fresh one's job is the main chat's words and that note,
        // first line and all (the main chat passes it on), and it read b.py
        std::fs::write(store.join("config"), "remember = on\n").unwrap();
        let job = starts("a1", "Review a.py and b.py.", "a.py");
        let next = starts("a2", &format!("Review a.py and b.py.\n\nThe helper before you handed off with this note:\n{handoff}"), "b.py");
        assert!(!job.contains(HANDOFF_LINE) && next.contains(HANDOFF_LINE));
        let told = |out: Option<String>| out.is_some_and(|o| o.contains("additionalContext") && o.contains("fewer: the helper above handed off"));
        // the switch not set: a handoff gets fewer's note to the main chat, the fresh helper's
        // reply nothing, and nothing is kept
        std::fs::write(store.join("config"), "").unwrap();
        // (the handoff alone, after Claude Code's note of the tools used in a part of its own,
        // and after it in the same text: the main chat told each time)
        let behind = format!("{used}{handoff}");
        for texts in [vec![handoff.as_str()], vec![used, handoff.as_str()], vec![behind.as_str()]] {
            let out = done("a1", &job, &texts);
            assert!(told(out.clone()), "{texts:?}: {out:?}");
            // (the same bytes as fewer printed for a handoff alone, byte for byte)
            assert_eq!(out, done("a1", &job, &[&handoff]));
        }
        assert_eq!(done("a2", &next, &[used, reply]), None);
        assert!(!store.join(crate::remember::DIR).exists());
        // on. A reply that is itself a handoff: the note to the main chat, and its notes kept as
        // any helper's are (alone, or after Claude Code's note of the tools used): only those of
        // the files it read itself
        std::fs::write(store.join("config"), "remember = on\n").unwrap();
        assert!(told(done("a1", &job, &[&handoff])));
        assert_eq!(kept(), [("a.py".to_string(), "RATE 1, line 1.".to_string())]);
        assert!(told(done("a1", &job, &[used, &handoff])));
        assert_eq!(kept(), [("a.py".to_string(), "RATE 1, line 1.".to_string())]);
        // the fresh helper's reply is no handoff, though its job holds one: nothing is said, and
        // its note of the file it read itself is kept
        assert_eq!(done("a2", &next, &[used, reply]), None);
        assert_eq!(kept(), [("a.py".to_string(), "RATE 1, line 1.".to_string()), ("b.py".to_string(), "RATE 1, line 1.".to_string())]);
        // the next helper the same message gets: the handing-off helper's note in its job, and the
        // fresh one's; once a.py's bytes change, a.py named as changed and its note not given
        let given = |prompt: &str| -> String {
            let out = json::parse(job_for(&call(prompt), Some(&store), |_, _, _| None).unwrap().as_bytes()).unwrap();
            out.get("hookSpecificOutput").and_then(|h| h.get("updatedInput")).and_then(|i| i.get("prompt")).and_then(Json::str).unwrap().to_string()
        };
        let later = given("Review a.py and b.py again.");
        assert!(later.contains(crate::remember::MARK) && later.contains("\n- a.py: RATE 1, line 1.\n") && later.contains("\n- b.py: RATE 1, line 1.\n"), "{later}");
        std::fs::write(d.join("proj/a.py"), "RATE = 2\n").unwrap();
        let later = given("Review a.py and b.py again.");
        assert!(!later.contains("- a.py:") && later.contains("\n- b.py: RATE 1, line 1.\n") && later.contains("Changed since those notes, so read as the job says: a.py."), "{later}");
        std::fs::write(d.join("proj/a.py"), "RATE = 1\n").unwrap();
        // with `short_report = on` alone: the fresh helper's reply goes to the main chat without
        // its kept note, a handoff as it is, and none of a handoff's notes kept (as before: none
        // is given to a later helper without `remember = on`)
        std::fs::remove_dir_all(store.join(crate::remember::DIR)).unwrap();
        std::fs::write(store.join("config"), "short_report = on\n").unwrap();
        let short = done("a2", &next, &[used, reply]).unwrap();
        assert!(short.contains("updatedToolOutput") && short.contains(crate::remember::SHORT_MARK) && short.contains("- a.py: RATE 1, as the note says.") && !short.contains("- b.py"), "{short}");
        assert!(told(done("a1", &job, &[&handoff])));
        assert!(told(done("a1", &job, &[used, &handoff])));
        assert_eq!(kept(), [("b.py".to_string(), "RATE 1, line 1.".to_string())]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn learn_is_off_unless_set_and_then_offers_a_helpers_kept_program_to_the_next_one() {
        let d = std::env::temp_dir().join(format!("fewer-hook-learn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for sub in ["proj/.git", "store", "main/subagents"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        let d = std::fs::canonicalize(&d).unwrap();
        for f in ["a.py", "b.py"] {
            std::fs::write(d.join("proj").join(f), "RATE = 1\n").unwrap();
        }
        let line = |kind: &str, content: Json| Json::o(vec![("type", kind.into()), ("message", Json::o(vec![("role", kind.into()), ("content", content)]))]).to_string();
        std::fs::write(d.join("main.jsonl"), line("user", "Have a helper count the lines of a.py and b.py with a program.".into()) + "\n").unwrap();
        // the helper's own chat: its job, a python3 heredoc of 8 lines, and that call's result
        let program: String = (0..8).map(|n| format!("print({n})\n")).collect();
        let call = Json::o(vec![("command", format!("python3 - a.py b.py <<'EOF'\n{program}EOF").into()), ("description", "Count the lines".into())]);
        let ran = line("assistant", Json::Arr(vec![Json::o(vec![("type", "tool_use".into()), ("id", "t1".into()), ("name", "Bash".into()), ("input", call)])]));
        let result = line("user", Json::Arr(vec![Json::o(vec![("type", "tool_result".into()), ("tool_use_id", "t1".into()), ("content", "0".into())])]));
        std::fs::write(d.join("main/subagents/agent-h1.jsonl"), format!("{}\n{ran}\n{result}\n", line("user", "Count the lines.".into()))).unwrap();
        let path = |p: &str| -> Json { d.join(p).to_string_lossy().as_ref().into() };
        let job = vec![("prompt", "Count the lines of a.py and b.py.".into()), ("subagent_type", "Explore".into())];
        let j = Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", path("main.jsonl")), ("cwd", path("proj")), ("tool_input", Json::o(job))]);
        let mut done = j.clone();
        done.set("tool_response", Json::o(vec![("status", "completed".into()), ("agentId", "h1".into()), ("content", "2 lines.".into())]));
        let store = d.join("store");
        let made = |view: Option<&str>| job_for(&j, Some(&store), |_, _, _| view.map(str::to_string));
        let plain = |view: Option<&str>| with_recipe(&j, |_, _, _| view.map(str::to_string));
        // off unless set: nothing kept as a helper ends, and a helper's job byte for byte as without it
        for off in ["", "learn = off\n"] {
            std::fs::write(store.join("config"), off).unwrap();
            assert_eq!(crate::learn::keep_from(&done, &store, 1), 0, "{off:?}");
            for view in [None, Some("fewer, before you started: ...")] {
                assert_eq!(made(view), plain(view), "{off:?}");
            }
        }
        assert!(!store.join(crate::learn::DIR).exists());
        // on, and no program kept yet: the job still as without it
        std::fs::write(store.join("config"), "learn = on\n").unwrap();
        assert_eq!(made(Some("VIEW")), plain(Some("VIEW")));
        // kept as the helper ends; the next helper under the same message is offered it after the
        // recipe and before read-ahead's view; the same store, the same bytes
        assert_eq!(crate::learn::keep_from(&done, &store, 1), 1);
        let out = made(Some("VIEW")).unwrap();
        let (recipe, offer, view) = (out.find(RECIPE_MARK).unwrap(), out.find(crate::learn::MARK).unwrap(), out.find("VIEW").unwrap());
        assert!(recipe < offer && offer < view && out.contains(" a.py b.py`"), "{out}");
        assert_eq!(made(Some("VIEW")).unwrap(), out);
        // with REMEMBER on too: before its ask
        std::fs::write(store.join("config"), "learn = on\nremember = on\n").unwrap();
        let both = made(Some("VIEW")).unwrap();
        assert!(both.find(crate::learn::MARK).unwrap() < both.find(crate::remember::ASK).unwrap(), "{both}");
        // off again, the program still in the store: the job as without it
        std::fs::write(store.join("config"), "learn = off\n").unwrap();
        assert_eq!(made(Some("VIEW")), plain(Some("VIEW")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn short_report_is_off_unless_set_and_then_the_main_chat_gets_a_reply_without_its_kept_notes() {
        let d = std::env::temp_dir().join(format!("fewer-hook-short-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for sub in ["proj/.git", "store", "main/subagents"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        for f in ["a.py", "b.py"] {
            std::fs::write(d.join("proj").join(f), "RATE = 1\n").unwrap();
        }
        let said = Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", "Have a helper review a.py and b.py.".into())]))]);
        std::fs::write(d.join("main.jsonl"), said.to_string() + "\n").unwrap();
        let path = |p: &str| -> Json { d.join(p).to_string_lossy().as_ref().into() };
        let call = vec![("prompt", "Review a.py and b.py.".into()), ("subagent_type", "Explore".into())];
        let j = Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", path("main.jsonl")), ("cwd", path("proj")), ("tool_input", Json::o(call.clone()))]);
        let store = d.join("store");
        let made = |view: Option<&str>| job_for(&j, Some(&store), |_, _, _| view.map(str::to_string));
        // off unless set: a helper's job byte for byte as without REPORT SMALL
        for off in ["", "short_report = off\n"] {
            std::fs::write(store.join("config"), off).unwrap();
            for view in [None, Some("fewer, before you started: ...")] {
                assert_eq!(made(view), with_recipe(&j, |_, _, _| view.map(str::to_string)), "{off:?}");
            }
        }
        // on: the ask for notes, then for a short report, after the recipe and before read-ahead's view
        std::fs::write(store.join("config"), "short_report = on\n").unwrap();
        let out = made(Some("VIEW")).unwrap();
        let (recipe, ask, short, view) = (out.find(RECIPE_MARK).unwrap(), out.find(crate::remember::ASK).unwrap(), out.find(crate::remember::SHORT_ASK).unwrap(), out.find("VIEW").unwrap());
        assert!(recipe < ask && ask < short && short < view, "{out}");
        assert_eq!(made(Some("VIEW")).unwrap(), out);
        // the helper's own chat: its job as it got it, then the two files read
        let job = json::parse(out.as_bytes()).unwrap().get("hookSpecificOutput").and_then(|h| h.get("updatedInput")).and_then(|i| i.get("prompt")).and_then(Json::str).unwrap().to_string();
        let first = Json::o(vec![("type", "user".into()), ("message", Json::o(vec![("role", "user".into()), ("content", job.as_str().into())]))]).to_string();
        let reads: Vec<String> = ["a.py", "b.py"].iter().map(|f| call_line("Read", "file_path", &d.join("proj").join(f).to_string_lossy())).collect();
        std::fs::write(d.join("main/subagents/agent-a1.jsonl"), format!("{first}\n{}\n", reads.join("\n"))).unwrap();
        // its reply passing, as Claude Code 2.1.332 gives it (its own note of the tools used in a
        // part before the reply): the Agent tool's own result with the reply's part short, the
        // other part and every other field as they were
        let part = |kind: &str, text: Option<&str>| Json::o([Some(("type", kind.into())), text.map(|t| ("text", t.into()))].into_iter().flatten().collect());
        let used = "<tools-used-before-summary>Read</tools-used-before-summary>\n";
        let reply = "RATE is 1 in both.\n\nNotes per file:\n- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.";
        let resp = vec![("status", "completed".into()), ("agentId", "a1".into()), ("content", Json::Arr(vec![part("text", Some(used)), part("text", Some(reply))])), ("totalTokens", 1234.into())];
        let done = Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", path("main.jsonl")), ("cwd", path("proj")), ("tool_input", Json::o(call)), ("tool_response", Json::o(resp))]);
        let answer = json::parse(short_done(&done, &store, 1_000).unwrap().as_bytes()).unwrap();
        let h = answer.get("hookSpecificOutput").unwrap();
        let new = h.get("updatedToolOutput").unwrap();
        assert_eq!(h.get("hookEventName").and_then(Json::str), Some("PostToolUse"));
        let Some(Json::Arr(parts)) = new.get("content") else { panic!("{new}") };
        let got = parts[1].get("text").and_then(Json::str).unwrap();
        assert!(parts.len() == 2 && parts[0].to_string() == part("text", Some(used)).to_string(), "{new}");
        assert!(got.starts_with("RATE is 1 in both.\n\nNotes per file:\nfewer: this helper's notes on 2 files are in fewer's store, not shown here: `fewer notes ") && !got.contains("- a.py") && !got.contains("- b.py"), "{got}");
        assert_eq!((new.get("status").and_then(Json::str), new.get("agentId").and_then(Json::str), new.get("totalTokens").and_then(Json::int)), (Some("completed"), Some("a1"), Some(1234)));
        // the short result passing again, and any reply with the switch off: left as it is
        let again = Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", path("main.jsonl")), ("cwd", path("proj")), ("tool_response", new.clone())]);
        assert_eq!(short_done(&again, &store, 2_000), None);
        std::fs::write(store.join("config"), "").unwrap();
        assert_eq!(short_done(&done, &store, 2_000), None);
        // each text by itself, the parts that are no text and every other field kept; a content
        // or a result that is one text; no text changed: none
        let cut = |t: &str| t.strip_suffix(" long").map(str::to_string);
        let two = Json::o(vec![("content", Json::Arr(vec![part("text", Some("one")), part("image", None), part("text", Some("two long"))])), ("agentId", "a1".into())]);
        assert_eq!(with_texts(&two, cut).unwrap().to_string(), r#"{"content":[{"type":"text","text":"one"},{"type":"image"},{"type":"text","text":"two"}],"agentId":"a1"}"#);
        assert_eq!(with_texts(&Json::o(vec![("content", "all long".into())]), cut).unwrap().to_string(), r#"{"content":"all"}"#);
        assert_eq!(with_texts(&Json::Str("all long".into()), cut).unwrap().to_string(), r#""all""#);
        for same in [Json::o(vec![("status", "completed".into())]), Json::o(vec![("content", Json::Arr(vec![part("text", Some("one")), part("image", None)]))]), Json::Str("one".into()), Json::Null] {
            assert!(with_texts(&same, cut).is_none(), "{same}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_fresh_helpers_job_gets_fewers_record_of_the_helper_whose_note_it_holds() {
        let h = HandoffCase::new("handoff-record");
        let store = h.0.join("store");
        let first = "HANDOFF: not finished. Do not send this helper more (its chat is full): start a new fewer-worker helper with the Agent tool, giving it the original job and this note.";
        let note = format!("{first}\nDONE: src/a.rs changed: parse() takes a limit now.\nOPEN: the three callers in src/b.rs still pass none.\nFACTS: the limit is 4096 bytes (docs/limits.md, line 12).\nNEXT: change the callers, then cargo test.");
        // a helper asked for its handoff by agent-size (its mark), which then ends with its note:
        // what it changed, read and ran is in its own chat
        let ends = |id: &str, mut lines: Vec<String>, last: &str| {
            lines.insert(0, reply_line(1_000));
            lines.push(reply_line(70_000));
            assert!(h.step(id, &lines).is_some(), "{id}");
            lines.push(said_line(last));
            std::fs::write(h.chat(id), lines.join("\n") + "\n").unwrap();
        };
        let work = || vec![call_line("Read", "file_path", "/w/p/docs/limits.md"), call_line("Edit", "file_path", "/w/p/src/a.rs"), call_line("Bash", "command", "fewer read src/b.rs  src/c.rs 2>&1 || true"), call_line("Bash", "command", "cargo test parse")];
        ends("a1", work(), &note);
        let call = |chat: &str, prompt: &str| {
            let job = vec![("description", "go on".into()), ("prompt", prompt.into()), ("subagent_type", "fewer-worker".into()), ("run_in_background", true.into())];
            Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", h.0.join("proj").join(chat).to_string_lossy().as_ref().into()), ("cwd", "/w/p".into()), ("tool_input", Json::o(job))])
        };
        let given = |j: &Json, view: Option<&str>| {
            let out = json::parse(job_for(j, Some(&store), |_, _, _| view.map(str::to_string)).unwrap().as_bytes()).unwrap();
            let u = out.get("hookSpecificOutput").unwrap().get("updatedInput").unwrap();
            assert_eq!((u.get("description").and_then(Json::str), u.get("run_in_background")), (Some("go on"), Some(&Json::from(true))));
            u.get("prompt").and_then(Json::str).unwrap().to_string()
        };
        // the fresh helper's job holds the note: fewer's record of that helper after the recipe,
        // before read-ahead's view, through updatedInput (the main chat never pays for it). The
        // link is the note itself and the mark agent-size wrote: agent-done never ran here, as
        // for a background helper, and the first line may be left out
        let job = format!("Make parse() take a limit everywhere.\n\nThe helper before you stopped with this note:\n{note}");
        let got = given(&call("s1.jsonl", &job), Some("VIEW"));
        let record = got.strip_prefix(&format!("{job}\n\n{RECIPE}\n\n")).unwrap().strip_suffix("\n\nVIEW").unwrap();
        let chat = h.chat("a1").display().to_string();
        assert_eq!(
            record,
            format!(
                "fewer's record of the helper before you (it handed off; agent a1): go on from its note, and do not redo its work.\nFiles it changed: src/a.rs\nFiles it read: docs/limits.md, src/b.rs, src/c.rs\nIts last commands: `fewer read src/b.rs src/c.rs 2>&1 || true` · `cargo test parse`\nIts whole chat, word for word: {chat} (one JSON line a step: before you redo a step of it, look there with grep -o '.\\{{0,200\\}}WORDS.\\{{0,200\\}}')"
            )
        );
        let body = note.strip_prefix(first).unwrap().replace('\n', "\n  > ");
        assert!(given(&call("s1.jsonl", &format!("Go on.{body}")), None).ends_with(record));
        // nothing added, the job as without it (the recipe alone): no note in the job; the note of
        // a helper that is not this chat's; only a command shared with a note; a helper that was
        // asked but ended with a plain result, quoted in the job
        let plain = |j: &Json| assert_eq!(given(j, None), format!("{}\n\n{RECIPE}", j.get("tool_input").unwrap().get("prompt").and_then(Json::str).unwrap()));
        plain(&call("s1.jsonl", "Fix the tests."));
        plain(&call("s1.jsonl", &format!("Go on.\n{first}\nDONE: the report's first half is written in out/report.md.\nOPEN: its second half, from the part on costs.\nFACTS: 12 runs, $2.128 in all.\nNEXT: write the part on costs.")));
        std::fs::write(h.0.join("proj").join("s2.jsonl"), "{}\n").unwrap();
        plain(&call("s2.jsonl", &job));
        plain(&call("s1.jsonl", "Run the tests:\nNEXT: change the callers, then cargo test."));
        let result = "All 40 files checked: 3 findings, each with its file and line, are in out/findings.md as asked.\nNothing else is open on this job.";
        ends("a2", work(), result);
        plain(&call("s1.jsonl", &format!("Fix the findings.\n{first}\n{result}")));
        // the switch off: nothing; on again: the record
        std::fs::write(store.join("config"), "handoff_at = off\n").unwrap();
        plain(&call("s1.jsonl", &job));
        std::fs::remove_file(store.join("config")).unwrap();
        assert!(given(&call("s1.jsonl", &job), None).ends_with(record));
        // a later helper's note that carries the first one's facts on: the later helper's record
        let later = format!("{note}\nDONE too: the callers in src/b.rs pass the limit; src/c.rs is left.");
        ends("a3", vec![call_line("Write", "file_path", "/w/p/src/b.rs")], &later);
        let got = given(&call("s1.jsonl", &format!("Make parse() take a limit everywhere.\n{later}")), None);
        assert!(got.contains("agent a3): go on") && got.contains("Files it changed: src/b.rs\nIts whole chat") && !got.contains("agent a1"), "{got}");
        // two helpers that ended with the same note: which one cannot be told, so nothing
        ends("a4", work(), &later);
        plain(&call("s1.jsonl", &format!("Make parse() take a limit everywhere.\n{later}")));
    }

    #[test]
    fn fewers_record_of_a_helper_stays_under_its_cap() {
        let h = HandoffCase::new("handoff-cap");
        let long = |kind: &str, i: usize| format!("/w/p/{}/{kind}-{i:03}.rs", "deep/".repeat(30));
        let mut lines = vec![reply_line(1_000)];
        for i in 0..60 {
            lines.push(call_line("Read", "file_path", &long("read", i)));
            lines.push(call_line("Edit", "file_path", &long("changed", i)));
            lines.push(call_line("Bash", "command", &format!("cargo test case_{i:03} -- {}", "--nocapture ".repeat(40))));
        }
        lines.push(reply_line(90_000));
        assert!(h.step("big", &lines).is_some());
        let note = "HANDOFF: not finished. Do not send this helper more (its chat is full): start a new Explore helper with the Agent tool, giving it the original job and this note.\nDONE: sixty files changed under deep/, each with its test run.\nOPEN: the files from 060 on.\nFACTS: none beyond the files themselves.\nNEXT: go on with changed-060.rs.";
        lines.push(said_line(note));
        std::fs::write(h.chat("big"), lines.join("\n") + "\n").unwrap();
        let j = Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", h.0.join("proj").join("s1.jsonl").to_string_lossy().as_ref().into()), ("cwd", "/w/p".into()), ("tool_input", Json::o(vec![("prompt", note.into())]))]);
        let record = earlier_helper(&j, note, &h.0.join("store")).unwrap();
        // (about 1,500 characters at most, whatever the helper did: the newest of each list, "…"
        // for the older ones, and where its chat is kept always)
        assert!(record.chars().count() <= crate::handoff::RECORD_CHARS && crate::handoff::RECORD_CHARS == 1_500, "{}", record.chars().count());
        assert!(record.contains("Files it changed: …, ") && record.contains("changed-059.rs") && !record.contains("changed-049.rs"), "{record}");
        assert!(record.contains("Files it read: …, ") && record.contains("read-059.rs") && record.contains("Its last commands: …") && record.contains("`cargo test case_059 -- --nocapture"), "{record}");
        assert!(record.contains(&format!("Its whole chat, word for word: {}", h.chat("big").display())) && record.lines().count() == 5, "{record}");
    }

    #[test]
    fn fewers_record_of_a_helper_split_by_a_clear_names_each_part() {
        let h = HandoffCase::new("handoff-split");
        let proj = h.0.join("proj");
        std::fs::create_dir_all(proj.join("s2").join("subagents")).unwrap();
        std::fs::write(proj.join("s2.jsonl"), "{}\n").unwrap();
        let note = "HANDOFF: not finished. Do not send this helper more (its chat is full): start a new fewer-worker helper with the Agent tool, giving it the original job and this note.\nDONE: src/a.rs changed: parse() takes a limit now.\nOPEN: the three callers in src/b.rs still pass none.\nFACTS: the limit is 4096 bytes (docs/limits.md, line 12).\nNEXT: change the callers, then cargo test.";
        // a background helper asked for its handoff (its mark in the store); then a /clear of the
        // main chat: its first lines stay under s1, the rest goes under the fresh chat s2, whose
        // first line names the last line of the part before (hook::helper_parts)
        let before = [reply_line(1_000), call_line("Read", "file_path", "/w/p/docs/limits.md"), call_line("Edit", "file_path", "/w/p/src/a.rs")];
        let after = [call_line("Bash", "command", "cargo test parse"), call_line("Edit", "file_path", "/w/p/src/b.rs"), reply_line(70_000), said_line(note)];
        assert!(h.step("sp", &[before.to_vec(), vec![reply_line(70_000)]].concat()).is_some());
        let line = |l: &String, parent: &str, uuid: String| format!(r#"{{"parentUuid":{parent},"uuid":"{uuid}",{}"#, &l[1..]);
        let parent = |i: usize| if i == 0 { "null".to_string() } else { format!("\"u{i}\"") };
        let lines: Vec<String> = before.iter().chain(&after).enumerate().map(|(i, l)| line(l, &parent(i), format!("u{}", i + 1))).collect();
        let (old, new) = (h.chat("sp"), proj.join("s2").join("subagents").join("agent-sp.jsonl"));
        std::fs::write(&old, lines[..3].join("\n") + "\n").unwrap();
        std::fs::write(&new, lines[3..].join("\n") + "\n").unwrap();
        // the fresh helper's job, given in the fresh chat, holds the note: the record shows what
        // the helper did in both parts, and where each part is, the first to the last
        let at = |chat: &str| Json::o(vec![("tool_name", "Agent".into()), ("transcript_path", proj.join(chat).to_string_lossy().as_ref().into()), ("cwd", "/w/p".into()), ("tool_input", Json::o(vec![("prompt", note.into())]))]);
        let record = earlier_helper(&at("s2.jsonl"), note, &h.0.join("store")).unwrap();
        assert_eq!(
            record,
            format!(
                "fewer's record of the helper before you (it handed off; agent sp): go on from its note, and do not redo its work.\nFiles it changed: src/a.rs, src/b.rs\nFiles it read: docs/limits.md\nIts last commands: `cargo test parse`\nIts whole chat, word for word: {} then {} (one JSON line a step: before you redo a step of it, look there with grep -o '.\\{{0,200\\}}WORDS.\\{{0,200\\}}')",
                old.display(),
                new.display()
            )
        );
        // from the chat it started in, its part there ends with no note: no record
        assert_eq!(earlier_helper(&at("s1.jsonl"), note, &h.0.join("store")), None);
    }

    #[test]
    fn commands_read_as_the_shell_reads_them() {
        let p = pipelines(r#"cd /w && A=1 cargo test 2>&1 | grep -E "test result|FAILED"; echo 'a b' x\ y"#);
        assert_eq!(p, [
            vec![vec!["cd", "/w"]],
            vec![vec!["A=1", "cargo", "test", "2>&1"], vec!["grep", "-E", "test result|FAILED"]],
            vec![vec!["echo", "a b", "x y"]],
        ]);
        assert_eq!(pipelines("make &> out.txt & wait || true"), [vec![vec!["make", "&>", "out.txt"]], vec![vec!["wait"]], vec![vec!["true"]]]);
        assert_eq!(program(&["sudo".into(), "-E".into(), "/usr/bin/make".into(), "-j8".into()]).map(|p| p.0), Some("make"));
        assert_eq!(program(&["timeout".into(), "600".into(), "env".into(), "X=1".into(), "go".into(), "test".into()]).map(|p| p.0), Some("go"));
    }

    #[test]
    fn a_run_then_fewers_reads_splits_where_the_reads_start() {
        let run = (1..=150).map(|i| format!("test_add_{i:03} (tests.test_calc.TestCalc) ... ok\n")).collect::<String>() + "FAILED (failures=1)\n";
        let reads = "== calc.py (7 lines)\n1 def add(a, b):\n== tests/test_calc.py (3 lines)\n1 import unittest\n";
        let text = format!("{run}{reads}");
        let c = "python3 -m pytest -q 2>&1 || python3 -m unittest -v 2>&1 || true; fewer read calc.py tests/test_calc.py";
        assert_eq!(run_then_reads(c, &text), Some((run.as_str(), reads)));
        // (two reads in a row; a read's options before its files)
        let c2 = "cargo test 2>&1 || true; fewer read --max 3000 calc.py; fewer table data.csv";
        assert_eq!(run_then_reads(c2, &text).map(|(a, _)| a.len()), Some(run.len()));
        // not split: no run before the reads, reads not last, a run already cut down, no header
        assert_eq!(run_then_reads("fewer read calc.py", &text), None);
        assert_eq!(run_then_reads("ls; fewer read calc.py", &text), None);
        assert_eq!(run_then_reads("fewer read calc.py; cargo test", &text), None);
        assert_eq!(run_then_reads("cargo test 2>&1 | tail -5; fewer read calc.py", &text), None);
        assert_eq!(run_then_reads("cargo test; fewer read other.py", &text), None);
    }

    #[test]
    fn runs_and_logs_are_shortened_files_and_searches_are_not() {
        let code = "fn main() {\n    println!(\"hi\");\n}\n".repeat(100);
        let log = (0..300).map(|i| format!("2026-11-23 12:00:{:02} INFO served request {i}\n", i % 60)).collect::<String>();
        let syslog = (0..300).map(|i| format!("Nov 23 12:00:{:02} host sshd[{i}]: Accepted key\n", i % 60)).collect::<String>();
        for c in [
            "cargo test",
            "cd /w && cargo test --release 2>&1",
            "cargo +nightly clippy --all-targets",
            "python3 -m pytest -q",
            "FEWER_HOME=/x python3 -I -m unittest -v",
            "sudo -E make -j8",
            "npx vitest run",
            "env FOO=1 go test ./...",
            "timeout 600 cargo test",
            "./gradlew build",
            "npm --silent test",
            "docker compose logs web",
        ] {
            assert!(worth_shortening(c, code.as_bytes()), "{c}");
        }
        for c in [
            "cat src/main.rs",
            "git diff",
            "sed -n 1,400p src/main.rs",
            "rg -n fn src",
            "cargo test 2>&1 | tail -30",
            "cargo test 2>&1 | grep -E \"test result|FAILED\"",
            "python3 -I checks/x.py out",
            "fewer run --short -- cargo test",
            "/opt/fewer/fewer sessions sync",
            "FEWER_FULL=1 cargo test",
            "ls -la",
        ] {
            assert!(!worth_shortening(c, code.as_bytes()), "{c}");
        }
        // a log is shortened whatever printed it, unless a filter cut it down already
        assert!(worth_shortening("cat /var/log/app.log", log.as_bytes()));
        assert!(worth_shortening("tail -n 500 /var/log/system.log", syslog.as_bytes()));
        assert!(!worth_shortening("cat /var/log/app.log | grep -v DEBUG", log.as_bytes()));
        assert!(!log_like(b"-rw-r--r--  1 me  staff  123 Nov 23 12:34 a.txt\n"));
        assert!(log_like(b"[ERROR] it broke\n[WARN] careful\nplain\n"));
    }

    /// A Maven log of the trials' shape (made up): `n` lines of a test run, then a test's failure,
    /// the results, BUILD FAILURE and Maven's last words (19 lines).
    fn maven(n: usize) -> String {
        let mut s: String = (0..n).map(|i| format!("[INFO] Tests run: 4, Failures: 0, Errors: 0, Skipped: 0, Time elapsed: 0.0{} s -- in com.example.calc.Case{i:03}Test\n", i % 10)).collect();
        s.push_str("[ERROR] Tests run: 3, Failures: 1, Errors: 0, Skipped: 0, Time elapsed: 0.041 s <<< FAILURE! -- in com.example.calc.PriceTest\n");
        s.push_str("[ERROR] com.example.calc.PriceTest.roundsHalfUp -- Time elapsed: 0.012 s <<< FAILURE!\n");
        s.push_str("org.opentest4j.AssertionFailedError: expected: <10.05> but was: <10.04>\n\tat com.example.calc.PriceTest.roundsHalfUp(PriceTest.java:42)\n");
        s.push_str("[INFO] \n[INFO] Results:\n[INFO] \n[ERROR] Failures: \n[ERROR]   PriceTest.roundsHalfUp:42 expected: <10.05> but was: <10.04>\n[INFO] \n");
        s.push_str("[ERROR] Tests run: 284, Failures: 1, Errors: 0, Skipped: 0\n[INFO] \n[INFO] ------------------------------------------------------------------------\n[INFO] BUILD FAILURE\n");
        s.push_str("[INFO] ------------------------------------------------------------------------\n[INFO] Total time:  14.203 s\n[INFO] Finished at: 2026-12-09T10:00:00Z\n");
        s.push_str("[ERROR] Failed to execute goal org.apache.maven.plugins:maven-surefire-plugin:3.2.5:test (default-test) on project calc: There are test failures.\n[ERROR] -> [Help 1]\n");
        s
    }

    #[test]
    fn a_long_output_its_own_tail_or_head_cut_gets_the_short_view_saying_so() {
        use crate::short::Cut;
        // `| tail -100` let 100 lines of a Maven log through, past 4,000 bytes: the short view,
        // naming the filter, with the errors, the results and the end
        let log = maven(81);
        assert_eq!(log.lines().count(), 100);
        let c = "cd calc && mvn -B test 2>&1 | tail -100";
        assert!(!worth_shortening(c, log.as_bytes()), "worth_shortening alone leaves it whole, as before");
        let cut = cut_down(c, log.as_bytes());
        assert_eq!(cut, Some(Cut { filter: "tail -100".into() }));
        let tags = crate::catalog::Tags { name: c.into(), file_ms: Some(1_763_900_000_000), zone: None, arrivals: None, errs: Vec::new(), files: Vec::new() };
        let v = crate::short::view_cut(c, "r7", "exit 0", None, log.as_bytes(), &tags, 1_763_900_000_000, cut.as_ref());
        assert!(v.starts_with("cd calc && mvn -B test 2>&1 | tail -100: exit 0; the output as the command's own `| tail -100` let it through, every line of it one call away; 100 lines saved as r7\n"), "{v}");
        for l in ["[ERROR]   PriceTest.roundsHalfUp:42 expected: <10.05> but was: <10.04>", "[ERROR] Tests run: 284, Failures: 1, Errors: 0, Skipped: 0", "[INFO] BUILD FAILURE", "\nlast lines:\n", "  100 [ERROR] -> [Help 1]\nthe whole output (100 lines)"] {
            assert!(v.contains(l), "{l}: {v}");
        }
        assert!(v.len() < log.len() / 3, "{} bytes of {}", v.len(), log.len());
        // left whole, as before: an output its filter left short; grep's matches; another filter,
        // or a tail not last; a head (the view would show only its first lines); a diff; a file;
        // search results; no run (a log, a file's or a query's rows, a diff: rows with clock times
        // read as a log's); another run or filtered pipeline; fewer's own output; FEWER_FULL=1; no
        // filter at all (worth_shortening's to say)
        let code = "fn main() {\n    println!(\"hi\");\n}\n".repeat(100);
        // (`docker logs` and `kubectl logs` are runs, as worth_shortening has them: whatever they print)
        assert_eq!(cut_down("docker logs web 2>&1 | tail -n 200", code.as_bytes()).map(|c| c.filter), Some("tail -n 200".to_string()));
        let short: String = log.lines().skip(70).map(|l| format!("{l}\n")).collect();
        assert!(short.lines().count() <= WHOLE_LINES && short.len() <= WHOLE_BYTES);
        let diff = (0..200).map(|i| format!("+2026-11-23 12:00:{:02} INFO line {i}\n", i % 60)).collect::<String>();
        let matches = (0..100).map(|i| format!("2026-11-23 12:{:02}:{:02} WARN db timeout after 30 s, query {i}\n", i / 60, i % 60)).collect::<String>();
        let rows = (0..100).map(|i| format!("2024-01-02 09:{:02}:00,AAPL,{}.25,{}.50,{}\n", i % 60, 180 + i % 7, 181 + i % 7, 1000 + i)).collect::<String>();
        let head: String = log.lines().take(50).map(|l| format!("{l}\n")).collect();
        assert!([&matches, &rows].iter().all(|t| log_like(t.as_bytes()) && t.lines().count() > WHOLE_LINES), "long rows that read as a log's");
        for (c, t) in [
            ("./mvnw -q verify 2>&1 | head -50", &head),
            ("mvn -B compile 2>&1 | head -300", &log),
            ("zgrep -h ERROR logs/app.log.gz | tail -100", &matches),
            ("find logs -name '*.log' | xargs grep -h timeout | tail -100", &matches),
            ("mvn -B test 2>&1 | xargs grep -h timeout | tail -100", &matches),
            ("mvn -B test 2>&1 | zgrep -v DEBUG | tail -100", &log),
            ("cat data/prices.csv | head -100", &rows),
            ("cat data/prices.csv | tail -100", &rows),
            ("python3 query.py | head -100", &rows),
            ("sqlite3 app.db 'select * from prices' | tail -100", &rows),
            ("gh pr diff 7 | head -300", &diff),
            ("gh pr diff 7 | tail -300", &diff),
            ("cat logs/app.log | tail -300", &log),
            ("mvn -B test 2>&1 | tail -30", &short),
            ("mvn -B test 2>&1 | grep -E \"ERROR|FAIL\"", &log),
            ("mvn -B test 2>&1 | grep -v DEBUG | tail -100", &log),
            ("mvn -B test 2>&1 | tail -100 | sort", &log),
            ("mvn -B test 2>&1 | sed -n 1,200p", &log),
            ("git diff | head -200", &diff),
            ("diff -u a.log b.log | tail -200", &diff),
            ("cat src/main.rs | head -300", &code),
            ("rg -n INFO target/logs | head -100", &log),
            ("grep -h INFO target/logs/a.log | tail -100", &log),
            ("mvn compile 2>&1 | tail -5; mvn test", &log),
            ("mvn compile; mvn -B test 2>&1 | tail -100", &log),
            ("mvn -B test 2>&1 | tail -100; cat out.log | tail -5", &log),
            ("fewer run --short -- mvn test | tail -100", &log),
            ("FEWER_FULL=1 mvn -B test 2>&1 | tail -100", &log),
            ("mvn -B test 2>&1", &log),
        ] {
            assert_eq!(cut_down(c, t.as_bytes()), None, "{c}");
        }
    }
}
