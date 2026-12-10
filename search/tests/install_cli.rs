//! `install claude` and `uninstall claude` end to end, with stdin not a terminal
//! (checks/install_check.py checks the questions, with a terminal from Python's pty module):
//! claude found through FEWER_CLAUDE_BIN (a path, or a name on PATH), or missing; in development
//! nothing without FEWER_CLAUDE_BIN, and never the claude of an editor's Claude Code extension;
//! the exact `claude mcp add` arguments; no --yes; --dry-run; no store; Homebrew's install,
//! update and uninstall (this program in a made-up Cellar, run through its link, with a stand-in
//! brew: never the computer's own Homebrew).
//!
//! claude is always the stub (tests/data/claude-stub), copied into the target folder's tmp/
//! (CARGO_TARGET_TMPDIR); the PATH given to the program is checked to hold no other claude,
//! and HOME is a folder there too, checked to stay empty.
//!
//! (Mac and Linux: the stub is a shell script run as a program, which Windows cannot run.)
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");
const STUB: &str = include_str!("data/claude-stub");
const SYSTEM_PATH: &str = "/usr/bin:/bin";

struct Case {
    base: PathBuf,
    stub_dir: PathBuf,
    home: PathBuf,
}

impl Case {
    fn new(name: &str) -> Case {
        // the real claude must not be on the PATH the program gets
        for d in SYSTEM_PATH.split(':') {
            assert!(!Path::new(d).join("claude").exists(), "{d}/claude exists: these tests would find it");
        }
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("install-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let stub_dir = base.join("stub");
        fs::create_dir_all(&stub_dir).unwrap();
        fs::create_dir_all(base.join("fakehome")).unwrap();
        fs::write(stub_dir.join("claude"), STUB).unwrap();
        fs::set_permissions(stub_dir.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
        Case { home: base.join("home"), stub_dir, base }
    }

    fn stub(&self) -> PathBuf {
        self.stub_dir.join("claude")
    }

    /// The program with a clean environment: PATH without claude, HOME and the store in this
    /// case's folder, claude given by FEWER_CLAUDE_BIN.
    fn cmd(&self, args: &[&str]) -> Command {
        self.cmd_of(Path::new(BIN), args)
    }

    /// The same, run as `prog` (Homebrew's link to a copy of it).
    fn cmd_of(&self, prog: &Path, args: &[&str]) -> Command {
        let mut c = Command::new(prog);
        c.args(args)
            .env_clear().env("FEWER_DEV", "1")
            .env("PATH", SYSTEM_PATH)
            .env("HOME", self.base.join("fakehome"))
            .env("FEWER_HOME", &self.home)
            .env("FEWER_CLAUDE_BIN", self.stub())
            .stdin(Stdio::null());
        c
    }

    fn calls(&self) -> Vec<Vec<String>> {
        let b = fs::read(self.stub_dir.join("calls")).unwrap_or_default();
        b.split(|&c| c == 0x1e).filter(|c| !c.is_empty()).map(|c| c.split(|&x| x == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect()).collect()
    }

    fn registered(&self) -> Option<String> {
        fs::read_to_string(self.stub_dir.join("server-fewer")).ok()
    }

    fn done(self) {
        // the program never wrote into HOME
        assert_eq!(fs::read_dir(self.base.join("fakehome")).unwrap().count(), 0);
        fs::remove_dir_all(&self.base).unwrap();
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|a| a.to_string()).collect()
}

fn ok(o: &Output) -> String {
    assert!(o.status.success(), "{:?}\n{}\n{}", o.status, text(&o.stdout), text(&o.stderr));
    text(&o.stdout)
}

#[test]
fn registers_with_the_exact_arguments() {
    let c = Case::new("exact");
    let home = c.home.display().to_string();
    let out = ok(&c.cmd(&["install", "claude", "--yes"]).output().unwrap());
    let add = strings(&["mcp", "add", "--scope", "user", "fewer", "-e", &format!("FEWER_HOME={home}"), "--", BIN, "mcp"]);
    // (then whether Claude Code has Fewer's plugin, and its adding: by default, --yes too)
    assert_eq!(
        c.calls(),
        [
            strings(&["mcp", "get", "fewer"]),
            add,
            strings(&["plugin", "list", "--json"]),
            strings(&["plugin", "marketplace", "list", "--json"]),
            strings(&["plugin", "marketplace", "add", "--scope", "user", "hazemdawahi/fewer"]),
            strings(&["plugin", "install", "--scope", "user", "fewer@fewer"]),
        ]
    );
    // the stub read them as claude does: user scope, this program, mcp, the store
    assert_eq!(c.registered().unwrap(), format!("scope=user\ncommand={BIN}\narg=mcp\nenv=FEWER_HOME={home}\n"));
    assert!(out.contains(&format!("Added stdio MCP server fewer with command: {BIN} mcp to user config\n")), "{out}");
    assert!(out.ends_with("  fewer off      turn fewer off (fewer on turns it back on)\n"), "{out}");
    // no one to ask the sessions question: the config holds only the plugin's records (what
    // fewer added, for uninstall)
    assert_eq!(fs::read_to_string(c.home.join("config")).unwrap(), "savers.plugin = yes\nsavers.plugin_added = marketplace,plugin\n");
    // again: registered already, nothing else run
    let out = ok(&c.cmd(&["install", "claude", "--yes"]).output().unwrap());
    assert!(out.starts_with("Claude Code has an MCP server named fewer already"), "{out}");
    // (the first install's six, then one look: the plugin, recorded, is not looked for again)
    assert_eq!(c.calls().len(), 7);
    c.done();
}

/// An update (the install it runs: FEWER_UPDATE=1) brings Fewer's plugin up with Claude Code's
/// own commands when Claude Code has it from Fewer's marketplace: updated and said (from which
/// version to which); not there: nothing, and nothing installed; a failing command, a plugin from
/// a folder or another marketplace: the two chat commands, exit 0 as before; --no-plugin (the
/// update's flag, FEWER_UPDATE_NO_PLUGIN=1 for the install) and an earlier no leave it alone.
#[test]
fn an_update_brings_fewers_plugin_up() {
    let c = Case::new("pupdate");
    let claude = c.base.join("claude");
    ok(&c.cmd(&["install", "claude", "--yes"]).env("FEWER_CLAUDE_DIR", &claude).output().unwrap());
    let plugin_file = c.stub_dir.join("plugin-fewer@fewer-user");
    let mkt_file = c.stub_dir.join("marketplace-fewer");
    assert!(plugin_file.exists() && mkt_file.exists());
    let update = |extra: &[(&str, &str)]| {
        let mut cmd = c.cmd(&["install", "claude", "--yes"]);
        cmd.env("FEWER_UPDATE", "1").env("FEWER_CLAUDE_DIR", &claude);
        for (k, v) in extra {
            cmd.env(k, v);
        }
        ok(&cmd.output().unwrap())
    };
    let plugin_calls = |from: usize| c.calls().into_iter().skip(from).filter(|a| a[0] == "plugin").map(|a| a[1..].join(" ")).collect::<Vec<_>>();
    let hand = "To update it, type in a Claude Code chat: /plugin marketplace update fewer, then /plugin update fewer@fewer";
    let flat = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    // the plugin there and older: updated, and said from which version to which
    fs::write(c.stub_dir.join("latest-version"), "1.3.0\n").unwrap();
    let n = c.calls().len();
    let out = update(&[]);
    assert!(out.contains("Updating Fewer's plugin with Claude Code. This can take a minute…\n✓ Fewer's plugin is updated from 1.2.12 to 1.3.0: new chats use it.\n"), "{out}");
    assert_eq!(
        plugin_calls(n),
        ["list --json", "marketplace list --json", "list --json", "marketplace update fewer", "update --scope user fewer@fewer", "list --json"]
    );
    assert!(fs::read_to_string(&plugin_file).unwrap().contains("version=1.3.0"));
    // (again: already the newest)
    let out = update(&[]);
    assert!(out.contains("\n✓ Fewer's plugin is at the newest version (1.3.0).\n"), "{out}");
    // the command fails: the two commands said, exit as before (0)
    fs::write(c.stub_dir.join("fail-update"), "").unwrap();
    let out = update(&[]);
    assert!(flat(&out).contains(&format!("Fewer's plugin was not updated. Claude Code said: Failed to update plugin \"fewer@fewer\": Plugin \"fewer@fewer\" is not installed at user scope. {hand}")), "{out}");
    fs::remove_file(c.stub_dir.join("fail-update")).unwrap();
    // no network for the marketplace
    fs::write(c.stub_dir.join("fail-marketplace"), "").unwrap();
    let out = update(&[]);
    assert!(flat(&out).contains(&format!("Fewer's plugin was not updated. Claude Code said: Failed to update marketplace 'fewer': Failed to refresh from GitHub: Failed to connect to github.com port 443 after 1 ms: Couldn't connect to server. {hand}")), "{out}");
    fs::remove_file(c.stub_dir.join("fail-marketplace")).unwrap();
    // a Claude Code with no plugin commands: the same two commands, nothing started
    fs::write(c.stub_dir.join("no-plugin-commands"), "").unwrap();
    let out = update(&[]);
    assert!(flat(&out).contains(&format!("Fewer's plugin was not updated. This Claude Code is too old for it: update Claude Code first. {hand}")) || !out.contains("Fewer's plugin was not updated"), "{out}");
    fs::remove_file(c.stub_dir.join("no-plugin-commands")).unwrap();
    assert!(!c.stub_dir.join("chat-started").exists());
    // --no-plugin: nothing run, nothing said
    fs::write(c.stub_dir.join("latest-version"), "1.4.0\n").unwrap();
    let n = c.calls().len();
    let out = update(&[("FEWER_UPDATE_NO_PLUGIN", "1")]);
    assert!(plugin_calls(n).is_empty() && !out.contains("Fewer's plugin"), "{out}");
    // an earlier no stands
    let config = fs::read_to_string(c.home.join("config")).unwrap();
    fs::write(c.home.join("config"), config.replace("savers.plugin = yes", "savers.plugin = no")).unwrap();
    let n = c.calls().len();
    let out = update(&[]);
    assert!(plugin_calls(n).is_empty() && !out.contains("Fewer's plugin"), "{out}");
    fs::write(c.home.join("config"), &config).unwrap();
    // a marketplace added by hand from a folder: left, the two commands said
    fs::write(&mkt_file, "scope=user\nsource=directory\nrepo=/somewhere/fewer\n").unwrap();
    let n = c.calls().len();
    let out = update(&[]);
    assert!(flat(&out).contains(&format!("Fewer's plugin was not updated. It was not added from Fewer's marketplace (a folder of your own?). {hand}")), "{out}");
    assert!(!plugin_calls(n).iter().any(|a| a.contains("update")), "{:?}", plugin_calls(n));
    // not there: nothing updated, nothing installed, nothing said
    fs::write(&mkt_file, "scope=user\nrepo=hazemdawahi/fewer\n").unwrap();
    fs::remove_file(&plugin_file).unwrap();
    let n = c.calls().len();
    let out = update(&[]);
    assert!(!out.contains("Fewer's plugin"), "{out}");
    assert_eq!(plugin_calls(n), ["list --json"]);
    assert!(!plugin_file.exists());
    c.done();
}

#[test]
fn finds_a_named_claude_on_path() {
    // FEWER_CLAUDE_BIN a name: looked up on the PATH given (here the stub's folder)
    let c = Case::new("path");
    let path = format!("{}:{SYSTEM_PATH}", c.stub_dir.display());
    // (without the plugin: its uninstall is checked elsewhere)
    let out = ok(&c.cmd(&["install", "claude", "--yes", "--no-plugin"]).env("FEWER_CLAUDE_BIN", "claude").env("PATH", &path).output().unwrap());
    assert!(out.contains("\n       claude mcp add --scope user fewer -e "), "{out}");
    assert!(c.registered().is_some());
    let out = ok(&c.cmd(&["uninstall", "claude", "--yes"]).env("FEWER_CLAUDE_BIN", "claude").env("PATH", &path).output().unwrap());
    assert!(out.contains("The command:\n  claude mcp remove --scope user fewer\nRemoved MCP server fewer from user config\n"), "{out}");
    // (after the install's: mcp get, mcp add and plugin list)
    assert_eq!(c.calls()[3..], [strings(&["mcp", "get", "fewer"]), strings(&["mcp", "remove", "--scope", "user", "fewer"])]);
    assert!(c.registered().is_none());
    c.done();
}

#[test]
fn claude_missing_or_not_set() {
    let c = Case::new("missing");
    let home = c.home.display().to_string();
    // FEWER_CLAUDE_BIN names no program: the command to run later, exit 1 (nothing done: a
    // script that removes the programs after it must not go on)
    let missing = c.base.join("nowhere").join("claude");
    let o = c.cmd(&["install", "claude"]).env("FEWER_CLAUDE_BIN", &missing).output().unwrap();
    let out = text(&o.stdout);
    assert_eq!(o.status.code(), Some(1), "{out}");
    assert!(out.ends_with(&format!("When Claude Code is installed, run fewer install again (or, for fewer's MCP server alone: the command below).\n  {} mcp add --scope user fewer -e FEWER_HOME={home} -- {BIN} mcp\n", missing.display())), "{out}");
    // (uninstall: exit 3, Claude Code not found and nothing of fewer in its settings: install.sh
    // may remove the programs then)
    let o = c.cmd(&["uninstall", "claude"]).env("FEWER_CLAUDE_BIN", &missing).output().unwrap();
    let out = text(&o.stdout);
    assert_eq!(o.status.code(), Some(3), "{out}");
    assert!(out.ends_with(&format!("so fewer's MCP server cannot be taken out of Claude Code now. When Claude Code is there, run:\n  {} mcp remove --scope user fewer\n", missing.display())), "{out}");
    // in development, FEWER_CLAUDE_BIN not set: exit 2 and how to set it, even with the stub on PATH
    let path = format!("{}:{SYSTEM_PATH}", c.stub_dir.display());
    for args in [&["install", "claude", "--yes"][..], &["install", "claude", "--dry-run"], &["uninstall", "claude", "--yes"]] {
        let o = c.cmd(args).env_remove("FEWER_CLAUDE_BIN").env("PATH", &path).output().unwrap();
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(o.stdout.is_empty());
        let err = text(&o.stderr);
        assert!(err.contains("FEWER_CLAUDE_BIN is not set. In development (FEWER_DEV), fewer runs Claude Code's `claude` only from FEWER_CLAUDE_BIN"), "{args:?}: {err}");
        assert!(err.ends_with(&format!("  FEWER_CLAUDE_BIN=\"$(command -v claude)\" fewer {}\n", args[0])), "{err}");
    }
    assert!(c.calls().is_empty() && !c.home.exists());
    c.done();
}

#[test]
fn development_never_runs_an_editors_claude() {
    // a made-up home whose VS Code holds Claude Code's extension, its claude the stub: in
    // development claude comes only from FEWER_CLAUDE_BIN, so that one is never run
    let c = Case::new("dev-editor");
    let home = c.base.join("editor-home");
    let ext = home.join(".vscode").join("extensions").join("anthropic.claude-code-2.1.333").join("resources").join("native-binary");
    fs::create_dir_all(&ext).unwrap();
    fs::write(ext.join("claude"), STUB).unwrap();
    fs::set_permissions(ext.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
    let o = c.cmd(&["install", "claude", "--yes"]).env_remove("FEWER_CLAUDE_BIN").env("HOME", &home).output().unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", text(&o.stderr));
    let o = c.cmd(&["install", "claude", "--yes"]).env("FEWER_CLAUDE_BIN", "claude").env("HOME", &home).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stdout).starts_with("FEWER_CLAUDE_BIN=claude was not found on PATH. "), "{}", text(&o.stdout));
    let o = c.cmd(&["helper", "say hi"]).env_remove("FEWER_CLAUDE_BIN").env("HOME", &home).output().unwrap();
    assert!(o.status.code() == Some(1) && text(&o.stderr).contains("FEWER_CLAUDE_BIN is not set"), "{}", text(&o.stderr));
    // (the stub keeps its calls beside it)
    assert!(!ext.join("calls").exists() && c.calls().is_empty());
    c.done();
}

#[test]
fn asks_only_a_terminal() {
    let c = Case::new("no-terminal");
    // stdin /dev/null, and a pipe holding "y": not a terminal, so nothing is registered
    for input in [None, Some("y\ny\n")] {
        let mut cmd = c.cmd(&["install", "claude"]);
        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        if let Some(i) = input {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(i.as_bytes()).unwrap();
        }
        let o = child.wait_with_output().unwrap();
        assert_eq!(o.status.code(), Some(1));
        assert!(text(&o.stderr).contains("not registered: stdin is not a terminal"), "{}", text(&o.stderr));
        assert!(!text(&o.stdout).contains("[y/N]"));
    }
    // --dry-run: shown, nothing changed
    let out = ok(&c.cmd(&["install", "claude", "--dry-run"]).output().unwrap());
    assert!(out.contains("\nDry run: nothing was changed. "), "{out}");
    // (and whether the plugin's question would be asked: Claude Code's list of plugins)
    let get = strings(&["mcp", "get", "fewer"]);
    assert_eq!(c.calls(), [get.clone(), get.clone(), get, strings(&["plugin", "list", "--json"])]);
    assert!(c.registered().is_none());
    assert!(!c.home.exists());
    // uninstall, the same: not a terminal, no --yes
    c.cmd(&["install", "claude", "--yes"]).output().unwrap();
    let o = c.cmd(&["uninstall", "claude"]).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(text(&o.stderr).contains("not removed: stdin is not a terminal"));
    assert!(c.registered().is_some());
    c.done();
}

#[test]
fn needs_a_store_and_good_arguments() {
    let c = Case::new("usage");
    let o = c.cmd(&["install", "claude", "--yes"]).env_remove("FEWER_HOME").output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o.stderr).contains("FEWER_HOME is not set"));
    assert!(c.calls().is_empty());
    for args in [&["install", "codex"][..], &["install", "claude", "--force"], &["install", "claude", "claude"], &["uninstall", "claude", "-y"]] {
        let o = c.cmd(args).output().unwrap();
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        assert!(text(&o.stderr).contains("usage: fewer "), "{args:?}");
    }
    for cmd in ["install", "uninstall"] {
        let out = ok(&c.cmd(&[cmd, "--help"]).output().unwrap());
        assert!(out.starts_with(&format!("fewer {cmd} - ")), "{out}");
    }
    assert!(c.calls().is_empty());
    // without a name: Claude Code, the only agent for now (a dry run, as with `claude`)
    for cmd in ["install", "uninstall"] {
        let named = c.cmd(&[cmd, "claude", "--dry-run"]).output().unwrap();
        let plain = c.cmd(&[cmd, "--dry-run"]).output().unwrap();
        assert_eq!((plain.status.code(), text(&plain.stdout)), (named.status.code(), text(&named.stdout)), "{cmd}");
    }
    // uninstall needs no store
    c.cmd(&["install", "claude", "--yes"]).output().unwrap();
    let out = ok(&c.cmd(&["uninstall", "claude", "--yes"]).env_remove("FEWER_HOME").output().unwrap());
    assert!(out.contains("Removed from Claude Code.\n"), "{out}");
    c.done();
}

#[test]
fn on_after_a_no_makes_installs_changes() {
    // `fewer on` after a no to install's question, the store's config as the installer's no leaves
    // it (where it put fewer, and the answer): a dry run changes nothing; then install's changes
    // listed as install lists them, made, and fewer on, the Fewer map's line last; with stdin not
    // a terminal nothing is asked (the plugin: how to add it). Then fewer on is fewer on again, and
    // off and uninstall take it out as after a yes, the programs too
    let c = Case::new("on-after-no");
    let claude = c.base.join("claude");
    let bin = c.base.join("bin");
    fs::create_dir_all(&bin).unwrap();
    for name in ["fewer", "fewer-pack"] {
        fs::write(bin.join(name), "#!/bin/sh\n").unwrap();
    }
    fs::create_dir_all(&c.home).unwrap();
    let record = format!("install.from = release\ninstall.bin = {}\ninstall.answer = no\n", bin.display());
    fs::write(c.home.join("config"), &record).unwrap();
    let cmd = |args: &[&str]| c.cmd(args).env("FEWER_CLAUDE_DIR", &claude).output().unwrap();
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let why = "Fewer is not in Claude Code yet, as its install was answered no: fewer on makes these changes in Claude Code";
    let out = ok(&cmd(&["on", "--dry-run"]));
    assert!(flat(&out).starts_with(&format!("{why} (a dry run: nothing is changed now): 1. Register fewer's MCP server for all your projects (user scope): ")), "{out}");
    assert!(out.ends_with("Dry run: nothing was changed. `fewer on` makes these changes; `fewer off` takes fewer back out.\n"), "{out}");
    assert!(!claude.exists() && c.registered().is_none() && fs::read_to_string(c.home.join("config")).unwrap() == record);
    let out = ok(&cmd(&["on"]));
    assert!(flat(&out).starts_with(&format!("{why}: 1. Register fewer's MCP server for all your projects (user scope): ")) && !out.contains("[y/N]"), "{out}");
    for said in ["\n✓ fewer's MCP server is registered.\n", "\n✓ Your Claude Code chats will be saved (sessions = on in ", "\n✓ fewer is on: new Claude Code chats get all of it;", "\n✓ fewer's slash commands are in Claude Code: "] {
        assert!(out.contains(said), "{said}: {out}");
    }
    assert!(out.ends_with("  fewer off      turn fewer off (fewer on turns it back on)\nYour Fewer map: fewer analyze (after 10 chats; 0 so far)\n"), "{out}");
    let get = strings(&["mcp", "get", "fewer"]);
    let add = strings(&["mcp", "add", "--scope", "user", "fewer", "-e", &format!("FEWER_HOME={}", c.home.display()), "--", BIN, "mcp"]);
    let list = strings(&["plugin", "list", "--json"]);
    let adding = [strings(&["plugin", "marketplace", "list", "--json"]), strings(&["plugin", "marketplace", "add", "--scope", "user", "hazemdawahi/fewer"]), strings(&["plugin", "install", "--scope", "user", "fewer@fewer"])];
    let [mlist, madd, pinstall] = adding;
    assert_eq!(c.calls(), [get.clone(), list.clone(), get.clone(), add, list, mlist, madd, pinstall]);
    assert!(c.registered().is_some() && claude.join("commands").join("fewer-on.md").exists() && fs::read_to_string(claude.join("settings.json")).unwrap().contains("\"agent\": \"fewer-lean\""));
    // (the answer forgotten, where fewer is kept; the chats saved, fewer on)
    let cfg = fs::read_to_string(c.home.join("config")).unwrap();
    assert!(cfg.starts_with(&format!("install.from = release\ninstall.bin = {}\nsessions = on\n", bin.display())) && !cfg.contains("install.answer") && cfg.contains("\nsavers.lean = lean:agent,"), "{cfg}");
    assert_eq!(ok(&cmd(&["on"])), "Fewer is on already. To turn it off: fewer off\n");
    assert!(ok(&cmd(&["off"])).starts_with("✓ Fewer is off. To turn it on: fewer on\n"));
    // (fewer off let go of the tools it left out: on again decides them again, and says so)
    let out = ok(&cmd(&["on"]));
    let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(out.starts_with("✓ Fewer is on. To turn it off: fewer off\n") && flat.contains("A smaller start: fewer leaves 11 of Claude Code's tools out of Claude's start from the next new chat") && flat.ends_with("to bring them back: fewer tools all"), "{out}");
    let out = ok(&cmd(&["uninstall", "--yes"]));
    assert!(out.contains("\nRemoved from Claude Code.\n") && out.contains(&format!("\n✓ Removed fewer and fewer-pack from {}.\n", bin.display())), "{out}");
    assert!(c.registered().is_none() && !claude.join("commands").exists() && !claude.join("settings.json").exists() && fs::read_dir(&bin).unwrap().count() == 0);
    c.done();
}

/// A stand-in for Homebrew's brew, never the computer's own: it records its arguments beside
/// the prefix's folders, `update` finds nothing new, and `upgrade fewer` moves fewer's one version
/// in the Cellar to a newer folder and points the links at it, as brew upgrade does (the old
/// folder gone).
const BREW: &str = r#"#!/bin/sh
p=$(cd "$(dirname "$0")/.." && pwd)
printf '%s\n' "$*" >> "$p/brew-calls"
if [ "$*" = update ]; then echo "Already up-to-date."; exit 0; fi
[ "$*" = "upgrade fewer" ] || exit 1
cd "$p/Cellar/fewer" || exit 1
old=$(ls)
new=$old.1
mv "$old" "$new"
for n in fewer fewer-pack; do ln -sfn "../Cellar/fewer/$new/bin/$n" "$p/bin/$n"; done
ln -sfn "../Cellar/fewer/$new" "$p/opt/fewer"
echo "==> Upgrading fewer $old -> $new"
"#;

#[test]
fn homebrews_install_update_and_uninstall() {
    // Homebrew's install, made up in the case's folder: this program in a Cellar, as Homebrew
    // installs it, with its links and the stand-in brew in the prefix's bin/. Claude Code is given
    // the link, never the Cellar's path, and the store records Homebrew; update runs the prefix's
    // brew, then the new version's install through the link; uninstall leaves the programs to
    // Homebrew and says the command that removes them. Without brew, update says what to run;
    // while Fewer is not set up, the update leaves Claude Code as it is
    let c = Case::new("homebrew");
    let claude = c.base.join("claude");
    let prefix = fs::canonicalize(&c.base).unwrap().join("brew");
    let keg = prefix.join("Cellar").join("fewer").join("1.2.14").join("bin");
    for d in [&keg, &prefix.join("bin"), &prefix.join("opt")] {
        fs::create_dir_all(d).unwrap();
    }
    fs::copy(BIN, keg.join("fewer")).unwrap();
    fs::write(keg.join("fewer-pack"), "#!/bin/sh\n").unwrap();
    fs::set_permissions(keg.join("fewer-pack"), fs::Permissions::from_mode(0o755)).unwrap();
    for n in ["fewer", "fewer-pack"] {
        std::os::unix::fs::symlink(format!("../Cellar/fewer/1.2.14/bin/{n}"), prefix.join("bin").join(n)).unwrap();
    }
    std::os::unix::fs::symlink("../Cellar/fewer/1.2.14", prefix.join("opt").join("fewer")).unwrap();
    let brew = prefix.join("bin").join("brew");
    fs::write(&brew, BREW).unwrap();
    fs::set_permissions(&brew, fs::Permissions::from_mode(0o755)).unwrap();
    let link = prefix.join("bin").join("fewer");
    let run = |args: &[&str]| c.cmd_of(&link, args).env("FEWER_CLAUDE_DIR", &claude).output().unwrap();
    let home = c.home.display().to_string();
    let no_cellar = |what: &str, text: &str| assert!(!text.contains("Cellar"), "{what} names the Cellar: {text}");
    // install: the link, everywhere Claude Code is given the program
    let out = ok(&run(&["install", "--yes"]));
    assert_eq!(c.registered().unwrap(), format!("scope=user\ncommand={}\narg=mcp\nenv=FEWER_HOME={home}\n", link.display()));
    let settings = fs::read_to_string(claude.join("settings.json")).unwrap();
    assert!(settings.contains(&format!("FEWER_HOME={home} {} hook ", link.display())), "{settings}");
    no_cellar("install", &out);
    no_cellar("settings.json", &settings);
    for dir in ["agents", "commands"] {
        for f in fs::read_dir(claude.join(dir)).unwrap() {
            no_cellar(dir, &fs::read_to_string(f.unwrap().path()).unwrap());
        }
    }
    let cfg = fs::read_to_string(c.home.join("config")).unwrap();
    assert!(cfg.contains("\ninstall.from = homebrew\n") && cfg.contains(&format!("\ninstall.bin = {}\n", prefix.join("bin").display())), "{cfg}");
    // update: brew update, then brew upgrade fewer (the prefix's brew), then the new version's
    // install through the link
    let o = run(&["update"]);
    let out = ok(&o);
    assert_eq!(fs::read_to_string(prefix.join("brew-calls")).unwrap(), "update\nupgrade fewer\n");
    // (the new version's install, as an update's: fewer on already, its own MCP server kept off)
    assert!(out.starts_with("Getting the new version of Fewer (brew update, then brew upgrade fewer)...\nAlready up-to-date.\n==> Upgrading fewer 1.2.14 -> 1.2.14.1\n\nfewer's MCP server is left as it is: ") && out.contains("\nfewer is on already in ") && out.ends_with("\nYour Fewer map: fewer analyze (after 10 chats; 0 so far)\n"), "{out}");
    assert!(!prefix.join("Cellar/fewer/1.2.14").exists() && fs::canonicalize(&link).unwrap().starts_with(prefix.join("Cellar/fewer/1.2.14.1")));
    assert_eq!(c.registered().unwrap(), format!("scope=user\ncommand={}\narg=mcp\nenv=FEWER_HOME={home}\n", link.display()));
    assert_eq!(fs::read_to_string(claude.join("settings.json")).unwrap(), settings);
    // (the plugin there: the update brought it up, and said so; with --no-plugin it is not looked at)
    assert!(out.contains("\n✓ Fewer's plugin is at the newest version (1.2.12).\n"), "{out}");
    let n = c.calls().len();
    let out = ok(&run(&["update", "--no-plugin"]));
    assert!(!out.contains("Fewer's plugin") && !c.calls().iter().skip(n).any(|a| a[0] == "plugin"), "{out}");
    // uninstall: Claude Code's side out, the programs left to Homebrew, its command said last
    let out = ok(&run(&["uninstall", "--yes"]));
    assert!(out.contains("\nRemoved from Claude Code.\n") && out.ends_with(&format!("Kept what fewer saved, in {home} (to delete it: rm -r {home}).\nTo remove Fewer's programs too, which Homebrew installed: brew uninstall fewer\n")), "{out}");
    assert!(c.registered().is_none() && link.exists() && prefix.join("bin").join("fewer-pack").exists());
    // the update now, with HOMEBREW_NO_AUTO_UPDATE set (the person's switch: no brew update, and
    // that said): the new version, and Claude Code left as it is (Fewer is not in it)
    let n = c.calls().len();
    let out = ok(&c.cmd_of(&link, &["update"]).env("FEWER_CLAUDE_DIR", &claude).env("HOMEBREW_NO_AUTO_UPDATE", "1").output().unwrap());
    assert!(out == "HOMEBREW_NO_AUTO_UPDATE is set, so fewer update does not run brew update: brew upgrade fewer sees the versions Homebrew knew at your last brew update.\nGetting the new version of Fewer (brew upgrade fewer)...\n==> Upgrading fewer 1.2.14.1.1 -> 1.2.14.1.1.1\n\nFewer is not in Claude Code, so the update leaves Claude Code as it is. To put Fewer into Claude\nCode: fewer install\n", "{out}");
    assert!(c.calls().len() == n && c.registered().is_none());
    assert_eq!(fs::read_to_string(prefix.join("brew-calls")).unwrap(), "update\nupgrade fewer\nupdate\nupgrade fewer\nupgrade fewer\n");
    // without brew: what to run, nothing else
    fs::remove_file(&brew).unwrap();
    let o = run(&["update"]);
    assert_eq!((o.status.code(), text(&o.stdout), text(&o.stderr)), (Some(1), String::new(), format!("fewer update: brew was not found, and Homebrew installed this Fewer (in {}). To update it: brew update && brew upgrade fewer, then fewer install (it brings Claude Code's side up to the new version).\n", prefix.display())));
    assert_eq!(fs::read_to_string(prefix.join("brew-calls")).unwrap(), "update\nupgrade fewer\nupdate\nupgrade fewer\nupgrade fewer\n");
    c.done();
}

/// packaging/homebrew/formula.sh, the tap's formula from a release's SHA256SUMS: the release's
/// own links name its version (.../download/vX/...), so there is no version line (brew audit
/// calls one redundant there: the tap's first push failed on it); FEWER_DOWNLOAD's links
/// (homebrew.yml's file:// ones) do not, so they keep it; a tag before 1.2.15 or a checksum
/// missing is refused, with nothing written.
#[test]
fn homebrews_formula_names_its_version_only_where_its_links_do_not() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("formula-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let names = ["fewer-aarch64-apple-darwin.tar.gz", "fewer-x86_64-apple-darwin.tar.gz", "fewer-aarch64-unknown-linux-musl.tar.gz", "fewer-x86_64-unknown-linux-musl.tar.gz"];
    let sum = |i: usize| format!("{i:x}").repeat(64);
    let sums: String = names.iter().enumerate().map(|(i, n)| format!("{}  {n}\n", sum(i + 1))).collect();
    let sums_file = base.join("SHA256SUMS");
    fs::write(&sums_file, &sums).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packaging/homebrew/formula.sh");
    let run = |tag: &str, download: Option<&str>| {
        let mut c = Command::new("/bin/sh");
        c.arg(&script).arg(tag).arg(&sums_file).env_clear().env("PATH", SYSTEM_PATH).stdin(Stdio::null());
        if let Some(d) = download {
            c.env("FEWER_DOWNLOAD", d);
        }
        c.output().unwrap()
    };
    // the release's own links: no version line; each link and checksum filled, no blank left
    let release = ok(&run("v1.2.15", None));
    assert!(!release.contains("version \""), "{release}");
    for (i, n) in names.iter().enumerate() {
        assert!(release.contains(&format!("\n      url \"https://github.com/hazemdawahi/fewer/releases/download/v1.2.15/{n}\"\n      sha256 \"{}\"\n", sum(i + 1))), "{n}:\n{release}");
    }
    assert!(!release.contains("VERSION") && !release.contains("\"SHA256\"") && release.contains("assert_match \"fewer #{version}\""), "{release}");
    // FEWER_DOWNLOAD's links: the version line kept, for links that do not name it
    let local = ok(&run("v1.2.15.1", Some("file:///tmp/dist")));
    assert!(local.contains("\n  version \"1.2.15.1\"\n") && local.contains("\n      url \"file:///tmp/dist/fewer-aarch64-apple-darwin.tar.gz\"\n"), "{local}");
    // refused, nothing written: a tag before 1.2.15; a checksum missing
    let old = run("v1.2.14", None);
    assert!(!old.status.success() && old.stdout.is_empty() && text(&old.stderr).contains("older than v1.2.15"), "{old:?}");
    fs::write(&sums_file, sums.lines().skip(1).map(|l| format!("{l}\n")).collect::<String>()).unwrap();
    let short = run("v1.2.15", None);
    assert!(!short.status.success() && short.stdout.is_empty() && text(&short.stderr).contains("fewer-aarch64-apple-darwin.tar.gz has no checksum"), "{short:?}");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_claude_md_switch_by_its_command() {
    // `fewer claude-md [on|off]` from the command line (GitHub issue #1; 1.3: its new name, on by
    // default), and its old form `fewer subagents claude-md [on|off]`, which does the same: the
    // new line set in the store's config and the old one taken out, every other line kept; with
    // Fewer on (install, Claude Code's folder given), the agents' files at once; its slash
    // commands, both names, written by install and taken out by uninstall; the word in any case; a
    // wrong word: the usage, exit 2; listed in fewer --help, with a note on the old form
    let c = Case::new("claude-md");
    let claude = c.base.join("claude");
    let cmd = |args: &[&str]| c.cmd(args).env("FEWER_CLAUDE_DIR", &claude).output().unwrap();
    let config = || fs::read_to_string(c.home.join("config")).unwrap();
    // (the lines as the screen wraps them, joined)
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let fewer_off = |other: &str| format!("Fewer is off: fewer helper and fewer workflow follow it now, a chat's subagents and workflows once Fewer is turned on (fewer on). To turn it {other}: fewer claude-md {other} (in a chat: /fewer-claude-md-{other})");
    fs::create_dir_all(&c.home).unwrap();
    fs::write(c.home.join("config"), "# mine\r\ndna = off\n").unwrap();
    // no line: on, the default; both forms say the same
    let out = ok(&cmd(&["claude-md"]));
    assert!(out.starts_with("claude_md is on (the default): ") && flat(&out).ends_with(&fewer_off("off")), "{out}");
    assert_eq!(ok(&cmd(&["subagents", "claude-md"])), out);
    // the old form: the new line written
    let out = ok(&cmd(&["subagents", "claude-md", "OFF"]));
    assert_eq!(flat(&out), "✓ fewer helper and fewer workflow start without your CLAUDE.md files from now on; Fewer is off, so a chat's subagents and workflows start without them once it is turned on (fewer on).");
    assert_eq!(config(), "# mine\r\ndna = off\nclaude_md = off\n");
    assert!(!claude.exists());
    // a 1.2.x line by hand (the old name, on): the new form writes its own line and takes the old
    // one out, one line afterwards
    fs::write(c.home.join("config"), "# mine\r\ndna = off\nsubagents_claude_md = on\n").unwrap();
    let out = ok(&cmd(&["claude-md"]));
    assert!(flat(&out).starts_with("subagents_claude_md (claude_md's old name) is on in ") && flat(&out).ends_with(&fewer_off("off")), "{out}");
    let out = ok(&cmd(&["claude-md", "On"]));
    assert_eq!(flat(&out), "✓ fewer helper and fewer workflow start with your CLAUDE.md files from now on; Fewer is off, so a chat's subagents and workflows start with them once it is turned on (fewer on).");
    assert_eq!(config(), "# mine\r\ndna = off\nclaude_md = on\n");
    // Fewer on (install writes the agents' files for the switch on), then off at once, by either form
    ok(&cmd(&["install", "claude", "--yes"]));
    let worker = || fs::read_to_string(claude.join("agents").join("fewer-worker.md")).unwrap();
    assert!(!worker().contains("omitClaudeMd"), "{}", worker());
    let off_now = "✓ Subagents, workflows and helpers start without your CLAUDE.md files: in new chats, and in open chats within seconds (one left idle for a minute or more may keep the old setting: start a new chat there). Fewer's rules tell Claude to put the CLAUDE.md rules each one must keep into its job.";
    assert_eq!(flat(&ok(&cmd(&["claude-md", "off"]))), off_now);
    assert!(worker().contains("\nomitClaudeMd: true\n"), "{}", worker());
    ok(&cmd(&["claude-md", "on"]));
    assert!(!worker().contains("omitClaudeMd"), "{}", worker());
    assert_eq!(flat(&ok(&cmd(&["subagents", "claude-md", "off"]))), off_now);
    assert!(worker().contains("\nomitClaudeMd: true\n"), "{}", worker());
    for name in ["fewer-claude-md.md", "fewer-claude-md-on.md", "fewer-claude-md-off.md", "fewer-subagents-claude-md.md", "fewer-subagents-claude-md-on.md", "fewer-subagents-claude-md-off.md"] {
        assert!(claude.join("commands").join(name).exists(), "{name}");
    }
    for bad in [&["subagents"][..], &["subagents", "claude-md", "yes"], &["subagents", "on"], &["subagents", "claude-md", "on", "off"], &["claude-md", "yes"], &["claude-md", "claude-md", "on"], &["claude-md", "on", "off"]] {
        let o = cmd(bad);
        assert_eq!(o.status.code(), Some(2), "{bad:?}");
        assert!(o.stdout.is_empty() && text(&o.stderr).contains("usage: fewer claude-md [on|off]\n"), "{bad:?}");
    }
    assert_eq!(config().matches("claude_md").count(), 1);
    assert!(config().contains("\nclaude_md = off\n"));
    for help in [&["claude-md", "--help"][..], &["subagents", "claude-md", "--help"]] {
        assert!(ok(&cmd(help)).starts_with("usage: fewer claude-md [on|off]\n"), "{help:?}");
    }
    let help = ok(&cmd(&["--help"]));
    assert!(help.contains("\n  fewer claude-md on | off        subagents, workflows and helpers start with your CLAUDE.md\n") && flat(&help).contains("(its old form, fewer subagents claude-md, still works)"), "{help}");
    ok(&cmd(&["uninstall", "claude", "--yes"]));
    assert!(!claude.join("commands").exists());
    c.done();
}

#[test]
fn the_helper_window_line_by_the_config() {
    // `helper_window = N` in the store's config, end to end (off unless set): install writes
    // fewer-flow's file with `autoCompactWindow: N`, the last of its front matter (after
    // helper_model's line), and the rules naming it for a Workflow script's agents; fewer-worker's
    // file never gets the line; `fewer on` brings files written before the line to it; a value it
    // does not take, or `off`, writes no fewer-flow and the three agents' files byte for byte an
    // install's without the line, a refused value said once; uninstall takes them out
    let c = Case::new("helper-window");
    let claude = c.base.join("claude");
    let agents = claude.join("agents");
    let cmd = |args: &[&str]| c.cmd(args).env("FEWER_CLAUDE_DIR", &claude).output().unwrap();
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let files = || ["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md"].map(|n| fs::read_to_string(agents.join(n)).unwrap());
    let config = c.home.join("config");
    fs::create_dir_all(&c.home).unwrap();
    fs::write(&config, "dna = off\n").unwrap();
    ok(&cmd(&["install", "claude", "--yes"]));
    let plain = files();
    let flow = || fs::read_to_string(agents.join("fewer-flow.md")).ok();
    assert!(plain.iter().all(|t| !t.contains("autoCompactWindow") && !t.contains("fewer-flow")) && flow().is_none() && plain[0].contains("agentType: 'fewer-worker' for every agent() call"), "{}", plain[0]);
    ok(&cmd(&["uninstall", "claude", "--yes"]));
    assert!(!agents.join("fewer-worker.md").exists());
    // set before the install, beside helper_model: fewer-flow's file with both lines, the
    // worker's with the model's alone, the rules naming fewer-flow
    fs::write(&config, "dna = off\nhelper_model = haiku\nhelper_window = 150000\n").unwrap();
    ok(&cmd(&["install", "claude", "--yes"]));
    let with = files();
    let named = |t: &String| t.replace("agentType: 'fewer-worker'", "agentType: 'fewer-flow'");
    assert_eq!((with[0].clone(), with[1].clone()), (named(&plain[0]), named(&plain[1])));
    assert!(with[2].contains("\ntools: Bash, Read, Edit, Write\nmodel: haiku\n---\n") && !with[2].contains("autoCompactWindow"), "{}", with[2]);
    assert_eq!(with[2].replacen("model: haiku\n", "", 1), plain[2]);
    let with_flow = flow().unwrap();
    assert!(with_flow.starts_with("---\nname: fewer-flow\ndescription: fewer: one job of a Workflow script\ntools: Bash, Read, Edit, Write\nmodel: haiku\nautoCompactWindow: 150000\n---\n") && with_flow.contains("whatever you need word for word"), "{with_flow}");
    // files as an install from before the line wrote them: `fewer on` brings them to the line
    fs::remove_file(agents.join("fewer-flow.md")).unwrap();
    fs::write(agents.join("fewer-lean.md"), &plain[0]).unwrap();
    ok(&cmd(&["on"]));
    assert_eq!((files(), flow()), (with, Some(with_flow)));
    // a value it does not take: no fewer-flow (the files as without the switch), said once
    let config_now = fs::read_to_string(&config).unwrap().replace("helper_model = haiku\n", "").replace("helper_window = 150000", "helper_window = 100k");
    fs::write(&config, config_now).unwrap();
    let out = ok(&cmd(&["on"]));
    assert_eq!(flat(&out).matches("`helper_window = 100k` is not a whole number of tokens of 100000 or more, so a Workflow script's agents get no compaction point (autoCompactWindow) of their own.").count(), 1, "{out}");
    assert_eq!((files(), flow()), (plain.clone(), None));
    // `helper_window = off`: the same files, said nothing
    let config_now = fs::read_to_string(&config).unwrap().replace("helper_window = 100k", "helper_window = off");
    fs::write(&config, config_now).unwrap();
    let out = ok(&cmd(&["on"]));
    assert!(!out.contains("helper_window") && flow().is_none(), "{out}");
    assert_eq!(files(), plain);
    ok(&cmd(&["uninstall", "claude", "--yes"]));
    assert!(!agents.join("fewer-worker.md").exists() && !agents.join("fewer-flow.md").exists());
    c.done();
}

#[test]
fn autoclear_by_its_command() {
    // `fewer autoclear [on|off]` (1.2.17): the line set in the store's config, every other line
    // kept; with it on, what it still needs (Fewer's plugin in Claude Code's list, Fewer on); a
    // hand-written line with a note read as the plugin reads it; the word in any case; a wrong
    // word: the usage, exit 2; listed in fewer --help
    let c = Case::new("autoclear");
    let claude = c.base.join("claude");
    let cmd = |args: &[&str]| c.cmd(args).env("FEWER_CLAUDE_DIR", &claude).output().unwrap();
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let config = c.home.join("config");
    fs::create_dir_all(&c.home).unwrap();
    fs::write(&config, "# mine\r\ndna = off\n").unwrap();
    let on = "Fewer clears long chats itself: once a chat re-reads 80K tokens a reply, your next message goes to a fresh chat, with where you were carried over.";
    let what_on = on.trim_start_matches("Fewer clears long chats itself: ");
    let no_plugin = "Fewer's plugin does it, and it is not in Claude Code yet: in a chat, /plugin marketplace add hazemdawahi/fewer, then /plugin install fewer@fewer.";
    let fewer_off = "Fewer is off: it starts once Fewer is on (fewer on).";
    // (on by default)
    assert_eq!(flat(&ok(&cmd(&["autoclear"]))), format!("autoclear is on (the default): {what_on} {no_plugin} {fewer_off} To turn it off: fewer autoclear off"));
    assert_eq!(fs::read_to_string(&config).unwrap(), "# mine\r\ndna = off\n");
    assert_eq!(flat(&ok(&cmd(&["autoclear", "ON"]))), format!("✓ {on} {no_plugin} {fewer_off}"));
    assert_eq!(fs::read_to_string(&config).unwrap(), "# mine\r\ndna = off\nautoclear = on\n");
    // (the plugin in Claude Code's list: not said)
    fs::create_dir_all(claude.join("plugins")).unwrap();
    fs::write(claude.join("plugins").join("installed_plugins.json"), r#"{"version":2,"plugins":{"fewer@fewer":[{"scope":"user"}]}}"#).unwrap();
    let out = flat(&ok(&cmd(&["autoclear"])));
    assert!(out.starts_with("autoclear is on in ") && out.ends_with(&format!(": {what_on} {fewer_off} To turn it off: fewer autoclear off")), "{out}");
    assert_eq!(flat(&ok(&cmd(&["autoclear", "off"]))), "✓ Fewer leaves long chats as they are: /clear when you start your next task, and Fewer carries over where you were.");
    assert_eq!(fs::read_to_string(&config).unwrap(), "# mine\r\ndna = off\nautoclear = off\n");
    let out = flat(&ok(&cmd(&["autoclear"])));
    assert!(out.starts_with("autoclear is off in ") && out.ends_with("To turn it on: fewer autoclear on"), "{out}");
    fs::write(&config, "autoclear = Off # mine\nautoclear = on\n").unwrap();
    assert!(flat(&ok(&cmd(&["autoclear"]))).starts_with("autoclear is off in "));
    fs::write(&config, "autoclear = maybe\n").unwrap();
    assert!(flat(&ok(&cmd(&["autoclear"]))).starts_with("autoclear is on in "));
    for bad in [&["autoclear", "yes"][..], &["autoclear", "on", "off"]] {
        let o = cmd(bad);
        assert_eq!(o.status.code(), Some(2), "{bad:?}");
        assert!(o.stdout.is_empty() && text(&o.stderr).contains("usage: fewer autoclear [on|off]\n"), "{bad:?}");
    }
    assert!(ok(&cmd(&["autoclear", "--help"])).starts_with("usage: fewer autoclear [on|off]\n"));
    assert!(ok(&cmd(&["--help"])).contains("\n  fewer autoclear [on | off]      on (the default): once a chat grows long"));
    c.done();
}

#[test]
fn threads_by_its_command() {
    // `fewer threads [on|off]` (1.3): Claude Code's message threads turned off by a line in its
    // settings' env, written only when asked (a copy of the file kept; the store records that
    // fewer wrote it); on takes it out again; what is so already is left; a line the person wrote
    // is theirs, and fewer off takes out fewer's line only; settings fewer cannot read are left
    // as they are; a wrong word: the usage, exit 2; listed in fewer --help
    let c = Case::new("threads");
    let claude = c.base.join("claude");
    let cmd = |args: &[&str]| c.cmd(args).env("FEWER_CLAUDE_DIR", &claude).output().unwrap();
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let settings = claude.join("settings.json");
    let config = c.home.join("config");
    let read = |p: &Path| fs::read_to_string(p).unwrap();
    let line = "\"CLAUDE_CODE_TETHER_LIVE\": \"0\"";
    let copies = || fs::read_dir(&claude).map(|d| d.filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("settings.json.before-fewer-")).count()).unwrap_or(0);
    // (no settings file: on, Claude Code's default; saying so writes nothing)
    assert_eq!(flat(&ok(&cmd(&["threads"]))), "Message threads are on (Claude Code's default): after a chat's first request Claude Code sends only the newest message. To turn them off: fewer threads off");
    assert_eq!(flat(&ok(&cmd(&["threads", "on"]))), "Message threads are on already (Claude Code's default).");
    assert!(!settings.exists() && !config.exists());
    // (off: the line, in a file fewer makes when there is none; the store's two records)
    let out = flat(&ok(&cmd(&["threads", "OFF"])));
    assert!(out.starts_with("✓ Message threads are off: CLAUDE_CODE_TETHER_LIVE=0 is in the env part of ") && out.ends_with("It counts for chats you start from now on. To turn them back on: fewer threads on"), "{out}");
    assert!(read(&settings).contains(line), "{}", read(&settings));
    assert!(read(&config).contains("threads.set = 2") && read(&config).contains("threads.made = settings.json"), "{}", read(&config));
    let out = flat(&ok(&cmd(&["threads"])));
    assert!(out.starts_with("Message threads are off: CLAUDE_CODE_TETHER_LIVE=0 in ") && out.contains("(fewer threads off put it there)") && out.ends_with("To turn them on: fewer threads on"), "{out}");
    assert!(flat(&ok(&cmd(&["threads", "off"]))).starts_with("Message threads are off already: CLAUDE_CODE_TETHER_LIVE=0 is in "));
    // (on: the file fewer made for that line alone is removed, and the records are cleared)
    let out = flat(&ok(&cmd(&["threads", "on"])));
    assert!(out.starts_with("✓ Message threads are on again (Claude Code's default): CLAUDE_CODE_TETHER_LIVE=0 is out of ") && out.ends_with("It counts for chats you start from now on."), "{out}");
    assert!(!settings.exists());
    assert!(!read(&config).contains("threads.set = 2") && !read(&config).contains("threads.made = settings.json"), "{}", read(&config));
    // (the person's own settings: everything of theirs kept, a copy of the file kept first)
    fs::create_dir_all(&claude).unwrap();
    fs::write(&settings, "{\"env\": {\"MINE\": \"1\"}, \"model\": \"opus\"}\n").unwrap();
    ok(&cmd(&["threads", "off"]));
    let now = read(&settings);
    assert!(now.contains(line) && now.contains("\"MINE\": \"1\"") && now.contains("\"model\": \"opus\""), "{now}");
    assert_eq!(copies(), 1);
    assert!(!read(&config).contains("threads.made = settings.json"));
    ok(&cmd(&["threads", "on"]));
    let now = read(&settings);
    assert!(!now.contains("CLAUDE_CODE_TETHER_LIVE") && now.contains("\"MINE\": \"1\"") && now.contains("\"model\": \"opus\""), "{now}");
    // (a line the person wrote: said as theirs, and fewer off leaves it where it is)
    let theirs = "{\"env\": {\"CLAUDE_CODE_TETHER_LIVE\": \"0\"}}\n";
    fs::write(&settings, theirs).unwrap();
    assert!(flat(&ok(&cmd(&["threads"]))).contains("(you wrote it yourself)"));
    assert!(flat(&ok(&cmd(&["threads", "off"]))).starts_with("Message threads are off already"));
    assert_eq!(flat(&ok(&cmd(&["off"]))), "fewer is off already.");
    assert_eq!(read(&settings), theirs);
    // (asked by name, it goes; set by fewer again, fewer off takes it out with the rest)
    ok(&cmd(&["threads", "on"]));
    assert!(!read(&settings).contains("CLAUDE_CODE_TETHER_LIVE"));
    ok(&cmd(&["threads", "off"]));
    assert!(read(&settings).contains(line));
    assert!(flat(&ok(&cmd(&["off", "--dry-run"]))).contains("message threads back on (CLAUDE_CODE_TETHER_LIVE=0 out of env)"));
    assert!(read(&settings).contains(line));
    assert!(flat(&ok(&cmd(&["off"]))).starts_with("✓ Fewer is off."));
    assert!(!read(&settings).contains("CLAUDE_CODE_TETHER_LIVE") && !read(&config).contains("threads.set = 2"));
    // (settings fewer cannot read, or an env that is no object: left as they are, exit 1)
    for bad in ["{\"env\": ", "{\"env\": 5}\n"] {
        fs::write(&settings, bad).unwrap();
        let o = cmd(&["threads", "off"]);
        assert_eq!(o.status.code(), Some(1), "{bad}");
        assert!(o.stdout.is_empty() && text(&o.stderr).contains("left as it is"), "{bad}: {}", text(&o.stderr));
        assert_eq!(read(&settings), bad);
    }
    for bad in [&["threads", "yes"][..], &["threads", "on", "off"]] {
        let o = cmd(bad);
        assert_eq!(o.status.code(), Some(2), "{bad:?}");
        assert!(o.stdout.is_empty() && text(&o.stderr).contains("usage: fewer threads [on|off]\n"), "{bad:?}");
    }
    assert!(ok(&cmd(&["threads", "--help"])).starts_with("usage: fewer threads [on|off]\n"));
    assert!(ok(&cmd(&["--help"])).contains("\n  fewer threads [on | off]        off: Claude Code's message threads off in its settings"));
    c.done();
}

#[test]
fn badge_by_its_command() {
    // `fewer badge` (1.3, opt-in): a README badge with the person's own saving, the token card's
    // percent. Where the card has nothing to count (Fewer never on; Claude Code's chats not
    // saved; on, with no chat in the last 7 days, also where an older comparison shows no
    // saving: 1.3, what Fewer saved is counted, src/saved.rs) it says why on stderr, prints no
    // badge and writes no file; a
    // fewer-badge.svg that fewer did not write is left as it is, and so is an older badge of
    // fewer's when there is no saving now; a wrong word: the usage, exit 2; listed in fewer
    // --help. (A saving and the card's rounding, on made-up counts: the unit test in
    // src/tokens.rs; the card's own percent on the badge, from made-up chats:
    // checks/analyze_check.py.)
    let c = Case::new("badge");
    let (claude, repo) = (c.base.join("claude"), c.base.join("repo"));
    fs::create_dir_all(&claude).unwrap();
    fs::create_dir_all(&repo).unwrap();
    let cmd = |args: &[&str]| c.cmd(args).env("FEWER_CLAUDE_DIR", &claude).current_dir(&repo).output().unwrap();
    let none = |why: &str| {
        let o = cmd(&["badge"]);
        let said = text(&o.stderr);
        assert_eq!(o.status.code(), Some(1), "{why}: {said}");
        assert!(o.stdout.is_empty() && said.starts_with("fewer badge: no badge: ") && said.contains(why) && said.lines().count() == 1, "{why}: {said}");
    };
    let file = repo.join("fewer-badge.svg");
    let config = c.home.join("config");
    // (no store: Fewer was never on; nothing is made for the question)
    none("Fewer was never turned on here (fewer install)");
    assert!(!c.home.exists());
    // (on, and Claude Code's chats are not saved)
    fs::create_dir_all(&c.home).unwrap();
    fs::write(&config, "savers.on = 2026-11-23T18:00:00\n").unwrap();
    none("your Claude Code chats are not being saved now (fewer memory sessions on)");
    // (on, its chats saved, none yet: the card has no saving to say)
    fs::write(&config, "sessions = on\nsavers.on = 2026-11-23T18:00:00\n").unwrap();
    none("the token card has no chat of yours to count in the last 7 days");
    assert_eq!(fs::read_dir(&repo).unwrap().count(), 0);
    // (chats now, 10 before fewer and 10 with it, and a message with fewer costs more than before
    // at the same point in a chat: the card says so, and that no saving shows in the comparison,
    // never "about 0 tokens saved"; and there is no badge then)
    let chats = claude.join("projects").join("-made-up");
    fs::create_dir_all(&chats).unwrap();
    for (side, day, each) in [(1u32, "2026-11-20", 20_000u32), (2, "2026-11-25", 30_000)] {
        for chat in 0..10u32 {
            let id = format!("{side:08x}-0000-4000-8000-{chat:012x}");
            let lines: String = (0..4u32)
                .map(|k| {
                    format!(
                        "{{\"type\":\"user\",\"timestamp\":\"{day}T09:{k:02}:00Z\",\"sessionId\":\"{id}\",\"message\":{{\"role\":\"user\",\"content\":\"go\"}}}}\n{{\"type\":\"assistant\",\"timestamp\":\"{day}T09:{k:02}:05Z\",\"isSidechain\":false,\"sessionId\":\"{id}\",\"message\":{{\"id\":\"m{side}-{chat}-{k}\",\"content\":[{{\"type\":\"text\",\"text\":\"ok\"}}],\"usage\":{{\"input_tokens\":0,\"cache_creation_input_tokens\":0,\"cache_read_input_tokens\":{each},\"output_tokens\":1}}}}}}\n"
                    )
                })
                .collect();
            fs::write(chats.join(format!("{id}.jsonl")), lines).unwrap();
        }
    }
    // (1.3's plain card says it first and in its row; --why holds the full card's words)
    let card = ok(&c.cmd(&["tokens"]).env("FEWER_CLAUDE_DIR", &claude).env("FEWER_TEST_NO_PACK", "1").current_dir(&repo).output().unwrap());
    assert!(
        card.contains("\n  Saved: nothing per message since ")
            && card.contains(": 50% more tokens for each message\n")
            && card.contains("\n  tokens Claude reads to answer one message           20,000       30,000   50% more\n")
            && !card.contains("about 0")
            && !card.contains("tokens saved"),
        "{card}"
    );
    let card = ok(&c.cmd(&["tokens", "--why"]).env("FEWER_CLAUDE_DIR", &claude).env("FEWER_TEST_NO_PACK", "1").current_dir(&repo).output().unwrap());
    assert!(
        card.contains("\n  50% more tokens per message you send since ") && card.contains(": 30,000 now, 20,000 before\n") && card.contains("\n  no saving shows in this comparison, of 40 messages\n") && !card.contains("about 0") && !card.contains("tokens saved"),
        "{card}"
    );
    none("the token card has no chat of yours to count in the last 7 days");
    assert_eq!(fs::read_dir(&repo).unwrap().count(), 0);
    // (a file of that name that fewer did not write is the person's)
    fs::write(&file, "<svg>mine</svg>\n").unwrap();
    none("fewer-badge.svg here is not a badge fewer wrote, so it is left as it is");
    assert_eq!(fs::read_to_string(&file).unwrap(), "<svg>mine</svg>\n");
    // (an older badge of fewer's, and no saving now: it stays as it was)
    let older = "<svg>\n<!-- fewer badge: made up -->\n</svg>\n";
    fs::write(&file, older).unwrap();
    none("the token card has no chat of yours to count in the last 7 days");
    assert_eq!(fs::read_to_string(&file).unwrap(), older);
    assert_eq!(fs::read_dir(&repo).unwrap().count(), 1);
    for bad in [&["badge", "now"][..], &["badge", "--yes"], &["badge", "a", "b"]] {
        let o = cmd(bad);
        assert_eq!(o.status.code(), Some(2), "{bad:?}");
        assert!(o.stdout.is_empty() && text(&o.stderr).contains("\nusage: fewer badge\n"), "{bad:?}");
    }
    assert!(ok(&cmd(&["badge", "--help"])).starts_with("usage: fewer badge\n"));
    assert!(ok(&cmd(&["--help"])).contains("\n  fewer badge                     a badge for your README with your own saving, the token card's\n"));
    c.done();
}
