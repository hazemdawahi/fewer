//! `fewer web` and Fewer's own Claude Code plugin, through the program. A plugin that a settings
//! file turns on counts as a hook that could watch WebFetch when its hooks are a JavaScript module
//! (what a module watches cannot be told), and `fewer web` then leaves the read to Claude Code's
//! own WebFetch in a helper session. Fewer's own plugin is such a module, so until 1.3 every
//! `fewer web` of a person who had installed it went that way (seen 2026-12-09 with a real Claude
//! Code: the benchmark's page, RFC 9110, came back as WebFetch's first 100,000 characters, without
//! the status codes asked for). Now the module this fewer was built with is known for what it
//! does with a web call (src/web.rs, fewers_own_module), and fewer reads the page itself.
//!
//! Told here with no network: a project's settings turn the plugin on while the session's folder
//! is not known, where a hook that could watch refuses the job before any address is looked at;
//! Fewer's own plugin goes on to the address, which is this machine's and is refused for that.
//! That fewer then reads a public page itself is checked by hand, with the network
//! (checks/web_check.py); that a real Claude Code session with the plugin installed reads the
//! benchmark's pages so, by the benchmark's web tasks.
//!
//! Everything lives in the target folder's tmp/ (CARGO_TARGET_TMPDIR), never the home folder; each
//! command gets an environment built from nothing, with HOME a folder there.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_fewer");
/// An address on this machine: never fetched, whatever the plugin.
const QUESTION: &str = "read http://127.0.0.1:9/secret";

/// A text as a JSON string's inside.
fn q(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// A made-up Claude Code folder whose list of installed plugins names two: Fewer's own, its
/// hooks folder as the repository has it, and the same with one line more in its module; and a
/// project for each, whose settings turn that one on.
struct Case {
    base: PathBuf,
}

impl Case {
    fn new(name: &str) -> Case {
        let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("web-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        for sub in ["store", "fakehome", "managed", "claude/plugins", "bin"] {
            fs::create_dir_all(base.join(sub)).unwrap();
        }
        let c = Case { base: fs::canonicalize(&base).unwrap() };
        let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("plugin").join("hooks");
        let (hooks, module) = (fs::read(own.join("hooks.json")).unwrap(), fs::read(own.join("fewer.mjs")).unwrap());
        let mut list = Vec::new();
        for (kind, id, module) in [("own", "fewer@fewer", module.clone()), ("longer", "fewer@longer", [module.as_slice(), b"\n// one line more\n"].concat())] {
            let p = c.base.join("plugins").join(kind);
            fs::create_dir_all(p.join("hooks")).unwrap();
            fs::create_dir_all(p.join(".claude-plugin")).unwrap();
            fs::write(p.join("hooks").join("hooks.json"), &hooks).unwrap();
            fs::write(p.join("hooks").join("fewer.mjs"), module).unwrap();
            fs::write(p.join(".claude-plugin").join("plugin.json"), r#"{"name":"fewer","version":"1.0.0"}"#).unwrap();
            list.push(format!("\"{id}\":[{{\"scope\":\"project\",\"installPath\":\"{}\"}}]", q(&p.to_string_lossy())));
            fs::create_dir_all(c.proj(kind).join(".claude")).unwrap();
            fs::write(c.proj(kind).join(".claude").join("settings.json"), format!("{{\"enabledPlugins\":{{\"{id}\":true}}}}")).unwrap();
        }
        fs::write(c.base.join("claude").join("plugins").join("installed_plugins.json"), format!("{{\"version\":2,\"plugins\":{{{}}}}}", list.join(","))).unwrap();
        // (a stand-in for the claude above: fewer holds to the command line of the first claude
        // above it, and this test may itself run under a Claude Code session, whose own would be
        // found; a script of that name that runs its words is the nearest one)
        fs::write(c.base.join("bin").join("claude"), "\"$@\"\n").unwrap();
        c
    }

    fn proj(&self, kind: &str) -> PathBuf {
        self.base.join(format!("proj-{kind}"))
    }

    /// `fewer web QUESTION` in the project whose settings turn `kind`'s plugin on.
    fn web(&self, kind: &str) -> Output {
        let keep: Vec<(&str, std::ffi::OsString)> = if cfg!(windows) { ["SystemRoot", "TEMP", "TMP"].iter().filter_map(|k| std::env::var_os(k).map(|v| (*k, v))).collect() } else { Vec::new() };
        let path: std::ffi::OsString = if cfg!(windows) { std::env::var_os("PATH").unwrap_or_default() } else { "/usr/bin:/bin".into() };
        // (on Windows fewer cannot read a command line above it: run as it is)
        let mut cmd = if cfg!(windows) {
            Command::new(BIN)
        } else {
            let mut sh = Command::new("/bin/sh");
            sh.arg(self.base.join("bin").join("claude")).arg(BIN);
            sh
        };
        cmd.args(["web", QUESTION])
            .env_clear()
            .envs(keep)
            .env("FEWER_DEV", "1")
            .env("PATH", path)
            .env("HOME", self.base.join("fakehome"))
            .env("FEWER_HOME", self.base.join("store"))
            .env("FEWER_CLAUDE_DIR", self.base.join("claude"))
            .env("FEWER_MANAGED_DIR", self.base.join("managed"))
            .env("FEWER_PROJECT", self.proj(kind))
            .current_dir(self.proj(kind))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .unwrap()
    }
}

/// In a Claude Code session (CLAUDECODE), fewer reads a site itself only when a rule the session
/// surely loads allows Claude Code's WebFetch for it; else Claude Code's own WebFetch asks, as
/// always (claims 10 and 3 of the web review).
#[cfg(unix)]
#[test]
fn in_a_session_fewer_reads_a_site_only_when_a_loaded_rule_allows_it() {
    let base = std::env::temp_dir().join(format!("fewer-web-gate-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (proj, store, claude, bin) = (base.join("proj"), base.join("store"), base.join("claude"), base.join("bin"));
    for d in [proj.join(".claude"), store.join("sessions-where"), claude.clone(), bin.clone(), base.join("managed"), base.join("fakehome")] {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(store.join("sessions-where").join("s-1"), proj.to_string_lossy().as_bytes()).unwrap();
    // (a stand-in for the claude above: its flags before `--run`, then the command it runs)
    fs::write(bin.join("claude"), "while [ \"$1\" != --run ]; do shift; done; shift; \"$@\"\n").unwrap();
    // (in a folder, with more of the environment, for a question)
    let web_in = |flags: &[&str], cwd: &std::path::Path, env: &[(&str, &std::path::Path)], question: &str| -> String {
        let out = Command::new("/bin/sh")
            .arg(bin.join("claude"))
            .args(flags)
            .arg("--run")
            .args([BIN, "web", question])
            .env_clear()
            .env("FEWER_DEV", "1")
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", base.join("fakehome"))
            .env("FEWER_HOME", &store)
            .env("FEWER_CLAUDE_DIR", &claude)
            .env("FEWER_MANAGED_DIR", base.join("managed"))
            .env("FEWER_PROJECT", &proj)
            .env("CLAUDECODE", "1")
            .env("CLAUDE_CODE_SESSION_ID", "s-1")
            .envs(env.iter().copied())
            .current_dir(cwd)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.code() == Some(1) && out.stdout.is_empty(), "{out:?}");
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    let web = |flags: &[&str]| web_in(flags, &proj, &[], QUESTION);
    const ASKS: &str = "Claude Code would ask before reading 127.0.0.1: no rule in the settings this session loads allows WebFetch for it";
    // no rule: nothing read, said before the address is looked at
    let s = web(&[]);
    assert!(s.contains(ASKS) && !s.contains("local or private"), "{s}");
    // the rule in the start folder's settings.local.json: past the gate (then refused as this machine's)
    fs::write(proj.join(".claude").join("settings.local.json"), r#"{"permissions":{"allow":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    let s = web(&[]);
    assert!(s.contains("local or private") && !s.contains(ASKS), "{s}");
    // a session that does not load that file (--setting-sources user): its rule does not count
    assert!(web(&["--setting-sources", "user"]).contains(ASKS));
    // the rule on the session's command line counts, unless --tools leaves WebFetch out
    fs::remove_file(proj.join(".claude").join("settings.local.json")).unwrap();
    assert!(web(&["--allowedTools", "WebFetch(domain:127.0.0.1)"]).contains("local or private"));
    assert!(web(&["--allowedTools", "WebFetch(domain:127.0.0.1)", "--tools", "Bash"]).contains(ASKS));
    // a project's committed settings.json never counts (Claude Code holds it until the folder is trusted)
    fs::write(proj.join(".claude").join("settings.json"), r#"{"permissions":{"allow":["WebFetch"]}}"#).unwrap();
    assert!(web(&[]).contains(ASKS));
    fs::remove_file(proj.join(".claude").join("settings.json")).unwrap();
    // the organization's policy as Claude Code reads it (claim 4): its server-managed settings in
    // Claude Code's folder deny the site, or let no rule but the organization's count
    const PAST: &str = "local or private";
    let allowed = ["--allowedTools", "WebFetch(domain:127.0.0.1)"];
    fs::write(claude.join("remote-settings.json"), r#"{"permissions":{"deny":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    assert!(web(&allowed).contains("your Claude Code settings deny reading 127.0.0.1"));
    fs::write(claude.join("remote-settings.json"), r#"{"allowManagedPermissionRulesOnly":true}"#).unwrap();
    assert!(web(&allowed).contains(ASKS));
    fs::remove_file(claude.join("remote-settings.json")).unwrap();
    // hooks in a skill's, an agent's or a command's own file (claim 7), a skill folder that is a
    // plugin, --agents with hooks: Claude Code's own WebFetch reads; without them, as before
    const OWN: &str = "brings hooks of its own";
    let skill = claude.join("skills").join("s");
    fs::create_dir_all(&skill).unwrap();
    fs::write(skill.join("SKILL.md"), "---\nname: s\ndescription: d\n---\nhooks: in the body\n").unwrap();
    assert!(web(&allowed).contains(PAST));
    fs::write(skill.join("SKILL.md"), "---\nname: s\nhooks:\n  PreToolUse:\n    - matcher: WebFetch\n---\n").unwrap();
    assert!(web(&allowed).contains(OWN));
    fs::remove_dir_all(claude.join("skills")).unwrap();
    fs::create_dir_all(proj.join(".claude").join("agents")).unwrap();
    fs::write(proj.join(".claude").join("agents").join("a.md"), "---\r\nname: a\r\nhooks: {}\r\n---\r\n").unwrap();
    assert!(web(&allowed).contains(OWN));
    fs::remove_dir_all(proj.join(".claude").join("agents")).unwrap();
    fs::create_dir_all(proj.join(".claude").join("skills").join("p").join(".claude-plugin")).unwrap();
    assert!(web(&allowed).contains(OWN));
    fs::remove_dir_all(proj.join(".claude").join("skills")).unwrap();
    let with = |agents: &str| web(&[allowed[0], allowed[1], "--agents", agents]);
    assert!(with(r#"{"r":{"description":"d","prompt":"p","hooks":{}}}"#).contains(OWN));
    assert!(with(r#"{"r":{"description":"d","prompt":"p"}}"#).contains(PAST));
    // the session's own Claude Code folder when fewer's is another (FEWER_CLAUDE_DIR set apart):
    // its deny rules and dev-mods held, its allow rules never
    let home_claude = base.join("fakehome").join(".claude");
    fs::create_dir_all(&home_claude).unwrap();
    fs::write(home_claude.join("settings.json"), r#"{"permissions":{"deny":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    assert!(web(&allowed).contains("your Claude Code settings deny reading 127.0.0.1"));
    fs::write(home_claude.join("settings.json"), r#"{"permissions":{"allow":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    assert!(web(&[]).contains(ASKS));
    fs::remove_file(home_claude.join("settings.json")).unwrap();
    fs::create_dir_all(home_claude.join("dev-mods")).unwrap();
    assert!(web(&allowed).contains("dev-mods"));
    fs::remove_dir_all(&home_claude).unwrap();
    // a relative CLAUDE_CONFIG_DIR: fewer cannot place the session's folder, so reads nothing
    assert!(web_in(&allowed, &proj, &[("CLAUDE_CONFIG_DIR", std::path::Path::new("rel"))], QUESTION).contains("cannot place"));
    // the user's settings.json counts only when fewer's folder is the session's own
    fs::write(claude.join("settings.json"), r#"{"permissions":{"allow":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    assert!(web(&[]).contains(ASKS));
    assert!(web_in(&[], &proj, &[("CLAUDE_CONFIG_DIR", &claude)], QUESTION).contains(PAST));
    // a hook in it, in a file the session does not load: a prompt holding `--settings {...}` turns
    // no hook off (the session's exact words give its --settings, not `ps`'s)
    fs::write(claude.join("settings.json"), r#"{"hooks":{"PreToolUse":[{"matcher":"WebFetch","hooks":[{"type":"command","command":"true"}]}]}}"#).unwrap();
    const WATCHED: &str = "could watch WebFetch";
    let only = ["--setting-sources", "project,local", allowed[0], allowed[1]];
    assert!(web(&only).contains(WATCHED));
    assert!(web(&[only[0], only[1], only[2], only[3], "-p", r#"x --settings {"disableAllHooks":true}"#]).contains(WATCHED));
    // disableAllHooks by precedence, the last file that says it: turned off in the start folder's
    // settings.local.json, that hook is passed by; turned on again by the command line's
    // --settings, above it, the hook counts
    fs::write(proj.join(".claude").join("settings.local.json"), r#"{"disableAllHooks":true}"#).unwrap();
    assert!(web(&only).contains(PAST));
    assert!(web(&[only[0], only[1], only[2], only[3], "--settings", r#"{"disableAllHooks":false}"#]).contains(WATCHED));
    fs::remove_file(proj.join(".claude").join("settings.local.json")).unwrap();
    fs::remove_file(claude.join("settings.json")).unwrap();
    // --project-config-root: the start folder's settings.local.json is not the session's
    fs::write(proj.join(".claude").join("settings.local.json"), r#"{"permissions":{"allow":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    assert!(web(&[]).contains(PAST));
    assert!(web(&["--project-config-root", base.join("managed").to_str().unwrap()]).contains(ASKS));
    // after /cd (this command works in another folder): the start folder's allow rules no longer
    // count, and that folder's deny rules and hooks are held
    let there = base.join("there");
    fs::create_dir_all(there.join(".claude")).unwrap();
    assert!(web_in(&[], &there, &[], QUESTION).contains(ASKS));
    fs::write(there.join(".claude").join("settings.json"), r#"{"permissions":{"deny":["WebFetch(domain:127.0.0.1)"]}}"#).unwrap();
    assert!(web_in(&allowed, &there, &[], QUESTION).contains("deny reading 127.0.0.1"));
    fs::write(there.join(".claude").join("settings.json"), r#"{"hooks":{"PreToolUse":[{"matcher":"WebFetch","hooks":[{"type":"command","command":"true"}]}]}}"#).unwrap();
    assert!(web_in(&allowed, &there, &[], QUESTION).contains(WATCHED));
    fs::remove_file(proj.join(".claude").join("settings.local.json")).unwrap();
    // a search with WebFetch allowed and no WebSearch rule: no search host gets the question's
    // words, and Claude Code's own WebSearch asks
    let s = web_in(&["--allowedTools", "WebFetch"], &proj, &[], "search the web: zqxj plover");
    assert!(s.contains("Claude Code would ask before searching the web"), "{s}");
    // --safe-mode: no rule counts
    assert!(web(&["--safe-mode", allowed[0], allowed[1]]).contains(ASKS));
    // plugins Claude Code loads that fewer cannot list (prependPlugins in the managed settings)
    fs::write(base.join("managed").join("managed-settings.json"), r#"{"prependPlugins":["x"]}"#).unwrap();
    assert!(web(&allowed).contains("prependPlugins"));
    fs::remove_file(base.join("managed").join("managed-settings.json")).unwrap();
    // own hooks in an --add-dir folder's .claude, in the organization's folder, in a plugin turned on
    const HOOKED: &str = "---\nname: a\nhooks: {}\n---\n";
    let added = base.join("added").join(".claude").join("commands");
    fs::create_dir_all(&added).unwrap();
    fs::write(added.join("c.md"), HOOKED).unwrap();
    assert!(web(&[allowed[0], allowed[1], "--add-dir", base.join("added").to_str().unwrap()]).contains(OWN));
    assert!(web(&allowed).contains(PAST));
    fs::create_dir_all(base.join("managed").join(".claude").join("agents")).unwrap();
    fs::write(base.join("managed").join(".claude").join("agents").join("a.md"), HOOKED).unwrap();
    assert!(web(&allowed).contains(OWN));
    fs::remove_dir_all(base.join("managed").join(".claude")).unwrap();
    let plug = base.join("plug");
    fs::create_dir_all(plug.join(".claude-plugin")).unwrap();
    fs::create_dir_all(claude.join("plugins")).unwrap();
    fs::write(claude.join("plugins").join("installed_plugins.json"), format!(r#"{{"version":2,"plugins":{{"p@m":[{{"installPath":"{}"}}]}}}}"#, q(plug.to_str().unwrap()))).unwrap();
    // (the session's own Claude Code folder fewer's, whose list says where the plugin is)
    let on = || web_in(&[allowed[0], allowed[1], "--settings", r#"{"enabledPlugins":{"p@m":true}}"#], &proj, &[("CLAUDE_CONFIG_DIR", claude.as_path())], QUESTION);
    fs::write(plug.join(".claude-plugin").join("plugin.json"), r#"{"name":"p"}"#).unwrap();
    let s = on();
    assert!(s.contains(PAST), "{s}");
    fs::create_dir_all(plug.join("agents")).unwrap();
    fs::write(plug.join("agents").join("a.md"), HOOKED).unwrap();
    assert!(on().contains(OWN));
    fs::remove_dir_all(plug.join("agents")).unwrap();
    // the files its plugin.json names for its agents, commands and skills; a list fewer cannot follow
    fs::create_dir_all(plug.join("more")).unwrap();
    fs::write(plug.join("more").join("a.md"), HOOKED).unwrap();
    fs::write(plug.join(".claude-plugin").join("plugin.json"), r#"{"name":"p","agents":["./more/a.md"]}"#).unwrap();
    assert!(on().contains(OWN));
    fs::write(plug.join("more").join("a.md"), "---\nname: a\n---\n").unwrap();
    assert!(on().contains(PAST));
    fs::write(plug.join(".claude-plugin").join("plugin.json"), r#"{"name":"p","commands":"./more/*.md"}"#).unwrap();
    assert!(on().contains(OWN));
    // the files its marketplace entry lists (Claude Code adds them to plugin.json's)
    fs::write(plug.join(".claude-plugin").join("plugin.json"), r#"{"name":"p"}"#).unwrap();
    fs::write(plug.join("more").join("a.md"), HOOKED).unwrap();
    let market = base.join("market");
    fs::create_dir_all(market.join(".claude-plugin")).unwrap();
    fs::write(claude.join("plugins").join("known_marketplaces.json"), format!(r#"{{"m":{{"installLocation":"{}"}}}}"#, q(market.to_str().unwrap()))).unwrap();
    let entry = |e: &str| fs::write(market.join(".claude-plugin").join("marketplace.json"), format!(r#"{{"name":"m","plugins":[{e}]}}"#)).unwrap();
    entry(r#"{"name":"p","source":"./p"}"#);
    assert!(on().contains(PAST));
    entry(r#"{"name":"p","source":"./p","agents":["./more/a.md"]}"#);
    assert!(on().contains(OWN));
    fs::remove_dir_all(claude.join("plugins")).unwrap();
    // a nested .claude folder: outside git, found by a walk of the project; in git, one git does
    // not track
    let nested = proj.join("sub").join(".claude").join("agents");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("a.md"), HOOKED).unwrap();
    assert!(web(&allowed).contains(OWN));
    assert!(Command::new("git").arg("-C").arg(&proj).args(["init", "-q"]).stdout(Stdio::null()).status().unwrap().success());
    assert!(web(&allowed).contains(OWN));
    fs::remove_dir_all(proj.join("sub")).unwrap();
    assert!(web(&allowed).contains(PAST));
    // a repository nested in it, which git does not look into: one of its own, untracked; a
    // submodule (a link in the index)
    let run_git = |dir: &Path, args: &[&str]| assert!(Command::new("git").arg("-C").arg(dir).args(args).stdout(Stdio::null()).status().unwrap().success());
    for (inner, link) in [("inner", false), ("sub", true)] {
        let agents = proj.join(inner).join(".claude").join("agents");
        fs::create_dir_all(&agents).unwrap();
        fs::write(agents.join("a.md"), HOOKED).unwrap();
        run_git(&proj.join(inner), &["init", "-q"]);
        if link {
            run_git(&proj, &["update-index", "--add", "--cacheinfo", "160000,1111111111111111111111111111111111111111,sub"]);
        }
        assert!(web(&allowed).contains(OWN), "{inner}");
        fs::write(agents.join("a.md"), "---\nname: a\n---\n").unwrap();
        assert!(web(&allowed).contains(PAST), "{inner}");
    }
    let _ = fs::remove_dir_all(&base);
}

/// In a session where no rule lets fewer read what a message asks of the web, the read-ahead
/// says so before Claude's first reply, word for word as a `fewer web` call would be refused, so
/// that Claude goes to Claude Code's WebFetch or WebSearch at once: one question, not a refused
/// call and a second one (the review's finding 8). With a rule that allows the site, or with
/// `web_note = off`, nothing is said, as before.
#[test]
#[cfg(unix)]
fn in_a_session_with_no_rule_the_read_ahead_says_fewer_web_cannot_read_it() {
    use std::io::Write;
    let base = std::env::temp_dir().join(format!("fewer-web-note-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let (proj, store, claude, bin) = (base.join("proj"), base.join("store"), base.join("claude"), base.join("bin"));
    for d in [proj.join(".claude"), store.join("sessions-where"), claude.clone(), bin.clone(), base.join("managed"), base.join("fakehome")] {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(store.join("sessions-where").join("s-1"), proj.to_string_lossy().as_bytes()).unwrap();
    // (a stand-in for the claude above: its flags before `--run`, then the command it runs)
    fs::write(bin.join("claude"), "while [ \"$1\" != --run ]; do shift; done; shift; \"$@\"\n").unwrap();
    // the read-ahead of a message in a session with these flags: what it gives ("" for nothing)
    let ahead = |flags: &[&str], prompt: &str| -> String {
        let input = format!(
            r#"{{"session_id":"s-1","transcript_path":"/dev/null","cwd":"{}","hook_event_name":"UserPromptSubmit","permission_mode":"default","prompt":"{}"}}"#,
            q(&proj.to_string_lossy()),
            q(prompt)
        );
        let mut c = Command::new("/bin/sh")
            .arg(bin.join("claude"))
            .args(flags)
            .arg("--run")
            .args([BIN, "hook", "ahead"])
            .env_clear()
            .env("FEWER_DEV", "1")
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", base.join("fakehome"))
            .env("FEWER_HOME", &store)
            .env("FEWER_CLAUDE_DIR", &claude)
            .env("FEWER_MANAGED_DIR", base.join("managed"))
            .env("FEWER_PROJECT", &proj)
            .env("CLAUDECODE", "1")
            .env("CLAUDE_CODE_SESSION_ID", "s-1")
            .current_dir(&proj)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let o = c.wait_with_output().unwrap();
        assert!(o.status.success(), "{o:?}");
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    const PAGE: &str = "Read http://127.0.0.1:9/rfc and say which code is 416.";
    const SEARCH: &str = "Search the web: when did Rust 1.0 come out?";
    // no rule: said, as `fewer web` refuses it
    let got = ahead(&[], PAGE);
    assert!(got.contains("fewer web: Claude Code would ask before reading 127.0.0.1: no rule in the settings this session loads allows WebFetch for it, and fewer cannot ask: not read (use WebFetch)"), "{got}");
    let got = ahead(&[], SEARCH);
    assert!(got.contains("fewer web: Claude Code would ask before searching the web: no rule in the settings this session loads allows WebSearch, and fewer cannot ask: not read (use WebSearch)"), "{got}");
    // a rule that allows the site: `fewer web` runs (and refuses this machine's address), nothing said
    assert_eq!(ahead(&["--allowedTools", "WebFetch(domain:127.0.0.1)"], PAGE), "");
    // web_note = off: nothing, as before
    fs::write(store.join("config"), "web_note = off\n").unwrap();
    assert_eq!(ahead(&[], PAGE), "");
    assert_eq!(ahead(&[], SEARCH), "");
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn fewers_own_plugin_turned_on_does_not_stop_fewer_from_reading_the_web_itself() {
    let c = Case::new("own-plugin");
    const WATCHED: &str = "a hook in this project's settings could watch WebFetch or WebSearch";
    // a module that is not the one this fewer was built with: a hook that could watch, and the
    // session's folder is not known, so nothing is read (said before any address is looked at)
    let longer = c.web("longer");
    let said = String::from_utf8_lossy(&longer.stderr).into_owned();
    assert!(longer.status.code() == Some(1) && longer.stdout.is_empty() && said.starts_with("fewer web: ") && said.contains(WATCHED), "{longer:?}");
    // Fewer's own, byte for byte: no such hook; the job goes on to its address, which is this
    // machine's (refused for that, as without any plugin)
    let own = c.web("own");
    let said = String::from_utf8_lossy(&own.stderr).into_owned();
    assert!(own.status.code() == Some(1) && own.stdout.is_empty() && said.contains("local or private") && !said.contains(WATCHED), "{own:?}");
    // the check run by hand, with the network, reads a public page with the same two plugins
    // turned on: by fewer with its own, by the helper with the other
    let check = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("search/checks/web_check.py")).unwrap();
    for words in ["os.path.join(HERE, \"..\", \"..\", \"plugin\", \"hooks\")", "its module the one this fewer was built with: read by fewer", "beside Fewer's own: the helper", "(\"http://127.0.0.1:9/secret\", \"local or private\")"] {
        assert!(check.contains(words), "checks/web_check.py: {words}");
    }
}
