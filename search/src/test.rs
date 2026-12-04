//! `fewer test [TEST...]` and `fewer test -- COMMAND...` (2026-11-28): the project's tests in one
//! plain command, the same in Bash, zsh, PowerShell and cmd. Fewer's rules had Claude end a test
//! command with ` 2>&1 || true`, which is Bash's: PowerShell has no `true`, and in the benchmark's
//! "fix a bug, then run its test" Claude ran the test again there (3 of the 6 Windows runs took 4
//! or 5 replies, the others 3).
//!
//! 1. The command. `-- COMMAND` runs COMMAND as given, in the current folder. Else how the project
//!    runs its tests (`find`), in the nearest folder from the current one up to the project's root
//!    (its git root, else the current folder) with a project file: Cargo.toml (cargo test), go.mod
//!    (go test ./...), a package.json with a test script (npm, pnpm, yarn or bun, as its
//!    packageManager or its lock file says), a Python project's (pyproject.toml, setup.py,
//!    setup.cfg, pytest.ini, tox.ini), deno.json, a .sln or .csproj (dotnet test), Package.swift,
//!    mix.exs, build.zig, a Makefile with a test target (make test); with none, the nearest of
//!    those folders with Python tests (not a tests or test folder: its tests run from the folder
//!    that holds it). Python's tests run with pytest when the project uses it and the python on
//!    PATH has it, else with unittest. TEST is put in the runner's own terms (`args_for`).
//! 2. The session's permission rules, loaded as read-ahead loads them (perms.rs): a command a deny
//!    or ask rule matches, whole or in a part, is not run; one line gives the plain command (as
//!    bash and zsh run it, after `cd DIR &&` when it runs in another folder), for Claude to run it
//!    itself, so that Claude Code refuses it or asks as usual (exit 2). With no such rule it runs:
//!    Claude Code asked about `fewer test` itself, or a rule allows it.
//! 3. It runs as `fewer run --short` runs a command (run.rs): the whole output saved as a run,
//!    secrets hidden, the short view printed (short.rs: each failure in full, the summary), and
//!    the command's exit status.
//! 4. Then the code the failures point at: their file:line places that are files of the project
//!    (Python's tracebacks, pytest's `x.py:7:`, Rust's panics and errors, Jest's and Vitest's
//!    stack lines, Go's `x_test.go:12:`), each with AROUND numbered lines around it, each place
//!    once, and the project's functions a failing line calls (the code under test); PLACES
//!    places and LINES lines at most. A file the Read rules deny or ask about is not shown.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::json::Json;
use crate::perms::{Rules, Verdict};

const USAGE: &str = "usage: fewer test [TEST...] | fewer test -- COMMAND [ARGS...]";

const HELP: &str = "\
fewer test - the project's tests, run as the project runs them

Usage: fewer test [TEST...]
       fewer test -- COMMAND [ARGS...]

It finds how the project runs its tests, from the current folder up to the project's root:
cargo test (Cargo.toml), go test ./... (go.mod), the test script of package.json (npm, pnpm,
yarn or bun, by its packageManager or lock file), pytest or unittest (Python; pytest when the
project uses it and Python has it), deno, dotnet, swift, mix, zig, or make test (a Makefile
with a test target).
TEST is what that runner takes: unittest a file or a dotted name (tests/test_x.py,
tests.test_x.C.test_y), pytest paths and node ids, cargo a test's name, go a package or a
test's name, npm and the others what their test script takes; a plain test name is matched by
name. With -- it runs COMMAND as given.

A command your permission rules deny or ask about is not run: one line gives the plain command
instead. The output is saved and shown as `fewer run --short` shows it (each failure in full,
the summary), then the lines of code the failures point at. It exits with the command's status
(2 when nothing was run).";

/// The most places shown, the most lines of code in all, the lines shown before and after a
/// place, and the most lines of a function a failing line calls.
const PLACES: usize = 6;
const LINES: usize = 60;
const AROUND: usize = 3;
const DEF_LINES: usize = 12;
/// The most lines after a problem line that its places are looked for in (a traceback's frames,
/// rustc's `-->`, Vitest's `❯`).
const ZONE_LINES: usize = 16;
/// The setting through which read-ahead names the files it showed whole already, a line each:
/// their lines are not shown again.
pub const SEEN_VAR: &str = "FEWER_TEST_SEEN";
/// Folders whose files are not the project's own code: caches, dependencies, builds.
const NOT_OWN: [&str; 10] = ["node_modules", "site-packages", "dist-packages", ".venv", "venv", "target", "vendor", "__pycache__", ".git", "dist"];

pub fn cmd_test(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    if matches!(words.first().map(String::as_str), Some("-h" | "--help")) {
        println!("{HELP}");
        return 0;
    }
    let seen_list = std::env::var(SEEN_VAR).unwrap_or_default();
    // SAFETY: no other thread runs yet (main starts `test` first, as it starts `run`); the test
    // command does not get the setting
    unsafe { std::env::remove_var(SEEN_VAR) };
    let cwd = match std::env::current_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("fewer test: cannot read the current folder: {e}");
            return 2;
        }
    };
    let here = real(&cwd).unwrap_or_else(|| cwd.clone());
    let root = crate::store::project_root(&cwd);
    let seen = seen_files(&seen_list, &cwd);
    let rules = Rules::load_session(&cwd);
    // (python starts to look pytest up only where the rules let it run: not where a rule denies
    // or asks about it, nor where fewer cannot see every rule of the session, where nothing runs:
    // the third check's finding 7)
    let look = rules.command(&[python(), "-m", "pytest"].map(OsString::from)) == Verdict::Free;
    let (argv, dir): (Vec<OsString>, PathBuf) = if words.first().is_some_and(|w| w == "--") {
        if args.len() < 2 {
            eprintln!("fewer test: give the command to run after --");
            eprintln!("{USAGE}");
            return 2;
        }
        (args[1..].to_vec(), here.clone())
    } else {
        match plan(&cwd, &root, &words, look) {
            Ok(p) => (p.words.iter().map(OsString::from).collect(), p.dir),
            Err(line) => {
                eprintln!("{line}");
                return 2;
            }
        }
    };
    let plain = command_line(&argv.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>(), &dir, &here);
    if let Some(line) = refusal(&rules.command(&argv), &plain) {
        eprintln!("{line}");
        return 2;
    }
    if dir != here {
        if let Err(e) = std::env::set_current_dir(&dir) {
            eprintln!("fewer test: cannot run in {}: {e}", dir.display());
            return 2;
        }
        // (the folder it runs in: the paths in its output are from there)
        println!("in {}:", crate::perms::tilde(&dir));
    }
    let (code, short) = crate::run::run_short(&argv);
    if let Some(s) = short {
        println!("{}", s.view);
        print!("{}", failure_code(&s.text, &dir, &root, &rules, &cwd, &seen));
    }
    code
}

/// The line that says a command is not run, with the plain command (None: it may run).
fn refusal(v: &Verdict, plain: &str) -> Option<String> {
    match v {
        Verdict::Deny(rule, file) => Some(format!("fewer test: not run: your permission rule {rule} (in {}) denies this command: {plain}", crate::perms::tilde(file))),
        Verdict::Ask(rule, file) => Some(format!(
            "fewer test: not run: your permission rule {rule} (in {}) says Claude Code asks you first; run the command itself, so that it asks: {plain}",
            crate::perms::tilde(file)
        )),
        Verdict::Unseen(why) => Some(format!("fewer test: not run: fewer cannot see every permission rule of this Claude Code session ({why}); run the command itself, so that Claude Code checks it: {plain}")),
        _ => None,
    }
}

/// A command as one line that bash and zsh run as it is, from `here`: after `cd DIR && ` when it
/// runs in another folder (`dir`). (Not perms::join, which the rules are matched against: it
/// leaves a | or a [ in a word as it is.)
fn command_line(words: &[String], dir: &Path, here: &Path) -> String {
    let line = words.iter().map(|w| quoted(w)).collect::<Vec<_>>().join(" ");
    if dir == here { line } else { format!("cd {} && {line}", quoted(&dir.to_string_lossy())) }
}

/// A word as bash and zsh take it: in '...' (a ' as '\'') when it is empty, starts with = (zsh
/// takes =name for a program's path) or has a character but A-Za-z0-9 and _./:=@%+,- (such as
/// | [ * ~ $ or a space).
pub(crate) fn quoted(w: &str) -> String {
    if !w.is_empty() && !w.starts_with('=') && w.chars().all(|c| c.is_ascii_alphanumeric() || "_./:=@%+,-".contains(c)) {
        w.to_string()
    } else {
        format!("'{}'", w.replace('\'', "'\\''"))
    }
}

/// The files read-ahead showed whole already (SEEN_VAR's lines), as they really are.
fn seen_files(list: &str, cwd: &Path) -> Vec<PathBuf> {
    list.lines().filter(|l| !l.is_empty()).filter_map(|l| real(&cwd.join(l))).collect()
}

/// Where a path really is (links and dots worked out), as the system writes it: on Windows without
/// the `\\?\` canonicalize puts before a drive's path (cmd.exe, which runs npm's .cmd file there,
/// takes no such folder as its own).
pub(crate) fn real(p: &Path) -> Option<PathBuf> {
    let r = std::fs::canonicalize(p).ok()?;
    #[cfg(windows)]
    if let Some(s) = r.to_str().and_then(|s| s.strip_prefix(r"\\?\")).filter(|s| s.as_bytes().get(1) == Some(&b':')) {
        return Some(PathBuf::from(s));
    }
    Some(r)
}

// ---------------------------------------------------------------- the command

/// A test command, as words, and the folder it runs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub words: Vec<String>,
    pub dir: PathBuf,
}

/// How the project in `cwd` runs its tests (`root`: the project's root), with `args` in the
/// runner's own terms; Err: the line that says why there is no command.
/// `look`: whether python may start to look pytest up, only where the person's rules let python
/// run; else a project that uses pytest is taken to have it.
pub fn plan(cwd: &Path, root: &Path, args: &[String], look: bool) -> Result<Plan, String> {
    let pytest: fn() -> bool = if look { pytest_installed } else { pytest_assumed };
    plan_with(cwd, root, args, &Asks { has: on_path, pytest })
}

/// pytest taken to be there (python is not started to look it up).
fn pytest_assumed() -> bool {
    true
}

/// What finding the command asks of the computer (the tests give their own answers): whether a
/// program is on PATH, and whether the python on PATH has pytest.
struct Asks {
    has: fn(&str) -> bool,
    pytest: fn() -> bool,
}

fn plan_with(cwd: &Path, root: &Path, args: &[String], asks: &Asks) -> Result<Plan, String> {
    let here = real(cwd).unwrap_or_else(|| cwd.to_path_buf());
    let top = real(root).unwrap_or_else(|| root.to_path_buf());
    let Some((runner, dir)) = find(&here, &top, args, asks) else {
        return Err(format!(
            "fewer test: found no tests to run in {} (no Cargo.toml, go.mod, package.json test script, Python tests, Makefile test target or other runner's file); give the command: {} test -- COMMAND",
            crate::perms::tilde(&top),
            crate::savers::me()
        ));
    };
    let args: Vec<String> = args.iter().map(|a| rebase(a, &here, &dir)).collect();
    Ok(Plan { words: args_for(runner, &dir, &args)?, dir })
}

/// A project's test runner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Runner {
    Cargo,
    Go,
    /// npm, pnpm, yarn or bun, running package.json's test script.
    Node(&'static str),
    Pytest,
    Unittest,
    Deno,
    Dotnet,
    Swift,
    Mix,
    Zig,
    Make,
}

/// Python's program: python3 (python on Windows, as read-ahead names it).
fn python() -> &'static str {
    if cfg!(windows) { "python" } else { "python3" }
}

/// A Python project's own files (any of them makes a folder a Python project's).
const PY_FILES: [&str; 5] = ["pyproject.toml", "setup.py", "setup.cfg", "pytest.ini", "tox.ini"];

/// The folders from `here` up to `top`, the nearest first (`top` alone when `here` is not in it).
fn folders(here: &Path, top: &Path) -> Vec<PathBuf> {
    let v: Vec<PathBuf> = here.ancestors().take_while(|a| a.starts_with(top)).map(Path::to_path_buf).collect();
    if v.is_empty() { vec![top.to_path_buf()] } else { v }
}

/// The runner and the folder it runs in: the nearest folder with a project file (`marked`), else
/// the nearest with Python tests (`python_tests`); a Python file among the arguments makes it
/// Python's, in the nearest folder with a Python project's file, else the nearest with Python
/// tests, else the root.
fn find(here: &Path, top: &Path, args: &[String], asks: &Asks) -> Option<(Runner, PathBuf)> {
    let dirs = folders(here, top);
    let root = dirs.last()?.clone();
    if args.iter().any(|a| a.split("::").next().is_some_and(|p| p.ends_with(".py"))) {
        let dir = dirs.iter().find(|d| PY_FILES.iter().any(|f| d.join(f).is_file())).cloned().or_else(|| python_tests(&dirs, &root)).unwrap_or(root);
        return Some((python_runner(&dir, asks), dir));
    }
    for d in &dirs {
        if let Some(r) = marked(d, asks) {
            return Some((r, d.clone()));
        }
    }
    let d = python_tests(&dirs, &root)?;
    Some((python_runner(&d, asks), d))
}

/// The nearest of these folders with Python tests, but not a tests or test folder below the root
/// or a folder in one: its tests run from the folder that holds it.
fn python_tests(dirs: &[PathBuf], root: &Path) -> Option<PathBuf> {
    let in_tests = |d: &Path| d.strip_prefix(root).is_ok_and(|r| r.components().any(|c| matches!(c.as_os_str().to_str(), Some("tests" | "test"))));
    dirs.iter().find(|d| !in_tests(d) && python_tests_at(d)).cloned()
}

/// The runner a folder's project files name, in this order (a folder with several runs the
/// first one's).
fn marked(d: &Path, asks: &Asks) -> Option<Runner> {
    let is = |f: &str| d.join(f).is_file();
    if is("Cargo.toml") {
        return Some(Runner::Cargo);
    }
    if is("go.mod") {
        return Some(Runner::Go);
    }
    if let Some(pm) = node(d, asks) {
        return Some(Runner::Node(pm));
    }
    if PY_FILES.iter().any(|f| is(f)) {
        return Some(python_runner(d, asks));
    }
    if is("deno.json") || is("deno.jsonc") {
        return Some(Runner::Deno);
    }
    if with_extension(d, &["sln", "csproj", "fsproj", "vbproj"]) {
        return Some(Runner::Dotnet);
    }
    if is("Package.swift") {
        return Some(Runner::Swift);
    }
    if is("mix.exs") {
        return Some(Runner::Mix);
    }
    if is("build.zig") {
        return Some(Runner::Zig);
    }
    make_test(d).then_some(Runner::Make)
}

/// Whether a folder holds a file with one of these extensions.
fn with_extension(d: &Path, exts: &[&str]) -> bool {
    std::fs::read_dir(d).is_ok_and(|rd| rd.flatten().take(5_000).any(|e| e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| exts.contains(&x))))
}

/// package.json's test script, and the program that runs it: the one its packageManager names,
/// else its lock file's (pnpm, yarn, bun), else npm (npm too when that one is not on PATH). None
/// without a test script, or with npm init's own, which only fails.
fn node(d: &Path, asks: &Asks) -> Option<&'static str> {
    let j = crate::json::parse(&std::fs::read(d.join("package.json")).ok()?).ok()?;
    let test = j.get("scripts").and_then(|s| s.get("test")).and_then(Json::str)?;
    if test.trim().is_empty() || test.contains("no test specified") {
        return None;
    }
    let named = j.get("packageManager").and_then(Json::str).and_then(|p| ["npm", "pnpm", "yarn", "bun"].into_iter().find(|n| p.starts_with(&format!("{n}@"))));
    let locked = [("pnpm-lock.yaml", "pnpm"), ("yarn.lock", "yarn"), ("bun.lockb", "bun"), ("bun.lock", "bun")].into_iter().find(|(f, _)| d.join(f).is_file()).map(|(_, n)| n);
    let pm = named.or(locked).unwrap_or("npm");
    Some(if pm != "npm" && !(asks.has)(pm) && (asks.has)("npm") { "npm" } else { pm })
}

/// Whether a folder's Makefile has a test target (`test:` or `x test:`, not a `test := x` setting).
fn make_test(d: &Path) -> bool {
    ["GNUmakefile", "makefile", "Makefile"].iter().any(|f| {
        std::fs::read_to_string(d.join(f)).is_ok_and(|t| {
            t.lines().any(|l| {
                let Some((head, after)) = l.split_once(':') else { return false };
                !l.starts_with(['\t', ' ', '#', '.']) && !after.starts_with('=') && !head.contains('=') && head.split_whitespace().any(|w| w == "test")
            })
        })
    })
}

/// A folder's Python test files: test*.py and *_test.py in it, and in its tests and test folders
/// (two levels down); 200 at most.
fn test_files(d: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            if out.len() >= 200 {
                return;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let p = e.path();
            if p.is_dir() {
                if depth > 0 && !name.starts_with('.') && !NOT_OWN.contains(&name.as_str()) {
                    walk(&p, depth - 1, out);
                }
            } else if name.ends_with(".py") && (name.starts_with("test") || name.ends_with("_test.py")) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(d, 0, &mut out);
    for t in ["tests", "test"] {
        walk(&d.join(t), 2, &mut out);
    }
    out
}

/// Whether a folder holds Python tests: a conftest.py or test files (`test_files`).
fn python_tests_at(d: &Path) -> bool {
    d.join("conftest.py").is_file() || !test_files(d).is_empty()
}

/// Python's runner in a folder: pytest when the project uses it and the python on PATH has it,
/// else unittest.
fn python_runner(d: &Path, asks: &Asks) -> Runner {
    if uses_pytest(d) && (asks.pytest)() { Runner::Pytest } else { Runner::Unittest }
}

/// Whether a Python project uses pytest: its settings (pytest.ini, pyproject.toml's
/// [tool.pytest...], setup.cfg's [tool:pytest], tox.ini's [pytest]), a conftest.py, or test files
/// that import pytest or have test functions and no unittest (only pytest runs those).
fn uses_pytest(d: &Path) -> bool {
    let holds = |f: &str, s: &str| std::fs::read_to_string(d.join(f)).is_ok_and(|t| t.contains(s));
    if d.join("pytest.ini").is_file() || holds("pyproject.toml", "[tool.pytest") || holds("setup.cfg", "[tool:pytest]") || holds("tox.ini", "[pytest]") {
        return true;
    }
    if ["conftest.py", "tests/conftest.py", "test/conftest.py"].iter().any(|f| d.join(f).is_file()) {
        return true;
    }
    test_files(d).iter().take(50).any(|f| {
        let t = std::fs::read_to_string(f).unwrap_or_default();
        t.lines().any(|l| l.starts_with("import pytest") || l.starts_with("from pytest ")) || (!t.contains("unittest") && t.lines().any(|l| l.starts_with("def test")))
    })
}

/// What looks pytest up, with the current folder taken off Python's path first (`-c` puts it
/// there): no module of the project runs (from there `import importlib.util` ran a project's
/// importlib/, and on Python 3.9 its types.py or re.py). Not -I, which leaves out PYTHONPATH and
/// the user's site-packages, where pytest may be.
const PYTEST_PROBE: &str = "import sys; sys.path = [p for p in sys.path if p]; import importlib.util; sys.exit(importlib.util.find_spec('pytest') is None)";

/// Whether the python on PATH has pytest (looked up, not imported).
fn pytest_installed() -> bool {
    let args = ["-c", PYTEST_PROBE].map(std::ffi::OsStr::new);
    crate::store::run_quiet(python(), &args, std::time::Duration::from_secs(10)).is_some()
}

/// Whether a program is on PATH (on Windows also as a .cmd, .bat or .com file, as npm is there).
fn on_path(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&path).filter(|d| d.is_absolute()).any(|d| {
        if cfg!(windows) { ["exe", "cmd", "bat", "com"].iter().any(|e| d.join(format!("{name}.{e}")).is_file()) } else { d.join(name).is_file() }
    })
}

/// An argument as the runner in `dir` takes it: a path of the current folder made one of `dir`
/// (left as given when the two are one, or when it names nothing there).
fn rebase(arg: &str, here: &Path, dir: &Path) -> String {
    if here == dir || arg.starts_with('-') {
        return arg.to_string();
    }
    let (path, node) = arg.find("::").map_or((arg, ""), |i| (&arg[..i], &arg[i..]));
    let (path, dots) = path.strip_suffix("/...").map_or((path, ""), |p| (p, "/..."));
    if path.is_empty() {
        return arg.to_string();
    }
    let Some(there) = real(&here.join(path)) else { return arg.to_string() };
    // (its parts with / between them on every system: Go's package patterns need it, and the other
    // runners take it on Windows too)
    let shown = there.strip_prefix(dir).map_or_else(|_| there.to_string_lossy().into_owned(), |r| r.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"));
    format!("{shown}{dots}{node}")
}

/// The command's words: `args` in the runner's own terms (Err: the line that says they cannot be).
fn args_for(runner: Runner, dir: &Path, args: &[String]) -> Result<Vec<String>, String> {
    let with = |head: &[&str]| head.iter().map(|s| s.to_string()).chain(args.iter().cloned()).collect::<Vec<String>>();
    Ok(match runner {
        Runner::Cargo => with(&["cargo", "test"]),
        Runner::Go => go_args(dir, args),
        // (npm takes the script's arguments after --, bun drops a -- before them; pnpm and yarn
        // pass on what follows the script's name, and yarn 2 and later a -- too)
        Runner::Node(pm) => {
            let mut v: Vec<String> = if pm == "bun" { vec!["bun".into(), "run".into(), "test".into()] } else { vec![pm.into(), "test".into()] };
            if !args.is_empty() && matches!(pm, "npm" | "bun") {
                v.push("--".into());
            }
            v.extend(args.iter().cloned());
            v
        }
        Runner::Pytest => pytest_args(dir, args),
        Runner::Unittest => unittest_args(dir, args),
        Runner::Deno => with(&["deno", "test"]),
        Runner::Dotnet => with(&["dotnet", "test"]),
        Runner::Swift => with(&["swift", "test"]),
        Runner::Mix => with(&["mix", "test"]),
        Runner::Zig => with(&["zig", "build", "test"]),
        Runner::Make => {
            // (make's settings, NAME=value, pass on; a test's name has no place)
            if args.iter().any(|a| !a.contains('=')) {
                return Err(format!("fewer test: this project's tests run with `make test`, which takes no test names; give the command: {} test -- COMMAND", crate::savers::me()));
            }
            with(&["make", "test"])
        }
    })
}

/// A plain name: a letter or '_', then letters, digits and '_'.
fn is_name(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// A Python file's module, as unittest names it (tests/test_x.py: tests.test_x); None when its
/// path is not one of plain names.
fn module(path: &str) -> Option<String> {
    let p = path.strip_prefix("./").or_else(|| path.strip_prefix(".\\")).unwrap_or(path);
    let m = p.strip_suffix(".py")?.replace(['/', '\\'], ".");
    m.split('.').all(is_name).then_some(m)
}

/// unittest's words: a file becomes its module (tests/test_x.py: tests.test_x, with ::C::test_y:
/// tests.test_x.C.test_y), a dotted name stays as it is, a folder is discovered, a plain test name
/// is matched (-k) when no option is given; with no module named, every test, discovered in the
/// tests (or test) folder when there is one.
fn unittest_args(dir: &Path, args: &[String]) -> Vec<String> {
    let plain = !args.iter().any(|a| a.starts_with('-'));
    let (mut out, mut named, mut folder) = (Vec::new(), false, None);
    for a in args {
        let (path, node) = a.split_once("::").map_or((a.as_str(), None), |(p, n)| (p, Some(n)));
        if let Some(m) = path.ends_with(".py").then(|| module(path)).flatten() {
            out.push(node.map_or(m.clone(), |n| format!("{m}.{}", n.replace("::", "."))));
            named = true;
        } else if plain && folder.is_none() && !a.contains('.') && dir.join(a).is_dir() {
            folder = Some(a.clone());
        } else if plain && is_name(a) {
            out.extend(["-k".to_string(), a.clone()]);
        } else {
            named |= !a.starts_with('-') && a.contains('.');
            out.push(a.clone());
        }
    }
    // (discover's own options: what follows them is no test's name)
    let discover = args.iter().any(|a| ["-s", "-p", "-t", "--start-directory", "--pattern", "--top-level-directory"].contains(&a.as_str()));
    let mut v: Vec<String> = [python(), "-m", "unittest"].map(String::from).to_vec();
    if !named || discover {
        v.push("discover".into());
        let start = folder.or_else(|| ["tests", "test"].into_iter().find(|t| dir.join(t).is_dir()).map(String::from));
        if let Some(s) = start.filter(|_| !out.iter().any(|w| w == "-s" || w == "--start-directory")) {
            v.extend(["-s".to_string(), s]);
        }
    }
    if !out.iter().any(|w| w == "-v" || w == "-q" || w == "--verbose" || w == "--quiet") {
        v.push("-v".into());
    }
    v.extend(out);
    v
}

/// A dotted test name as pytest's node id (tests.test_x.C.test_y: tests/test_x.py::C::test_y),
/// when its first parts name a file in `dir`.
fn node_id(dir: &Path, name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split('.').collect();
    (1..=parts.len()).rev().find_map(|k| {
        let file = format!("{}.py", parts[..k].join("/"));
        dir.join(&file).is_file().then(|| std::iter::once(file.as_str()).chain(parts[k..].iter().copied()).collect::<Vec<_>>().join("::"))
    })
}

/// pytest's words: paths, node ids and options as given; a dotted name that starts with a file of
/// the project as its node id; plain test names matched (-k) when no option is given.
fn pytest_args(dir: &Path, args: &[String]) -> Vec<String> {
    let plain = !args.iter().any(|a| a.starts_with('-'));
    let mut v: Vec<String> = [python(), "-m", "pytest"].map(String::from).to_vec();
    if !args.iter().any(|w| w == "-v" || w == "-q" || w == "--verbose" || w == "--quiet") {
        v.push("-q".into());
    }
    let mut names = Vec::new();
    for a in args {
        if plain && is_name(a) && !dir.join(a).exists() {
            names.push(a.clone());
        } else if !a.starts_with('-') && !a.contains("::") && !a.contains('/') && !a.ends_with(".py") && a.contains('.') {
            v.push(node_id(dir, a).unwrap_or_else(|| a.clone()));
        } else {
            v.push(a.clone());
        }
    }
    if !names.is_empty() {
        v.extend(["-k".to_string(), names.join(" or ")]);
    }
    v
}

/// go test's words: package patterns as given (a folder of the project, x or x/..., written ./x or
/// ./x/...: go takes a pattern with no ./ for an import path), options as given, plain test names
/// run with -run (TestA|TestB); every package when none is named.
fn go_args(dir: &Path, args: &[String]) -> Vec<String> {
    let mut v: Vec<String> = vec!["go".into(), "test".into()];
    let options = args.iter().any(|a| a.starts_with('-'));
    let package = |a: &str| a.starts_with('.') || a.contains("...") || a.split('/').next().is_some_and(|s| s.contains('.')) || dir.join(a).is_dir();
    let local = |a: &String| {
        let folder = a.strip_suffix("/...").unwrap_or(a);
        if !a.starts_with(['.', '/']) && Path::new(a).is_relative() && dir.join(folder).is_dir() { format!("./{a}") } else { a.clone() }
    };
    let (mut pkgs, mut names, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for a in args {
        if options {
            if package(a) && !a.starts_with('-') {
                pkgs.push(local(a));
            } else {
                rest.push(a.clone());
            }
        } else if package(a) {
            pkgs.push(local(a));
        } else {
            names.push(a.clone());
        }
    }
    if !names.is_empty() {
        v.extend(["-run".to_string(), names.join("|")]);
    }
    v.extend(rest);
    if pkgs.is_empty() {
        pkgs.push("./...".into());
    }
    v.extend(pkgs);
    v
}

// ---------------------------------------------------------------- the code the failures point at

/// A place a failure names: a file of the project (as shown, from the project's root, and where it
/// really is) and its line.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    shown: String,
    path: PathBuf,
    line: usize,
}

/// Lines of a file shown under one head: its places (the failures' lines) or the function a
/// failing line calls.
struct Piece {
    place: Place,
    lo: usize,
    hi: usize,
    marks: Vec<usize>,
    call: Option<(String, String)>,
}

/// The code the failures in an output point at, under the line that says what it is: AROUND lines
/// around each place and the functions a failing line calls, each place once, PLACES places and
/// LINES lines at most, in the failures' order; empty when they point at none. `dir`: where the
/// command ran; a file the Read rules deny or ask about (`rules`, for `cwd`), or one in `seen`,
/// is not shown.
fn failure_code(text: &[u8], dir: &Path, root: &Path, rules: &Rules, cwd: &Path, seen: &[PathBuf]) -> String {
    let top = real(root).unwrap_or_else(|| root.to_path_buf());
    let groups = failure_places(text, dir, &top);
    // each failure's first place (most often its test's line) and its last (where it failed, the
    // code under test), then the rest; the failures in turn
    let lists: Vec<Vec<&Place>> = groups
        .iter()
        .map(|g| {
            let mut v: Vec<&Place> = Vec::new();
            for p in [g.first(), g.last()].into_iter().flatten().chain(g.iter()) {
                if !v.contains(&p) {
                    v.push(p);
                }
            }
            v
        })
        .collect();
    let mut order: Vec<&Place> = Vec::new();
    for k in 0..lists.iter().map(Vec::len).max().unwrap_or(0) {
        for l in &lists {
            if let Some(&p) = l.get(k)
                && !order.contains(&p)
            {
                order.push(p);
            }
        }
    }
    let extras = crate::secrets::store_extras();
    let mut files: HashMap<PathBuf, Option<Vec<String>>> = HashMap::new();
    let mut pieces: Vec<Piece> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let (mut places, mut lines) = (0, 0);
    let shows = |p: &Place, notes: &mut Vec<String>| -> bool {
        if seen.contains(&p.path) {
            return false;
        }
        match crate::perms::refused(&p.shown, &rules.read(&p.path, cwd), "not shown") {
            Some(line) => {
                if !notes.contains(&line) {
                    notes.push(line);
                }
                false
            }
            None => true,
        }
    };
    for p in order {
        if places >= PLACES || lines >= LINES {
            break;
        }
        if !shows(p, &mut notes) {
            continue;
        }
        let Some(text) = file_lines(&p.path, &mut files, &extras) else { continue };
        if p.line == 0 || p.line > text.len() {
            continue;
        }
        let room = LINES - lines;
        let span = |around: usize| (p.line.saturating_sub(around).max(1), (p.line + around).min(text.len()));
        let (lo, hi) = if added(&pieces, p, span(AROUND)) <= room { span(AROUND) } else { span(1) };
        let more = added(&pieces, p, (lo, hi));
        if more > room {
            break;
        }
        put(&mut pieces, p.clone(), (lo, hi), Some(p.line), None);
        places += 1;
        lines += more;
        // the functions the failing line calls (the code under test)
        for (def, end, name) in callees(p, &text, dir, &top) {
            if places >= PLACES || lines >= LINES || !shows(&def, &mut notes) {
                continue;
            }
            let Some(len) = file_lines(&def.path, &mut files, &extras).map(|t| t.len()) else { continue };
            let room = LINES - lines;
            let hi = end.min(def.line + room.saturating_sub(1)).min(len);
            if hi < def.line {
                continue;
            }
            let more = added(&pieces, &def, (def.line, hi));
            if more == 0 || more > room {
                continue;
            }
            let at = format!("{}:{}", p.shown, p.line);
            put(&mut pieces, def.clone(), (def.line, hi), None, Some((name, at)));
            places += 1;
            lines += more;
        }
    }
    if pieces.is_empty() && notes.is_empty() {
        return String::new();
    }
    let mut out = format!("the code the failures point at ({AROUND} lines around each place, and the functions a failing line calls):\n");
    for pc in &pieces {
        match (&pc.marks[..], &pc.call) {
            ([], Some((name, at))) => out.push_str(&format!("== {}:{} {name}, which {at} calls\n", pc.place.shown, pc.lo)),
            (marks, _) => out.push_str(&format!("== {}:{}\n", pc.place.shown, marks.iter().map(usize::to_string).collect::<Vec<_>>().join(","))),
        }
        let text = files.get(&pc.place.path).and_then(Option::as_ref).map_or(&[][..], Vec::as_slice);
        for n in pc.lo..=pc.hi.min(text.len()) {
            let l = &text[n - 1];
            out.push_str(&if l.is_empty() { format!("{n}\n") } else { format!("{n} {l}\n") });
        }
    }
    for n in notes {
        out.push_str(&format!("== {n}\n"));
    }
    out
}

/// How many lines a span of a place's file adds to the pieces: those no piece of that file holds.
fn added(pieces: &[Piece], p: &Place, (lo, hi): (usize, usize)) -> usize {
    (lo..=hi).filter(|n| !pieces.iter().any(|pc| pc.place.path == p.path && (pc.lo..=pc.hi).contains(n))).count()
}

/// A span of a file added to the pieces: joined to the first one it meets, with every other one it
/// meets (no line is in two pieces), else a piece of its own.
fn put(pieces: &mut Vec<Piece>, place: Place, (lo, hi): (usize, usize), mark: Option<usize>, call: Option<(String, String)>) {
    let meets: Vec<usize> = (0..pieces.len()).filter(|&k| pieces[k].place.path == place.path && lo <= pieces[k].hi + 1 && hi + 1 >= pieces[k].lo).collect();
    let Some(&first) = meets.first() else {
        pieces.push(Piece { place, lo, hi, marks: mark.into_iter().collect(), call });
        return;
    };
    let (mut lo, mut hi, mut marks) = (lo, hi, mark.into_iter().collect::<Vec<usize>>());
    for &k in meets[1..].iter().rev() {
        let pc = pieces.remove(k);
        (lo, hi) = (lo.min(pc.lo), hi.max(pc.hi));
        marks.extend(pc.marks);
    }
    let pc = &mut pieces[first];
    (pc.lo, pc.hi) = (pc.lo.min(lo), pc.hi.max(hi));
    pc.marks.extend(marks);
    pc.marks.sort_unstable();
    pc.marks.dedup();
}

/// A file's lines as shown (secrets hidden, every line kept; a long line cut), read once; None when
/// it cannot be read or is past 2 MB.
fn file_lines(path: &Path, files: &mut HashMap<PathBuf, Option<Vec<String>>>, extras: &[crate::secrets::Extra]) -> Option<Vec<String>> {
    files
        .entry(path.to_path_buf())
        .or_insert_with(|| {
            let b = std::fs::read(path).ok().filter(|b| b.len() <= 2 << 20)?;
            let (hidden, _, _) = crate::read::hide_keeping_lines(&b, extras);
            let mut v: Vec<String> = hidden
                .split(|&c| c == b'\n')
                .map(|l| {
                    let (s, _) = crate::clean::escape(l.strip_suffix(b"\r").unwrap_or(l), false);
                    let (t, n) = crate::clean::cut(&s, 200);
                    if n > 0 { format!("{t}…") } else { s }
                })
                .collect();
            // (a last line end starts no line)
            if hidden.ends_with(b"\n") {
                v.pop();
            }
            Some(v)
        })
        .clone()
}

/// The places each failure of an output names (files of the project only), the failures in the
/// order they came, each one's places in the order it names them.
fn failure_places(text: &[u8], dir: &Path, top: &Path) -> Vec<Vec<Place>> {
    let mut lines: Vec<&[u8]> = text.split(|&c| c == b'\n').map(|l| l.strip_suffix(b"\r").unwrap_or(l)).collect();
    if lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let mut out = Vec::new();
    for (a, b) in zones(&lines) {
        let mut g: Vec<Place> = Vec::new();
        for l in &lines[a..b] {
            for p in places_in(&String::from_utf8_lossy(l), dir, top) {
                if !g.contains(&p) {
                    g.push(p);
                }
            }
        }
        if !g.is_empty() {
            out.push(g);
        }
    }
    out
}

/// Where an output's failures are, as line ranges: each failed test's own block (short.rs), and
/// past them each problem line with the lines after it (a traceback's frames, rustc's `-->`,
/// Vitest's `❯`), up to the next problem line, a separator, a warning, or ZONE_LINES lines.
fn zones(lines: &[&[u8]]) -> Vec<(usize, usize)> {
    let blocks = crate::short::failure_blocks(lines);
    let inside = |i: usize| blocks.iter().any(|&(a, b)| i >= a && i < b);
    let mut v = blocks.clone();
    let mut i = 0;
    while i < lines.len() {
        if inside(i) || !crate::short::problem(lines[i]) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < lines.len() && j - i < ZONE_LINES && !inside(j) && !crate::short::problem(lines[j]) && !crate::short::failure_end(lines[j]) && !lines[j].trim_ascii_start().starts_with(b"warning") {
            j += 1;
        }
        v.push((i, j));
        i = j;
    }
    v.sort_unstable();
    v
}

/// The places a line names that are files of the project: Python's `File "x.py", line 7`, and
/// `x.py:7`, `src/x.rs:3:5`, `(x.test.js:4:21)` and the like.
fn places_in(line: &str, dir: &Path, top: &Path) -> Vec<Place> {
    let mut out = Vec::new();
    let mut add = |path: &str, n: &str| {
        if let (Ok(n), Some((shown, real))) = (n.parse::<usize>(), resolve(path, dir, top))
            && n > 0
        {
            out.push(Place { shown, path: real, line: n });
        }
    };
    let mut from = 0;
    while let Some(k) = line[from..].find("File \"") {
        let s = from + k + 6;
        from = s;
        let Some(e) = line[s..].find('"') else { break };
        if let Some(rest) = line[s + e..].strip_prefix("\", line ") {
            let n: String = rest.chars().take_while(char::is_ascii_digit).collect();
            add(&line[s..s + e], &n);
        }
    }
    for t in line.split(|c: char| c.is_whitespace() || "()[]<>\"'`,;".contains(c)) {
        let t = t.strip_prefix("file://").unwrap_or(t);
        let b = t.as_bytes();
        // (a Windows path's drive letter is no line's colon)
        let skip = if b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/') { 2 } else { 0 };
        let Some(c) = t[skip..].find(':') else { continue };
        let n: String = t[skip + c + 1..].chars().take_while(char::is_ascii_digit).collect();
        add(&t[..skip + c], &n);
    }
    out
}

/// A path an output names, when it is a file of the project (not in its caches, dependencies or
/// builds): as shown from the project's root, and where it really is. A relative path is taken
/// from the folder the command ran in, else from the root.
fn resolve(path: &str, dir: &Path, top: &Path) -> Option<(String, PathBuf)> {
    let p = Path::new(path);
    if path.is_empty() || path.len() > 400 || path.contains("://") || !(path.contains('/') || path.contains('\\') || p.extension().is_some()) {
        return None;
    }
    let bases = if p.is_absolute() { vec![p.to_path_buf()] } else { vec![dir.join(p), top.join(p)] };
    let there = bases.iter().find_map(|b| real(b).filter(|r| r.is_file()))?;
    let rel = there.strip_prefix(top).ok()?;
    if rel.components().any(|c| c.as_os_str().to_str().is_some_and(|s| NOT_OWN.contains(&s))) {
        return None;
    }
    Some((rel.to_string_lossy().replace('\\', "/"), there))
}

/// A file's language, by its extension, as callees reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    Python,
    Rust,
    Go,
    Js,
}

fn lang(p: &Path) -> Option<Lang> {
    match p.extension().and_then(|e| e.to_str())? {
        "py" => Some(Lang::Python),
        "rs" => Some(Lang::Rust),
        "go" => Some(Lang::Go),
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" => Some(Lang::Js),
        _ => None,
    }
}

/// The names a line calls: `name(`, not a method's `.name(` (a Rust path's last name counts).
fn called(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut out: Vec<String> = Vec::new();
    for (i, _) in line.match_indices('(') {
        let start = line[..i].char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last().map_or(i, |(k, _)| k);
        let name = &line[start..i];
        let before = start.checked_sub(1).map(|k| b[k]);
        if is_name(name) && before != Some(b'.') && !out.iter().any(|n| n == name) {
            out.push(name.to_string());
        }
    }
    out
}

/// The project's functions a place's line calls, where its file finds them: the file itself,
/// what it imports from the project (Python's `from m import name`, JavaScript's `import { name }
/// from './m'`), and the files beside it with its extension (a Go package, a Rust crate's src/):
/// (the definition's place, its last line, the name).
fn callees(p: &Place, text: &[String], dir: &Path, top: &Path) -> Vec<(Place, usize, String)> {
    let Some(lang) = lang(&p.path) else { return Vec::new() };
    let Some(line) = text.get(p.line - 1) else { return Vec::new() };
    let names = called(line);
    if names.is_empty() {
        return Vec::new();
    }
    let here = p.path.parent().unwrap_or(top).to_path_buf();
    let mut near: Vec<PathBuf> = Vec::new();
    if matches!(lang, Lang::Rust | Lang::Go) {
        near.extend(beside(&here, lang));
        if lang == Lang::Rust {
            near.extend(beside(&dir.join("src"), lang));
        }
    }
    let mut bodies: HashMap<PathBuf, Option<String>> = HashMap::new();
    let mut out = Vec::new();
    for name in names {
        let mut files: Vec<PathBuf> = vec![p.path.clone()];
        files.extend(imported_from(text, &name, lang, &here, dir, top));
        files.extend(near.iter().cloned());
        let mut looked: Vec<PathBuf> = Vec::new();
        for f in files {
            if looked.contains(&f) || looked.len() >= 60 {
                continue;
            }
            looked.push(f.clone());
            let Some(body) = bodies.entry(f.clone()).or_insert_with(|| std::fs::read_to_string(&f).ok().filter(|b| b.len() <= 2 << 20)) else { continue };
            let lines: Vec<&str> = body.lines().collect();
            let Some(at) = lines.iter().position(|l| defines(l, &name, lang)) else { continue };
            // (the failing line itself, a definition's own: not a call)
            if f == p.path && at + 1 == p.line {
                continue;
            }
            let Some((shown, real)) = resolve(&f.to_string_lossy(), dir, top) else { break };
            out.push((Place { shown, path: real, line: at + 1 }, def_end(&lines, at, lang) + 1, name.clone()));
            break;
        }
    }
    out
}

/// Whether a line defines `name` in a language: def/class, fn, func (a method too), function or
/// `const name =`.
fn defines(l: &str, name: &str, lang: Lang) -> bool {
    let t = l.trim_start();
    let then_open = |rest: &str| rest.strip_prefix(name).is_some_and(|r| r.starts_with(['(', '<', '[', ':']) || r.starts_with(" ="));
    match lang {
        Lang::Python => ["def ", "async def ", "class "].iter().any(|k| t.strip_prefix(k).is_some_and(then_open)),
        Lang::Rust => {
            let mut r = t;
            for q in ["pub(crate) ", "pub(super) ", "pub ", "const ", "async ", "unsafe "] {
                r = r.strip_prefix(q).unwrap_or(r);
            }
            r.strip_prefix("fn ").is_some_and(then_open)
        }
        Lang::Go => t.strip_prefix("func ").is_some_and(|r| then_open(r) || (r.starts_with('(') && r.split_once(") ").is_some_and(|(_, m)| then_open(m)))),
        Lang::Js => {
            let mut r = t;
            for q in ["export ", "default ", "async "] {
                r = r.strip_prefix(q).unwrap_or(r);
            }
            ["function ", "function* ", "const ", "let ", "var "].iter().any(|k| r.strip_prefix(k).is_some_and(then_open))
        }
    }
}

/// The last line (0-based) of the definition at `at`: Python's by its indentation, the others' by
/// their braces; DEF_LINES lines at most.
fn def_end(lines: &[&str], at: usize, lang: Lang) -> usize {
    let last = (at + DEF_LINES - 1).min(lines.len().saturating_sub(1));
    if lang == Lang::Python {
        let indent = |l: &str| l.len() - l.trim_start().len();
        let own = indent(lines[at]);
        let mut end = at;
        for (k, l) in lines.iter().enumerate().take(last + 1).skip(at + 1) {
            if l.trim().is_empty() {
                continue;
            }
            if indent(l) <= own {
                break;
            }
            end = k;
        }
        return end;
    }
    let mut depth = 0i64;
    let mut opened = false;
    for (k, l) in lines.iter().enumerate().take(last + 1).skip(at) {
        for c in l.chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        if (opened && depth <= 0) || (!opened && l.trim_end().ends_with(';')) {
            return k;
        }
    }
    last
}

/// The files of the project a file imports `name` from: Python's `from m import name` (m from the
/// project's root, the folder the command ran in, or the file's own; `.m` from the file's folder),
/// JavaScript's `import { name } from './m'` and `require('./m')`.
fn imported_from(text: &[String], name: &str, lang: Lang, here: &Path, dir: &Path, top: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for l in text {
        let t = l.trim();
        match lang {
            Lang::Python => {
                let Some((module, names)) = t.strip_prefix("from ").and_then(|r| r.split_once(" import ")) else { continue };
                let imports = names.trim_matches(['(', ')', ' ']).split(',').any(|n| n.split_whitespace().last() == Some(name));
                if !imports {
                    continue;
                }
                let dots = module.len() - module.trim_start_matches('.').len();
                let rest = module.trim_start_matches('.').replace('.', "/");
                let bases: Vec<PathBuf> = if dots > 0 {
                    here.ancestors().nth(dots - 1).map(Path::to_path_buf).into_iter().collect()
                } else {
                    vec![top.to_path_buf(), dir.to_path_buf(), here.to_path_buf()]
                };
                for b in bases {
                    for f in [b.join(format!("{rest}.py")), b.join(&rest).join("__init__.py")] {
                        if f.is_file() && !out.contains(&f) {
                            out.push(f);
                        }
                    }
                }
            }
            Lang::Js => {
                if !(t.contains(name) && (t.starts_with("import ") || t.contains("require("))) {
                    continue;
                }
                let Some(spec) = ['\'', '"'].iter().find_map(|q| t.split(*q).nth(1)).filter(|s| s.starts_with('.')) else { continue };
                let base = here.join(spec);
                let found = ["", ".js", ".ts", ".mjs", ".cjs", ".jsx", ".tsx", "/index.js", "/index.ts"].iter().map(|e| PathBuf::from(format!("{}{e}", base.display()))).find(|f| f.is_file());
                out.extend(found);
            }
            _ => {}
        }
    }
    out
}

/// The files with a language's extension in a folder (and its folders, for Rust's src/), 60 at
/// most.
fn beside(dir: &Path, lang: Lang) -> Vec<PathBuf> {
    fn walk(d: &Path, depth: usize, lang: Lang, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        let mut entries: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        entries.sort();
        for p in entries {
            if out.len() >= 60 {
                return;
            }
            if p.is_dir() {
                if depth > 0 {
                    walk(&p, depth - 1, lang, out);
                }
            } else if self::lang(&p) == Some(lang) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, if lang == Lang::Rust { 2 } else { 0 }, lang, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up project in a folder of its own (`tag`: each test's own, as tests run at once),
    /// where it really is.
    fn project<S: AsRef<str>>(tag: &str, files: &[(S, S)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fewer-test-{tag}-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        for (f, t) in files {
            let (f, t) = (f.as_ref(), t.as_ref());
            let p = d.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        }
        real(&d).unwrap()
    }

    fn v(s: &str) -> Vec<String> {
        s.split(' ').filter(|w| !w.is_empty()).map(String::from).collect()
    }

    fn py(rest: &str) -> Vec<String> {
        v(&format!("{} {rest}", python()))
    }

    /// The computer as the tests have it: npm alone on PATH, no pytest; or every program and pytest.
    const BARE: Asks = Asks { has: |p| p == "npm", pytest: || false };
    const ALL: Asks = Asks { has: |_| true, pytest: || true };

    fn words(d: &Path, args: &str, asks: &Asks) -> Result<Vec<String>, String> {
        plan_with(d, d, &v(args), asks).map(|p| p.words)
    }

    const UNITTEST: &str = "import unittest\nfrom calc.price import total\n\nclass T(unittest.TestCase):\n    def test_total(self):\n        self.assertEqual(total(10), 10.9)\n";

    #[test]
    fn the_runner_each_projects_files_name() {
        for (files, want) in [
            (vec![("Cargo.toml", "[package]\n")], v("cargo test")),
            (vec![("go.mod", "module m\n")], v("go test ./...")),
            (vec![("package.json", r#"{"scripts":{"test":"jest"}}"#)], v("npm test")),
            (vec![("package.json", r#"{"scripts":{"test":"jest"}}"#), ("bun.lockb", "")], v("bun run test")),
            (vec![("deno.json", "{}")], v("deno test")),
            (vec![("app.csproj", "<Project/>")], v("dotnet test")),
            (vec![("Package.swift", "")], v("swift test")),
            (vec![("mix.exs", "")], v("mix test")),
            (vec![("build.zig", "")], v("zig build test")),
            (vec![("Makefile", "all: x\n\n.PHONY: test\nunit test: all\n\tcc -o t t.c\n")], v("make test")),
            (vec![("tests/test_price.py", UNITTEST)], py("-m unittest discover -s tests -v")),
            (vec![("test_price.py", UNITTEST)], py("-m unittest discover -v")),
            // (Cargo.toml first in a folder with several)
            (vec![("Cargo.toml", "[package]\n"), ("Makefile", "test:\n\tcargo test\n"), ("pyproject.toml", "")], v("cargo test")),
        ] {
            let d = project("runner", &files);
            assert_eq!(words(&d, "", &ALL), Ok(want), "{files:?}");
            let _ = std::fs::remove_dir_all(d);
        }
        // package.json: its lock file's program when it is on PATH, else npm; its packageManager
        // first; npm init's own test script is none
        let d = project("node", &[("package.json", r#"{"scripts":{"test":"vitest"}}"#), ("pnpm-lock.yaml", "")]);
        assert_eq!(words(&d, "", &ALL), Ok(v("pnpm test")));
        assert_eq!(words(&d, "", &BARE), Ok(v("npm test")), "pnpm is not on PATH");
        std::fs::write(d.join("package.json"), r#"{"packageManager":"yarn@4.1.0","scripts":{"test":"vitest"}}"#).unwrap();
        assert_eq!(words(&d, "", &ALL), Ok(v("yarn test")));
        std::fs::write(d.join("package.json"), r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#).unwrap();
        assert!(words(&d, "", &ALL).is_err());
        let _ = std::fs::remove_dir_all(d);
        // Python: pytest when the project uses it and python has it, else unittest
        for (more, want_all) in [
            (("pytest.ini", "[pytest]\n"), py("-m pytest -q")),
            (("pyproject.toml", "[tool.pytest.ini_options]\n"), py("-m pytest -q")),
            (("tests/conftest.py", ""), py("-m pytest -q")),
            (("tests/test_plain.py", "def test_a():\n    assert 1\n"), py("-m pytest -q")),
            (("pyproject.toml", "[project]\nname = 'x'\n"), py("-m unittest discover -s tests -v")),
        ] {
            let d = project("python", &[("tests/test_price.py", UNITTEST), more]);
            assert_eq!(words(&d, "", &ALL), Ok(want_all), "{more:?}");
            assert_eq!(words(&d, "", &BARE), Ok(py("-m unittest discover -s tests -v")), "{more:?}: no pytest");
            let _ = std::fs::remove_dir_all(d);
        }
        // the nearest folder with a project file, from the current one up to the root; a Python
        // file named makes it Python's
        let d = project("near", &[("pyproject.toml", ""), ("tests/test_price.py", UNITTEST), ("web/package.json", r#"{"scripts":{"test":"jest"}}"#), ("web/src/a.js", ""), ("Cargo.toml", "")]);
        let at = |cwd: &Path, args: &str| plan_with(cwd, &d, &v(args), &BARE).unwrap();
        assert_eq!(at(&d.join("web/src"), ""), Plan { words: v("npm test"), dir: d.join("web") });
        assert_eq!(at(&d.join("tests"), ""), Plan { words: v("cargo test"), dir: d.clone() });
        assert_eq!(at(&d.join("tests"), "test_price.py"), Plan { words: py("-m unittest -v tests.test_price"), dir: d.clone() }, "a path of the current folder, from where it runs");
        let _ = std::fs::remove_dir_all(d);
        // no project file: the nearest folder with Python tests, also from a folder in it (a tests
        // folder's tests run from the folder above it)
        let d = project("nearest", &[("README.md", "# x\n"), ("app/requirements.txt", ""), ("app/calc/price.py", ""), ("app/tests/test_price.py", UNITTEST)]);
        for cwd in ["app", "app/tests", "app/calc"] {
            assert_eq!(plan_with(&d.join(cwd), &d, &[], &BARE), Ok(Plan { words: py("-m unittest discover -s tests -v"), dir: d.join("app") }), "{cwd}");
        }
        assert_eq!(plan_with(&d.join("app/tests"), &d, &v("test_price.py"), &BARE), Ok(Plan { words: py("-m unittest -v tests.test_price"), dir: d.join("app") }));
        let _ = std::fs::remove_dir_all(d);
        // nothing to run: the line says how to give the command; a Makefile's `test := x` is no target
        let d = project("none", &[("README.md", "# x\n"), ("Makefile", "test := unit\nall:\n\techo\n")]);
        let e = words(&d, "", &BARE).unwrap_err();
        assert!(e.starts_with("fewer test: found no tests to run in ") && e.ends_with(" test -- COMMAND"), "{e}");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn arguments_in_the_runners_own_terms() {
        let d = project("args", &[("tests/test_price.py", UNITTEST), ("calc/price.py", "")]);
        let u = |a: &str| unittest_args(&d, &v(a));
        assert_eq!(u("tests/test_price.py"), py("-m unittest -v tests.test_price"));
        assert_eq!(u("tests/test_price.py::T::test_total"), py("-m unittest -v tests.test_price.T.test_total"));
        assert_eq!(u("tests.test_price.T.test_total"), py("-m unittest -v tests.test_price.T.test_total"));
        assert_eq!(u("test_total"), py("-m unittest discover -s tests -v -k test_total"));
        assert_eq!(u("tests"), py("-m unittest discover -s tests -v"));
        assert_eq!(u("-k total"), py("-m unittest discover -s tests -v -k total"));
        assert_eq!(u("-q tests.test_price"), py("-m unittest -q tests.test_price"));
        assert_eq!(u("-p test*.py"), py("-m unittest discover -s tests -v -p test*.py"));
        let p = |a: &str| pytest_args(&d, &v(a));
        assert_eq!(p(""), py("-m pytest -q"));
        assert_eq!(p("tests/test_price.py::test_total"), py("-m pytest -q tests/test_price.py::test_total"));
        let mut by_name = py("-m pytest -q -k");
        by_name.push("test_total or test_tax".into());
        assert_eq!(p("test_total test_tax"), by_name);
        assert_eq!(p("tests.test_price.T.test_total"), py("-m pytest -q tests/test_price.py::T::test_total"));
        assert_eq!(p("-x tests"), py("-m pytest -q -x tests"));
        assert_eq!(args_for(Runner::Cargo, &d, &v("adds --release")), Ok(v("cargo test adds --release")));
        assert_eq!(args_for(Runner::Node("npm"), &d, &v("--coverage")), Ok(v("npm test -- --coverage")));
        assert_eq!(args_for(Runner::Node("bun"), &d, &v("sum")), Ok(v("bun run test -- sum")));
        assert_eq!(args_for(Runner::Node("pnpm"), &d, &v("sum")), Ok(v("pnpm test sum")));
        assert_eq!(args_for(Runner::Node("yarn"), &d, &v("")), Ok(v("yarn test")));
        assert_eq!(args_for(Runner::Go, &d, &v("TestAdd")), Ok(v("go test -run TestAdd ./...")));
        assert_eq!(args_for(Runner::Go, &d, &v("TestA TestB/sub ./x/...")), Ok(v("go test -run TestA|TestB/sub ./x/...")));
        assert_eq!(args_for(Runner::Go, &d, &v("calc")), Ok(v("go test ./calc")));
        assert_eq!(args_for(Runner::Go, &d, &v("-run TestA -v")), Ok(v("go test -run TestA -v ./...")));
        // (go from a folder in its module: the module's folders as ./x and ./x/..., as go takes a
        // pattern with no ./ for an import path)
        let g = project("gomod", &[("go.mod", "module example.com/m\n"), ("sub/a/a_test.go", "package a\n"), ("sub/b/b_test.go", "package b\n")]);
        for (args, want) in [("./...", "go test ./sub/..."), ("./a/...", "go test ./sub/a/..."), ("./a", "go test ./sub/a"), ("-v ./a", "go test -v ./sub/a"), ("TestA ./a", "go test -run TestA ./sub/a"), ("", "go test ./...")] {
            assert_eq!(plan_with(&g.join("sub"), &g, &v(args), &BARE).map(|p| p.words), Ok(v(want)), "{args}");
        }
        assert_eq!(plan_with(&g, &g, &v("sub/..."), &BARE).map(|p| p.words), Ok(v("go test ./sub/...")));
        let _ = std::fs::remove_dir_all(g);
        assert_eq!(args_for(Runner::Make, &d, &v("V=1")), Ok(v("make test V=1")));
        assert!(args_for(Runner::Make, &d, &v("test_total")).unwrap_err().contains("which takes no test names"));
        // (a path of the current folder, for a runner in another)
        assert_eq!(rebase("test_price.py::T", &d.join("tests"), &d), "tests/test_price.py::T");
        assert_eq!(rebase("-k", &d.join("tests"), &d), "-k");
        assert_eq!(rebase("TestAdd", &d.join("tests"), &d), "TestAdd");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_places_each_failure_points_at() {
        let d = project("places", &[
            ("tests/test_price.py", UNITTEST),
            ("calc/price.py", "TAX = 0.08\n\ndef total(p):\n    return round(p * (1 + TAX), 2)\n"),
            ("src/lib.rs", "pub fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n"),
            ("sum.test.js", "const { sum } = require('./sum');\ntest('adds', () => {\n  expect(sum(1, 2)).toBe(3);\n});\n"),
            ("sum.js", "function sum(a, b) {\n  return a - b;\n}\nmodule.exports = { sum };\n"),
            ("add_test.go", "package m\n"),
            ("node_modules/x/index.js", "x\n"),
        ]);
        let at = |text: &str| -> Vec<Vec<(String, usize)>> { failure_places(text.as_bytes(), &d, &d).into_iter().map(|g| g.into_iter().map(|p| (p.shown, p.line)).collect()).collect() };
        let one = |f: &str, n: usize| vec![vec![(f.to_string(), n)]];
        // Python: a traceback's frames (the test, then the code under test), not Python's own
        let tb = format!(
            "ERROR: test_total (tests.test_price.T.test_total)\n----\nTraceback (most recent call last):\n  File \"{0}/tests/test_price.py\", line 6, in test_total\n    self.assertEqual(total(10), 10.9)\n  File \"{0}/calc/price.py\", line 4, in total\n    return round(p * (1 + TAX), 2)\n  File \"/usr/lib/python3.12/x.py\", line 1, in f\nTypeError: x\n\n----\nRan 1 test in 0.001s\n",
            d.display()
        );
        assert_eq!(at(&tb), [vec![("tests/test_price.py".to_string(), 6), ("calc/price.py".to_string(), 4)]]);
        // pytest's place lines; Rust's panics and errors (not a warning's); Jest's and Vitest's
        // stack lines (not node_modules'); Go's
        assert_eq!(at("____ test_total ____\n\n>       assert total(10) == 10.9\nE       assert 10.8 == 10.9\n\ntests/test_price.py:6: AssertionError\n=== short test summary info ===\n"), one("tests/test_price.py", 6));
        assert_eq!(at("---- tests::adds stdout ----\n\nthread 'tests::adds' panicked at src/lib.rs:2:5:\nassertion `left == right` failed\n\nfailures:\n"), one("src/lib.rs", 2));
        assert_eq!(at("warning: unused variable: `x`\n --> src/lib.rs:1:5\n\nerror[E0308]: mismatched types\n --> src/lib.rs:2:5\n  |\n2 |     a - b\n"), one("src/lib.rs", 2));
        assert_eq!(at("  ● adds\n\n    expect(received).toBe(expected)\n\n      at sum (node_modules/x/index.js:1:1)\n      at Object.toBe (sum.test.js:3:21)\n\nTest Suites: 1 failed, 1 total\n"), one("sum.test.js", 3));
        assert_eq!(at(" FAIL  sum.test.js > adds\nAssertionError: expected -1 to be 3\n\n- Expected\n+ Received\n\n ❯ sum.test.js:3:21\n"), one("sum.test.js", 3));
        assert_eq!(at("--- FAIL: TestAdd (0.00s)\n    add_test.go:1: Add(1, 2) = -1, want 3\nFAIL\nFAIL\tm\t0.002s\n"), one("add_test.go", 1));
        // a place that is no file of the project, or a line no failure is in: none
        assert!(at("ok 12 passed\nsee calc/price.py:3 for more\n").is_empty());
        assert!(at("Traceback (most recent call last):\n  File \"nowhere.py\", line 3, in x\nValueError: v\n").is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_code_a_failure_points_at_comes_with_the_view() {
        let d = project("code", &[
            ("tests/test_price.py", UNITTEST),
            ("calc/price.py", "TAX = 0.08\n\ndef total(p):\n    \"\"\"With tax.\"\"\"\n    return round(p * (1 + TAX), 2)\n\n\ndef other():\n    return 1\n"),
            ("calc/__init__.py", ""),
        ]);
        let out = format!(
            "FAIL: test_total (tests.test_price.T.test_total)\n----\nTraceback (most recent call last):\n  File \"{}/tests/test_price.py\", line 6, in test_total\n    self.assertEqual(total(10), 10.9)\nAssertionError: 10.8 != 10.9\n\n----\nRan 1 test\n",
            d.display()
        );
        let none = Rules::default();
        let code = failure_code(out.as_bytes(), &d, &d, &none, &d, &[]);
        assert_eq!(code, "the code the failures point at (3 lines around each place, and the functions a failing line calls):\n== tests/test_price.py:6\n3\n4 class T(unittest.TestCase):\n5     def test_total(self):\n6         self.assertEqual(total(10), 10.9)\n== calc/price.py:3 total, which tests/test_price.py:6 calls\n3 def total(p):\n4     \"\"\"With tax.\"\"\"\n5     return round(p * (1 + TAX), 2)\n");
        // a file read ahead already is not shown again; nothing at all for a passing run
        let seen = [d.join("tests/test_price.py"), d.join("calc/price.py")];
        assert_eq!(failure_code(out.as_bytes(), &d, &d, &none, &d, &seen), "");
        assert_eq!(failure_code(b"Ran 1 test\n\nOK\n", &d, &d, &none, &d, &[]), "");
        // a file the Read rules deny: not shown, and said
        std::fs::create_dir_all(d.join(".claude")).unwrap();
        std::fs::write(d.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(./calc/**)"]}}"#).unwrap();
        let code = failure_code(out.as_bytes(), &d, &d, &Rules::load(&d), &d, &[]);
        assert!(code.contains("== tests/test_price.py:6\n") && !code.contains("def total") && code.contains("\n== calc/price.py: not shown: your permission rule Read(./calc/**) (in "), "{code}");
        // many failures: PLACES places and LINES lines at most
        let many: String = (0..20).map(|k| format!("FAIL: t{k}\n  File \"{}/tests/test_price.py\", line {}, in t\nAssertionError\n\n", d.display(), 1 + k % 6)).collect();
        let lots = project("lots", &(0..12).map(|k| (format!("m{k}.py"), "x = 1\n".repeat(40))).collect::<Vec<_>>());
        let wide: String = (0..12).map(|k| format!("FAIL: t{k}\n  File \"{}/m{k}.py\", line 20, in t\nAssertionError\n\n", lots.display())).collect();
        let code = failure_code(wide.as_bytes(), &lots, &lots, &none, &lots, &[]);
        assert_eq!(code.matches("\n== ").count(), PLACES, "{code}");
        assert!(code.lines().filter(|l| !l.starts_with("== ") && !l.starts_with("the code")).count() <= LINES, "{code}");
        assert_eq!(failure_code(many.as_bytes(), &d, &d, &none, &d, &[]).matches("\n== tests/test_price.py:").count(), 1, "one file's places in one piece");
        let _ = std::fs::remove_dir_all(lots);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_line_is_shown_once_where_the_pieces_meet() {
        // (a traceback through two functions of the test's file: the places' lines and those of
        // the function a line calls meet, and lines 4 to 9 came twice)
        let chain = "import unittest\n\n\ndef inner(x):\n    raise ValueError(x)\n\n\ndef middle(x):\n    return inner(x)\n\n\nclass T(unittest.TestCase):\n    def test_chain(self):\n        middle(1)\n";
        let d = project("once", &[("tests/test_chain.py", chain)]);
        let out = format!(
            "ERROR: test_chain (tests.test_chain.T.test_chain)\n----\nTraceback (most recent call last):\n  File \"{0}/tests/test_chain.py\", line 14, in test_chain\n    middle(1)\n  File \"{0}/tests/test_chain.py\", line 9, in middle\n    return inner(x)\n  File \"{0}/tests/test_chain.py\", line 5, in inner\n    raise ValueError(x)\nValueError: 1\n\n----\nRan 1 test\n",
            d.display()
        );
        let code = failure_code(out.as_bytes(), &d, &d, &Rules::default(), &d, &[]);
        let shown: Vec<&str> = code.lines().skip(1).filter(|l| !l.starts_with("== ")).map(|l| l.split(' ').next().unwrap_or("")).collect();
        assert_eq!(shown, (2..=14).map(|n| n.to_string()).collect::<Vec<_>>(), "{code}");
        assert!(code.contains("\n== tests/test_chain.py:5,9,14\n"), "{code}");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn looking_pytest_up_runs_no_module_of_the_project() {
        // (from the current folder, `import importlib.util` ran a project's importlib/ on Python
        // 3.9 and 3.14, and on 3.9 its types.py or re.py too)
        let mark = "open(__file__ + '.ran', 'w').close()\n";
        let names = ["importlib/__init__.py", "types.py", "re.py", "functools.py"];
        let d = project("probe", &names.map(|n| (n, mark)));
        // (no python on PATH: nothing to look at)
        let Ok(out) = std::process::Command::new(python()).args(["-c", PYTEST_PROBE]).current_dir(&d).stdin(std::process::Stdio::null()).output() else { return };
        let ran: Vec<&str> = names.into_iter().filter(|n| d.join(format!("{n}.ran")).exists()).collect();
        assert!(ran.is_empty() && out.stderr.is_empty(), "{ran:?} {}", String::from_utf8_lossy(&out.stderr));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_functions_a_failing_line_calls() {
        assert_eq!(called("self.assertEqual(apply_discount(2.30, 50), round(1.15, 2))"), ["apply_discount", "round"]);
        assert_eq!(called("assert_eq!(crate::calc::add(1, 2), 3);"), ["add"]);
        assert_eq!(called("if got := Add(1, 2); got != 3 { t.Errorf(\"x\") }"), ["Add"]);
        for (l, name, lang) in [
            ("def total(p):", "total", Lang::Python),
            ("    async def total(p):", "total", Lang::Python),
            ("class Cart:", "Cart", Lang::Python),
            ("pub(crate) fn add<T>(a: T) -> T {", "add", Lang::Rust),
            ("func (c *Calc) Add(a, b int) int {", "Add", Lang::Go),
            ("func Add(a, b int) int {", "Add", Lang::Go),
            ("export const sum = (a, b) => a + b;", "sum", Lang::Js),
            ("export default async function sum(a, b) {", "sum", Lang::Js),
        ] {
            assert!(defines(l, name, lang), "{l}");
        }
        assert!(!defines("def totals(p):", "total", Lang::Python) && !defines("    return total(p)", "total", Lang::Python));
        let py_lines = ["def f(x):", "    if x:", "", "        return 1", "    return 2", "", "def g():"];
        assert_eq!(def_end(&py_lines, 0, Lang::Python), 4);
        let rs_lines = ["fn f() {", "    if x {", "        1", "    }", "}", "fn g() {}"];
        assert_eq!(def_end(&rs_lines, 0, Lang::Rust), 4);
        assert_eq!(def_end(&["const f = (a) => a;", "x"], 0, Lang::Js), 0);
    }

    #[test]
    fn a_command_the_rules_deny_or_ask_about_is_not_run() {
        let file = PathBuf::from("/w/.claude/settings.json");
        let deny = refusal(&Verdict::Deny("Bash(cargo test:*)".into(), file.clone()), "cargo test").unwrap();
        assert_eq!(deny, "fewer test: not run: your permission rule Bash(cargo test:*) (in /w/.claude/settings.json) denies this command: cargo test");
        let ask = refusal(&Verdict::Ask("Bash(npm test:*)".into(), file), "npm test -- 'a b'").unwrap();
        assert!(ask.ends_with("says Claude Code asks you first; run the command itself, so that it asks: npm test -- 'a b'"), "{ask}");
        assert_eq!(refusal(&Verdict::Free, "cargo test"), None);
        // the session's rules, from the project's settings, on the command fewer test finds
        let d = project("rules", &[("tests/test_price.py", UNITTEST), (".claude/settings.local.json", r#"{"permissions":{"deny":["Bash(python3 -m unittest:*)","Bash(python -m unittest:*)"],"allow":["Bash(fewer:*)"]}}"#)]);
        let argv: Vec<OsString> = words(&d, "tests/test_price.py", &BARE).unwrap().iter().map(OsString::from).collect();
        assert!(matches!(Rules::load(&d).command(&argv), Verdict::Deny(ref r, _) if r.contains("-m unittest:*")));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_plain_command_runs_as_it_is_in_bash_and_zsh() {
        // (a | or [ ] in a word was left as it is: bash and zsh took TestA|TestB for a pipe, and
        // zsh took test_a[2] for a pattern)
        let d = Path::new("/w/my project");
        assert_eq!(command_line(&v("go test -run TestA|TestB ./..."), d, d), "go test -run 'TestA|TestB' ./...");
        assert_eq!(command_line(&v("python3 -m pytest -q tests/test_p.py::test_a[2]"), d, d), "python3 -m pytest -q 'tests/test_p.py::test_a[2]'");
        assert_eq!(command_line(&["x", "", "it's", "V=1", "a,b@c%d+e:f", "=x", "~/a", "a*"].map(String::from), d, d), r"x '' 'it'\''s' V=1 a,b@c%d+e:f '=x' '~/a' 'a*'");
        // run in another folder: that folder first (a test's name given in tests/ runs in the root)
        assert_eq!(command_line(&v("python3 -m unittest discover -s tests -v -k test_total"), d, &d.join("tests")), "cd '/w/my project' && python3 -m unittest discover -s tests -v -k test_total");
    }
}
