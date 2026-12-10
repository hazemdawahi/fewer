//! The SkillsBench runner (bench/skb and its workflow, .github/workflows/skillsbench.yml), as far
//! as it can be tried without the benchmark itself: no Docker, no harness, no Claude Code, no
//! login. What run.sh refuses before it removes or fetches anything; the script that installs
//! Fewer in a task's container, with made-up `claude` and `fewer` programs (the marketplace from
//! the uploaded tree first, then `fewer install --yes`, and each check that fails the install);
//! the gathering, the plan and the statistics on made-up results (their own Python tests, on the
//! system's python3); the workflow's step that cuts the login out of the results, as text and as
//! bytes; the workflow started by hand only; the task's skills (the list run.sh gives both sides,
//! the Fewer side's check that its Claude Code folder holds them as the plain side's does); and
//! what the files say to each other.
//!
//! Everything is made in the target folder's tmp/ (CARGO_TARGET_TMPDIR); each program gets an
//! environment built from nothing. (Mac and Linux: shell scripts, which GitHub's Linux machines run.)
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SYSTEM_PATH: &str = "/usr/bin:/bin";
const WORKFLOW: &str = ".github/workflows/skillsbench.yml";
const RUN_SH: &str = "bench/skb/run.sh";
const INSTALL: &str = "bench/skb/install-fewer.sh";
const AGENT: &str = "bench/skb/fewer_agent.py";
const SKILLS_CHECK: &str = "bench/skb/skills-check.sh";
/// A made-up key and a made-up token (no login of anyone's).
const KEY: &str = "made-up-key-of-this-test-0123";
const TOKEN: &str = "made-up-token-of-this-test-4567";
/// A made-up key as long as a real one is, near enough (67 characters).
const LONG_KEY: &str = "made-up-long-key-of-this-test-0123456789-ABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)
}

fn read(path: &str) -> String {
    fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("skb-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    base
}

fn put(path: &Path, content: &[u8], mode: u32) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn names(folder: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn python3() -> Option<&'static str> {
    ["/usr/bin/python3", "/bin/python3"].into_iter().find(|p| Path::new(p).exists())
}

#[test]
fn run_sh_refuses_before_it_removes_or_fetches_anything() {
    let base = scratch("refusals");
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
    let login = [("ANTHROPIC_API_KEY", KEY)];
    let cases: [(&[&str], &[(&str, &str)], &str); 17] = [
        (&[], &login, "side: plain, fewer or oracle"),
        (&["alone", "edit-pdf"], &login, "side: plain, fewer or oracle"),
        (&["plain"], &login, "task: one of the 87"),
        (&["plain", "no-such-task"], &login, "task: one of the 87"),
        (&["plain", "# SkillsBench v1.0 (14f3396760786d4ec9ea28e7b865f2ce4d199fdf): the 87 tasks of its tasks/ folder,"], &login, "task: one of the 87"),
        (&["plain", "edit-pdf", "0"], &login, "run: 1 to 9"),
        (&["plain", "edit-pdf", "10"], &login, "run: 1 to 9"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", KEY), ("SKB_EFFORT", "max")], "effort: low, medium or high"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", KEY), ("SKB_MODEL", "claude sonnet")], "model: a Claude model"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", KEY), ("SKB_MODEL", "gpt-5")], "model: a Claude model"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", KEY), ("SKB_STEP", "wiring")], "step: oracle, ten, ten3 or pass"),
        (&["oracle", "edit-pdf"], &[("SKB_STEP", "pass")], "step oracle and side oracle go together"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", KEY), ("SKB_STEP", "oracle")], "step oracle and side oracle go together"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", KEY), ("SKB_SKILLS", "yes")], "skills: on or off"),
        (&["oracle", "edit-pdf"], &[("SKB_STEP", "oracle"), ("SKB_SKILLS", "ON")], "skills: on or off"),
        // what it could run, but for Fewer's programs, then for the login (an empty one is none)
        (&["fewer", "edit-pdf"], &login, "FEWER_BIN"),
        (&["plain", "edit-pdf"], &[("ANTHROPIC_API_KEY", ""), ("CLAUDE_CODE_OAUTH_TOKEN", "")], "the login: ANTHROPIC_API_KEY or CLAUDE_CODE_OAUTH_TOKEN"),
    ];
    for (args, more, said) in cases {
        let o = run(args, more);
        assert!(refused(&o, said), "{args:?} {more:?}: {:?} {}", o.status, text(&o.stderr));
    }
    let o = run(&["fewer", "edit-pdf", "1"], &[("ANTHROPIC_API_KEY", KEY), ("FEWER_BIN", base.to_str().unwrap())]);
    assert!(refused(&o, "FEWER_BIN: no fewer and fewer-pack in"), "{}", text(&o.stderr));
    let _ = fs::remove_dir_all(&base);
}

/// A made-up Claude Code: notes how it was started; `plugin marketplace add TREE` leaves the
/// marketplace as Claude Code lists it.
const MADE_UP_CLAUDE: &str = r#"#!/bin/sh
echo "claude $*" >>"$RECORD"
if [ "$1 $2 $3" = "plugin marketplace add" ]; then
  mkdir -p "$CLAUDE_CONFIG_DIR/plugins"
  printf '{"fewer": {"source": {"source": "directory", "path": "%s"}}}\n' "$4" >"$CLAUDE_CONFIG_DIR/plugins/known_marketplaces.json"
fi
exit "${CLAUDE_EXIT:-0}"
"#;
/// A made-up Fewer: `install --yes` writes what the real one does as far as the checks look (its
/// agent, the plugin turned on, the plugin copied from the known marketplace), but for BREAK.
const MADE_UP_FEWER: &str = r#"#!/bin/sh
echo "fewer $*" >>"$RECORD"
[ "$1" = install ] || { echo "fewer 1.3.0"; exit 0; }
d=$CLAUDE_CONFIG_DIR
h=$d/plugins/cache/fewer/fewer/1.3.0/hooks
mkdir -p "$d/agents" "$h"
[ "$BREAK" = agent ] || echo x >"$d/agents/fewer-lean.md"
[ "$BREAK" = settings ] || printf '{\n  "enabledPlugins": {\n    "fewer@fewer": true\n  }\n}\n' >"$d/settings.json"
src=$(sed -n 's/.*"path": "\(.*\)".*/\1/p' "$d/plugins/known_marketplaces.json")
cp "$src/plugin/hooks/hooks.json" "$src/plugin/hooks/fewer.mjs" "$h/"
if [ "$BREAK" = hooks ]; then echo changed >>"$h/fewer.mjs"; fi
exit 0
"#;

#[test]
fn the_install_adds_the_tree_then_installs_fewer_and_checks_it() {
    let base = scratch("install");
    put(&base.join("bin").join("claude"), MADE_UP_CLAUDE.as_bytes(), 0o755);
    put(&base.join("bin").join("fewer"), MADE_UP_FEWER.as_bytes(), 0o755);
    let tree = base.join("fewer-src");
    put(&tree.join("plugin").join("hooks").join("hooks.json"), b"{\"hooks\": {}}\n", 0o644);
    put(&tree.join("plugin").join("hooks").join("fewer.mjs"), b"// the plugin under test\n", 0o644);
    let install = |name: &str, more: &[(&str, &str)]| -> (Output, Vec<String>) {
        let record = base.join(format!("record-{name}"));
        let mut c = Command::new("/bin/sh");
        c.arg(repo(INSTALL)).arg(&tree).env_clear().env("PATH", format!("{}:{SYSTEM_PATH}", base.join("bin").display()));
        c.env("CLAUDE_CONFIG_DIR", base.join(format!("claude-{name}"))).env("RECORD", &record).env("BREAK", "").stdin(Stdio::null());
        for (k, v) in more {
            c.env(k, v);
        }
        let o = c.output().unwrap();
        (o, fs::read_to_string(&record).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default())
    };
    // as a person installs it: the marketplace from the tree, then `fewer install --yes`, nothing more
    let (o, noted) = install("ok", &[]);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert_eq!(noted, [format!("claude plugin marketplace add {}", tree.display()), "fewer install --yes".to_string(), "fewer --version".to_string()]);
    assert_eq!(text(&o.stdout), "fewer 1.3.0\n");
    // each check fails the install (so the trial is one that did not run)
    for (broken, said) in [("agent", "wrote no fewer-lean agent"), ("settings", "does not turn fewer@fewer on"), ("hooks", "fewer.mjs byte for byte")] {
        let (o, _) = install(broken, &[("BREAK", broken)]);
        assert!(!o.status.success() && text(&o.stderr).contains(said), "{broken}: {}", text(&o.stderr));
    }
    // Claude Code's marketplace add failing stops it before Fewer's install
    let (o, noted) = install("claude-fails", &[("CLAUDE_EXIT", "1")]);
    assert_eq!((o.status.success(), noted.len()), (false, 1));
    // a small image, with no find and no cmp (the task suricata-custom-exfil's, 2026-12-10): the
    // checks still see the plugin, by the shell's own patterns and a checksum, and still tell a
    // changed plugin from the tree's
    let small = base.join("small-bin");
    fs::create_dir_all(&small).unwrap();
    for name in ["grep", "mkdir", "sed", "cp", "cksum"] {
        let from = ["/usr/bin", "/bin"].iter().map(|d| Path::new(d).join(name)).find(|p| p.exists()).unwrap_or_else(|| panic!("no {name} in /usr/bin or /bin"));
        std::os::unix::fs::symlink(&from, small.join(name)).unwrap();
    }
    let small_path = format!("{}:{}", base.join("bin").display(), small.display());
    let (o, noted) = install("small", &[("PATH", small_path.as_str())]);
    assert!(o.status.success() && noted.len() == 3, "{}", text(&o.stderr));
    let (o, _) = install("small-hooks", &[("PATH", small_path.as_str()), ("BREAK", "hooks")]);
    assert!(!o.status.success() && text(&o.stderr).contains("fewer.mjs byte for byte") && text(&o.stderr).contains("compared with cksum"), "{}", text(&o.stderr));
    // an image with nothing to compare two files with: the install fails and says so by name
    fs::remove_file(small.join("cksum")).unwrap();
    let (o, _) = install("small-none", &[("PATH", small_path.as_str())]);
    assert!(!o.status.success() && text(&o.stderr).contains("no cmp, cksum or sha256sum"), "{}", text(&o.stderr));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn both_sides_get_the_tasks_skills_and_the_fewer_side_checks_them() {
    let base = scratch("skills");
    // the list run.sh gives Harbor (its own function, as run.sh has it): each folder of the
    // task's environment/skills/ that holds a SKILL.md, by name in C order; a folder without one
    // and a file are no skills
    let run_sh = read(RUN_SH);
    let at = run_sh.find("\nskills_of() {\n").unwrap() + 1;
    let function = &run_sh[at..at + run_sh[at..].find("\n}\n").unwrap() + 3];
    let task = base.join("task");
    for name in ["pdf", "academic-pdf-redaction", "B-upper", "xlsx"] {
        put(&task.join("environment").join("skills").join(name).join("SKILL.md"), format!("---\nname: {name}\n---\n").as_bytes(), 0o644);
    }
    put(&task.join("environment").join("skills").join("licenses").join("LICENSE"), b"x", 0o644);
    put(&task.join("environment").join("skills").join("README.md"), b"x", 0o644);
    let listed = |dir: &Path| {
        let o = Command::new("/bin/bash").arg("-c").arg(format!("set -euo pipefail\n{function}skills_of \"$1\"\n")).arg("bash").arg(dir).env_clear().env("PATH", SYSTEM_PATH).output().unwrap();
        assert!(o.status.success(), "{}", text(&o.stderr));
        text(&o.stdout)
    };
    assert_eq!(listed(&task), "B-upper\nacademic-pdf-redaction\npdf\nxlsx\n");
    assert_eq!(listed(&base.join("no-task")), "");
    // the same flags on both sides (oracle: none, as Harbor's oracle agent takes none), none
    // with SKB_SKILLS=off, and the record told which
    assert!(run_sh.contains("\nskills=${SKB_SKILLS:-on}\n") && run_sh.contains("\n[ \"$side\" != oracle ] || skills=off\n"));
    assert!(run_sh.contains("\nif [ \"$skills\" = on ]; then\n  given=$(skills_of \"$work/skillsbench/tasks/$task\")\n"));
    assert!(run_sh.contains("\nfor name in $given; do args+=(--skill \"$work/skillsbench/tasks/$task/environment/skills/$name\"); done\n"));
    assert!(run_sh.contains(" skills=\"$skills\" ") && run_sh.contains("echo \"skills: on, given:\" $given >>out/run.txt") && run_sh.contains("echo \"skills: off\" >>out/run.txt"));
    // the Fewer side: Harbor's own copy, then the check (fewer_agent.py), from the uploaded tree
    let agent = read(AGENT);
    assert!(agent.contains("copy = super()._build_register_skills_command()\n") && agent.contains("return f\"{copy} && sh {TREE}/skills-check.sh {shlex.quote(self.skills_dir)} {out}\"\n"));
    assert!(run_sh.contains("\n  cp \"$here/skills-check.sh\" fewer-src/\n"));
    // the check: Harbor's skills in Claude Code's folder byte for byte, nothing added but the
    // image's own, none named in skillOverrides; each failure says why and fails
    let given = base.join("runtime").join("skills");
    // (each skill's every file is compared, its scripts and a hidden one too: the review of
    // rel13-j2 found only SKILL.md compared)
    let files = ["SKILL.md", "scripts/run.py", "assets/.gitkeep"];
    for name in ["academic-pdf-redaction", "pdf"] {
        put(&given.join(name).join("SKILL.md"), format!("---\nname: {name}\n---\nthe {name} skill\n").as_bytes(), 0o644);
        put(&given.join(name).join("scripts").join("run.py"), format!("print('{name}')\n").as_bytes(), 0o644);
        put(&given.join(name).join("assets").join(".gitkeep"), b"", 0o644);
    }
    let home = base.join("home");
    put(&home.join(".claude").join("skills").join("image-own").join("SKILL.md"), b"the image's\n", 0o644);
    put(&home.join(".claude").join("skills").join("pdf").join("notes").join("image.txt"), b"the image's copy of pdf\n", 0o644);
    let check = |name: &str, change: &dyn Fn(&Path), path: &str| -> (Output, String) {
        let dir = base.join(format!("claude-{name}"));
        for skill in ["academic-pdf-redaction", "pdf"] {
            for file in files {
                put(&dir.join("skills").join(skill).join(file), &fs::read(given.join(skill).join(file)).unwrap(), 0o644);
            }
        }
        put(&dir.join("skills").join("image-own").join("SKILL.md"), b"the image's\n", 0o644);
        put(&dir.join("settings.json"), b"{\n  \"enabledPlugins\": {\n    \"fewer@fewer\": true\n  },\n  \"skillOverrides\": {\n    \"dataviz\": \"name-only\"\n  }\n}\n", 0o644);
        change(&dir);
        let out = base.join(format!("verdict-{name}.txt"));
        let o = Command::new("/bin/sh").arg(repo(SKILLS_CHECK)).arg(&given).arg(&out).env_clear().env("PATH", path).env("HOME", &home).env("CLAUDE_CONFIG_DIR", &dir).stdin(Stdio::null()).output().unwrap();
        (o, fs::read_to_string(&out).unwrap_or_default())
    };
    let (o, verdict) = check("ok", &|_| {}, SYSTEM_PATH);
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(verdict.starts_with("ok 2 skills in ") && verdict.ends_with(" as Harbor gave them, none in skillOverrides: academic-pdf-redaction pdf\n"), "{verdict}");
    // (the image's own copy of a skill Harbor was given may add its files: Harbor copies it first)
    let (o, verdict) = check("image-adds", &|d| put(&d.join("skills").join("pdf").join("notes").join("image.txt"), b"the image's copy of pdf\n", 0o644), SYSTEM_PATH);
    assert!(o.status.success() && verdict.starts_with("ok 2 skills"), "{verdict} {}", text(&o.stderr));
    let fails: [(&str, &dyn Fn(&Path), &str); 9] = [
        ("script-changed", &|d| fs::write(d.join("skills").join("pdf").join("scripts").join("run.py"), "changed\n").unwrap(), "skills/pdf/scripts/run.py is not the run.py Harbor was given"),
        ("script-missing", &|d| fs::remove_file(d.join("skills").join("pdf").join("scripts").join("run.py")).unwrap(), "skills/pdf/scripts/run.py is missing (Harbor was given it)"),
        ("hidden-missing", &|d| fs::remove_file(d.join("skills").join("academic-pdf-redaction").join("assets").join(".gitkeep")).unwrap(), "skills/academic-pdf-redaction/assets/.gitkeep is missing (Harbor was given it)"),
        ("file-added", &|d| put(&d.join("skills").join("pdf").join("scripts").join(".more.py"), b"x", 0o644), "skills/pdf/scripts/.more.py is neither a file of the skill Harbor was given nor one of the image's own"),
        ("missing", &|d| fs::remove_dir_all(d.join("skills").join("pdf")).unwrap(), "the skill pdf is not in "),
        ("changed", &|d| fs::write(d.join("skills").join("pdf").join("SKILL.md"), "changed\n").unwrap(), "pdf/SKILL.md is not the SKILL.md Harbor was given"),
        ("added", &|d| put(&d.join("skills").join("other").join("SKILL.md"), b"x", 0o644), "skills/other is neither a skill Harbor was given nor one of the image's own"),
        ("hidden", &|d| fs::write(d.join("settings.json"), "{\"skillOverrides\":{\"dataviz\":\"off\",\"pdf\":\"name-only\"},\"enabledPlugins\":{\"fewer@fewer\":true}}\n").unwrap(), "settings.json names the skill pdf in skillOverrides"),
        ("none", &|d| fs::remove_dir_all(d.join("skills")).unwrap(), "the skill academic-pdf-redaction is not in "),
    ];
    for (name, change, said) in fails {
        let (o, verdict) = check(name, change, SYSTEM_PATH);
        assert!(!o.status.success() && verdict.starts_with("FAIL ") && verdict.contains(said) && text(&o.stderr).contains(said), "{name}: {verdict} {}", text(&o.stderr));
    }
    // a small image, with no find and no cmp: compared by a checksum, and still told apart
    let small = base.join("small-bin");
    fs::create_dir_all(&small).unwrap();
    for name in ["sed", "cksum"] {
        let from = ["/usr/bin", "/bin"].iter().map(|d| Path::new(d).join(name)).find(|p| p.exists()).unwrap_or_else(|| panic!("no {name} in /usr/bin or /bin"));
        std::os::unix::fs::symlink(&from, small.join(name)).unwrap();
    }
    let small_path = small.display().to_string();
    let (o, verdict) = check("small", &|_| {}, &small_path);
    assert!(o.status.success() && verdict.starts_with("ok 2 skills"), "{verdict} {}", text(&o.stderr));
    let (o, verdict) = check("small-changed", &|d| fs::write(d.join("skills").join("pdf").join("SKILL.md"), "changed\n").unwrap(), &small_path);
    assert!(!o.status.success() && verdict.contains("(compared with cksum)"), "{verdict}");
    let (o, verdict) = check("small-script", &|d| fs::write(d.join("skills").join("pdf").join("scripts").join("run.py"), "changed\n").unwrap(), &small_path);
    assert!(!o.status.success() && verdict.contains("scripts/run.py is not the run.py Harbor was given (compared with cksum)"), "{verdict}");
    // what the README says the check holds, the rule for a clean trial, and what is not measured
    let readme = read("bench/README.md").split_whitespace().collect::<Vec<_>>().join(" ");
    for said in [
        "every file of each skill byte for byte, its scripts and references too",
        "first skill list lacks any of its skills is not clean, on either side",
        "**Not measured: Fewer's listing of skills by name only.** `fewer install` lists by name only the skills already in Claude Code's folder, but in a trial it runs before Harbor copies the task's skills in",
    ] {
        assert!(readme.contains(said), "bench/README.md: {said}");
    }
    let _ = fs::remove_dir_all(&base);
}

/// A made-up git, with no network: `init` makes the folder, `fetch` notes the commit asked for,
/// `checkout` lays out the made-up tree of the folder's name (from MADE_UP), `rev-parse HEAD`
/// says the commit fetched.
const MADE_UP_GIT: &str = r#"#!/bin/sh
if [ "$1" = init ]; then mkdir -p "$3"; exit 0; fi
[ "$1" = -C ] || exit 1
d=$2
case $3 in
fetch) echo "$8" >"$d/.made-up-head" ;;
checkout) cp -R "$MADE_UP/${d##*/}/." "$d/" ;;
rev-parse) cat "$d/.made-up-head" 2>/dev/null || echo made-up ;;
*) exit 1 ;;
esac
"#;
/// A made-up Harbor: notes the two values run.sh sets in its environment, then its arguments, one
/// a line.
const MADE_UP_HARBOR: &str = "#!/bin/sh\n{ echo \"PYTHONPATH=$PYTHONPATH\"; echo \"SKB_FEWER_SRC=$SKB_FEWER_SRC\"; printf '%s\\n' \"$@\"; } >\"$RECORD\"\n";

#[test]
fn with_skills_off_harbor_is_started_as_before_the_skills() {
    // run.sh run through with a made-up git, uv and Harbor (no network, no Docker, no model, a
    // made-up key): with SKB_SKILLS=off Harbor gets, on each side, the very arguments and
    // environment run.sh gave it before the tasks' skills (75106fe^, run the same way: the review
    // of rel13-j2); with them on, those and one --skill a skill folder, in C order (the oracle:
    // none, on or off)
    let base = scratch("harbor-arguments");
    let (bin, made_up, fewer_bin, work, record) = (base.join("bin"), base.join("made-up"), base.join("fewer-bin"), base.join("work"), base.join("harbor.txt"));
    put(&bin.join("git"), MADE_UP_GIT.as_bytes(), 0o755);
    put(&bin.join("uv"), b"#!/bin/sh\nexit 0\n", 0o755);
    put(&made_up.join("harbor").join(".venv").join("bin").join("harbor"), MADE_UP_HARBOR.as_bytes(), 0o755);
    let skills = made_up.join("skillsbench").join("tasks").join("edit-pdf").join("environment").join("skills");
    for name in ["pdf", "B-upper"] {
        put(&skills.join(name).join("SKILL.md"), b"x", 0o644);
    }
    put(&skills.join("licenses").join("LICENSE"), b"x", 0o644);
    for name in ["fewer", "fewer-pack"] {
        put(&fewer_bin.join(name), b"x", 0o755);
    }
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let run = |side: &str, skills: &str| -> (Vec<String>, String) {
        let _ = fs::remove_file(&record);
        let mut c = Command::new("/bin/bash");
        c.arg(repo(RUN_SH)).args([side, "edit-pdf", "2"]).env_clear().env("PATH", &path).env("HOME", base.join("home")).env("WORK", &work);
        c.env("MADE_UP", &made_up).env("RECORD", &record).env("FEWER_BIN", &fewer_bin).env("SKB_SKILLS", skills).stdin(Stdio::null());
        if side == "oracle" {
            c.env("SKB_STEP", "oracle");
        } else {
            c.env("ANTHROPIC_API_KEY", KEY);
        }
        let o = c.output().unwrap();
        let said = fs::read_to_string(&record).unwrap_or_else(|_| panic!("{side} {skills}: Harbor was not started: {}", text(&o.stderr)));
        (said.lines().map(str::to_string).collect(), fs::read_to_string(work.join("out").join("run.txt")).unwrap_or_default())
    };
    let w = work.display().to_string();
    let here = fs::canonicalize(repo("bench/skb")).unwrap();
    for side in ["plain", "fewer", "oracle"] {
        let agent = match side {
            "plain" => "claude-code",
            "fewer" => "fewer_agent:FewerClaudeCode",
            _ => "oracle",
        };
        let mut before = vec![format!("SKB_FEWER_SRC={w}/fewer-src"), "run".into(), "--path".into(), format!("{w}/skillsbench/tasks"), "--include-task-name".into(), "edit-pdf".into()];
        before.extend(["--n-concurrent".into(), "1".into(), "--jobs-dir".into(), format!("{w}/jobs"), "--job-name".into(), format!("edit-pdf-{side}-2"), "--agent".into(), agent.into()]);
        if side != "oracle" {
            before.extend(["--model", "anthropic/claude-sonnet-5", "--effort", "low", "--ak", "version=2.1.332"].map(String::from));
        }
        let (said, run_txt) = run(side, "off");
        assert!(said[0].strip_prefix("PYTHONPATH=").is_some_and(|p| fs::canonicalize(p).ok().as_ref() == Some(&here)), "{side}: {}", said[0]);
        assert_eq!(&said[1..], &before[..], "{side}, skills off");
        assert!(run_txt.ends_with("\nskills: off\n"), "{side}: {run_txt}");
        let mut after = before.clone();
        if side != "oracle" {
            for name in ["B-upper", "pdf"] {
                after.extend(["--skill".to_string(), format!("{w}/skillsbench/tasks/edit-pdf/environment/skills/{name}")]);
            }
        }
        let (said, run_txt) = run(side, "on");
        assert_eq!(&said[1..], &after[..], "{side}, skills on");
        assert!(run_txt.ends_with(if side == "oracle" { "\nskills: off\n" } else { "\nskills: on, given: B-upper pdf\n" }), "{side}: {run_txt}");
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn an_arm_is_the_fewer_side_with_its_lines_and_a_bad_one_is_refused_first() {
    // run.sh with SKB_ARMS (the made-up git, uv and Harbor above): an arm's side fewer+NAME starts
    // Harbor exactly as the Fewer side does but for the job's name, with the arm's lines and their
    // check in the tree fewer_agent.py uploads; run.txt and the record name the run's arms and the
    // trial's arm; plain and Fewer in that run start Harbor as without arms. A bad arm, an arm not
    // asked for or one named twice is refused before anything is removed or fetched.
    let Some(_) = python3() else { return };
    let base = scratch("arms");
    let (bin, made_up, fewer_bin, work, record) = (base.join("bin"), base.join("made-up"), base.join("fewer-bin"), base.join("work"), base.join("harbor.txt"));
    // (a checkout of the runner with a made-up plugin that reads the two arms' keys and no other:
    // plan.py takes an arm only of keys the plugin under test reads; this repository's own plugin
    // reads both too, bench/skb/arms_test.py)
    let checkout = base.join("checkout");
    let here = checkout.join("bench").join("skb");
    for (from, to) in [(repo("bench/skb"), here.clone()), (repo("bench/skb/arms"), here.join("arms"))] {
        fs::create_dir_all(&to).unwrap();
        for e in fs::read_dir(&from).unwrap() {
            let p = e.unwrap().path();
            if p.is_file() {
                fs::copy(&p, to.join(p.file_name().unwrap())).unwrap();
            }
        }
    }
    let hooks = checkout.join("plugin").join("hooks").join("fewer.mjs");
    put(&hooks, b"const a = setting(cfg, 'defer_tools')\nconst b = setting(cfg, 'defer_list')\n", 0o644);
    put(&checkout.join(".claude-plugin").join("marketplace.json"), b"{}\n", 0o644);
    put(&bin.join("git"), MADE_UP_GIT.as_bytes(), 0o755);
    put(&bin.join("uv"), b"#!/bin/sh\nexit 0\n", 0o755);
    put(&made_up.join("harbor").join(".venv").join("bin").join("harbor"), MADE_UP_HARBOR.as_bytes(), 0o755);
    put(&made_up.join("skillsbench").join("tasks").join("edit-pdf").join("instruction.md"), b"x", 0o644);
    for name in ["fewer", "fewer-pack"] {
        put(&fewer_bin.join(name), b"x", 0o755);
    }
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let run = |side: &str, arms: Option<&str>| -> Output {
        let _ = fs::remove_file(&record);
        let mut c = Command::new("/bin/bash");
        c.arg(here.join("run.sh")).args([side, "edit-pdf", "2"]).env_clear().env("PATH", &path).env("HOME", base.join("home")).env("WORK", &work);
        c.env("MADE_UP", &made_up).env("RECORD", &record).env("FEWER_BIN", &fewer_bin).env("SKB_SKILLS", "off").env("ANTHROPIC_API_KEY", KEY).stdin(Stdio::null());
        if let Some(a) = arms {
            c.env("SKB_ARMS", a);
        }
        c.output().unwrap()
    };
    let harbor = || fs::read_to_string(&record).unwrap_or_default();
    let w = work.display().to_string();
    run("fewer", None);
    let fewer = harbor();
    assert!(fewer.contains("\n--job-name\nedit-pdf-fewer-2\n--agent\nfewer_agent:FewerClaudeCode\n"), "{fewer}");
    run("plain", None);
    let (plain, plain_txt) = (harbor(), fs::read_to_string(work.join("out").join("run.txt")).unwrap());
    // plain and Fewer in a run with arms: Harbor as without; run.txt and the record say the arms
    let o = run("plain", Some(" defer  defer-nolist "));
    assert!(o.status.success() || !harbor().is_empty(), "{}", text(&o.stderr));
    assert_eq!(harbor(), plain);
    let run_txt = fs::read_to_string(work.join("out").join("run.txt")).unwrap();
    assert!(run_txt.contains("\narms: defer defer-nolist\narm: none\nskills: off\n") && run_txt.replace("arms: defer defer-nolist\narm: none\n", "") == plain_txt, "{run_txt}");
    let rec = fs::read_to_string(work.join("out").join("record.json")).unwrap();
    assert!(rec.contains("\"arms\": \"defer defer-nolist\"") && rec.contains("\"arm\": \"\"") && rec.contains("\"arm_check\": null"), "{rec}");
    run("fewer", Some("defer defer-nolist"));
    assert_eq!(harbor(), fewer);
    assert!(!work.join("fewer-src").join("arm.conf").exists());
    // the arm's side
    let o = run("fewer+defer-nolist", Some("defer defer-nolist"));
    let said = harbor();
    assert_eq!(said, fewer.replace("edit-pdf-fewer-2", "edit-pdf-fewer+defer-nolist-2"), "{}", text(&o.stderr));
    assert!(said.contains(&format!("SKB_FEWER_SRC={w}/fewer-src\n")));
    assert_eq!(fs::read_to_string(work.join("fewer-src").join("arm.conf")).unwrap(), "defer_tools = on\ndefer_list = off\n");
    assert_eq!(fs::read(work.join("fewer-src").join("arm-check.sh")).unwrap(), fs::read(repo("bench/skb/arm-check.sh")).unwrap());
    assert!(work.join("fewer-src").join("install-fewer.sh").exists() && work.join("fewer-src").join("bin").join("fewer").exists());
    let run_txt = fs::read_to_string(work.join("out").join("run.txt")).unwrap();
    assert!(run_txt.contains("\nside: fewer+defer-nolist\n") && run_txt.contains("\narms: defer defer-nolist\narm: defer-nolist\narm line: defer_tools = on\narm line: defer_list = off\nskills: off\n"), "{run_txt}");
    let rec = fs::read_to_string(work.join("out").join("record.json")).unwrap();
    assert!(rec.contains("\"arm\": \"defer-nolist\"") && rec.contains("\"arm_lines\": [\"defer_tools = on\", \"defer_list = off\"]") && rec.contains("\"clean\": false"), "{rec}");
    // the other arm's side in the same run (its name begins the first one's): its own one line
    let o = run("fewer+defer", Some("defer defer-nolist"));
    assert_eq!(harbor(), fewer.replace("edit-pdf-fewer-2", "edit-pdf-fewer+defer-2"), "{}", text(&o.stderr));
    assert_eq!(fs::read_to_string(work.join("fewer-src").join("arm.conf")).unwrap(), "defer_tools = on\n");
    let run_txt = fs::read_to_string(work.join("out").join("run.txt")).unwrap();
    assert!(run_txt.contains("\nside: fewer+defer\n") && run_txt.contains("\narms: defer defer-nolist\narm: defer\narm line: defer_tools = on\nskills: off\n"), "{run_txt}");
    // refused before anything is removed or fetched
    let _ = fs::remove_dir_all(&work);
    put(&work.join("stays"), b"x", 0o644);
    let _ = fs::remove_file(&record);
    for (side, arms, said) in [
        ("fewer+defer-nolist", None, "its arm is not one of SKB_ARMS (none)"),
        ("fewer+defer", Some("defer-nolist"), "its arm is not one of SKB_ARMS (defer-nolist)"),
        ("fewer+", Some("defer-nolist"), "side: plain, fewer or oracle"),
        ("fewer+Defer-nolist", Some("defer-nolist"), "its arm is not one of SKB_ARMS"),
        ("plain", Some("no-such-arm"), "no file bench/skb/arms/no-such-arm.conf"),
        // (the arms that named a switch never built are gone: names with no file)
        ("plain", Some("defer shared"), "no file bench/skb/arms/shared.conf"),
        ("fewer+sure", Some("sure"), "no file bench/skb/arms/sure.conf"),
        ("plain", Some("defer-nolist Defer-nolist"), "arms (SKB_ARMS): names of small letters, digits, - and _"),
        ("plain", Some("defer-nolist;id"), "arms (SKB_ARMS): names of small letters"),
        ("plain", Some("$(id)"), "arms (SKB_ARMS): names of small letters"),
        ("plain", Some("*"), "arms (SKB_ARMS): names of small letters"),
        ("plain", Some("defer-nolist defer defer-nolist"), "arms (SKB_ARMS): defer-nolist is named twice"),
    ] {
        let o = run(side, arms);
        assert!(!o.status.success() && text(&o.stderr).contains(said) && names(&work) == ["stays"] && harbor().is_empty(), "{side} {arms:?}: {}", text(&o.stderr));
    }
    // an arm of a key the plugin under test does not read (a made-up arm of a made-up key, in this
    // made-up checkout): every trial of the run refused before anything, the arm's and plain's
    // alike, since the arm's trials would be Fewer as shipped
    put(&here.join("arms").join("made-up.conf"), b"defer_tools = on\nno_such_key = on\n", 0o644);
    for side in ["fewer+made-up", "plain", "fewer+defer"] {
        let o = run(side, Some("defer made-up"));
        let err = text(&o.stderr);
        assert!(!o.status.success() && err.contains("arm made-up, line 2: the plugin under test reads no no_such_key") && names(&work) == ["stays"] && harbor().is_empty(), "{side}: {err}");
    }
    // and a plugin that reads defer_tools only, as a build from before defer_list: the two arms'
    // run refused the same way (the arm defer-nolist sets defer_list)
    put(&hooks, b"const a = setting(cfg, 'defer_tools')\n// defer_list, in a note: not read\n", 0o644);
    for side in ["fewer+defer-nolist", "plain", "fewer+defer"] {
        let o = run(side, Some("defer defer-nolist"));
        let err = text(&o.stderr);
        assert!(!o.status.success() && err.contains("arm defer-nolist, line 2: the plugin under test reads no defer_list") && names(&work) == ["stays"] && harbor().is_empty(), "{side}: {err}");
    }
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_warm_up_is_the_trials_start_with_a_one_line_task() {
    // run.sh SIDE TASK warmup, with the made-up git, uv and Harbor of the test above: Harbor gets
    // the trial's very arguments and environment (the same agent, model, effort, flags and
    // skills; the Fewer side's tree) but for a copy of the task whose instruction is one line,
    // its job's name, and no tests; the task itself is left as it was. Its record keeps the
    // numbers and the values given only (collect.py), the login's kind among them; the oracle
    // has none
    let base = scratch("warm-up");
    let (bin, made_up, fewer_bin, work, record) = (base.join("bin"), base.join("made-up"), base.join("fewer-bin"), base.join("work"), base.join("harbor.txt"));
    put(&bin.join("git"), MADE_UP_GIT.as_bytes(), 0o755);
    put(&bin.join("uv"), b"#!/bin/sh\nexit 0\n", 0o755);
    put(&made_up.join("harbor").join(".venv").join("bin").join("harbor"), MADE_UP_HARBOR.as_bytes(), 0o755);
    let task = made_up.join("skillsbench").join("tasks").join("edit-pdf");
    put(&task.join("instruction.md"), b"Fill the form in /root/form.pdf.\n", 0o644);
    put(&task.join("environment").join("skills").join("pdf").join("SKILL.md"), b"x", 0o644);
    for name in ["fewer", "fewer-pack"] {
        put(&fewer_bin.join(name), b"x", 0o755);
    }
    let path = format!("{}:{SYSTEM_PATH}", bin.display());
    let run = |side: &str, run: &str| -> (std::process::Output, Vec<String>, String, String) {
        let _ = fs::remove_file(&record);
        let mut c = Command::new("/bin/bash");
        c.arg(repo(RUN_SH)).args([side, "edit-pdf", run]).env_clear().env("PATH", &path).env("HOME", base.join("home")).env("WORK", &work);
        c.env("MADE_UP", &made_up).env("RECORD", &record).env("FEWER_BIN", &fewer_bin).env("ANTHROPIC_API_KEY", KEY).stdin(Stdio::null());
        let o = c.output().unwrap();
        let said = fs::read_to_string(&record).unwrap_or_default().lines().map(str::to_string).collect();
        let told = fs::read_to_string(work.join("warmup-tasks").join("edit-pdf").join("instruction.md")).unwrap_or_default();
        (o, said, told, fs::read_to_string(work.join("out").join("record.json")).unwrap_or_default())
    };
    let w = work.display().to_string();
    for side in ["plain", "fewer"] {
        let (o, trial, told, rec) = run(side, "2");
        assert!(!trial.is_empty() && told.is_empty() && rec.contains("\"login\": \"key\"") && rec.contains("\"why\": "), "{side}: {}", text(&o.stderr));
        let mut warm: Vec<String> = trial.iter().map(|a| if *a == format!("{w}/skillsbench/tasks") { format!("{w}/warmup-tasks") } else if *a == format!("edit-pdf-{side}-2") { format!("edit-pdf-{side}-warmup") } else { a.clone() }).collect();
        warm.push("--disable-verification".into());
        let (o, said, told, rec) = run(side, "warmup");
        assert_eq!(said, warm, "{side}: {}", text(&o.stderr));
        assert!(said.contains(&format!("{w}/skillsbench/tasks/edit-pdf/environment/skills/pdf")) && said.contains(&"--model".to_string()));
        assert_eq!(told, "Answer with the one word ready, and nothing else: use no tool.\n");
        assert_eq!(fs::read_to_string(work.join("skillsbench").join("tasks").join("edit-pdf").join("instruction.md")).unwrap(), "Fill the form in /root/form.pdf.\n");
        assert!(rec.contains("\"run\": \"warmup\"") && rec.contains("\"login\": \"key\"") && rec.contains("\"side\": \"") && !rec.contains("\"why\"") && !rec.contains(KEY), "{rec}");
    }
    let (o, said, _, _) = run("oracle", "warmup");
    assert!(o.status.code() == Some(2) && said.is_empty() && text(&o.stderr).contains("the oracle has no warm-up"), "{}", text(&o.stderr));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_python_parts_gather_plan_count_and_clean() {
    let Some(py) = python3() else {
        eprintln!("no python3 in /usr/bin or /bin: the SkillsBench runner's Python parts not run");
        return;
    };
    // collect.py, plan.py and stats.py: their own tests (worked examples with known answers); the
    // arms: plan.py's sides and dollars with and without them, a bad arm refused before anything
    // else, arm-check.sh on made-up Fewer configs (a line missing, twice, another value)
    for test in ["bench/skb/stats_test.py", "bench/skb/collect_test.py", "bench/skb/arms_test.py"] {
        let o = Command::new(py).arg("-I").arg(repo(test)).env_clear().env("PATH", SYSTEM_PATH).stdin(Stdio::null()).output().unwrap();
        assert!(o.status.success() && text(&o.stderr).contains("\nOK\n"), "{test}: {}", text(&o.stderr));
    }
    // the workflow's clean step: both logins cut out of every file, as text or as bytes; a link
    // that points outside the results taken away
    let flow: String = read(WORKFLOW).lines().map(|l| format!("{}\n", l.strip_prefix("          ").unwrap_or(l))).collect();
    let at = flow.find("<<'EOF'\n").unwrap() + "<<'EOF'\n".len();
    let end = flow[at..].find("\nEOF\n").unwrap();
    let base = scratch("clean");
    let clean = base.join("clean.py");
    fs::write(&clean, format!("{}\n", &flow[at..at + end])).unwrap();
    let out = base.join("skb").join("out");
    put(&out.join("run.log"), format!("key {KEY} token {TOKEN} key {KEY}\n").as_bytes(), 0o644);
    put(&out.join("bytes.bin"), &[&[0u8, 255][..], TOKEN.as_bytes(), &[254u8, 0][..]].concat(), 0o644);
    put(&out.join("jobs").join("record.json"), b"{\"clean\": true}\n", 0o644);
    put(&base.join("outside.txt"), KEY.as_bytes(), 0o644);
    std::os::unix::fs::symlink(base.join("outside.txt"), out.join("link-out")).unwrap();
    std::os::unix::fs::symlink(out.join("run.log"), out.join("link-in")).unwrap();
    let cleaned = |out: &Path, login: &[(&str, &str)]| {
        let mut c = Command::new(py);
        c.arg("-I").arg(&clean).arg(out).env_clear().env("PATH", SYSTEM_PATH).stdin(Stdio::null());
        for (k, v) in login {
            c.env(k, v);
        }
        c.output().unwrap()
    };
    let o = cleaned(&out, &[("ANTHROPIC_API_KEY", KEY), ("CLAUDE_CODE_OAUTH_TOKEN", TOKEN)]);
    let said = text(&o.stdout);
    assert!(o.status.success() && said.contains("the login was in 2 of the results' files") && said.contains("::warning::1 of the results' files could not be checked"), "{said} {}", text(&o.stderr));
    assert!(!said.contains(KEY) && !said.contains(TOKEN));
    assert_eq!(fs::read_to_string(out.join("run.log")).unwrap(), "key (the login) token (the login) key (the login)\n");
    assert_eq!(fs::read(out.join("bytes.bin")).unwrap(), [&[0u8, 255][..], &b"(the login)"[..], &[254u8, 0][..]].concat());
    assert_eq!(names(&out), ["bytes.bin", "jobs", "link-in", "run.log"]);
    assert_eq!(fs::read_to_string(base.join("outside.txt")).unwrap(), KEY);
    // the oracle's run (no login set at all) and a second pass find nothing to cut
    for login in [&[][..], &[("ANTHROPIC_API_KEY", KEY)][..]] {
        let o = cleaned(&out, login);
        assert!(o.status.success() && !text(&o.stdout).contains("::warning::"), "{}", text(&o.stdout));
    }
    // a login (a longer one, as real ones are) written other ways: in two pieces over two lines
    // and around a JSON "\n" (as a message kept in part can cut it), in base64, in a file's and a
    // folder's name, in a link's target; and a compressed file. Each piece of 16 characters or
    // more is cut (a shorter one is no login); what is named with it, and what is compressed, is
    // not uploaded
    let out = base.join("other").join("out");
    let (a, b) = LONG_KEY.split_at(30);
    put(&out.join("split.log"), format!("{a}\n{b}\n").as_bytes(), 0o644);
    let (c, d) = LONG_KEY.split_at(20);
    put(&out.join("json.log"), format!("{{\"m\": \"{c}\\n{d}\"}}\n").as_bytes(), 0o644);
    // (base64 of "ANTHROPIC_API_KEY=" and the key and a line's end: the 24 characters of the
    // name, the 89 that are the key's alone, and "go=", which the line's end shares)
    put(&out.join("b64.txt"), b"QU5USFJPUElDX0FQSV9LRVk9bWFkZS11cC1sb25nLWtleS1vZi10aGlzLXRlc3QtMDEyMzQ1Njc4OS1BQkNERUZHSElKS0xNTk9QUVJTVFVWV1hZWgo=\n", 0o644);
    put(&out.join("short.txt"), format!("{}\n", &LONG_KEY[..15]).as_bytes(), 0o644);
    put(&out.join(format!("named-{LONG_KEY}.txt")), b"x\n", 0o644);
    put(&out.join(format!("folder-{LONG_KEY}")).join("a.txt"), b"x\n", 0o644);
    put(&out.join("logs.gz"), &[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 3], 0o644);
    std::os::unix::fs::symlink(out.join(format!("named-{LONG_KEY}.txt")), out.join("link-named")).unwrap();
    let o = cleaned(&out, &[("ANTHROPIC_API_KEY", LONG_KEY)]);
    let said = text(&o.stdout);
    assert!(o.status.success() && said.contains("the login was in 3 of the results' files") && said.contains("::warning::4 of the results' files could not be checked"), "{said} {}", text(&o.stderr));
    assert_eq!(fs::read_to_string(out.join("split.log")).unwrap(), "(the login)\n(the login)\n");
    assert_eq!(fs::read_to_string(out.join("json.log")).unwrap(), "{\"m\": \"(the login)\\n(the login)\"}\n");
    assert_eq!(fs::read_to_string(out.join("b64.txt")).unwrap(), "QU5USFJPUElDX0FQSV9LRVk9(the login)go=\n");
    assert_eq!(fs::read_to_string(out.join("short.txt")).unwrap(), format!("{}\n", &LONG_KEY[..15]));
    assert_eq!(names(&out), ["b64.txt", "json.log", "short.txt", "split.log"]);
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn the_workflow_runs_by_hand_and_the_files_agree() {
    let (flow, run_sh, agent) = (read(WORKFLOW), read(RUN_SH), read(AGENT));
    // by hand only: nothing pushed to the repository starts a run that spends
    let on: Vec<&str> = flow.lines().skip_while(|l| *l != "on:").skip(1).take_while(|l| l.starts_with(' ')).filter(|l| !l.starts_with("   ")).collect();
    assert_eq!(on, ["  workflow_dispatch:"]);
    let head = flow.split("\npermissions:\n").next().unwrap();
    let inputs: Vec<&str> = head.lines().filter(|l| l.starts_with("      ") && !l.starts_with("       ") && l.ends_with(':')).map(str::trim).collect();
    assert_eq!(inputs, ["step:", "effort:", "model:", "tasks:", "login:", "arms:", "warmup:", "skills:"]);
    // the arms: blank unless given, handed to the plan and the trial's run only (never the
    // warm-up's), each arm's trial with Fewer's build; the arm's side Harbor's Fewer agent
    assert!(flow.contains("\n      arms:\n        description: \"blank (plain and Fewer only) or arms, names of bench/skb/arms/ split by spaces") && flow.contains("\n        default: \"\"\n      warmup:\n"));
    assert_eq!(flow.matches("SKB_ARMS").count(), 2);
    assert_eq!(flow.matches("inputs.arms").count(), 2);
    assert!(flow.contains("\n          SKB_LOGIN: ${{ inputs.login }}\n          SKB_ARMS: ${{ inputs.arms }}\n        run: python3 bench/skb/plan.py >>\"$GITHUB_OUTPUT\"\n"));
    assert!(flow.contains("\n          SKB_MODEL: ${{ inputs.model }}\n          SKB_ARMS: ${{ inputs.arms }}\n          SKB_SKILLS: ${{ inputs.skills }}\n        run: bash bench/skb/run.sh \"$SKB_SIDE\" \"$SKB_TASK\" \"$SKB_RUN\"\n"));
    assert!(flow.contains("\n      - uses: actions/download-artifact@v4\n        if: startsWith(matrix.side, 'fewer')\n"));
    assert!(run_sh.contains("\nfewer+*) args+=(--agent fewer_agent:FewerClaudeCode) ;;\n") && run_sh.contains("${arms:+arms=\"$arms\"} ${arm:+arm=\"$arm\"}"));
    assert!(agent.contains("sh {tree}/arm-check.sh {tree}/arm.conf {out}") && agent.find("install-fewer.sh {TREE}") < agent.find("command=ARM.format(tree=TREE, out=out)"));
    // the warm-up: off unless said (it warms plain's start in one working folder only, so on it
    // leaves the start's cost on plain's side alone: bench/README.md), its switch the warm-up
    // job's condition only
    assert!(flow.contains("\n      warmup:\n        description: ") && flow.contains("\n          - \"on\"\n          - \"off\"\n        default: \"off\"\n      skills:\n"));
    assert!(flow.contains("[-f warmup=off]") && flow.contains("plain's only for the tasks in that task's working folder") && !flow.contains("no side's first trial"));
    assert_eq!(flow.matches("inputs.warmup").count(), 1);
    // the tasks' skills: on unless said, and handed to the trial's run only
    assert!(flow.contains("\n      skills:\n") && flow.contains("\n          - \"on\"\n          - \"off\"\n        default: \"on\"\npermissions:\n"));
    // (the trial's run and the warm-up's)
    assert_eq!(flow.matches("SKB_SKILLS").count(), 2);
    assert!(flow.contains("\n          SKB_SKILLS: ${{ inputs.skills }}\n        run: bash bench/skb/run.sh \"$SKB_SIDE\" \"$SKB_TASK\" \"$SKB_RUN\"\n"));
    assert!(flow.contains("\n          SKB_SKILLS: ${{ inputs.skills }}\n        run: bash bench/skb/run.sh \"$SKB_SIDE\" \"$SKB_TASK\" warmup\n"));
    // what a task's own files can do with the login, said where the login is chosen
    let readme = read("bench/README.md");
    let choose = &readme[readme.find("`login` (`key`").unwrap()..];
    let choose = choose[..choose.find("One trial a job.").unwrap()].split_whitespace().collect::<Vec<_>>().join(" ");
    // (every run step that gets the login named, the warm-up's too, and the upload it has with no
    // clean step)
    for said in ["in the environment of every process in the task's container", "a task's own files can ask for it by name", "the same secret benchmark.yml and scbench.yml use, with no spend stop",
                 "The login reaches only the step that runs the trial, the step that cuts it out of the results and, with `warmup` on, the warm-up's run step; inside each run step",
                 "The warm-up has no clean step: it uploads its record.json alone, which collect.py writes with the values given and the numbers only"] {
        assert!(choose.contains(said), "bench/README.md, where the login is chosen: {said}");
    }
    // what the warm-up warms, and why it is off unless asked
    let warm_said = &readme[readme.find("- **The warm-up** (off unless asked)").unwrap()..readme.find("- **Run it**").unwrap()].split_whitespace().collect::<Vec<_>>().join(" ");
    for said in ["It warms Fewer's start for every task but plain's only for the tasks in that folder", "So `warmup` is `off` by default"] {
        assert!(warm_said.contains(said), "bench/README.md, the warm-up: {said}");
    }
    assert!(readme.split_whitespace().collect::<Vec<_>>().join(" ").contains("`warmup` (`off`, the default: none; `on`:"));
    assert!(head.contains("\n          - oracle\n          - ten\n          - ten3\n          - pass\n        default: oracle\n") && head.contains("\n        default: claude-sonnet-5\n"));
    // the login: in the warm-up's run, the trial's run and its clean step only, the one asked
    // for, never the oracle's
    let login: Vec<&str> = flow.lines().filter(|l| l.contains("secrets.")).map(str::trim).collect();
    let key = "ANTHROPIC_API_KEY: ${{ inputs.step != 'oracle' && inputs.login == 'key' && secrets.SKB_ANTHROPIC_API_KEY || '' }}";
    let token = "CLAUDE_CODE_OAUTH_TOKEN: ${{ inputs.step != 'oracle' && inputs.login == 'token' && secrets.CLAUDE_CODE_OAUTH_TOKEN || '' }}";
    assert_eq!(login, [key, token, key, token, key, token]);
    let at = |what: &str| flow.find(what).unwrap_or_else(|| panic!("{what}"));
    let trial = &flow[at("\n  trial:\n")..];
    assert!(trial.matches(key).count() == 2 && trial.find(key) < trial.find("bash bench/skb/run.sh") && trial.find("bash bench/skb/run.sh") < trial.find("\n        id: clean\n        if: always()\n"));
    // the warm-up (bench/README.md): one job a side before the trials, the login in its run step
    // only (no clean step: it uploads its record alone, which keeps the numbers only, collect.py);
    // the trials start after both, whatever they did, and on the oracle step with none
    let warm = &flow[at("\n  warmup:\n")..at("\n  trial:\n")];
    assert!(at("\n  plan:\n") < at("\n  warmup:\n") && warm.matches(key).count() == 1 && warm.matches(token).count() == 1 && !warm.contains("id: clean"));
    for said in ["\n    needs: plan\n    if: inputs.step != 'oracle' && inputs.warmup == 'on'\n","\n      matrix:\n        side: [plain, fewer]\n", "\n          SKB_TASK: ${{ needs.plan.outputs.warmup }}\n",
                 "\n      - uses: actions/upload-artifact@v4\n        if: always()\n        with:\n          name: skb-warmup-${{ matrix.side }}\n          path: ${{ runner.temp }}/skb/out/record.json\n  trial:\n"] {
        assert!(warm.contains(said) || flow[at("\n  warmup:\n")..].contains(said), "the warm-up: {said}");
    }
    assert!(warm.find(key) < warm.find("bash bench/skb/run.sh") && warm.matches("upload-artifact").count() == 1 && warm.matches("path: ").count() == 2);
    assert!(trial.starts_with("\n  trial:\n    # (after both warm-ups, whatever they did; with none on the oracle step or warmup off)\n    needs: [plan, warmup]\n    if: ${{ !cancelled() && needs.plan.result == 'success' }}\n"));
    assert!(flow.contains("\n      warmup: ${{ steps.plan.outputs.warmup }}\n"));
    assert!(!flow.lines().any(|l| l == "env:" || l == "    env:"));
    // nothing GitHub fills in is written into a script: each such value is a step's variable,
    // a step's or job's name, a condition, the matrix or an artifact's name or path
    for line in flow.lines().filter(|l| l.contains("${{")) {
        let l = line.trim_start();
        let ok = ["ANTHROPIC_API_KEY: ", "CLAUDE_CODE_OAUTH_TOKEN: ", "SKB_", "FEWER_BIN: ", "- name: ", "name: ", "path: ", "matrix: ", "warmup: ", "if: "].iter().any(|p| l.starts_with(p));
        assert!(ok, "{line}");
    }
    assert!(flow.contains("\n        run: bash bench/skb/run.sh \"$SKB_SIDE\" \"$SKB_TASK\" \"$SKB_RUN\"\n") && flow.contains("\n        run: python3 bench/skb/plan.py >>\"$GITHUB_OUTPUT\"\n"));
    // one trial upload, after the clean step and only when it went through
    assert!(at("\n        id: clean\n") < at("\n        if: always() && steps.clean.outcome == 'success'\n") && flow.matches("id: clean").count() == 1);
    assert!(run_sh.contains("\nwork=${WORK:-${RUNNER_TEMP:-/tmp}/skb}\n") && flow.contains("python3 -I -S - \"$RUNNER_TEMP/skb/out\" <<'EOF'\n") && flow.contains("\n          path: ${{ runner.temp }}/skb/out\n"));
    // the harness and the tasks: each at a full commit, fetched by it and checked
    for (name, url) in [("harbor_commit", "https://github.com/harbor-framework/harbor.git harbor"), ("tasks_commit", "https://github.com/benchflow-ai/skillsbench.git skillsbench")] {
        let value = run_sh.lines().find_map(|l| l.strip_prefix(&format!("{name}="))).unwrap_or_else(|| panic!("{name}"));
        assert!(value.len() == 40 && value.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)), "{name}={value}");
        assert!(run_sh.contains(&format!("\nfetch {url} \"${name}\"\n")), "{name}");
    }
    assert!(read("bench/skb/tasks.txt").starts_with("# SkillsBench v1.0 (14f3396760786d4ec9ea28e7b865f2ce4d199fdf)"));
    assert!(run_sh.contains("\ntasks_commit=14f3396760786d4ec9ea28e7b865f2ce4d199fdf\n") && run_sh.contains("\nharbor_commit=5e117052dfa4a6262c93fc5d5655473b0ce38969\n"));
    // both sides: the same Claude Code, model, effort and flags; only the agent differs, and
    // the Fewer side's agent is Harbor's own with Fewer's install before its run
    assert!(run_sh.contains("\nclaude_code=2.1.332\n") && run_sh.contains("\nmodel=${SKB_MODEL:-claude-sonnet-5}\n") && run_sh.contains("\neffort=${SKB_EFFORT:-low}\n"));
    assert!(run_sh.contains("\n[ \"$side\" = oracle ] || args+=(--model \"anthropic/$model\" --effort \"$effort\" --ak \"version=$claude_code\")\n"));
    assert!(run_sh.contains("\nplain) args+=(--agent claude-code) ;;\nfewer) args+=(--agent fewer_agent:FewerClaudeCode) ;;\n"));
    assert!(agent.contains("\nclass FewerClaudeCode(ClaudeCode):\n") && agent.contains("await super().install(environment)\n") && agent.contains("await super().run(instruction, environment, context)\n"));
    assert!(run_sh.contains("\n  cp \"$here/install-fewer.sh\" fewer-src/\n") && agent.contains("sh {TREE}/install-fewer.sh {TREE}") && agent.contains("\nTREE = \"/opt/fewer-src\"\n"));
    assert!(run_sh.contains("cp -R \"$here/../../.claude-plugin\" \"$here/../../plugin\" fewer-src/\n"));
}
