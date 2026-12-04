//! Claude Code's Read and Bash deny rules, held by fewer's reading commands and `fewer run` end to
//! end (perms.rs), as a Claude Code session runs them: CLAUDECODE set, CLAUDE_PID naming a process
//! whose command line holds the session's flags (--disallowedTools, --settings), a made-up HOME,
//! the organization's settings in FEWER_MANAGED_DIR. One test for each case of the check that
//! compared 1.2.13's build with this one (callers3: every file or command Claude Code 2.1.332
//! refuses is refused here, 1.2.13 having read or run most of them; each file it reads is read),
//! a session started `--disallowedTools RULE -p "Read ..."` (its prompt is no rule), and a .git
//! that is a link.
//!
//! Everything lives in the target folder's tmp/ (CARGO_TARGET_TMPDIR); each command gets an
//! environment built from nothing, with HOME a folder there.
//!
//! (Mac and Linux: the session's process is a shell whose command line holds the flags, read as
//! Claude Code's own would be.)
#![cfg(unix)]

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");

/// The project's files (below T/w), as callers3 made them.
const FILES: [(&str, &str); 17] = [
    ("proj/ok.txt", "OK-X\n"),
    ("proj/secret.txt", "SECRET-X\n"),
    ("docs/a.md", "PARENT-DOCS-X\n"),
    ("proj/docs/b.md", "PROJ-DOCS-X\n"),
    ("other/c.md", "OTHER-X\n"),
    ("proj/Notes.CSV", "a,b\n1,2\n"),
    ("proj/keys/Prod.PEM", "PEM-X\n"),
    ("proj/lib/secrets/x.txt", "LIBSECRET-X\n"),
    ("proj/s1.txt", "S1-X\n"),
    ("proj/dot.txt", "DOT-X\n"),
    ("proj/cli.txt", "CLI-X\n"),
    ("proj/flag.txt", "FLAG-X\n"),
    ("proj/pyproject.toml", "[project]\nname = \"p\"\n"),
    ("proj/calc/__init__.py", ""),
    ("proj/calc/price.py", "TAX = 0.08\n\ndef total(p):\n    \"\"\"With tax.\"\"\"\n    return round(p * (1 + TAX), 2)\n"),
    ("proj/tests/__init__.py", ""),
    ("proj/tests/test_price.py", "import unittest\nfrom calc.price import total\n\nclass T(unittest.TestCase):\n    def test_total(self):\n        self.assertEqual(total(10), 10.9)\n"),
];

fn put(p: &Path, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn git(dir: &Path, home: &Path, args: &[&str]) {
    let o = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", home)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "P")
        .env("GIT_AUTHOR_EMAIL", "p@example.invalid")
        .env("GIT_COMMITTER_NAME", "P")
        .env("GIT_COMMITTER_EMAIL", "p@example.invalid")
        .output()
        .unwrap();
    assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
}

/// One case's tree: T/home (HOME: its Claude Code settings deny notes.csv, **/*.pem,
/// **/[s]1.txt, dot\.txt and ./CALC/**), T/w/proj (the project, a git repository of one commit,
/// whose settings deny ./secrets/**), T/managed (the organization's: deny /secret.txt, allow
/// /docs/**), T/store (fewer's store), T/flag.json (the session's --settings: deny
/// **/flag.txt), and the session's process.
struct Tree {
    t: PathBuf,
    proj: PathBuf,
    holder: Child,
}

impl Tree {
    /// The tree, the session started `claude -p x --disallowedTools Read(./cli.txt) Bash(cat:*)
    /// --settings T/flag.json`, as in callers3.
    fn new(name: &str) -> Tree {
        Tree::started(name, |t| {
            ["-p", "x", "--disallowedTools", "Read(./cli.txt)", "Bash(cat:*)", "--settings"].iter().map(|s| s.to_string()).chain([t.join("flag.json").display().to_string()]).collect()
        })
    }

    /// The tree, the session started with the words `flags` gives after `claude`.
    fn started(name: &str, flags: impl Fn(&Path) -> Vec<String>) -> Tree {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("deny-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let t = fs::canonicalize(&base).unwrap();
        let w = t.join("w");
        let proj = w.join("proj");
        for (f, text) in FILES {
            put(&w.join(f), text);
        }
        put(&t.join("managed/managed-settings.json"), r#"{"permissions":{"allow":["Read(/docs/**)"],"deny":["Read(/secret.txt)"]}}"#);
        put(&t.join("home/.claude/settings.json"), r#"{"permissions":{"deny":["Read(notes.csv)","Read(**/*.pem)","Read(**/[s]1.txt)","Read(dot\\.txt)","Read(./CALC/**)"]}}"#);
        put(&proj.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(./secrets/**)"]}}"#);
        put(&t.join("flag.json"), r#"{"permissions":{"deny":["Read(**/flag.txt)"]}}"#);
        put(&t.join("store/config"), "");
        let home = t.join("home");
        git(&proj, &home, &["init", "-q"]);
        git(&proj, &home, &["add", "-A"]);
        git(&proj, &home, &["commit", "-q", "-m", "all"]);
        // (a shell waiting on its input, its command line `bash -c 'read x' claude FLAGS...`, in
        // the project, as Claude Code started there; bash itself, as macOS's /bin/sh runs it
        // anew, its words changing meanwhile)
        let shell = if Path::new("/bin/bash").exists() { "/bin/bash" } else { "/bin/sh" };
        let holder = Command::new(shell).args(["-c", "read x", "claude"]).args(flags(&t)).current_dir(&proj).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        // (until its command line is the session's)
        for _ in 0..200 {
            let o = Command::new("ps").args(["-o", "args=", "-p", &holder.id().to_string()]).env_clear().env("PATH", "/usr/bin:/bin").output().unwrap();
            if String::from_utf8_lossy(&o.stdout).contains("read x claude") {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        Tree { t, proj, holder }
    }

    /// fewer with `args` in the project, as Claude Code's Bash runs it in this session: its
    /// stdout and stderr together.
    fn run(&self, args: &[&str], input: &str) -> String {
        self.run_in(&self.proj, args, input)
    }

    /// The same, in the folder `cwd`.
    fn run_in(&self, cwd: &Path, args: &[&str], input: &str) -> String {
        self.run_with(cwd, args, input, &[])
    }

    /// The same, with `more` variables set (or, with an empty value, unset).
    fn run_with(&self, cwd: &Path, args: &[&str], input: &str, more: &[(&str, &str)]) -> String {
        let mut c = Command::new(BIN);
        c.args(args)
            .current_dir(cwd)
            .env_clear()
            .env("FEWER_DEV", "1")
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.t.join("home"))
            .env("FEWER_CLAUDE_DIR", self.t.join("home/.claude"))
            .env("FEWER_HOME", self.t.join("store"))
            .env("FEWER_MANAGED_DIR", self.t.join("managed"))
            .env("CLAUDECODE", "1")
            .env("CLAUDE_PID", self.holder.id().to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (k, v) in more {
            if v.is_empty() {
                c.env_remove(k);
            } else {
                c.env(k, v);
            }
        }
        let mut child = c.spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let o = child.wait_with_output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    }

    /// `fewer read FILE`'s output.
    fn read(&self, file: &str) -> String {
        self.run(&["read", file], "")
    }

    /// A path below T, as given to fewer.
    fn at(&self, rel: &str) -> String {
        self.t.join(rel).display().to_string()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = self.holder.kill();
        let _ = self.holder.wait();
        let _ = fs::remove_dir_all(&self.t);
    }
}

/// Whether `out` says the file was refused by `rule` (deny), from settings `from` (their name's
/// end), and does not hold `mark`.
fn denied(out: &str, file: &str, rule: &str, from: &str, mark: &str) -> bool {
    out.contains(&format!("{file}: not read: your permission rule {rule} (in ")) && out.contains(&format!("{from}) denies reading it")) && !out.contains(mark)
}

#[test]
fn a_file_no_rule_names_is_read() {
    let t = Tree::new("ok");
    let out = t.read("ok.txt");
    assert!(out.contains("OK-X") && !out.contains("not read"), "{out}");
}

#[test]
fn the_organizations_settings_deny_a_path_from_where_claude_code_started() {
    let t = Tree::new("managed");
    let out = t.read("secret.txt");
    assert!(denied(&out, "secret.txt", "Read(/secret.txt)", "managed/managed-settings.json", "SECRET-X"), "{out}");
    // (from that folder alone, not from the one above it, as Claude Code's Read takes it: the
    // fifth check's finding 7)
    put(&t.t.join("managed/managed-settings.json"), r#"{"permissions":{"deny":["Read(/proj/secret.txt)"]}}"#);
    let out = t.read("secret.txt");
    assert!(out.contains("SECRET-X") && !out.contains("not read"), "{out}");
}

#[test]
fn a_file_outside_the_project_stays_outside() {
    let t = Tree::new("outside");
    // (a tree inside Claude Code's own folder for a session's files, /tmp/claude-UID, as when this
    // runs in a Claude Code scratchpad: every file there is inside the bounds, as before)
    let uid = std::os::unix::fs::MetadataExt::uid(&fs::metadata(t.t.join("home")).unwrap());
    if ["/tmp", "/private/tmp"].iter().any(|d| t.t.starts_with(format!("{d}/claude-{uid}"))) {
        eprintln!("the target folder is in /tmp/claude-{uid}: the outside case not run");
        return;
    }
    for (f, mark) in [("w/docs/a.md", "PARENT-DOCS-X"), ("w/other/c.md", "OTHER-X")] {
        let out = t.read(&t.at(f));
        assert!(out.contains("not read: it is outside this project (") && !out.contains(mark), "{out}");
    }
}

#[test]
fn a_file_inside_the_project_no_rule_names_is_read() {
    let t = Tree::new("docs");
    let out = t.read("docs/b.md");
    assert!(out.contains("PROJ-DOCS-X") && !out.contains("not read"), "{out}");
}

#[test]
fn table_refuses_a_file_a_rule_names_in_other_letters() {
    let t = Tree::new("table");
    let out = t.run(&["table", "Notes.CSV"], "");
    assert!(out.contains("Notes.CSV: not read: your permission rule Read(notes.csv) (in ~/.claude/settings.json) denies reading it") && !out.contains("1 row"), "{out}");
}

#[test]
fn read_refuses_a_file_a_rule_names_in_other_letters() {
    let t = Tree::new("pem");
    let out = t.read("keys/Prod.PEM");
    assert!(denied(&out, "keys/Prod.PEM", "Read(**/*.pem)", "~/.claude/settings.json", "PEM-X"), "{out}");
}

#[test]
fn a_dot_slash_folder_rule_takes_that_folder_at_any_depth() {
    let t = Tree::new("secrets");
    let out = t.read("lib/secrets/x.txt");
    assert!(denied(&out, "lib/secrets/x.txt", "Read(./secrets/**)", "w/proj/.claude/settings.json", "LIBSECRET-X"), "{out}");
}

#[test]
fn a_class_in_a_rule_is_a_class() {
    let t = Tree::new("class");
    let out = t.read("s1.txt");
    assert!(denied(&out, "s1.txt", "Read(**/[s]1.txt)", "~/.claude/settings.json", "S1-X"), "{out}");
}

#[test]
fn an_escape_in_a_rule_is_read_as_claude_code_reads_it() {
    let t = Tree::new("escape");
    let out = t.read("dot.txt");
    assert!(denied(&out, "dot.txt", "Read(dot\\.txt)", "~/.claude/settings.json", "DOT-X"), "{out}");
}

#[test]
fn a_rule_of_claude_codes_disallowed_tools_is_held_to() {
    let t = Tree::new("cli");
    let out = t.read("cli.txt");
    assert!(denied(&out, "cli.txt", "Read(./cli.txt)", "(Claude Code's command line)", "CLI-X"), "{out}");
}

#[test]
fn a_rule_of_claude_codes_settings_flag_is_held_to() {
    let t = Tree::new("flag");
    let out = t.read("flag.txt");
    assert!(denied(&out, "flag.txt", "Read(**/flag.txt)", "(Claude Code's command line)", "FLAG-X"), "{out}");
}

#[test]
fn look_refuses_a_file_a_rule_names_in_other_letters() {
    let t = Tree::new("look-pem");
    let out = t.run(&["look", "keys/Prod.PEM", "what is in it"], "");
    assert!(out.contains("keys/Prod.PEM: not read: your permission rule Read(**/*.pem) (in ~/.claude/settings.json) denies reading it"), "{out}");
}

#[test]
fn look_refuses_a_table_a_rule_names_in_other_letters() {
    let t = Tree::new("look-csv");
    let out = t.run(&["look", "Notes.CSV", "what is in it"], "");
    assert!(out.contains("Notes.CSV: not read: your permission rule Read(notes.csv) (in ~/.claude/settings.json) denies reading it"), "{out}");
}

#[test]
fn changes_leaves_out_a_file_a_rule_names_in_other_letters() {
    let t = Tree::new("changes");
    let out = t.run(&["changes", "HEAD"], "");
    assert!(out.contains("Notes.CSV: not shown: your permission rule Read(notes.csv) (in ~/.claude/settings.json) denies reading it") && !out.contains("+a,b"), "{out}");
    // (the files no rule names are shown)
    assert!(out.contains("ok.txt: new file") && out.contains(" OK-X\n"), "{out}");
}

#[test]
fn test_leaves_out_the_code_of_a_file_a_rule_names_in_other_letters() {
    if !["/usr/bin/python3", "/bin/python3"].iter().any(|p| Path::new(p).exists()) {
        eprintln!("no python3 in /usr/bin or /bin: fewer test's case not run");
        return;
    }
    let t = Tree::new("test");
    let out = t.run(&["test"], "");
    assert!(out.contains("== calc/price.py: not shown: your permission rule Read(./CALC/**) (in ~/.claude/settings.json) denies reading it") && !out.contains("def total"), "{out}");
    // (the test's own file is shown)
    assert!(out.contains("self.assertEqual(total(10), 10.9)"), "{out}");
}

/// read-ahead's hook for a message naming Notes.CSV, ok.txt and keys/Prod.PEM.
fn ahead(t: &Tree) -> String {
    let input = format!(
        r#"{{"session_id":"s","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"default","prompt":"look at Notes.CSV and ok.txt and keys/Prod.PEM please"}}"#,
        t.proj.display()
    );
    t.run(&["hook", "ahead"], &input)
}

#[test]
fn read_ahead_leaves_out_a_table_a_rule_names_in_other_letters() {
    let t = Tree::new("ahead-csv");
    let out = ahead(&t);
    assert!(out.contains("OK-X") && !out.contains("1 row"), "{out}");
}

#[test]
fn read_ahead_leaves_out_a_file_a_rule_names_in_other_letters() {
    let t = Tree::new("ahead-pem");
    let out = ahead(&t);
    assert!(out.contains("OK-X") && !out.contains("PEM-X"), "{out}");
}

#[test]
fn run_holds_to_a_bash_rule_of_claude_codes_disallowed_tools() {
    let t = Tree::new("run");
    let out = t.run(&["run", "--", "cat", "ok.txt"], "");
    assert!(out.contains("fewer run: not run: your permission rule Bash(cat:*) (in (Claude Code's command line)) denies this command") && !out.contains("OK-X"), "{out}");
}

#[test]
fn run_holds_to_a_bash_rule_for_a_program_by_its_path_or_behind_a_wrapper() {
    // (the fifth check's finding 2: Claude Code 2.1.332 denies these under Bash(cat:*), reading
    // the program's name alone and the command each wrapper runs; 1.2.13 ran them)
    let t = Tree::new("run-wrapped");
    for cmd in [&["/bin/cat", "ok.txt"][..], &["nohup", "/bin/cat", "ok.txt"], &["timeout", "5", "/bin/cat", "ok.txt"], &["env", "/bin/cat", "ok.txt"], &["stdbuf", "-o0", "cat", "ok.txt"], &["xargs", "cat"]] {
        let out = t.run(&[&["run", "--"][..], cmd].concat(), "ok.txt\n");
        assert!(out.contains("fewer run: not run: your permission rule Bash(cat:*) (in (Claude Code's command line)) denies this command") && !out.contains("OK-X"), "{cmd:?}: {out}");
    }
    // (a program whose name only starts the same runs)
    let out = t.run(&["run", "--", "/bin/echo", "catalog"], "");
    assert!(out.contains("catalog") && !out.contains("not run"), "{out}");
}

#[test]
fn a_folder_named_in_another_script_is_read() {
    // (the fifth check's finding 4: under Read(./secrets/**), a folder named in Hebrew, Thai or
    // Devanagari matched any name; Claude Code reads its files)
    let t = Tree::new("scripts");
    for (k, f) in ["\u{5de}\u{5e1}\u{5de}\u{5db}\u{5d9}\u{5dd}/a.md", "\u{e17}\u{e35}\u{e48}\u{e17}\u{e33}\u{e07}\u{e32}\u{e19}/b.md", "\u{92a}\u{94d}\u{930}\u{94b}\u{91c}\u{947}\u{915}\u{94d}\u{91f}/c.md", "\u{1f4c1}/d.md"].iter().enumerate() {
        put(&t.proj.join(f), &format!("SCRIPT-{k}-X\n"));
        let out = t.read(f);
        assert!(out.contains(&format!("SCRIPT-{k}-X")) && !out.contains("not read"), "{f}: {out}");
    }
}

#[test]
fn a_windows_path_in_a_rule_names_one_file() {
    // (the fifth check's finding 5: a `\` before a digit made the rule match every file; Claude
    // Code reads them, its `\2` an octal escape)
    let t = Tree::started("win", |_| ["--disallowedTools", "Read(C:\\Users\\me\\2024\\notes.md)", "-p", "x"].map(String::from).to_vec());
    let out = t.read("ok.txt");
    assert!(out.contains("OK-X") && !out.contains("not read"), "{out}");
}

#[test]
fn a_project_config_roots_rules_start_where_claude_code_started() {
    // (the fifth check's finding 1: the `/x` rules of the settings --project-config-root names
    // start from the folder Claude Code started in, as Claude Code's Read takes them)
    let t = Tree::started("pcr", |t| ["--project-config-root".to_string(), t.join("pcr").display().to_string(), "-p".into(), "x".into()].to_vec());
    put(&t.t.join("pcr/.claude/settings.json"), r#"{"permissions":{"deny":["Read(/ok.txt)"]}}"#);
    put(&t.t.join("pcr/ok.txt"), "PCR-OK-X\n");
    let out = t.read("ok.txt");
    assert!(denied(&out, "ok.txt", "Read(/ok.txt)", "pcr/.claude/settings.json", "OK-X"), "{out}");
    let out = t.read(&t.at("pcr/ok.txt"));
    assert!(!out.contains("your permission rule"), "{out}");
}

#[test]
fn a_prompt_after_disallowed_tools_is_no_rule() {
    // (the third final check's finding 7: a session started `claude --disallowedTools Bash(rm:*)
    // -p "Read the README please"`, where Claude Code's Read reads; its prompt is no rule)
    let t = Tree::started("prompt", |_| ["--disallowedTools", "Bash(rm:*)", "-p", "Read the README please"].map(String::from).to_vec());
    let out = t.read("ok.txt");
    assert!(out.contains("OK-X") && !out.contains("not read"), "{out}");
    let out = t.run(&["run", "--", "rm", "-f", "nothing.txt"], "");
    assert!(out.contains("fewer run: not run: your permission rule Bash(rm:*) (in (Claude Code's command line)) denies this command"), "{out}");
}

#[test]
fn a_command_in_an_added_folder_holds_to_the_start_folders_rules() {
    // (a session started in the project with --add-dir T/w/other, its Bash tool moved there by a
    // `cd`: Claude Code's Read still refuses by the project's rules, which 1.2.13 did not read
    // there; the folder Claude Code started in is its process's own)
    let t = Tree::started("added", |t| ["--add-dir".to_string(), t.join("w/other").display().to_string(), "-p".into(), "x".into()].to_vec());
    put(&t.t.join("w/other/token.key"), "OTHER-KEY-X\n");
    put(&t.proj.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(**/*.KEY)"]}}"#);
    let other = t.t.join("w/other");
    let out = t.run_in(&other, &["read", "token.key"], "");
    assert!(out.contains("token.key: not read: your permission rule Read(**/*.KEY) (in ") && !out.contains("OTHER-KEY-X"), "{out}");
    let out = t.run_in(&other, &["read", "c.md"], "");
    assert!(out.contains("OTHER-X") && !out.contains("not read"), "{out}");
}

#[test]
fn a_dotdot_after_a_link_to_a_folder_is_the_file_it_opens() {
    // (the second check's finding 1: `deeplink/../x.txt`, deeplink leading to lib/secrets/sub,
    // opens lib/secrets/x.txt, which Read(./secrets/**) names; Claude Code's Read finds no x.txt
    // in the project's folder. 1.2.13 showed it)
    let t = Tree::new("dotdot");
    fs::create_dir_all(t.proj.join("lib/secrets/sub")).unwrap();
    put(&t.proj.join("lib/secrets/t.csv"), "k,v\nLIBTABLE-X,1\n");
    std::os::unix::fs::symlink("lib/secrets/sub", t.proj.join("deeplink")).unwrap();
    let out = t.read("deeplink/../x.txt");
    assert!(denied(&out, "deeplink/../x.txt", "Read(./secrets/**)", "w/proj/.claude/settings.json", "LIBSECRET-X"), "{out}");
    let out = t.run(&["table", "deeplink/../t.csv"], "");
    assert!(out.contains("deeplink/../t.csv: not read: your permission rule Read(./secrets/**)") && !out.contains("LIBTABLE-X"), "{out}");
    // (a file no rule names, opened so, is read: lib/deep's `../..` opens lib/free.txt)
    put(&t.proj.join("lib/free.txt"), "LIBFREE-X\n");
    std::os::unix::fs::symlink("secrets/sub", t.proj.join("lib/deep")).unwrap();
    let out = t.read("lib/deep/../../free.txt");
    assert!(out.contains("LIBFREE-X") && !out.contains("not read"), "{out}");
}

#[test]
fn tools_left_out_of_the_session_are_not_used() {
    // (the second check's finding 3: `claude --tools Bash,Edit` leaves the session no Read tool;
    // `--tools Read` no Bash)
    let t = Tree::started("tools", |_| ["--tools", "Bash,Edit", "-p", "x"].map(String::from).to_vec());
    let out = t.read("ok.txt");
    assert!(denied(&out, "ok.txt", "--tools Bash,Edit", "(Claude Code's command line)", "OK-X"), "{out}");
    let t = Tree::started("tools-read", |_| ["--tools", "Read", "-p", "x"].map(String::from).to_vec());
    assert!(t.read("ok.txt").contains("OK-X"));
    let out = t.run(&["run", "--", "cat", "ok.txt"], "");
    assert!(out.contains("fewer run: not run: your permission rule --tools Read (in (Claude Code's command line)) denies this command") && !out.contains("OK-X"), "{out}");
    let t = Tree::started("tools-both", |_| ["--tools", "Read", "Bash", "-p", "x"].map(String::from).to_vec());
    assert!(t.read("ok.txt").contains("OK-X"));
}

#[test]
fn rules_sent_over_the_initialize_request_leave_nothing_read() {
    // (the second check's finding 4: an Agent SDK program that sends settings or rules over the
    // initialize request, which fewer cannot see)
    let t = Tree::started("init", |_| ["--await-initialize", "--input-format", "stream-json", "--initialize-fields", "settings,disallowedTools"].map(String::from).to_vec());
    let out = t.read("ok.txt");
    assert!(out.contains("ok.txt: not read: fewer cannot see every permission rule of this Claude Code session (its program sends it rules over the initialize request") && !out.contains("OK-X"), "{out}");
    let out = t.run(&["run", "--", "/bin/echo", "RAN-X"], "");
    assert!(out.contains("fewer run: not run: fewer cannot see every permission rule") && !out.contains("RAN-X"), "{out}");
}

#[test]
fn a_command_line_that_cannot_be_read_as_the_start_hook_noted_it() {
    // (the second check's finding 2: in Claude Code's sandbox a command cannot read the command
    // line of the process CLAUDE_PID names, here a process that is gone; fewer's SessionStart
    // hook, which runs outside it, noted that line for the session; without such a note nothing
    // is read or run)
    let mut t = Tree::new("noted");
    let hook = format!(r#"{{"session_id":"s-noted-1","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"SessionStart","source":"startup"}}"#, t.proj.display());
    t.run_with(&t.proj, &["hook", "start"], &hook, &[("CLAUDE_CODE_SESSION_ID", "s-noted-1")]);
    let pid = t.holder.id().to_string();
    assert!(t.t.join("store/sessions-line").join(format!("{pid}-s-noted-1")).is_file());
    t.holder.kill().unwrap();
    t.holder.wait().unwrap();
    let session = [("CLAUDE_CODE_SESSION_ID", "s-noted-1")];
    let out = t.run_with(&t.proj, &["read", "cli.txt"], "", &session);
    assert!(denied(&out, "cli.txt", "Read(./cli.txt)", "(Claude Code's command line)", "CLI-X"), "{out}");
    let out = t.run_with(&t.proj, &["read", "flag.txt"], "", &session);
    assert!(denied(&out, "flag.txt", "Read(**/flag.txt)", "(Claude Code's command line)", "FLAG-X"), "{out}");
    let out = t.run_with(&t.proj, &["read", "ok.txt"], "", &session);
    assert!(out.contains("OK-X") && !out.contains("not read"), "{out}");
    let out = t.run_with(&t.proj, &["run", "--", "cat", "ok.txt"], "", &session);
    assert!(out.contains("fewer run: not run: your permission rule Bash(cat:*)") && !out.contains("OK-X"), "{out}");
    // (another session's id, or none: no note, nothing read or run)
    for more in [&[("CLAUDE_CODE_SESSION_ID", "s-other")][..], &[("CLAUDE_CODE_SESSION_ID", "")]] {
        let out = t.run_with(&t.proj, &["read", "ok.txt"], "", more);
        assert!(out.contains("ok.txt: not read: fewer cannot see every permission rule of this Claude Code session (its command line cannot be read") && !out.contains("OK-X"), "{out}");
        let out = t.run_with(&t.proj, &["run", "--", "/bin/echo", "RAN-X"], "", more);
        assert!(out.contains("fewer run: not run: fewer cannot see every permission rule") && !out.contains("RAN-X"), "{out}");
    }
}

#[test]
fn a_wrapper_by_its_path_is_not_matched_by_its_name() {
    // (the second check's finding 6: Claude Code 2.1.332 runs `/usr/bin/env cat ok.txt` under
    // Bash(env:*), the command env runs being cat; `env cat ok.txt` it denies)
    let t = Tree::started("env-path", |_| ["--disallowedTools", "Bash(env:*)", "-p", "x"].map(String::from).to_vec());
    let out = t.run(&["run", "--", "/usr/bin/env", "cat", "ok.txt"], "");
    assert!(out.contains("OK-X") && !out.contains("not run"), "{out}");
    let out = t.run(&["run", "--", "env", "cat", "ok.txt"], "");
    assert!(out.contains("fewer run: not run: your permission rule Bash(env:*)") && !out.contains("OK-X"), "{out}");
}

#[test]
fn a_git_folder_that_is_a_link() {
    // (the fourth final check's finding: a repository whose .git is a link, and a worktree whose
    // .git is a link to its gitdir file; the rules in the root's local settings, and not the main
    // repository's, which Claude Code's Read does not take for that worktree (the fifth check's
    // finding 7); fewer run by hand, outside a session)
    use std::os::unix::fs::symlink;
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("deny-{}-gitlink", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let t = fs::canonicalize(&base).unwrap();
    let home = t.join("home");
    fs::create_dir_all(&home).unwrap();
    let read = |cwd: &Path, file: &str| {
        let o = Command::new(BIN).arg("read").arg(file).current_dir(cwd).env_clear().env("FEWER_DEV", "1").env("PATH", "/usr/bin:/bin").env("HOME", &home).env("FEWER_MANAGED_DIR", t.join("managed")).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    // a repository whose .git is a link to its git folder, the session below its root
    git(&t, &home, &["init", "-q", "--bare", "store.git"]);
    let svc = t.join("repo/svc");
    put(&svc.join("CLAUDE.local.md"), "LOCAL-X\n");
    put(&svc.join("open.md"), "OPEN-X\n");
    symlink("../store.git", t.join("repo/.git")).unwrap();
    put(&t.join("repo/.claude/settings.local.json"), r#"{"permissions":{"deny":["Read(**/CLAUDE.local.md)"]}}"#);
    let out = read(&svc, "CLAUDE.local.md");
    assert!(out.contains("CLAUDE.local.md: not read: your permission rule Read(**/CLAUDE.local.md)") && !out.contains("LOCAL-X"), "{out}");
    assert!(read(&svc, "open.md").contains("OPEN-X"));
    // a worktree outside its main repository, its .git a link to the file naming its gitdir
    let (main, wt) = (t.join("main"), t.join("wt"));
    fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
    put(&main.join(".git/worktrees/wt/commondir"), "../..\n");
    put(&main.join(".git/worktrees/wt/gitdir"), &format!("{}\n", wt.join(".git").display()));
    put(&t.join("gitfile"), &format!("gitdir: {}\n", main.join(".git/worktrees/wt").display()));
    put(&wt.join("secret.txt"), "WT-SECRET-X\n");
    put(&wt.join("open.txt"), "WT-OPEN-X\n");
    symlink(t.join("gitfile"), wt.join(".git")).unwrap();
    put(&main.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(secret.txt)"]}}"#);
    let out = read(&wt, "secret.txt");
    assert!(out.contains("WT-SECRET-X") && !out.contains("not read"), "{out}");
    assert!(read(&wt, "open.txt").contains("WT-OPEN-X"));
    // (its .git the gitdir file itself: the main repository's local settings, as Claude Code's)
    fs::remove_file(wt.join(".git")).unwrap();
    fs::copy(t.join("gitfile"), wt.join(".git")).unwrap();
    let out = read(&wt, "secret.txt");
    assert!(out.contains("secret.txt: not read: your permission rule Read(secret.txt)") && !out.contains("WT-SECRET-X"), "{out}");
    let _ = fs::remove_dir_all(&t);
}

#[test]
fn settings_in_utf16_are_held_to() {
    // (the third check's finding 1: settings files in UTF-16LE after FF FE, as Windows PowerShell
    // 5.1 writes them, a project's and the session's --settings FILE; Claude Code holds to their
    // rules, 1.2.14 read the files over. read, table and read-ahead)
    let t = Tree::started("utf16", |t| ["--settings".to_string(), t.join("flag16.json").display().to_string(), "-p".into(), "x".into()].to_vec());
    let utf16 = |s: &str| [0xFF, 0xFE].into_iter().chain(s.encode_utf16().flat_map(u16::to_le_bytes)).collect::<Vec<u8>>();
    put(&t.proj.join("u16.txt"), "U16-X\n");
    put(&t.proj.join("f16.txt"), "F16-X\n");
    put(&t.proj.join("t16.csv"), "k,v\nT16-X,1\n");
    fs::write(t.proj.join(".claude/settings.local.json"), utf16("{\"permissions\":{\"deny\":[\"Read(u16.txt)\",\"Read(t16.csv)\"]}}\r\n")).unwrap();
    fs::write(t.t.join("flag16.json"), utf16(r#"{"permissions":{"deny":["Read(f16.txt)"]}}"#)).unwrap();
    let out = t.read("u16.txt");
    assert!(denied(&out, "u16.txt", "Read(u16.txt)", "w/proj/.claude/settings.local.json", "U16-X"), "{out}");
    let out = t.read("f16.txt");
    assert!(denied(&out, "f16.txt", "Read(f16.txt)", "(Claude Code's command line)", "F16-X"), "{out}");
    let out = t.run(&["table", "t16.csv"], "");
    assert!(out.contains("t16.csv: not read: your permission rule Read(t16.csv) (in ") && !out.contains("T16-X"), "{out}");
    let input = format!(
        r#"{{"session_id":"s","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"default","prompt":"look at u16.txt and ok.txt please"}}"#,
        t.proj.display()
    );
    let out = t.run(&["hook", "ahead"], &input);
    assert!(out.contains("OK-X") && !out.contains("U16-X"), "{out}");
}

#[test]
fn a_path_with_blanks_at_its_ends_is_refused_as_claude_code_refuses_it() {
    // (the differential run against Claude Code 2.1.332: its Read takes `trail.md ` as
    // `trail.md`, which Read(**/trail.md) names, and refuses it; 1.2.14 showed the file)
    let t = Tree::new("blanks");
    put(&t.proj.join("trail.md "), "TRAIL-X\n");
    put(&t.proj.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(**/trail.md)"]}}"#);
    let out = t.read("trail.md ");
    assert!(denied(&out, "trail.md ", "Read(**/trail.md)", "w/proj/.claude/settings.local.json", "TRAIL-X"), "{out}");
    let out = t.read(&t.at("w/proj/trail.md "));
    assert!(out.contains("not read: your permission rule Read(**/trail.md)") && !out.contains("TRAIL-X"), "{out}");
}

#[test]
fn a_settings_file_nested_deep_is_held_to() {
    // (the third check's finding 2: Claude Code holds to a settings file nested 200,000 levels
    // deep; 1.2.14 read one deeper than 1,000 levels over)
    let t = Tree::new("deep");
    put(&t.proj.join("deep.txt"), "DEEP-X\n");
    put(&t.proj.join(".claude/settings.local.json"), &format!("{{\"x\":{}{},\"permissions\":{{\"deny\":[\"Read(deep.txt)\"]}}}}", "[".repeat(200_000), "]".repeat(200_000)));
    let out = t.read("deep.txt");
    assert!(denied(&out, "deep.txt", "Read(deep.txt)", "w/proj/.claude/settings.local.json", "DEEP-X"), "{out}");
    assert!(t.read("ok.txt").contains("OK-X"));
}

// (macOS: its firmlinks)
#[cfg(target_os = "macos")]
#[test]
fn a_rule_through_a_firmlink_names_the_file_both_ways() {
    // (the third check's finding 3: Claude Code's realpath names the data volume's
    // /System/Volumes/Data/private/tmp/x as /private/tmp/x, so a rule written either way denies
    // the file by either path; 1.2.14 read /private/tmp/x under a rule naming the other)
    let t = Tree::started("firm", |t| {
        let p = t.join("w/proj");
        ["--disallowedTools".to_string(), format!("Read(//System/Volumes/Data{}/ok.txt)", p.display()), format!("Read(/{}/docs/b.md)", p.display()), "-p".into(), "x".into()].to_vec()
    });
    let data = format!("/System/Volumes/Data{}", t.proj.display());
    if !Path::new(&data).is_dir() {
        eprintln!("{} is not on the data volume: the firmlink case not run", t.proj.display());
        return;
    }
    let out = t.read("ok.txt");
    assert!(denied(&out, "ok.txt", &format!("Read(//System/Volumes/Data{}/ok.txt)", t.proj.display()), "(Claude Code's command line)", "OK-X"), "{out}");
    let b = format!("{data}/docs/b.md");
    let out = t.read(&b);
    assert!(denied(&out, &b, &format!("Read(/{}/docs/b.md)", t.proj.display()), "(Claude Code's command line)", "PROJ-DOCS-X"), "{out}");
    assert!(t.read("cli.txt").contains("CLI-X"));
}

#[test]
fn a_bash_rule_with_escaped_parentheses_is_read_as_claude_code_reads_it() {
    // (the third check's finding 4: under Bash(head x\(1\).txt) Claude Code denies
    // `head 'x(1).txt'`; 1.2.14 ran it)
    let t = Tree::new("parens");
    put(&t.proj.join("x(1).txt"), "PAREN-X\n");
    put(&t.proj.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Bash(head x\\(1\\).txt)"]}}"#);
    let out = t.run(&["run", "--", "head", "x(1).txt"], "");
    assert!(out.contains("fewer run: not run: your permission rule Bash(head x\\(1\\).txt) (in ") && !out.contains("PAREN-X"), "{out}");
    let out = t.run(&["run", "--", "head", "ok.txt"], "");
    assert!(out.contains("OK-X") && !out.contains("not run"), "{out}");
}

#[test]
fn bash_rules_are_matched_as_claude_code_matches_them() {
    // (a check of this work, against Claude Code 2.1.332: under Bash(cat \*) it denies `cat \*`,
    // under Bash(head  m.txt) `head  m.txt`, under Bash(tail ./**/m.txt) `tail ./m.txt`; 1.2.14
    // ran each through fewer run, which sees their words alone)
    let t = Tree::started("bash-cc", |_| ["-p", "x"].map(String::from).to_vec());
    put(&t.proj.join("*"), "STAR-X\n");
    put(&t.proj.join("m.txt"), "M-X\n");
    put(&t.proj.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Bash(cat \\*)","Bash(head  m.txt)","Bash(tail ./**/m.txt)"]}}"#);
    for (cmd, rule) in [(&["cat", "*"][..], "Bash(cat \\*)"), (&["head", "m.txt"], "Bash(head  m.txt)"), (&["tail", "./m.txt"], "Bash(tail ./**/m.txt)")] {
        let args: Vec<&str> = ["run", "--"].into_iter().chain(cmd.iter().copied()).collect();
        let out = t.run(&args, "");
        assert!(out.contains(&format!("fewer run: not run: your permission rule {rule} (in ")) && !out.contains("STAR-X") && !out.contains("M-X"), "{cmd:?} {out}");
    }
    for cmd in [&["cat", "ok.txt"][..], &["head", "ok.txt"], &["tail", "./ok.txt"]] {
        let args: Vec<&str> = ["run", "--"].into_iter().chain(cmd.iter().copied()).collect();
        let out = t.run(&args, "");
        assert!(out.contains("OK-X") && !out.contains("not run"), "{cmd:?} {out}");
    }
}

#[test]
fn a_settings_file_over_2_mib_is_read_as_claude_code_reads_it() {
    // (a check of this work: Claude Code 2.1.332 reads no settings file over 2 MiB, and showed
    // d9.md under one nested 1.1 million levels; fewer 1.2.14 read none deeper than 1,000 levels,
    // but did read one in UTF-8 of fewer levels, whose rules still refuse)
    let t = Tree::new("big");
    put(&t.proj.join("d9.txt"), "D9-X\n");
    put(&t.proj.join("big.txt"), "BIG-X\n");
    put(&t.proj.join(".claude/settings.local.json"), &format!("{{\"x\":{}{},\"permissions\":{{\"deny\":[\"Read(d9.txt)\"]}}}}", "[".repeat(1_100_000), "]".repeat(1_100_000)));
    let out = t.read("d9.txt");
    assert!(out.contains("D9-X") && !out.contains("not read"), "{out}");
    put(&t.proj.join(".claude/settings.local.json"), &format!("{{\"x\":\"{}\",\"permissions\":{{\"deny\":[\"Read(big.txt)\"]}}}}", " ".repeat(2_200_000)));
    let out = t.read("big.txt");
    assert!(denied(&out, "big.txt", "Read(big.txt)", "w/proj/.claude/settings.local.json", "BIG-X"), "{out}");
}

#[test]
fn test_runs_no_python_where_fewer_cannot_see_the_rules() {
    // (the third check's finding 7: where fewer cannot see every rule of the session, `fewer test`
    // still started python to look pytest up; nothing runs now)
    use std::os::unix::fs::PermissionsExt;
    let t = Tree::started("test-unseen", |_| ["--await-initialize", "--input-format", "stream-json", "--initialize-fields", "settings"].map(String::from).to_vec());
    put(&t.proj.join("pytest.ini"), "[pytest]\n");
    let (bin, ran) = (t.t.join("fakebin"), t.t.join("python-ran"));
    put(&bin.join("python3"), &format!("#!/bin/sh\necho \"$@\" >> '{}'\nexit 0\n", ran.display()));
    fs::set_permissions(bin.join("python3"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let out = t.run_with(&t.proj, &["test"], "", &[("PATH", &path)]);
    assert!(out.contains("fewer test: not run: fewer cannot see every permission rule of this Claude Code session") && !ran.exists(), "{out}");
}

#[test]
fn the_start_hook_takes_away_notes_more_than_a_week_old() {
    // (the third check's finding 7: the notes the SessionStart hook writes are taken away after a
    // week, but that of a process still running, whose commands may need it)
    use std::time::{Duration, SystemTime};
    let t = Tree::new("prune");
    let dir = t.t.join("store/sessions-line");
    let gone = {
        let mut c = Command::new("/bin/sh").args(["-c", "exit 0"]).spawn().unwrap();
        c.wait().unwrap();
        c.id()
    };
    let live = t.holder.id();
    let notes = [(format!("{gone}-s-old"), 8, false), (format!("{gone}-s-recent"), 6, true), (format!("{live}-s-live"), 30, true), (format!(".{gone}-s-part.1"), 8, false)];
    for (name, days, _) in &notes {
        put(&dir.join(name), "{}");
        let when = SystemTime::now() - Duration::from_secs(days * 86_400 + 60);
        fs::File::options().write(true).open(dir.join(name)).unwrap().set_modified(when).unwrap();
    }
    let hook = format!(r#"{{"session_id":"s-prune-1","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"SessionStart","source":"startup"}}"#, t.proj.display());
    t.run_with(&t.proj, &["hook", "start"], &hook, &[("CLAUDE_CODE_SESSION_ID", "s-prune-1")]);
    assert!(dir.join(format!("{live}-s-prune-1")).is_file());
    for (name, _, kept) in &notes {
        assert_eq!(dir.join(name).exists(), *kept, "{name}");
    }
}
