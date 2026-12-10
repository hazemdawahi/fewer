//! Claude Code's permission rules, kept by fewer's own commands, so that permissions work as
//! usual. With fewer on, Claude reads files with `fewer read`, `fewer table`
//! and `fewer look`, and runs tests and builds with `fewer run`, all through Bash: Claude Code's
//! Read rules never see those files, and its Bash rules see `fewer run ...`, not the command
//! inside. So these commands check the developer's rules themselves, deny first:
//! - a file a Read deny rule names is not read; one a Read ask rule names is not read either:
//!   Claude reads it with Claude Code's Read tool, which asks the developer as usual;
//! - a command a Bash deny rule matches is not run by `fewer run`; one an ask rule matches is
//!   not run either: Claude runs it itself, without fewer run, so Claude Code asks as usual.
//!
//! The rules come from the settings Claude Code reads: the managed settings (FEWER_MANAGED_DIR,
//! else macOS /Library/Application Support/ClaudeCode, Windows C:\Program Files\ClaudeCode and
//! /etc/claude-code, which fewer read before, Linux /etc/claude-code) and the organization's
//! other policy (its MDM profile, the server-managed settings Claude Code keeps, and in WSL the
//! Windows host's policy when one of its administrator sources says WSL inherits it: `policy`),
//! the user's (Claude Code's folder: FEWER_CLAUDE_DIR, else its usual place), the project's
//! (.claude/settings.json and settings.local.json of the folder Claude Code started in, the
//! repository root's settings.local.json for a session started below it, and in a worktree its
//! main repository's, which Claude Code 2.1.332 reads for it), and in a Claude Code session its
//! own command line (the last --settings and --managed-settings, which it holds to,
//! --disallowedTools, --tools, a tool it leaves out (Read, Bash) as good as denied,
//! --project-config-root, --add-dir: web::session_line, read from the process CLAUDE_PID names,
//! whose own folder is the one it started in: its Bash tool's `cd` does not move it, so a command
//! run in a folder --add-dir adds is still held to the start folder's rules; in Claude Code's
//! sandbox, which keeps a command from reading it, as fewer's SessionStart hook noted it; its allow
//! rules count only for `test` and read-ahead, as before). When fewer cannot see every rule of a
//! session (that command line cannot be read and no note of it was made, or the session's program
//! sends rules over the initialize request), nothing is read or run (Verdict::Unseen). Deny and ask
//! rules come from each file as Claude Code reads it (json::parse_settings: UTF-16LE after FF FE,
//! a byte-order mark, a lone surrogate, every value of a key given twice, any depth; none over
//! 2 MiB, which Claude Code does not read, but one fewer 1.2.14 read: parse_settings_file); allow
//! rules and the project's bounds only as before (the strict reading of UTF-8, a key's first value,
//! the files fewer read before), never wider. In WSL reg.exe is asked about the Windows host's
//! policy once for many commands, as Claude Code asks it when it starts and every 30 minutes, and
//! a minute after it gave no answer (windows_registry).
//! A Read deny or ask rule of the settings Claude Code reads is matched by Claude Code 2.1.332's
//! own matcher (ccignore.rs: letter case ignored, gitignore's classes and escapes, `X/**` at any
//! depth, a pattern it cannot compile as the path it spells), covering every file it covers, or
//! more:
//! - Read(PATTERN): `//path` from `/` (on Windows also `//c/path`, `C:\path` and `C:/path` from
//!   that drive's root, `~\path` and `\path` with `\` as `/`: `Fc` @311178266), `~/path` from the
//!   home folder, `/path` from the folder that holds the settings file's `.claude` and from that
//!   `.claude` (the managed settings', the organization's other policy's, the repository root's
//!   local settings', --project-config-root's and the command line's: the folder Claude Code
//!   started in, or when that is not known this folder or one above it; --settings FILE's: that
//!   file's folder; --settings JSON's: Claude Code's folder for a session's files), `./path` and
//!   `path` from the working folders (this one, the folder Claude Code started in, or when that
//!   is not known every folder above this one, the settings file's, and those
//!   permissions.additionalDirectories and --add-dir add, as given and as they really are). Bare
//!   `Read`, `Read()`, `Read(*)`, and a bare rule whose name takes Read (`*`, `Re*`), are every
//!   file. The file's path is tested as Claude Code tests it, in Unicode's normalization form C
//!   (nfc.rs), from each folder as it is spelled and in that form.
//! - Links, as Claude Code checks a deny or an ask rule: the file by its path, by the paths a
//!   link at its end leads to, and by its real path; the rule as written and as it really is
//!   (Claude Code's physical twin: its folder and the names after it up to the first with a
//!   wildcard, links worked out: `~/work/x.md` with HOME reached through a link names the file's
//!   real path too). On macOS a path through a firmlink also as the system names it from `/`, as
//!   Claude Code's realpath does (`/System/Volumes/Data/private/tmp/x` is `/private/tmp/x`): the
//!   file's paths, and a rule's twin.
//! - The file the system opens: a path with a `..` is opened with a link to a folder before the
//!   `..` followed first (`deeplink/../d.txt` with deeplink leading to a/b/c opens a/b/d.txt, where
//!   Claude Code's Read, which works the `..` out on paper, finds no file), so that file is
//!   checked too, by the rules (its path, the paths a link at its end leads to, where it really
//!   is) and by the project's bounds.
//! - Each deny and ask rule of the settings fewer read before (1.2.13: the managed and the user's
//!   settings, those of this folder and every folder above it, and the command line as read-ahead
//!   and `test` read it) is also matched as fewer matched it then (its own globs, letter case
//!   kept), so that no file fewer refused before is read now; a rule of a folder above the one
//!   Claude Code started in, which Claude Code does not read, only so. (Not a rule of a file fewer
//!   1.2.14 read over, in UTF-16LE or of more than 1,000 levels: none refused a file then.)
//! - A path given with blanks at its ends is also checked as Claude Code's Read takes the same
//!   words: those blanks taken off (`u6r`), which names another file.
//! - An allow rule (which only lets a file outside the project's bounds be read) is matched as
//!   before, never wider: as written, letter case kept, `/path` of the managed settings from `/`.
//! - Bash(COMMAND): `cmd:*` and `cmd *` a command that is cmd or starts with cmd and a space;
//!   another `*` stands for any text; else the whole command. Bare `Bash` (or `Bash(*)`, or a bare
//!   deny or ask rule whose name takes Bash) is every command. A deny or an ask rule's COMMAND as
//!   written, and as Claude Code reads it (`rr`: `\(`, `\)` and `\\` as `(`, `)` and `\`, as a
//!   Read rule's); one of the settings Claude Code reads also as Claude Code 2.1.332 matches it
//!   (cc_bash_covers: each run of blanks as one space, `\*` a star itself, `/**/` a slash too),
//!   against the command written out each usual way, and by the words a shell reads from every
//!   text it covers, which are all `fewer run` sees (under Bash(cat \*) `cat '*'` is refused too,
//!   the same words; under Bash(cat m.tx?) `cat m.txt`, the file name the shell makes of it). A
//!   rule fewer 1.2.14 did not hold (of a file it read over) only so; a --disallowedTools rule
//!   Claude Code does not hold so (one of fewer's readings before) only as written. As Claude Code
//!   2.1.332 checks a
//!   command against them: the command a wrapper runs too (env, sudo, exec, command, nohup, nice,
//!   time, timeout, stdbuf, watch and the others it reads, with their options), each by its
//!   program's name alone too (`/bin/cat x` as `cat x`; a wrapper it takes off not by its own:
//!   `/usr/bin/env cat x` is `cat x`, never `env cat x`), and `xargs P` as P for a prefix or a
//!   wildcard rule. A shell's `-c` script is checked part by part (&&, ||, ;, |, a new line), as
//!   fewer checked it before.
//!
//! In a Claude Code session (CLAUDECODE set) the reading commands also keep the project's bounds,
//! as Claude Code's Read does: fewer's install lets them run without asking (savers::READS),
//! so a file outside the project (its git root, else the current folder), the folders
//! `permissions.additionalDirectories` adds, and Claude Code's own folder for a session's files
//! (/tmp/claude-UID), that no Read allow rule names, is not read: Claude reads it with Claude
//! Code's Read tool, which asks the developer as usual. (The bounds are as before, also where the
//! folder Claude Code started in is known: a session started deep in a repository may read up to
//! the repository's root.)
//!
//! Where it cannot tell (a pattern it cannot read), a rule is taken to match: for a deny or an
//! ask rule, refusing is the safe side. Settings that are not JSON are passed over, as Claude Code
//! passes them over. Thousands of rules take little time: each folder's real path, each rule's
//! folders and each pattern's needed text are found once, and a path without that text is not
//! tested.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::ccignore::{self, From, Pattern};
use crate::json::{self, Json};

/// What the rules say about one file or one command.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// No deny or ask rule names it.
    Free,
    /// A deny rule names it: the rule as written, and the file it is in.
    Deny(String, PathBuf),
    /// An ask rule names it (and no deny rule).
    Ask(String, PathBuf),
    /// (a Claude Code session) A file outside the project's bounds that no Read allow rule names:
    /// the project's root.
    Outside(PathBuf),
    /// (a Claude Code session) fewer cannot see every rule the session holds to: why.
    Unseen(String),
}

/// One rule: as written, its tool, its pattern (None for a bare tool name), the file it came from,
/// and the folders its `/path` patterns start from.
#[derive(Debug, Clone)]
struct Rule {
    /// as written in its settings (Claude Code reads it so)
    raw: String,
    /// as written, the spaces around it taken off (shown)
    text: String,
    tool: String,
    spec: Option<String>,
    file: PathBuf,
    /// the folder holding the settings file's `.claude`: its `/path` patterns from there and from
    /// that `.claude`, as fewer took them before
    root: PathBuf,
    /// another folder its `/path` patterns start from, as Claude Code takes them: --settings FILE's
    also: Option<PathBuf>,
    /// its `/path` patterns start from the folder Claude Code started in, this folder or one above
    /// it: the managed settings', the command line's
    at_start: bool,
    /// matched as fewer matched it before (1.2.13): a rule of the settings fewer read then
    old: bool,
    /// matched by Claude Code's matcher: a rule of the settings Claude Code reads
    cc: bool,
    /// a Bash rule fewer 1.2.14 held (a rule of the settings it read: not one of a file in
    /// UTF-16LE or of more than 1,000 levels, nor the Windows host's in WSL): matched as it matched
    /// one too (bash_covers, the command as written), so that no command it refused is run now
    was: bool,
}

/// A deny or an ask rule as a Read rule: every file, or its patterns, each with where it starts.
#[derive(Debug)]
struct ReadRule {
    all: bool,
    /// each pattern with where it starts, and whether Claude Code reads it so (else it is only
    /// as fewer read the rule before: its physical twin with no firmlink worked out, as then)
    pats: Vec<(From, Pattern, bool)>,
}

/// The deny and ask rules of every settings file Claude Code would read here, its Read allow
/// rules, and the project's bounds.
#[derive(Debug, Default)]
pub struct Rules {
    deny: Vec<Rule>,
    ask: Vec<Rule>,
    allow: Vec<Rule>,
    /// The project's root first, then the folders the settings add and Claude Code's own.
    roots: Vec<PathBuf>,
    /// Whether a file outside them is refused: in a Claude Code session (CLAUDECODE).
    bounded: bool,
    /// The home folder for `~/` patterns (None: the HOME variable's).
    home: Option<PathBuf>,
    /// The working folders besides the current one (permissions.additionalDirectories, --add-dir),
    /// as given and as they really are: Read patterns from the working folders start there too.
    work: Vec<PathBuf>,
    /// The folder Claude Code started in, when known (its own process's: web::session_line); else
    /// this folder or one above it.
    start: Option<PathBuf>,
    /// Where the paths a deny or an ask rule names really are, once found (real_far).
    found: Mutex<HashMap<PathBuf, PathBuf>>,
    /// The deny and the ask rules as Read rules, compiled once.
    compiled: OnceLock<[Vec<Option<ReadRule>>; 2]>,
    /// The physical twins found.
    twins: Mutex<Twins>,
    /// The folders a rule's patterns start from, once found for a current folder and the rule's
    /// settings.
    folders: Mutex<FolderCache>,
    /// Where folders really are (std::fs::canonicalize), once found.
    canon: Mutex<HashMap<PathBuf, Option<PathBuf>>>,
    /// (a Claude Code session) Why fewer cannot see every rule the session holds to (web::Line):
    /// then no file is read and no command run.
    unseen: Option<String>,
}

/// Physical twins by (deny or ask, rule, pattern, folder).
type Twins = HashMap<(usize, usize, usize, PathBuf), Option<Pattern>>;

/// Folders, each with its names (ccignore::parts).
type Folders = Vec<(PathBuf, ccignore::Parts)>;

/// The folders by where a rule's patterns start, the current folder, and what of the rule's
/// settings they depend on.
type FolderCache = HashMap<FolderKey, std::sync::Arc<Folders>>;

/// What a rule's folders depend on (cached_folders): where its patterns start, the current folder,
/// and for `/x`, `./x` and `x` patterns its settings (their folder, file and other folder, and
/// whether they start from where Claude Code started).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FolderKey {
    kind: u16,
    cwd: PathBuf,
    root: Option<PathBuf>,
    file: Option<PathBuf>,
    also: Option<PathBuf>,
    at_start: bool,
}

/// The organization's settings folder Claude Code 2.1.332 reads (`hr`): FEWER_MANAGED_DIR, else
/// the system's own (web::managed_dir, the one fewer read before), but on Windows C:\Program
/// Files\ClaudeCode, where fewer read /etc/claude-code before (both are read there).
fn claude_managed_dir() -> PathBuf {
    if cfg!(windows) && std::env::var_os("FEWER_MANAGED_DIR").is_none_or(|v| v.is_empty()) {
        PathBuf::from("C:\\Program Files\\ClaudeCode")
    } else {
        crate::web::managed_dir()
    }
}

/// The managed settings files in the organization's folder `dir`: managed-settings.json, then
/// managed-settings.d/*.json by name.
fn managed_files(dir: &Path) -> Vec<PathBuf> {
    let mut v = vec![dir.join("managed-settings.json")];
    if let Ok(rd) = std::fs::read_dir(dir.join("managed-settings.d")) {
        let mut more: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "json") && !p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.')))
            .collect();
        more.sort();
        v.extend(more);
    }
    v
}

/// A settings file fewer reads for a session (settings_files).
struct SettingsFile {
    file: PathBuf,
    /// the folder its `/path` patterns start from (`/`: from where Claude Code started)
    root: PathBuf,
    /// fewer read it before (1.2.13): its deny and ask rules matched as then too, its allow rules
    /// and folders widen what is read (never wider than before)
    old: bool,
    /// Claude Code reads it: its deny and ask rules matched by Claude Code's matcher
    cc: bool,
}

/// The settings files for a session in `cwd` (started in `start`, when known): those Claude Code
/// reads, and those fewer read before (1.2.13).
fn settings_files(cwd: &Path, start: Option<&Path>) -> Vec<SettingsFile> {
    let entry = |file: PathBuf, root: &Path, old: bool, cc: bool| SettingsFile { file, root: root.to_path_buf(), old, cc };
    // (the organization's folder fewer read before, and Claude Code's: the same but on Windows,
    // where the one fewer read before keeps its rules as then, its allow rules too, and Claude
    // Code's gives its deny and ask rules alone)
    let (before, claudes) = (crate::web::managed_dir(), claude_managed_dir());
    let same = before == claudes;
    let mut v: Vec<SettingsFile> = managed_files(&before).into_iter().map(|f| entry(f, Path::new("/"), true, same)).collect();
    if !same {
        v.extend(managed_files(&claudes).into_iter().map(|f| entry(f, Path::new("/"), false, true)));
    }
    if let Some(dir) = crate::defaults::setting("FEWER_CLAUDE_DIR") {
        let dir = PathBuf::from(dir);
        let root = dir.parent().map(Path::to_path_buf).unwrap_or_else(|| dir.clone());
        v.push(entry(dir.join("settings.json"), &root, true, true));
    }
    // (every folder from here up, as fewer read them before: Claude Code reads a project's settings
    // in the folder it started in, which a command cannot always see, and a project need not be a
    // git repository. When that folder is known (Claude Code's own process's), its rules alone are
    // Claude Code's, matched as Claude Code matches them; those of the folders above it are matched
    // as before: a command run in a folder --add-dir adds is held to the start folder's rules too)
    for a in cwd.ancestors() {
        for name in ["settings.json", "settings.local.json"] {
            v.push(entry(a.join(".claude").join(name), a, true, start.is_none()));
        }
    }
    if let Some(s) = start {
        for name in ["settings.json", "settings.local.json"] {
            v.push(entry(s.join(".claude").join(name), s, false, true));
        }
    }
    // (and the local settings Claude Code 2.1.332 keeps at the repository's root for a session
    // started below it, and at the main repository's root for one in its worktrees, `Sj` with the
    // canonical git root; their `/path` rules start from the folder the session started in, as a
    // project's do, `rwa`: marked by the root `/`, from where Claude Code started)
    let d = start.unwrap_or(cwd);
    if let Some(main) = canonical_git_root(d).filter(|m| m != d) {
        v.push(entry(main.join(".claude").join("settings.local.json"), Path::new("/"), false, true));
    }
    v
}

/// The main repository's root for a session in `dir` (Claude Code 2.1.332's canonical git root,
/// `HD`): the repository's root (git_root), and when its .git is a file (not a link to one: the
/// fifth check's finding 7, Claude Code reads no main repository's settings then) naming a
/// worktree's git folder, whose commondir is the main .git and whose gitdir names this .git back,
/// the main repository's root; None outside a repository.
fn canonical_git_root(dir: &Path) -> Option<PathBuf> {
    let root = git_root(dir)?;
    let main = || -> Option<PathBuf> {
        if !std::fs::symlink_metadata(root.join(".git")).ok()?.file_type().is_file() {
            return None;
        }
        let text = std::fs::read_to_string(root.join(".git")).ok()?;
        let gitdir = text.trim().strip_prefix("gitdir:")?.trim();
        let l = normal(&root.join(gitdir));
        let f = normal(&l.join(std::fs::read_to_string(l.join("commondir")).ok()?.trim()));
        if l.parent().map(normal) != Some(f.join("worktrees")) {
            return None;
        }
        let back = real_far(&normal(&l.join(std::fs::read_to_string(l.join("gitdir")).ok()?.trim())));
        // (the .git named back by where it is, or by where a link there leads)
        if back != real_far(&root).join(".git") && back != real_far(&root.join(".git")) {
            return None;
        }
        if f.file_name().is_some_and(|n| n == ".git") {
            f.parent().map(Path::to_path_buf)
        } else if f.join(".git").exists() {
            None
        } else {
            Some(f)
        }
    };
    Some(main().unwrap_or(root))
}

/// The git repository's root of `dir`, as Claude Code finds it: the nearest folder up whose .git
/// is a folder or a file, a .git link that leads to one too (one that leads nowhere is passed
/// over, and the search goes on above it).
fn git_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().find(|a| std::fs::metadata(a.join(".git")).is_ok_and(|m| m.is_dir() || m.is_file())).map(Path::to_path_buf)
}

/// Claude Code's own folder for a session's files (`ag`: CLAUDE_CODE_TMPDIR, else /tmp, and in it
/// claude-UID, the user's id the home folder's owner's), where it writes --settings JSON before it
/// reads it.
fn claude_tmp() -> Option<PathBuf> {
    let base = std::env::var_os("CLAUDE_CODE_TMPDIR").filter(|v| !v.is_empty()).map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
    // (Windows: from the root of the current drive, as Node resolves "/tmp" there, so that a rule
    // starting there names a real folder; a CLAUDE_CODE_TMPDIR with its drive stays as it is)
    #[cfg(not(unix))]
    let base = std::env::current_dir().ok()?.join(base);
    #[cfg(unix)]
    let uid = std::os::unix::fs::MetadataExt::uid(&std::fs::metadata(crate::defaults::home_var()?).ok()?);
    #[cfg(not(unix))]
    let uid = 0;
    Some(base.join(format!("claude-{uid}")))
}

/// Every item of a `permissions` list in a settings document read as Claude Code reads it
/// (json::parse_settings): of each `permissions` and each `key` given, a key given twice too
/// (JavaScript keeps the last; fewer read the first: both refuse).
pub(crate) fn all_lists(settings: &Json, key: &str) -> Vec<String> {
    settings.get_all("permissions").flat_map(|p| p.get_all(key)).filter_map(Json::arr).flatten().filter_map(Json::str).map(str::to_string).collect()
}

/// The organization's policy besides its managed-settings files, as Claude Code 2.1.332 reads it:
/// its MDM profile (macOS: com.anthropic.claudecode.plist in /Library/Managed Preferences and in
/// the user's folder there, read by plutil as Claude Code reads it, only when the file is there;
/// Windows: the Settings value of HKLM's and HKCU's SOFTWARE\Policies\ClaudeCode), in WSL the
/// Windows host's policy when WSL inherits it (wsl_policy), and the server-managed settings
/// Claude Code keeps in its folder `config` (remote-settings.json, or
/// CLAUDE_CODE_REMOTE_SETTINGS_PATH; and state/hybrid-settings*.json). Each document read, with
/// where it came from (one that cannot be read gives no rules) and whether fewer 1.2.14 read it
/// (json::read_by_1214; not the Windows host's: Rule::was).
fn policy(config: Option<&Path>) -> Vec<(Json, PathBuf, bool)> {
    let mut docs: Vec<(Json, PathBuf, bool)> = Vec::new();
    #[cfg(target_os = "macos")]
    {
        let mp = Path::new("/Library/Managed Preferences");
        if mp.is_dir() {
            const NAME: &str = "com.anthropic.claudecode.plist";
            let mut files = vec![mp.join(NAME)];
            // (the user's own folder, by every name the user may go by)
            let home_name = crate::defaults::home_var().map(PathBuf::from).and_then(|h| h.file_name().map(|n| n.to_os_string()));
            for n in [std::env::var_os("USER"), std::env::var_os("LOGNAME"), home_name].into_iter().flatten() {
                let f = mp.join(&n).join(NAME);
                if !n.is_empty() && !files.contains(&f) {
                    files.push(f);
                }
            }
            for f in files.into_iter().filter(|f| f.is_file()) {
                // (a binary list read here as plutil gives it, without plutil's 4 ms a file;
                // anything else by plutil, the second check's finding 5)
                if let Some(j) = std::fs::read(&f).ok().and_then(|b| crate::plist::json(&b)) {
                    docs.push((j, f, true));
                    continue;
                }
                let out = std::process::Command::new("/usr/bin/plutil")
                    .args(["-convert", "json", "-o", "-", "--"])
                    .arg(&f)
                    .stdin(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .output();
                if let Some((j, was)) = out.ok().filter(|o| o.status.success()).and_then(|o| Some((json::parse_settings(&o.stdout).ok()?, json::read_by_1214(&o.stdout)))) {
                    docs.push((j, f, was));
                }
            }
        }
    }
    #[cfg(windows)]
    for (hive, name) in [(registry::HKLM, "HKLM"), (registry::HKCU, "HKCU")] {
        if let Some((j, was)) = registry::settings(hive).ok().flatten().and_then(|text| Some((json::parse_settings(text.as_bytes()).ok()?, json::read_by_1214(text.as_bytes())))) {
            docs.push((j, PathBuf::from(format!("{name}\\SOFTWARE\\Policies\\ClaudeCode")), was));
        }
    }
    #[cfg(target_os = "linux")]
    docs.extend(wsl_policy().into_iter().map(|(j, f)| (j, f, false)));
    let mut remote: Vec<PathBuf> = std::env::var_os("CLAUDE_CODE_REMOTE_SETTINGS_PATH").filter(|v| !v.is_empty()).map(PathBuf::from).into_iter().collect();
    if let Some(c) = config {
        remote.push(c.join("remote-settings.json"));
        if let Ok(rd) = std::fs::read_dir(c.join("state")) {
            let mut h: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|f| f.file_name().is_some_and(|n| n.to_string_lossy().starts_with("hybrid-settings") && n.to_string_lossy().ends_with(".json"))).collect();
            h.sort();
            remote.extend(h);
        }
    }
    for f in remote.into_iter().filter(|f| f.is_file()) {
        if let Some((j, was)) = std::fs::read(&f).ok().and_then(|b| Some((json::parse_settings(&b).ok()?, json::read_by_1214(&b)))) {
            // (the settings, or a document that holds them)
            if let Some(s) = j.get("settings").filter(|s| matches!(s, Json::Obj(_))) {
                docs.push((s.clone(), f.clone(), was));
            }
            docs.push((j, f, was));
        }
    }
    docs
}

/// The organization's settings Claude Code 2.1.332 holds to that web::managed_settings does not
/// read, for fewer's own web reading (web::web_rules): on Windows the managed settings files of
/// Claude Code's own folder (C:\Program Files\ClaudeCode), and the policy (policy: the MDM
/// profile, the Windows registry, the WSL host's, the server-managed settings in `config`).
pub(crate) fn more_managed(config: Option<&Path>) -> Vec<Json> {
    let (before, claudes) = (crate::web::managed_dir(), claude_managed_dir());
    let mut v = if before == claudes { Vec::new() } else { crate::web::managed_settings(&claudes) };
    v.extend(policy(config).into_iter().map(|(j, ..)| j));
    v
}

/// The Windows host's managed settings folder and registry tool as a Claude Code in WSL reaches
/// them (`SH`, `qLt`), and the registry keys it asks about (`AXt`, `E6r`).
#[cfg(target_os = "linux")]
const WSL_DIR: &str = "/mnt/c/Program Files/ClaudeCode";
#[cfg(target_os = "linux")]
const WSL_REG: &str = "/mnt/c/Windows/System32/reg.exe";
#[cfg(any(target_os = "linux", test))]
const WSL_HKLM: &str = "HKLM\\SOFTWARE\\Policies\\ClaudeCode";
#[cfg(any(target_os = "linux", test))]
const WSL_HKCU: &str = "HKCU\\SOFTWARE\\Policies\\ClaudeCode";

/// The Windows host's policy a Claude Code in WSL holds to (`vt`, `$a`, `vn` @306660859): its
/// managed settings files in C:\Program Files\ClaudeCode and the Settings value of HKLM's
/// SOFTWARE\Policies\ClaudeCode (reg.exe's answer, as Claude Code asks it: windows_registry), when
/// one of them turns wslInheritsWindowsSettings on, and then HKCU's value too when it turns it on
/// itself (wsl_docs). None outside WSL, and nothing asked or read on a Linux with neither that
/// folder nor reg.exe (one look at each).
#[cfg(target_os = "linux")]
fn wsl_policy() -> Vec<(Json, PathBuf)> {
    let (dir, reg) = (Path::new(WSL_DIR), Path::new(WSL_REG));
    let (has_dir, has_reg) = (dir.is_dir(), reg.is_file());
    if !(has_dir || has_reg) || !in_wsl() {
        return Vec::new();
    }
    let files: Vec<(Json, PathBuf)> = if has_dir {
        managed_files(dir).into_iter().filter_map(|f| Some((std::fs::read(&f).ok().and_then(|b| json::parse_settings_file(&b).ok())?, f))).collect()
    } else {
        Vec::new()
    };
    // (in Claude Code's sandbox, the answer fewer's hooks noted outside it, whatever its age: a
    // command there may not run reg.exe, nor note what it asks)
    let kept = if std::env::var_os("SANDBOX_RUNTIME").is_some() { u64::MAX } else { REG_KEPT_SECS };
    let (hklm, hkcu) = if has_reg { windows_registry(reg, registry_note().as_deref(), kept, REG_LIMIT) } else { (None, None) };
    wsl_docs(files, hklm.as_deref(), hkcu.as_deref())
}

/// fewer's hooks (hook.rs), which run outside Claude Code's sandbox: in WSL, reg.exe asked about the
/// Windows host's policy and its answer noted for the session's commands (windows_registry), at a
/// session's start (`fresh`), as Claude Code asks when it starts, and at each message when the
/// answer noted is 30 minutes old (a minute, when reg.exe gave none), as Claude Code asks again;
/// each ask waits 5 seconds at most. Nothing elsewhere: on Linux, one look for reg.exe.
pub fn note_windows_policy(fresh: bool) {
    #[cfg(target_os = "linux")]
    if Path::new(WSL_REG).is_file() && in_wsl() {
        let _ = windows_registry(Path::new(WSL_REG), registry_note().as_deref(), if fresh { 0 } else { REG_KEPT_SECS }, REG_LIMIT);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = fresh;
}

/// Whether this Linux is WSL, as Claude Code tells (`RZn`): WSL_DISTRO_NAME or WSL_INTEROP set,
/// else /proc/version naming microsoft or wsl.
#[cfg(target_os = "linux")]
fn in_wsl() -> bool {
    ["WSL_DISTRO_NAME", "WSL_INTEROP"].iter().any(|v| std::env::var_os(v).is_some_and(|x| !x.is_empty()))
        || std::fs::read_to_string("/proc/version").is_ok_and(|t| {
            let t = t.to_lowercase();
            t.contains("microsoft") || t.contains("wsl")
        })
}

/// Where reg.exe's last answer is noted: store/windows-policy (None without a store).
#[cfg(target_os = "linux")]
fn registry_note() -> Option<PathBuf> {
    Some(crate::store::home().ok()?.join("windows-policy"))
}

/// How long Claude Code waits for an answer of reg.exe (`EGo`): here for all the questions of one
/// ask together (windows_registry), so that a hook waits no longer.
#[cfg(target_os = "linux")]
const REG_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

/// How long an answer of reg.exe noted is taken as it is (seconds): as long as Claude Code holds to
/// its own before it asks again (`mdmPollInterval`, 30 minutes).
#[cfg(any(target_os = "linux", all(test, unix)))]
const REG_KEPT_SECS: u64 = 1800;

/// How long a note that reg.exe gave no answer about HKLM is taken as it is (seconds): as long as
/// Claude Code waits before it reads a policy it could not read again (`jqs`, a minute).
#[cfg(any(target_os = "linux", all(test, unix)))]
const REG_RETRY_SECS: u64 = 60;

/// reg.exe's answers about the Settings value of HKLM's and HKCU's SOFTWARE\Policies\ClaudeCode
/// (its output to `query KEY /v Settings`; None where it printed none), as Claude Code 2.1.332
/// gets them (`o6r`, `v`: both at once), all the questions of one ask within `limit` together,
/// asked once for many commands: noted in `note` and taken from there while under `kept` seconds
/// old (REG_KEPT_SECS, as Claude Code asks again after as long; 0 at a session's start, which
/// Claude Code asks at), else asked again. An answer about HKLM that does not come (reg.exe fails
/// or takes longer, or does not print the value: `E`, `BSa`) changes no answer: the one noted
/// before is kept, as Claude Code keeps its last (`lastAnswered`), and with none noted, none of
/// HKLM's, as a Claude Code that starts with no answer; noted so, and asked again a minute later
/// (REG_RETRY_SECS, as Claude Code reads again a policy it could not read): Claude Code's own
/// question may have had an answer (the second check of this work's finding 2). The note is a
/// file of the user's, as a session's noted line is (web::note_session_line): a process of the
/// user's may write another answer there, but not a command in Claude Code's sandbox, which cannot
/// write fewer's store (and whose files are kept by the sandbox itself, which Claude Code gives
/// its Read deny rules); a command outside the sandbox runs with the user's rights, as one `fewer
/// run` runs does.
#[cfg(any(target_os = "linux", all(test, unix)))]
fn windows_registry(reg: &Path, note: Option<&Path>, kept: u64, limit: std::time::Duration) -> (Option<String>, Option<String>) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // (the note: {"asked": seconds, "hklm": answer or null, "hkcu": answer or null, "answered":
    // whether HKLM's question had an answer then})
    let noted = note.and_then(|n| std::fs::read(n).ok()).and_then(|b| json::parse(&b).ok()).and_then(|j| {
        let answer = |k: &str| match j.get(k)? {
            Json::Null => Some(None),
            Json::Str(s) => Some(Some(s.clone())),
            _ => None,
        };
        let answered = !matches!(j.get("answered"), Some(Json::Bool(false)));
        Some((j.get("asked")?.int()?, answer("hklm")?, answer("hkcu")?, answered))
    });
    // (one from the future is asked again: a clock set back; in Claude Code's sandbox, `kept` is
    // any age, a note of no answer too)
    if let Some((at, lm, cu, answered)) = &noted
        && u64::try_from(*at).is_ok_and(|at| at <= now && now - at < if *answered || kept == u64::MAX { kept } else { kept.min(REG_RETRY_SECS) })
    {
        return (lm.clone(), cu.clone());
    }
    let until = std::time::Instant::now() + limit;
    let ask = |key: &'static str| {
        let reg = reg.to_path_buf();
        std::thread::spawn(move || reg_query(&reg, &["query", key, "/v", "Settings"], until))
    };
    let (lm, cu) = (ask(WSL_HKLM), ask(WSL_HKCU));
    let (lm, cu) = (lm.join().ok().flatten(), cu.join().ok().flatten());
    // (HKLM's answered: its value printed, or reg.exe's word that there is none; in another
    // language, the word of the key or of the folder that would hold it, as Claude Code asks
    // again: `b`, in the time left)
    let hklm = match &lm {
        Some((Some(0), out, _)) if names_value(out) => Some(Some(out.clone())),
        Some((Some(1), _, err)) if err.contains("unable to find the specified registry key or value") => Some(None),
        Some((Some(c), _, err)) if *c != 0 && !err.trim().is_empty() && hklm_holds_none(reg, until) => Some(None),
        _ => None,
    };
    let answered = hklm.is_some();
    let hkcu = cu.filter(|(code, ..)| *code == Some(0)).map(|(_, out, _)| out);
    let (hklm, hkcu) = match (hklm, noted) {
        (Some(lm), _) => (lm, hkcu),
        (None, Some((_, lm, cu, _))) => (lm, cu),
        (None, None) => (None, hkcu),
    };
    if let Some(n) = note {
        // (written whole, then put in place: a command never reads half of it)
        let text = Json::o(vec![
            ("asked", Json::from(i64::try_from(now).unwrap_or(i64::MAX))),
            ("hklm", hklm.as_deref().map_or(Json::Null, Json::from)),
            ("hkcu", hkcu.as_deref().map_or(Json::Null, Json::from)),
            ("answered", Json::Bool(answered)),
        ]);
        let part = n.with_file_name(format!(".windows-policy.{}", std::process::id()));
        if std::fs::write(&part, text.to_string()).is_err() || std::fs::rename(&part, n).is_err() {
            let _ = std::fs::remove_file(&part);
        }
    }
    (hklm, hkcu)
}

/// Whether reg.exe says HKLM's SOFTWARE\Policies\ClaudeCode holds no Settings value, asked as
/// Claude Code asks when the answer about the value is an error it cannot read (`b`): the key
/// itself holds none, or the folder that would hold it lists no such key; each answer by `until`.
#[cfg(any(target_os = "linux", all(test, unix)))]
fn hklm_holds_none(reg: &Path, until: std::time::Instant) -> bool {
    if let Some((Some(0), out, _)) = reg_query(reg, &["query", WSL_HKLM], until)
        && !out.is_empty()
    {
        return !names_value(&out);
    }
    let Some((folder, key)) = WSL_HKLM.rsplit_once('\\') else { return false };
    let Some((Some(0), out, _)) = reg_query(reg, &["query", folder], until) else { return false };
    let keys: Vec<&str> = out.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|l| l.starts_with("HKEY_")).collect();
    let end = format!("\\{}", key.to_lowercase());
    !keys.is_empty() && !keys.iter().any(|k| k.trim_end().to_lowercase().ends_with(&end))
}

/// One question to reg.exe (`args`): its exit code, output and error output; None when it cannot
/// be run or has not ended by `until` (then stopped; not started when that time has passed).
#[cfg(any(target_os = "linux", all(test, unix)))]
fn reg_query(reg: &Path, args: &[&str], until: std::time::Instant) -> Option<(Option<i32>, String, String)> {
    if std::time::Instant::now() >= until {
        return None;
    }
    use std::io::Read;
    let mut child = std::process::Command::new(reg)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let read = |r: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut b);
            }
            String::from_utf8_lossy(&b).into_owned()
        })
    };
    let out = read(child.stdout.take().map(|o| Box::new(o) as Box<dyn Read + Send>));
    let err = read(child.stderr.take().map(|e| Box::new(e) as Box<dyn Read + Send>));
    loop {
        match child.try_wait() {
            Ok(Some(s)) => return Some((s.code(), out.join().ok()?, err.join().ok()?)),
            Ok(None) if std::time::Instant::now() < until => std::thread::sleep(std::time::Duration::from_millis(5)),
            // (its readers left to end with it)
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// The documents of the Windows host's policy a Claude Code in WSL holds to (wsl_policy), from the
/// host's managed settings files (as read) and reg.exe's answers about HKLM's and HKCU's Settings
/// value: none unless one of the files or HKLM's value turns wslInheritsWindowsSettings on (true,
/// "true", or a value Claude Code cannot read, which it fails closed on: refusing is the safe
/// side); then those, and HKCU's value when it turns it on itself (true or "true").
#[cfg(any(target_os = "linux", test))]
fn wsl_docs(files: Vec<(Json, PathBuf)>, hklm: Option<&str>, hkcu: Option<&str>) -> Vec<(Json, PathBuf)> {
    let value = |answer: Option<&str>| answer.and_then(reg_value).and_then(|v| json::parse_settings(v.as_bytes()).ok());
    let (hklm, hkcu) = (value(hklm), value(hkcu));
    let flag = |j: &Json, armed: bool| {
        j.get_all("wslInheritsWindowsSettings").any(|v| match v {
            Json::Bool(b) => *b,
            Json::Str(s) if s == "true" || s == "false" => s == "true",
            Json::Null => false,
            _ => armed,
        })
    };
    if !files.iter().any(|(j, _)| flag(j, true)) && !hklm.as_ref().is_some_and(|j| flag(j, true)) {
        return Vec::new();
    }
    let mut docs = files;
    docs.extend(hklm.map(|j| (j, PathBuf::from(WSL_HKLM))));
    docs.extend(hkcu.filter(|j| flag(j, false)).map(|j| (j, PathBuf::from(WSL_HKCU))));
    docs
}

/// The Settings value in reg.exe's answer to `query KEY /v Settings`, as Claude Code takes it
/// (`Ot`): on the first line that starts with blanks, then `Settings`, blanks, REG_SZ or
/// REG_EXPAND_SZ and blanks (in any letter case), the rest of the answer, the blanks at its end
/// taken off; None when there is none or it is empty.
#[cfg(any(target_os = "linux", test))]
fn reg_value(answer: &str) -> Option<String> {
    for at in line_starts(answer) {
        let rest = reg_blanks(&answer[at..]).and_then(|s| reg_word(s, "Settings")).and_then(reg_blanks).and_then(|s| reg_word(s, "REG_")).map(|s| reg_word(s, "EXPAND_").unwrap_or(s)).and_then(|s| reg_word(s, "SZ")).and_then(reg_blanks);
        if let Some(v) = rest {
            let v = v.trim_end_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
            return (!v.is_empty()).then(|| v.to_string());
        }
    }
    None
}

/// Whether reg.exe's answer prints the Settings value, of any type, as Claude Code tells (`_`: a
/// line that starts with blanks, then `Settings`, blanks and `REG_`, in any letter case).
#[cfg(any(target_os = "linux", test))]
fn names_value(answer: &str) -> bool {
    line_starts(answer).any(|at| reg_blanks(&answer[at..]).and_then(|s| reg_word(s, "Settings")).and_then(reg_blanks).and_then(|s| reg_word(s, "REG_")).is_some())
}

/// Each line's start in a text, as JavaScript's `^` takes it in a multiline expression.
#[cfg(any(target_os = "linux", test))]
fn line_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0).chain(text.char_indices().filter(|(_, c)| matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')).map(|(i, c)| i + c.len_utf8()))
}

/// What follows one blank or more at the start of `s`.
#[cfg(any(target_os = "linux", test))]
fn reg_blanks(s: &str) -> Option<&str> {
    let t = s.trim_start_matches([' ', '\t']);
    (t.len() < s.len()).then_some(t)
}

/// What follows the word `w` at the start of `s`, in any letter case.
#[cfg(any(target_os = "linux", test))]
fn reg_word<'a>(s: &'a str, w: &str) -> Option<&'a str> {
    s.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).map(|_| &s[w.len()..])
}

/// The organization's Claude Code policy in Windows' registry.
#[cfg(windows)]
mod registry {
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, ty: *mut u32, data: *mut u8, len: *mut u32) -> i32;
    }

    pub const HKLM: isize = 0x8000_0002u32 as i32 as isize;
    pub const HKCU: isize = 0x8000_0001u32 as i32 as isize;
    /// RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND
    const FLAGS: u32 = 0x2 | 0x4 | 0x1000_0000;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// The Settings value of SOFTWARE\Policies\ClaudeCode under `hive`: Ok(None) when there is none.
    pub fn settings(hive: isize) -> Result<Option<String>, ()> {
        let (sub, value) = (wide("SOFTWARE\\Policies\\ClaudeCode"), wide("Settings"));
        let mut len = 0u32;
        // SAFETY: asks only for the size (no buffer), into `len`
        let r = unsafe { RegGetValueW(hive, sub.as_ptr(), value.as_ptr(), FLAGS, std::ptr::null_mut(), std::ptr::null_mut(), &mut len) };
        // (ERROR_FILE_NOT_FOUND: no key or no value)
        if r == 2 {
            return Ok(None);
        }
        if r != 0 || len == 0 || len > 4 << 20 {
            return Err(());
        }
        let mut buf = vec![0u16; (len as usize).div_ceil(2) + 1];
        let mut len = u32::try_from(buf.len() * 2).map_err(|_| ())?;
        // SAFETY: writes at most `len` bytes into `buf`
        let r = unsafe { RegGetValueW(hive, sub.as_ptr(), value.as_ptr(), FLAGS, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut len) };
        if r != 0 {
            return Err(());
        }
        let units = &buf[..(len as usize / 2).min(buf.len())];
        let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
        Ok(Some(String::from_utf16_lossy(&units[..end])))
    }
}

/// One `permissions` list of a settings file.
fn list(settings: &Json, key: &str) -> Vec<String> {
    match settings.get("permissions").and_then(|p| p.get(key)) {
        Some(Json::Arr(a)) => a.iter().filter_map(Json::str).map(str::to_string).collect(),
        _ => Vec::new(),
    }
}

/// A rule as written: `Tool` or `Tool(spec)`.
fn parse_rule(text: &str, file: &Path, root: &Path) -> Option<Rule> {
    let t = text.trim();
    let (tool, spec) = match t.find('(') {
        Some(i) if t.ends_with(')') => (t[..i].trim().to_string(), Some(t[i + 1..t.len() - 1].trim().to_string())),
        Some(_) => return None,
        None => (t.to_string(), None),
    };
    if tool.is_empty() {
        return None;
    }
    Some(Rule { raw: text.to_string(), text: t.to_string(), tool, spec, file: file.to_path_buf(), root: root.to_path_buf(), also: None, at_start: root.parent().is_none(), old: true, cc: true, was: true })
}

/// A rule from settings fewer did not read before (1.2.13): matched by Claude Code's matcher alone.
fn new_rule(mut r: Rule) -> Rule {
    r.old = false;
    r
}

/// A deny or an ask rule as a Read rule, as Claude Code reads it (ccignore::split_rule), and one
/// of the settings fewer read before as fewer read it then too (the spaces around it and around
/// its pattern taken off): None when it is not one. (A rule of other settings Claude Code cannot
/// read is none: the fifth check's differential run, `Read(x\)` given on the command line.)
fn read_rule(r: &Rule) -> Option<ReadRule> {
    let mut all = false;
    let mut contents: Vec<(String, bool)> = Vec::new();
    match ccignore::split_rule(&r.raw) {
        (tool, None) if ccignore::names_tool(&tool, "Read") => all = true,
        (tool, Some(c)) if tool == "Read" => contents.push((c, true)),
        _ => {}
    }
    if r.old && r.tool == "Read" {
        match r.spec.as_deref() {
            None | Some("" | "*") => all = true,
            Some(s) => {
                let c = ccignore::split_rule(&format!("Read({s})")).1.unwrap_or_else(|| s.to_string());
                if !contents.iter().any(|(x, _)| *x == c) {
                    contents.push((c, false));
                }
            }
        }
    }
    let pats: Vec<(From, Pattern, bool)> = contents
        .iter()
        .filter_map(|(c, cc)| {
            let (from, pattern) = ccignore::split_pattern(c);
            Pattern::deny(&pattern).map(|p| (from, p, *cc))
        })
        .collect();
    (all || !pats.is_empty()).then_some(ReadRule { all, pats })
}

impl Rules {
    /// The rules for a session in `cwd`: its settings files, the organization's policy, and (in a
    /// Claude Code session) the deny and ask rules of Claude Code's own command line, and the
    /// settings of the folder it started in.
    pub fn load(cwd: &Path) -> Rules {
        let line = crate::web::session_line();
        let mut r = Rules::load_files(cwd, line.as_ref().and_then(|l| l.start.as_deref()));
        if let Some(line) = &line {
            r.add_line(line, cwd);
        }
        r
    }

    /// The rules of the settings files and the organization's policy, for a session in `cwd`
    /// (started in `start`, when known).
    fn load_files(cwd: &Path, start: Option<&Path>) -> Rules {
        let mut r = Rules { bounded: std::env::var_os("CLAUDECODE").is_some_and(|v| !v.is_empty()), start: start.map(Path::to_path_buf), ..Rules::default() };
        let home = crate::defaults::home_var().map(PathBuf::from);
        r.roots.push(crate::store::project_root(cwd));
        // (Claude Code's own folder for a session's files: a background command's output)
        #[cfg(unix)]
        if let Some(uid) = home.as_deref().and_then(|h| std::fs::metadata(h).ok()).map(|m| std::os::unix::fs::MetadataExt::uid(&m)) {
            r.roots.extend(["/tmp", "/private/tmp"].map(|t| PathBuf::from(format!("{t}/claude-{uid}"))));
        }
        // (the same file twice with the same folder, a project in the home folder or a folder
        // reached through a link: once, as both of its places say; with another folder its `/path`
        // rules start from, as the repository root's local settings are both a folder's above
        // this one and Claude Code's from where it started: each way)
        let mut files: Vec<((PathBuf, PathBuf), SettingsFile)> = Vec::new();
        for f in settings_files(cwd, start) {
            let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            let key = (real(&f.file), real(&f.root));
            match files.iter_mut().find(|(k, _)| *k == key) {
                Some((_, e)) => {
                    e.old |= f.old;
                    e.cc |= f.cc;
                }
                None => files.push((key, f)),
            }
        }
        for (_, SettingsFile { file, root, old, cc }) in files {
            let Ok(bytes) = std::fs::read(&file) else { continue };
            // (deny and ask rules: the file as Claude Code reads it, UTF-16LE after FF FE, a
            // byte-order mark, a lone surrogate, every value of a key given twice, any depth, none
            // over 2 MiB that fewer 1.2.14 did not read either; allow rules and the project's bounds
            // as before, never wider: the strict reading, a key's first value)
            if let Ok(s) = json::parse_settings_file(&bytes) {
                // (a file fewer 1.2.14 read over, in UTF-16LE or of more than 1,000 levels: its
                // rules by Claude Code's matcher alone, no file or command having been refused by
                // them before: under Bash(git status :*), which Claude Code never matches, fewer
                // 1.2.14 refused `git status`, the second check of this work's finding 4)
                let was = json::read_by_1214(&bytes);
                let old = old && was;
                for (key, into) in [("deny", &mut r.deny), ("ask", &mut r.ask)] {
                    into.extend(all_lists(&s, key).iter().filter_map(|t| parse_rule(t, &file, &root)).map(|mut x| {
                        x.old = old;
                        x.cc = cc;
                        x.was = was;
                        x
                    }));
                }
                // (the working folders Claude Code's matcher starts from: those of its own files)
                for d in all_lists(&s, "additionalDirectories").iter().filter(|_| cc) {
                    let p = match (d.strip_prefix("~/"), &home) {
                        (Some(rest), Some(h)) => h.join(rest),
                        _ if d == "~" => home.clone().unwrap_or_default(),
                        _ => root.join(d),
                    };
                    r.add_work(&[normal(&p), normal(&cwd.join(d))]);
                }
            }
            let Ok(s) = json::parse(&bytes) else { continue };
            if !old {
                continue;
            }
            r.allow.extend(list(&s, "allow").iter().filter_map(|t| parse_rule(t, &file, &root)));
            // (a folder as Claude Code reads it: absolute, from the home folder, else from the
            // folder the settings are for)
            for d in list(&s, "additionalDirectories") {
                let p = match (d.strip_prefix("~/"), &home) {
                    (Some(rest), Some(h)) => h.join(rest),
                    _ if d == "~" => home.clone().unwrap_or_default(),
                    _ => root.join(&d),
                };
                r.roots.push(normal(&p));
            }
        }
        // (the organization's other policy: its deny and ask rules, and its working folders; its
        // allow rules never, so that nothing is read that was not before)
        let claude = crate::defaults::setting("FEWER_CLAUDE_DIR").map(PathBuf::from);
        for (s, file, was) in policy(claude.as_deref()) {
            for (key, into) in [("deny", &mut r.deny), ("ask", &mut r.ask)] {
                into.extend(all_lists(&s, key).iter().filter_map(|t| parse_rule(t, &file, Path::new("/"))).map(|mut x| {
                    x.was = was;
                    new_rule(x)
                }));
            }
            for d in all_lists(&s, "additionalDirectories") {
                let p = match (d.strip_prefix("~/"), &home) {
                    (Some(rest), Some(h)) => h.join(rest),
                    _ => cwd.join(&d),
                };
                r.add_work(&[normal(&p)]);
            }
        }
        // (each root as given and as it really is: a path is checked both ways)
        let real: Vec<PathBuf> = r.roots.iter().filter_map(|p| std::fs::canonicalize(p).ok()).collect();
        r.roots.extend(real);
        r
    }

    /// The deny and ask rules of Claude Code's own command line (its --settings, --managed-settings
    /// and --disallowedTools, and the project's settings --project-config-root names), and the
    /// folders --add-dir adds to the working ones, matched by Claude Code's matcher alone (fewer's
    /// reading commands did not read them before). Their `/path` patterns (`rwa`, `g3n`): from the
    /// folder Claude Code started in; --settings FILE's from that file's folder, and --settings
    /// JSON's from Claude Code's folder for a session's files, where it writes that JSON to a file
    /// first (`VNs`, `dot`).
    fn add_line(&mut self, line: &crate::web::Line, cwd: &Path) {
        let file = PathBuf::from("(Claude Code's command line)");
        let base = self.start.clone().unwrap_or_else(|| cwd.to_path_buf());
        let settings = line.settings.iter().map(|(j, d, was)| (j, d.clone().or_else(claude_tmp), *was));
        let docs = settings.chain(line.managed.iter().map(|(j, was)| (j, None, *was)));
        for (s, dir, was) in docs {
            for (key, into) in [("deny", &mut self.deny), ("ask", &mut self.ask)] {
                into.extend(all_lists(s, key).iter().filter_map(|t| parse_rule(t, &file, &base)).map(|mut r| {
                    r.at_start = dir.is_none();
                    r.also = dir.clone();
                    r.was = was;
                    new_rule(r)
                }));
            }
            for d in all_lists(s, "additionalDirectories") {
                self.add_work(&[normal(&base.join(&d)), normal(&cwd.join(&d))]);
            }
        }
        // (--project-config-root: the project's settings Claude Code reads from that folder, their
        // `/path` patterns from the folder it started in, as a project's)
        if let Some(root) = &line.project_config_root {
            for name in ["settings.json", "settings.local.json"] {
                let f = root.join(".claude").join(name);
                let Some((s, was)) = std::fs::read(&f).ok().and_then(|b| Some((json::parse_settings_file(&b).ok()?, json::read_by_1214(&b)))) else { continue };
                for (key, into) in [("deny", &mut self.deny), ("ask", &mut self.ask)] {
                    into.extend(all_lists(&s, key).iter().filter_map(|t| parse_rule(t, &f, &base)).map(|mut r| {
                        r.at_start = true;
                        r.was = was;
                        new_rule(r)
                    }));
                }
            }
        }
        // (a Bash rule Claude Code does not hold so, one of fewer's readings before alone: matched
        // as fewer 1.2.14 matched it, as written, not as Claude Code would read it, the second
        // check of this work's finding 4; a Read rule as before)
        self.deny.extend(line.disallowed.iter().filter_map(|t| parse_rule(t, &file, &base).map(|r| (r, line.held.contains(t)))).map(|(mut r, held)| {
            r.at_start = true;
            r.cc = held || !matches!(ccignore::split_rule(&r.raw), (tool, Some(_)) if tool == "Bash");
            new_rule(r)
        }));
        // (a tool --tools leaves out, which the session does not have: as a bare deny rule for it,
        // shown as the flag was given, the second check's finding 3)
        for tool in ["Read", "Bash"] {
            if let Some(given) = line.left_out(tool)
                && let Some(mut r) = parse_rule(tool, &file, &base)
            {
                r.text = format!("--tools {given}");
                r.at_start = true;
                self.deny.push(new_rule(r));
            }
        }
        let dirs: Vec<PathBuf> = line.add_dirs.iter().map(|d| normal(&cwd.join(d))).collect();
        self.add_work(&dirs);
        if line.unseen.is_some() {
            self.unseen.clone_from(&line.unseen);
        }
    }

    /// More working folders, as given and as they really are.
    fn add_work(&mut self, dirs: &[PathBuf]) {
        for d in dirs {
            for p in [Some(d.clone()), std::fs::canonicalize(d).ok()].into_iter().flatten() {
                if !self.work.contains(&p) {
                    self.work.push(p);
                }
            }
        }
    }

    /// The same, with `home` (when given) the home folder of `~/` patterns (tests).
    #[cfg(test)]
    fn with_home(mut self, home: Option<PathBuf>) -> Rules {
        if home.is_some() {
            self.home = home;
        }
        self
    }

    /// Rules given directly (tests, here and read-ahead's).
    #[cfg(test)]
    pub(crate) fn of(deny: &[&str], ask: &[&str], root: &Path) -> Rules {
        let f = root.join(".claude").join("settings.json");
        Rules {
            deny: deny.iter().filter_map(|t| parse_rule(t, &f, root)).collect(),
            ask: ask.iter().filter_map(|t| parse_rule(t, &f, root)).collect(),
            ..Rules::default()
        }
    }

    /// The same, bounded to these roots with these Read allow rules (tests, Mac and Linux).
    #[cfg(all(test, unix))]
    fn bounded_to(mut self, roots: &[&Path], allow: &[&str]) -> Rules {
        let f = roots[0].join(".claude").join("settings.json");
        self.allow = allow.iter().filter_map(|t| parse_rule(t, &f, roots[0])).collect();
        self.roots = roots.iter().map(|p| p.to_path_buf()).collect();
        self.bounded = true;
        self
    }

    /// What the Read rules say about reading `path` (relative to `cwd` when not absolute).
    pub fn read(&self, path: &Path, cwd: &Path) -> Verdict {
        let given = if path.is_absolute() { path.to_path_buf() } else { cwd.join(path) };
        let abs = normal(&given);
        let real = std::fs::canonicalize(&abs).ok();
        let home = self.home.clone().or_else(|| crate::defaults::home_var().map(PathBuf::from));
        // (the file the system opens for a path with a `..`, which follows a link to a folder
        // before the `..` after it, where `normal` takes the link's name off on paper (the second
        // check's finding 1: `deeplink/../d.txt` opens a/b/d.txt when deeplink leads to a/b/c):
        // its path from its folder as it really is, the paths a link at its end leads to, and
        // where it really is)
        let mut opened: Vec<PathBuf> = Vec::new();
        let mut opened_real: Option<PathBuf> = None;
        if given.components().any(|c| c == Component::ParentDir) {
            if let (Some(dir), Some(name)) = (given.parent(), given.file_name())
                && let Ok(d) = std::fs::canonicalize(dir)
            {
                let at = d.join(name);
                opened.extend(hops(&at));
                opened.insert(0, at);
            }
            opened_real = std::fs::canonicalize(&given).ok();
            opened.extend(opened_real.clone());
            opened.retain(|p| *p != abs && Some(p) != real.as_ref());
        }
        // (a deny or an ask rule, as Claude Code checks one: the file as given, by the paths a
        // link at its end leads to, and where it really is, each normalized as Claude Code
        // normalizes it (NFC), and through a firmlink also as Claude Code's realpath names it; and
        // as fewer checked it before: as given and where it really is; the file the system opens,
        // each way too)
        let mut names: Vec<PathBuf> = Vec::new();
        let mut ways: Vec<PathBuf> = [abs.clone()].into_iter().chain(hops(&abs)).chain(real.clone()).chain(opened.iter().cloned()).collect();
        // (the path Claude Code's Read takes for the same words: their blanks at the ends taken
        // off (`u6r`), another file when there are any, and a rule that names that one refuses
        // these words there)
        let words = path.to_str().unwrap_or("");
        let trimmed = words.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
        if !trimmed.is_empty() && trimmed != words {
            // (that file need not be there: where it would be, its folders' links worked out)
            let t = normal(&cwd.join(trimmed));
            ways.extend(hops(&t).into_iter().chain([real_far(&t)]));
            ways.push(t);
        }
        let firm: Vec<PathBuf> = ways.iter().filter_map(|p| firmlinked(p)).collect();
        for p in ways.into_iter().chain(firm) {
            let p = crate::nfc::path(&p).unwrap_or(p);
            if !names.contains(&p) {
                names.push(p);
            }
        }
        let lexical: Vec<&PathBuf> = [Some(&abs), real.as_ref()].into_iter().flatten().collect();
        let before: Vec<&PathBuf> = lexical.iter().copied().chain(opened.iter()).collect();
        let compile = |rules: &[Rule]| rules.iter().map(|r| if r.cc { read_rule(r) } else { None }).collect();
        let compiled = self.compiled.get_or_init(|| [compile(&self.deny), compile(&self.ask)]);
        // (each name cut into its parts once, for every rule)
        let named: Vec<(&PathBuf, ccignore::Parts)> = names.iter().map(|p| (p, ccignore::parts(p))).collect();
        let hit = |which: usize| -> Option<(String, PathBuf)> {
            let rules = if which == 0 { &self.deny } else { &self.ask };
            rules
                .iter()
                .enumerate()
                .find(|(i, r)| {
                    (r.old && r.tool == "Read" && before.iter().any(|p| old_matches(r.spec.as_deref(), p, cwd, &r.root, home.as_deref())))
                        || compiled[which][*i].as_ref().is_some_and(|rr| self.covers(rr, r, (which, *i), &named, cwd, home.as_deref()))
                })
                .map(|(_, r)| (r.text.clone(), r.file.clone()))
        };
        if let Some((rule, file)) = hit(0) {
            return Verdict::Deny(rule, file);
        }
        if let Some((rule, file)) = hit(1) {
            return Verdict::Ask(rule, file);
        }
        if let Some(why) = &self.unseen {
            return Verdict::Unseen(why.clone());
        }
        if !self.bounded {
            return Verdict::Free;
        }
        // (inside: where the file really is, so a link in the project to a file outside it is
        // outside; or a Read allow rule names it, as given or as it really is; and the file the
        // system opens, the same way)
        let inside = real.as_ref().unwrap_or(&abs);
        // (a bare Read allow rule: every file, as Claude Code reads it; the HOME variable's `~/`, as
        // before)
        let home_var = crate::defaults::home_var().map(PathBuf::from);
        let allowed = |p: &&PathBuf| self.allow.iter().any(|r| r.tool == "Read" && old_matches(r.spec.as_deref(), p, cwd, &r.root, home_var.as_deref()));
        let within = |p: &PathBuf| self.roots.iter().any(|r| p.starts_with(r));
        if (within(inside) || lexical.iter().any(allowed)) && opened_real.iter().all(|o| within(o) || allowed(&o)) {
            Verdict::Free
        } else {
            Verdict::Outside(self.roots.first().cloned().unwrap_or_else(|| cwd.to_path_buf()))
        }
    }

    /// Whether a deny or an ask rule (`at`: which list, which rule) covers a file by one of its
    /// `names`, as Claude Code's matcher does: each pattern from each folder it starts from, and
    /// its physical twin from there.
    fn covers(&self, rr: &ReadRule, rule: &Rule, at: (usize, usize), names: &[(&PathBuf, ccignore::Parts)], cwd: &Path, home: Option<&Path>) -> bool {
        if rr.all {
            return true;
        }
        for (k, (from, pat, cc)) in rr.pats.iter().enumerate() {
            if *from == From::Home && home.is_none() {
                return true;
            }
            // (a name without a text every match holds is covered from no folder: not tried)
            let maybe: Vec<&ccignore::Parts> = names.iter().map(|(_, p)| p).filter(|p| pat.may_cover(p)).collect();
            if maybe.is_empty() && *from == From::Working {
                continue;
            }
            let folders = self.cached_folders(*from, rule, cwd, home);
            for (f, fp) in folders.iter() {
                if maybe.iter().any(|p| pat.covers_parts(fp, p)) {
                    return true;
                }
                if *from != From::Working && self.twin_covers((at.0, at.1, k), pat, f, names, *cc) {
                    return true;
                }
            }
        }
        false
    }

    /// The folders a rule's patterns that start from `from` start from, each cut into its names,
    /// found once for this current folder and every rule of the same settings that starts there:
    /// `/` (on Windows this folder's drive's root too), a drive's root, the home folder,
    /// `settings_folders` or `working_folders`.
    fn cached_folders(&self, from: From, rule: &Rule, cwd: &Path, home: Option<&Path>) -> std::sync::Arc<Folders> {
        let kind = match from {
            From::Root => 0,
            From::Drive(d) => 1 + u16::from(d),
            From::Home => 300,
            From::Settings => 301,
            From::Working => 302,
        };
        // (what the folders depend on: the rule's settings for `/x`, `./x` and `x` patterns)
        let of_rule = matches!(from, From::Settings | From::Working);
        let key = FolderKey {
            kind,
            cwd: cwd.to_path_buf(),
            root: of_rule.then(|| rule.root.clone()),
            file: of_rule.then(|| rule.file.clone()),
            also: rule.also.clone().filter(|_| of_rule),
            at_start: of_rule && rule.at_start,
        };
        if let Some(v) = self.folders.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&key) {
            return v.clone();
        }
        let list = match from {
            From::Root => {
                let mut v = vec![PathBuf::from("/")];
                if let Some(Component::Prefix(p)) = cwd.components().next() {
                    let mut root = p.as_os_str().to_os_string();
                    root.push("\\");
                    v.push(PathBuf::from(root));
                }
                v
            }
            From::Drive(d) => vec![PathBuf::from(format!("{}:\\", d as char))],
            From::Home => home.map(Path::to_path_buf).into_iter().collect(),
            From::Settings => self.settings_folders(rule, cwd),
            From::Working => self.working_folders(rule, cwd),
        };
        // (each as it is spelled and normalized as Claude Code normalizes the paths it tests, which
        // it does to the home folder of `~/`)
        let normalized: Vec<PathBuf> = list.iter().filter_map(|p| crate::nfc::path(p)).collect();
        let v = std::sync::Arc::new(
            dedup(list.into_iter().chain(normalized).collect())
                .into_iter()
                .map(|p| {
                    let parts = ccignore::parts(&p);
                    (p, parts)
                })
                .collect::<Vec<_>>(),
        );
        self.folders.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(key, v.clone());
        v
    }

    /// std::fs::canonicalize, each path once for these rules.
    fn canonical(&self, p: &Path) -> Option<PathBuf> {
        let mut c = self.canon.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        c.entry(p.to_path_buf()).or_insert_with(|| std::fs::canonicalize(p).ok()).clone()
    }

    /// The folders a rule's `/path` patterns start from (Claude Code's `rwa` and `g3n`): for the
    /// managed settings, the organization's other policy, the repository root's local settings,
    /// those --project-config-root names and the command line's, the folder Claude Code started
    /// in; else the folder holding its settings' `.claude`, that `.claude`, the settings file's
    /// own folder (Claude Code's for the user's settings: its folder, CLAUDE_CONFIG_DIR's too),
    /// and the other it names; each as given and as it really is (Claude Code's own for a
    /// project's settings is the folder it works in by its real path, which a folder reached
    /// through a link is not).
    fn settings_folders(&self, rule: &Rule, cwd: &Path) -> Vec<PathBuf> {
        let mut v = if rule.at_start {
            // (this folder and every one above it, when the one Claude Code started in is not
            // known)
            self.starts(cwd)
        } else {
            // (a --settings FILE's: that file's folder alone, as Claude Code takes it)
            let mut v = match &rule.also {
                Some(dir) => vec![dir.clone()],
                None => vec![rule.root.clone(), rule.root.join(".claude")],
            };
            v.extend(rule.file.parent().filter(|p| p.is_absolute()).map(Path::to_path_buf));
            v
        };
        let real: Vec<PathBuf> = v.iter().filter_map(|p| self.canonical(p)).collect();
        v.extend(real);
        dedup(v)
    }

    /// The working folders a rule's `./path` and `path` patterns start from: the folder Claude Code
    /// started in and this one (when that is not known: this one, every one above it and the
    /// settings file's, any of which it may be; Claude Code 2.1.332 starts the user's and the
    /// repository root's local rules from it too), and the others the settings and the command
    /// line add, each as given and as it really is.
    fn working_folders(&self, rule: &Rule, cwd: &Path) -> Vec<PathBuf> {
        let mut v = match &self.start {
            Some(_) => {
                let mut v = vec![cwd.to_path_buf()];
                v.extend(self.starts(cwd));
                v
            }
            None => {
                let mut v = self.above(cwd);
                if !rule.at_start {
                    v.push(rule.root.clone());
                }
                v
            }
        };
        let real: Vec<PathBuf> = v.iter().filter_map(|p| self.canonical(p)).collect();
        v.extend(real);
        v.extend(self.work.iter().cloned());
        dedup(v)
    }

    /// The folders Claude Code may have started in: the one known (its own process's), else this
    /// folder and every one above it; as given and as they really are.
    fn starts(&self, cwd: &Path) -> Vec<PathBuf> {
        match &self.start {
            Some(s) => [Some(s.clone()), self.canonical(s)].into_iter().flatten().collect(),
            None => self.above(cwd),
        }
    }

    /// This folder and every one above it, as given and as they really are.
    fn above(&self, cwd: &Path) -> Vec<PathBuf> {
        let real = self.canonical(cwd);
        cwd.ancestors().chain(real.iter().flat_map(|r| r.ancestors())).map(Path::to_path_buf).collect()
    }

    /// Whether the physical twin of a rule's pattern (`key`: which list, rule and pattern) from
    /// `folder` covers one of `names`; each twin found once.
    fn twin_covers(&self, key: (usize, usize, usize), pat: &Pattern, folder: &Path, names: &[(&PathBuf, ccignore::Parts)], cc: bool) -> bool {
        let root = ccignore::parts(Path::new("/"));
        let k = (key.0, key.1, key.2, folder.to_path_buf());
        if let Some(t) = self.twins.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&k) {
            return t.as_ref().is_some_and(|t| names.iter().any(|(_, p)| t.covers_parts(&root, p)));
        }
        // (a pattern only as fewer read its rule before, `Read( x )` as `Read(x)`, which Claude
        // Code does not read so: its twin as then, with no firmlink worked out)
        let t = pat.twin(folder, &|p| if cc { self.real_far(p) } else { real_far(p) });
        let hit = t.as_ref().is_some_and(|t| names.iter().any(|(_, p)| t.covers_parts(&root, p)));
        self.twins.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(k, t);
        hit
    }

    /// What the Bash rules say about running `argv` (as `fewer run` would, with no shell): a deny
    /// or ask rule fewer 1.2.14 held as it matched it (the command as written; one of the settings
    /// Claude Code reads also as Claude Code reads it, unescaped_spec), and one of the settings
    /// Claude Code reads as Claude Code matches it (cc_bash_covers): never a rule only fewer read
    /// before by 1.2.14's matcher alone, nor one Claude Code does not hold by Claude Code's.
    pub fn command(&self, argv: &[OsString]) -> Verdict {
        let parts = command_parts(argv);
        let covers = |spec: Option<&str>| parts.iter().any(|c| bash_covers(spec, c));
        let words: Vec<String> = argv.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        let lists = command_words(&words);
        let mut texts = parts.clone();
        for t in lists.iter().flat_map(|w| written(w)) {
            if !texts.contains(&t) {
                texts.push(t);
            }
        }
        let joined: Vec<String> = lists.iter().map(|w| unquoted(&w.join(" "))).collect();
        let home = crate::defaults::home_var().and_then(|h| h.into_string().ok());
        let cc = |r: &Rule| match ccignore::split_rule(&r.raw) {
            (tool, Some(c)) if tool == "Bash" => cc_bash_covers(&c, &texts, &joined, home.as_deref()),
            // (a bare rule whose name takes Bash, Bash(*) and Bash(): every command)
            (tool, None) => ccignore::names_tool(&tool, "Bash"),
            _ => false,
        };
        let hit = |r: &Rule| is_bash(r) && ((r.was && (covers(r.spec.as_deref()) || (r.cc && unescaped_spec(r).is_some_and(|s| covers(Some(&s)))))) || (r.cc && cc(r)));
        match (verdict(&self.deny, &self.ask, hit), &self.unseen) {
            (Verdict::Free, Some(why)) => Verdict::Unseen(why.clone()),
            (v, _) => v,
        }
    }

    /// The rules for a session in `cwd` with those its own command line gives as well (the
    /// settings of --settings, --allowedTools, --disallowedTools: web.rs), as Claude Code holds
    /// the session to them. (Its allow rules as before: none when fewer cannot hold to the whole
    /// command line.)
    pub fn load_session(cwd: &Path) -> Rules {
        let mut r = Rules::load(cwd);
        let (settings, allowed, disallowed) = crate::web::session_rules();
        let file = PathBuf::from("(Claude Code's command line)");
        // (the command line as read-ahead read it before (1.2.13), its rules matched as then;
        // Claude Code's own reading of it is session_line's, in `load`)
        let before = |mut x: Rule| {
            x.cc = false;
            x
        };
        for s in &settings {
            for (key, into) in [("deny", &mut r.deny), ("ask", &mut r.ask), ("allow", &mut r.allow)] {
                into.extend(list(s, key).iter().filter_map(|t| parse_rule(t, &file, cwd)).map(before));
            }
        }
        r.allow.extend(allowed.iter().filter_map(|t| parse_rule(t, &file, cwd)).map(before));
        r.deny.extend(disallowed.iter().filter_map(|t| parse_rule(t, &file, cwd)).map(before));
        r
    }

    /// Whether the rules let `argv` run with no question asked: a Bash allow rule covers the
    /// whole command, and no deny or ask rule matches it or a part of it (read-ahead runs only
    /// such a command, before Claude's reply: what Claude Code would run without asking).
    pub fn allows_command(&self, argv: &[OsString]) -> bool {
        if self.command(argv) != Verdict::Free {
            return false;
        }
        let Some(whole) = command_parts(argv).into_iter().next() else { return false };
        self.allow.iter().any(|r| r.tool == "Bash" && bash_matches(r.spec.as_deref(), &whole))
    }

    /// Where `p` really is (real_far), each path and each folder on its way found once for these
    /// rules (thousands of rules under the same folders); through a firmlink as Claude Code's
    /// realpath names it (a rule's physical twin).
    fn real_far(&self, p: &Path) -> PathBuf {
        if let Some(r) = self.found.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(p) {
            return r.clone();
        }
        let r = match crate::test::real(p) {
            Some(r) => firmlinked(&r).unwrap_or(r),
            None => match (p.parent(), p.file_name()) {
                (Some(dir), Some(name)) => self.real_far(dir).join(name),
                _ => p.to_path_buf(),
            },
        };
        self.found.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(p.to_path_buf(), r.clone());
        r
    }
}

/// A Bash rule for a deny or an ask: `Bash`, or a bare rule whose name takes Bash (`*`).
fn is_bash(r: &Rule) -> bool {
    r.tool == "Bash" || (r.spec.is_none() && ccignore::names_tool(&r.tool, "Bash"))
}

/// A Bash rule's command as Claude Code 2.1.332 reads it (`rr` @305061093, as a Read rule's:
/// ccignore::split_rule, `\(`, `\)` and `\\` there being `(`, `)` and `\`), when that is not the
/// command as written: under Bash(cat x\(1\).txt) Claude Code denies `cat 'x(1).txt'` (the third
/// check's finding 4).
fn unescaped_spec(r: &Rule) -> Option<String> {
    match ccignore::split_rule(&r.raw) {
        (tool, Some(c)) if tool == "Bash" && Some(c.as_str()) != r.spec.as_deref() => Some(c),
        _ => None,
    }
}

fn dedup(v: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for p in v {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Pattern segments with each run of `**` made one (`**/**` takes what `**` takes): the same
/// matches, without the old matcher's time growing with each `**`.
fn collapse_globstars<'a>(p: &[&'a str]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for &s in p {
        if !(s == "**" && out.last() == Some(&"**")) {
            out.push(s);
        }
    }
    out
}

fn verdict(deny: &[Rule], ask: &[Rule], hit: impl Fn(&Rule) -> bool) -> Verdict {
    if let Some(r) = deny.iter().find(|r| hit(r)) {
        return Verdict::Deny(r.text.clone(), r.file.clone());
    }
    if let Some(r) = ask.iter().find(|r| hit(r)) {
        return Verdict::Ask(r.text.clone(), r.file.clone());
    }
    Verdict::Free
}

/// A path with its `.` and `..` worked out (no file system).
fn normal(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Whether a Read rule's pattern covers `path` (absolute, normal), as fewer matched a rule before
/// (1.2.13): an allow rule's only matcher (`home`: the HOME variable's, as before), a deny or an
/// ask rule's besides Claude Code's (`home`: the rules' home folder, the HOME variable's unless
/// given).
fn old_matches(spec: Option<&str>, path: &Path, cwd: &Path, root: &Path, home: Option<&Path>) -> bool {
    let Some(s) = spec.map(str::trim) else { return true };
    if s.is_empty() || s == "*" || s == "**" {
        return true;
    }
    let (bases, pat, anchored): (Vec<PathBuf>, &str, bool) = if let Some(p) = s.strip_prefix("//") {
        (vec![PathBuf::from("/")], p, true)
    } else if let Some(p) = s.strip_prefix("~/") {
        match home {
            Some(h) => (vec![h.to_path_buf()], p, true),
            None => return true,
        }
    } else if let Some(p) = s.strip_prefix('/') {
        // (relative to the settings file: its project's root, or the folder holding it, as the
        // documentation can be read either way; both, refusing being the safe side)
        (vec![root.to_path_buf(), root.join(".claude")], p, true)
    } else if let Some(p) = s.strip_prefix("./") {
        (vec![cwd.to_path_buf(), root.to_path_buf()], p, true)
    } else {
        // (gitignore: a slash before the end anchors the pattern; with none it matches at any depth)
        let anchored = s.trim_end_matches('/').contains('/');
        (vec![cwd.to_path_buf(), root.to_path_buf()], s, anchored)
    };
    let pat = pat.trim_end_matches('/');
    if pat.is_empty() {
        return bases.iter().any(|b| path.starts_with(b));
    }
    let pat_segs: Vec<&str> = collapse_globstars(&pat.split('/').filter(|x| !x.is_empty()).collect::<Vec<_>>());
    bases.iter().any(|b| {
        let Ok(rel) = path.strip_prefix(b) else { return false };
        let segs: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        // (a rule that names a folder covers what is in it: every leading part of the path)
        (1..=segs.len()).any(|n| {
            let head: Vec<&str> = segs[..n].iter().map(String::as_str).collect();
            if anchored { segs_match(&pat_segs, &head) } else { (0..head.len()).any(|k| segs_match(&pat_segs, &head[k..])) }
        })
    })
}

/// Where a path really is, as far as it is there: its links worked out, the names that are not
/// there kept as written (Claude Code's physical twin of a rule's path).
fn real_far(p: &Path) -> PathBuf {
    if let Some(r) = crate::test::real(p) {
        return r;
    }
    match (p.parent(), p.file_name()) {
        (Some(dir), Some(name)) => real_far(dir).join(name),
        _ => p.to_path_buf(),
    }
}

/// (macOS) A path under one of the system's firmlinks as the system names it from `/`: the data
/// volume's /System/Volumes/Data/private/tmp/x is /private/tmp/x, as /usr/share/firmlinks pairs
/// them. That is what Claude Code's realpath gives for either (fcntl's F_GETPATH: the third check's
/// finding 3), where std::fs::canonicalize keeps the path it was given. None for any other path,
/// and on other systems. (With no list to read, every path there: refusing is the safe side.)
fn firmlinked(p: &Path) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let rest = p.strip_prefix("/System/Volumes/Data").ok()?;
        // (each line `/PATH<tab>PATH ON THE DATA VOLUME`)
        static LINKS: OnceLock<Option<Vec<(PathBuf, PathBuf)>>> = OnceLock::new();
        let links = LINKS.get_or_init(|| {
            let text = std::fs::read_to_string("/usr/share/firmlinks").ok()?;
            Some(text.lines().filter_map(|l| l.split_once('\t')).map(|(at, data)| (PathBuf::from(at.trim()), PathBuf::from(data.trim()))).filter(|(at, data)| at.is_absolute() && data.components().next().is_some()).collect())
        });
        match links {
            Some(l) => l.iter().find_map(|(at, data)| rest.strip_prefix(data).ok().map(|r| if r.as_os_str().is_empty() { at.clone() } else { at.join(r) })),
            None => rest.components().next().map(|_| Path::new("/").join(rest)),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = p;
        None
    }
}

/// The paths a link at the end of `p` leads to, link after link (a relative link from the folder
/// it really is in), as Claude Code spells a path it checks; at most 32.
fn hops(p: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut at = p.to_path_buf();
    while out.len() < 32 {
        let Ok(to) = std::fs::read_link(&at) else { break };
        let next = if to.is_absolute() { normal(&to) } else { normal(&at.parent().map(real_far).unwrap_or_default().join(&to)) };
        if next == at || out.contains(&next) {
            break;
        }
        out.push(next.clone());
        at = next;
    }
    out
}

/// Path segments against pattern segments: `**` takes any number of segments, the others match
/// one segment each (`*` and `?` within it). (Each pair of places worked out once: a pattern of
/// many `**` takes no longer than its length times the path's.)
fn segs_match(p: &[&str], t: &[&str]) -> bool {
    fn go(i: usize, j: usize, p: &[&str], t: &[&str], memo: &mut [u8]) -> bool {
        let at = i * (t.len() + 1) + j;
        if memo[at] != 0 {
            return memo[at] == 1;
        }
        let r = match p.get(i) {
            None => j == t.len(),
            Some(&"**") => (j..=t.len()).any(|k| go(i + 1, k, p, t, memo)),
            Some(first) => j < t.len() && glob(first.as_bytes(), t[j].as_bytes(), true) && go(i + 1, j + 1, p, t, memo),
        };
        memo[at] = if r { 1 } else { 2 };
        r
    }
    let mut memo = vec![0u8; (p.len() + 1) * (t.len() + 1)];
    go(0, 0, p, t, &mut memo)
}

/// A text against a pattern whose `*` stands for any text (with `one_segment`, never a '/') and
/// `?` for one character.
fn glob(p: &[u8], t: &[u8], one_segment: bool) -> bool {
    let (mut i, mut j, mut star, mut mark) = (0usize, 0usize, None::<usize>, 0usize);
    while j < t.len() {
        if i < p.len() && (p[i] == t[j] || (p[i] == b'?' && !(one_segment && t[j] == b'/'))) && p[i] != b'*' {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == b'*' {
            star = Some(i);
            mark = j;
            i += 1;
        } else if let Some(si) = star
            && !(one_segment && t[mark] == b'/')
        {
            i = si + 1;
            mark += 1;
            j = mark;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|&c| c == b'*')
}

/// Whether a Bash rule's pattern covers one simple command.
fn bash_matches(spec: Option<&str>, cmd: &str) -> bool {
    let Some(s) = spec.map(str::trim) else { return true };
    let cmd = cmd.trim();
    if s.is_empty() || s == "*" {
        return true;
    }
    // (the legacy `cmd:*` and `cmd *`: the command itself, or it with more words)
    let prefix = s.strip_suffix(":*").or_else(|| s.strip_suffix(" *"));
    if let Some(p) = prefix
        && !p.contains('*')
    {
        let p = p.trim_end();
        return cmd == p || cmd.starts_with(&format!("{p} "));
    }
    if s.contains('*') {
        let flat = s.replace(":*", " *");
        // (`x *` at the end also takes x alone)
        if let Some(head) = flat.strip_suffix(" *")
            && glob(head.as_bytes(), cmd.as_bytes(), false)
        {
            return true;
        }
        return glob(flat.as_bytes(), cmd.as_bytes(), false);
    }
    cmd == s
}

/// Whether a deny or an ask rule's pattern covers one simple command: as bash_matches, and a
/// prefix or a wildcard rule the command `xargs` runs too (`xargs P`, Claude Code's `one`).
fn bash_covers(spec: Option<&str>, cmd: &str) -> bool {
    if bash_matches(spec, cmd) {
        return true;
    }
    let (Some(s), Some(rest)) = (spec.map(str::trim), cmd.trim().strip_prefix("xargs ")) else { return false };
    s.contains('*') && bash_matches(spec, rest)
}

/// A Bash rule's command as Claude Code 2.1.332 takes it (`$yt`): `P:*` (P on one line) the prefix
/// P, a command with a `*` that no odd run of `\` escapes a wildcard, any other the exact command.
#[derive(Debug, PartialEq)]
enum CcBash<'a> {
    Prefix(&'a str),
    Wildcard(&'a str),
    Exact(&'a str),
}

fn cc_bash_kind(c: &str) -> CcBash<'_> {
    if let Some(p) = c.strip_suffix(":*") {
        return if p.is_empty() || p.contains(['\n', '\r', '\u{2028}', '\u{2029}']) { CcBash::Exact(c) } else { CcBash::Prefix(p) };
    }
    let b = c.as_bytes();
    let free = |i: usize| b[..i].iter().rev().take_while(|&&x| x == b'\\').count() % 2 == 0;
    if (0..b.len()).any(|i| b[i] == b'*' && free(i)) { CcBash::Wildcard(c) } else { CcBash::Exact(c) }
}

/// A command's text with each run of blanks as one space, as Claude Code matches a rule (`DXt`:
/// two spaces or tabs or more, or one tab, as a space).
fn one_blank(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut blank = false;
    for c in s.chars() {
        if c == ' ' || c == '\t' {
            if !blank {
                out.push(' ');
            }
            blank = true;
        } else {
            out.push(c);
            blank = false;
        }
    }
    out
}

/// Whether a wildcard pattern of a Bash rule covers a command's text, as Claude Code 2.1.332 matches
/// them (`iX` @306212529, as its Bash deny and ask rules call it: `dSe`, the letter case kept): the
/// pattern's blanks at its ends taken off, each run of blanks in either as one space; `\*` and
/// `\\` a star and a backslash themselves, another `*` any text; `/**/` (and `/**/**/`) a slash,
/// or any text between two (`Td`: `cat ./**/m.txt` covers `cat ./m.txt`); `P *` at the end P alone
/// too; the pattern from the text's start to its end.
fn cc_wildcard(pattern: &str, text: &str) -> bool {
    if pattern.contains('\0') || !may_start(pattern, text) {
        return false;
    }
    let p = one_blank(pattern.trim_matches(json::js_space));
    let t = one_blank(text);
    // (each character of the pattern: as it is, a character `\` escaped, or a star)
    #[derive(Clone, Copy, PartialEq)]
    enum Tok {
        Ch(char),
        Escaped(char),
        Star,
    }
    let cs: Vec<char> = p.chars().collect();
    let mut toks: Vec<Tok> = Vec::with_capacity(cs.len());
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\\' && matches!(cs.get(i + 1), Some('*' | '\\')) {
            toks.push(Tok::Escaped(cs[i + 1]));
            i += 2;
            continue;
        }
        toks.push(if cs[i] == '*' { Tok::Star } else { Tok::Ch(cs[i]) });
        i += 1;
    }
    // (apart at each `/**/`, `/**/**/`..., each piece but the first starting with its `/` and each
    // but the last ending with its own; then apart at each star: its parts in turn, the first part
    // of a piece but the first allowed to start on the last `/` of the part before)
    let mut pieces: Vec<&[Tok]> = Vec::new();
    let (mut from, mut k) = (0, 0);
    while k < toks.len() {
        let mut end = k + 1;
        if toks[k] == Tok::Ch('/') {
            while toks.get(end..end + 3) == Some(&[Tok::Star, Tok::Star, Tok::Ch('/')]) {
                end += 3;
            }
        }
        if end > k + 1 {
            pieces.push(&toks[from..k]);
            from = end;
        }
        k = end;
    }
    pieces.push(&toks[from..]);
    let mut parts: Vec<(String, usize)> = Vec::new();
    for (n, piece) in pieces.iter().enumerate() {
        let mut cur = if n > 0 { "/".to_string() } else { String::new() };
        let mut first = true;
        for tok in piece.iter() {
            match tok {
                Tok::Star => {
                    parts.push((std::mem::take(&mut cur), usize::from(n > 0 && first)));
                    first = false;
                }
                Tok::Ch(c) | Tok::Escaped(c) => cur.push(*c),
            }
        }
        if n + 1 < pieces.len() {
            cur.push('/');
        }
        parts.push((cur, usize::from(n > 0 && first)));
    }
    // (`P *`: P then a space or the end)
    let either = parts.len() == 2 && parts[1].0.is_empty() && parts[0].0.ends_with(' ');
    let mut at = 0usize;
    for (n, (part, overlap)) in parts.iter().enumerate() {
        let last = n + 1 == parts.len();
        if n == 0 {
            if either {
                let head = &part[..part.len() - 1];
                if !t.starts_with(head) {
                    return false;
                }
                at = if t[head.len()..].starts_with(' ') {
                    head.len() + 1
                } else if t.len() == head.len() {
                    head.len()
                } else {
                    return false;
                };
            } else {
                if !t.starts_with(part.as_str()) || (last && t.len() != part.len()) {
                    return false;
                }
                at = part.len();
            }
            continue;
        }
        let from = at.saturating_sub(*overlap);
        if last {
            if !t.ends_with(part.as_str()) || t.len() - part.len() < from {
                return false;
            }
            at = t.len();
        } else {
            match t.get(from..).and_then(|rest| rest.find(part.as_str())) {
                Some(p) => at = from + p + part.len(),
                None => return false,
            }
        }
    }
    true
}

/// Whether a text can start as cc_wildcard's pattern must: the pattern's characters before its first
/// `*` or `\` (its blanks at its ends out, each run of blanks in it and in the text as one; before a
/// last ` *` the text may end), with nothing made: the quick test before the whole one, which
/// thousands of rules ask of each text of a command.
fn may_start(pattern: &str, text: &str) -> bool {
    let blank = |c: &char| *c == ' ' || *c == '\t';
    let (mut p, mut t) = (pattern.trim_matches(json::js_space).chars().peekable(), text.chars().peekable());
    while let Some(c) = p.next() {
        if c == '*' || c == '\\' {
            return true;
        }
        if blank(&c) {
            while p.next_if(blank).is_some() {}
            if p.peek() == Some(&'*') && t.peek().is_none() {
                return true;
            }
            if t.next_if(blank).is_none() {
                return false;
            }
            while t.next_if(blank).is_some() {}
        } else if t.next() != Some(c) {
            return false;
        }
    }
    true
}

/// Whether a Bash rule's command, taken as Claude Code takes it (cc_bash_kind), covers one text of
/// a command as its deny and ask rules check one (`one` @319817390): the exact command that text;
/// a prefix that text, or it and a space, or `xargs ` and that, each run of blanks as one space; a
/// wildcard pattern that text, or `xargs ` and it (cc_wildcard).
fn cc_bash_text(kind: &CcBash, text: &str) -> bool {
    match *kind {
        CcBash::Exact(c) => c == text,
        CcBash::Prefix(p) => {
            // (quick, with nothing made: the text starts as the prefix does, or with xargs)
            let first = |s: &str| s.chars().next().map(|c| if c == '\t' { ' ' } else { c });
            if first(text) != first(p) && !text.starts_with("xargs") {
                return false;
            }
            let (h, p) = (one_blank(text), one_blank(p));
            let at = |x: &str| h == x || h.strip_prefix(x).is_some_and(|r| r.starts_with(' '));
            at(&p) || at(&format!("xargs {p}"))
        }
        CcBash::Wildcard(w) => cc_wildcard(w, text) || (text.starts_with("xargs") && cc_wildcard(&format!("xargs {w}"), text)),
    }
}

/// Whether a Bash deny or ask rule whose command Claude Code 2.1.332 reads as `content`
/// (ccignore::split_rule) covers a command (fewer run's words), as Claude Code checks the command
/// as written: `texts` are the command's texts (command_parts, and each of its simple commands
/// written out with `\` and with double quotes: written), `joined` each of its simple commands'
/// words (command_words) joined by spaces, their quotes and `\` taken out (unquoted). Claude Code
/// matches the text as written, which fewer does not see: a rule also covers the words a shell
/// reads from every text it covers (word_patterns), so that under Bash(cat \*), which Claude Code
/// reads as the command `cat \*`, `cat '*'` is refused too, and under Bash(cat  m.txt) `cat m.txt`
/// (measured against Claude Code 2.1.332: it denies `cat \*` and `cat  m.txt`, and runs `cat '*'`
/// and `cat m.txt`; their words are the same); and under Bash(nohup "cat" *) `nohup cat ./x`, under
/// Bash(cat m.tx?) `cat m.txt`, under Bash(cat $PWD/m.txt) `cat` and that file, the words the shell
/// makes of the texts Claude Code denies (the second check of this work's finding 3).
fn cc_bash_covers(content: &str, texts: &[String], joined: &[String], home: Option<&str>) -> bool {
    let kind = cc_bash_kind(content);
    if texts.iter().any(|t| cc_bash_text(&kind, t)) {
        return true;
    }
    let pats = word_patterns(&kind, home, &shell_var);
    joined.iter().any(|w| pats.iter().any(|p| cc_wildcard(p, w)))
}

/// A variable as the shell that runs fewer has it: this process's own (a shell gives its exported
/// variables to the command it runs), PWD this folder when it gives none.
fn shell_var(name: &str) -> Option<String> {
    std::env::var(name).ok().or_else(|| if name == "PWD" { std::env::current_dir().ok()?.into_os_string().into_string().ok() } else { None })
}

/// A command's words joined by spaces, their quotes and `\` taken out, as word_patterns' patterns
/// take them: how the shell quoted them, which fewer does not see, then counts for nothing.
fn unquoted(text: &str) -> String {
    text.chars().filter(|c| !matches!(c, '\'' | '"' | '\\')).collect()
}

/// The patterns (cc_wildcard's, `*` any text) of the words a shell reads from each text a Bash
/// rule's command covers (cc_bash_kind, as cc_bash_text), joined by spaces, their quotes and `\`
/// taken out (unquoted): an exact command's; a prefix's alone, and with a blank and more after it,
/// and these after `xargs `; a wildcard pattern's, each `*` any text, and after `xargs `. None from
/// a text that is no plain command (shell_pieces), nor from an exact command or a prefix with
/// blanks at its ends: Claude Code matches a command with its own taken off (`one`: `trim`), so
/// such a rule covers none (Bash(git status :*) not `git status`, the second check of this work's
/// finding 4).
fn word_patterns(kind: &CcBash, home: Option<&str>, var: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let known = |s: &str| s.chars().map(Some).collect::<Vec<Option<char>>>();
    if let CcBash::Exact(s) | CcBash::Prefix(s) = *kind
        && (s.starts_with(json::js_space) || s.ends_with(json::js_space))
    {
        return Vec::new();
    }
    let (texts, xargs) = match *kind {
        CcBash::Exact(c) => (vec![known(c)], false),
        CcBash::Prefix(p) => (vec![known(p), known(p).into_iter().chain([Some(' '), None]).collect()], true),
        CcBash::Wildcard(w) => {
            // (as cc_wildcard takes the pattern: its blanks at its ends out, each run as one; `P *`
            // P alone too)
            let t = wildcard_text(&one_blank(w.trim_matches(json::js_space)));
            let alone = (t.iter().filter(|c| c.is_none()).count() == 1 && t.ends_with(&[Some(' '), None])).then(|| t[..t.len() - 2].to_vec());
            ([t].into_iter().chain(alone).collect(), true)
        }
    };
    let mut out: Vec<String> = Vec::new();
    for t in &texts {
        let Some(pieces) = shell_pieces(t, home, var) else { continue };
        let mut p = String::new();
        for piece in pieces {
            match piece {
                Sh::Ch('\'' | '"' | '\\') => {}
                Sh::Ch('*') => p.push_str("\\*"),
                Sh::Ch(c) => p.push(c),
                Sh::Blank => p.push(' '),
                Sh::Any => p.push('*'),
            }
        }
        if xargs {
            out.push(format!("xargs {p}"));
        }
        out.push(p);
    }
    out
}

/// The texts a wildcard pattern of a Bash rule covers (cc_wildcard), as shell_pieces reads one:
/// `\*` and `\\` a star and a backslash, another `*` any text (None).
fn wildcard_text(w: &str) -> Vec<Option<char>> {
    let cs: Vec<char> = w.chars().collect();
    let mut out = Vec::with_capacity(cs.len());
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\\' && matches!(cs.get(i + 1), Some('*' | '\\')) {
            out.push(Some(cs[i + 1]));
            i += 2;
            continue;
        }
        out.push(if cs[i] == '*' { None } else { Some(cs[i]) });
        i += 1;
    }
    out
}

/// What a shell reads from a command's text (shell_pieces): a character of a word, a blank between
/// words, or any text.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sh {
    Ch(char),
    Blank,
    Any,
}

/// A command's text (its characters; None for any text, a wildcard rule's `*`) as a shell reads it
/// into words: quotes and `\` taken off, `~` or `~/` that starts a word the home folder (`home`),
/// `$NAME` and `${NAME}` the variable's value (`var`; apart at its blanks outside double quotes),
/// and any text where fewer cannot tell what the shell makes: another expansion (`$(...)`,
/// `` `...` ``, `$1`, a variable `var` has not), file names (`*`, `?`, `[...]`), braces (`{a,b}`,
/// `{1..3}`), and after any text, where a quote may be open or not, each of these, every quote and
/// `\` taken out. None when the text is no plain command: an operator or a parenthesis outside
/// quotes (`fewer run` runs one plain command), or a quote or a `\` left open at its end.
fn shell_pieces(text: &[Option<char>], home: Option<&str>, var: &dyn Fn(&str) -> Option<String>) -> Option<Vec<Sh>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Q {
        Plain,
        Single,
        Double,
        Unknown,
    }
    let mut out: Vec<Sh> = Vec::new();
    let (mut q, mut i, mut fresh) = (Q::Plain, 0usize, true);
    while i < text.len() {
        let Some(c) = text[i] else {
            out.push(Sh::Any);
            (q, i, fresh) = (Q::Unknown, i + 1, false);
            continue;
        };
        // (whether c starts a word: `~` and `#` there)
        let at_start = std::mem::replace(&mut fresh, false);
        let next = text.get(i + 1).copied();
        match (q, c) {
            (Q::Single, '\'') | (Q::Double, '"') => q = Q::Plain,
            (Q::Single, _) => out.push(Sh::Ch(c)),
            (Q::Double | Q::Plain, '\\') => match next {
                // (a line continued)
                Some(Some('\n')) => {
                    fresh = at_start;
                    i += 1;
                }
                Some(Some(x)) if q == Q::Plain || matches!(x, '$' | '`' | '"' | '\\') => {
                    out.push(Sh::Ch(x));
                    i += 1;
                }
                Some(Some(_)) => out.push(Sh::Ch('\\')),
                Some(None) => {}
                None => return None,
            },
            (Q::Double | Q::Plain | Q::Unknown, '$' | '`') => {
                let (e, after) = expansion(text, i, q == Q::Double);
                match e {
                    _ if q == Q::Unknown => out.push(Sh::Any),
                    // (a value in double quotes as it is; else apart at its blanks, and file names
                    // when it holds a pattern of them)
                    Exp::Var(name) => match var(&name) {
                        Some(v) if q == Q::Double => out.extend(v.chars().map(Sh::Ch)),
                        Some(v) if !v.contains(['*', '?', '[']) => out.extend(v.chars().map(|c| if matches!(c, ' ' | '\t' | '\n') { Sh::Blank } else { Sh::Ch(c) })),
                        _ => out.push(Sh::Any),
                    },
                    Exp::Any => out.push(Sh::Any),
                    Exp::Lost => {
                        out.push(Sh::Any);
                        q = Q::Unknown;
                    }
                    Exp::Dollar => out.push(Sh::Ch('$')),
                    Exp::Nothing => {}
                    Exp::Open => return None,
                }
                i = after;
                continue;
            }
            (Q::Double, _) => out.push(Sh::Ch(c)),
            (Q::Plain, ' ' | '\t') | (Q::Unknown, ' ' | '\t') => {
                if out.last() != Some(&Sh::Blank) {
                    out.push(Sh::Blank);
                }
                fresh = q == Q::Plain;
            }
            (Q::Plain, '\'') => q = Q::Single,
            (Q::Plain, '"') => q = Q::Double,
            (Q::Plain, '*' | '?') => out.push(Sh::Any),
            (Q::Plain, '[' | '{') => match group(text, i) {
                Group::Whole(end) => {
                    out.push(Sh::Any);
                    i = end;
                }
                Group::Unsure => {
                    out.push(Sh::Any);
                    q = Q::Unknown;
                }
                Group::Not => out.push(Sh::Ch(c)),
            },
            (Q::Plain, '~') if at_start => match (next, home) {
                (None | Some(Some('/' | ' ' | '\t')), Some(h)) => out.extend(h.chars().map(Sh::Ch)),
                _ => {
                    // (`~user`, `~+`: a folder fewer does not know, the name with it)
                    out.push(Sh::Any);
                    while let Some(Some(x)) = text.get(i + 1)
                        && !matches!(x, '/' | ' ' | '\t' | '\'' | '"' | '\\')
                    {
                        i += 1;
                    }
                }
            },
            (Q::Plain, '#') if at_start => break,
            (Q::Plain, '|' | '&' | ';' | '<' | '>' | '(' | ')' | '\n') => return None,
            (Q::Plain, _) => out.push(Sh::Ch(c)),
            // (after any text: what may be quoted or not)
            (Q::Unknown, '\'' | '"' | '\\') => {}
            (Q::Unknown, '*' | '?' | '[' | ']' | '{' | '}' | ',' | '~') => {
                if out.last() != Some(&Sh::Any) {
                    out.push(Sh::Any);
                }
                while c == '~'
                    && let Some(Some(x)) = text.get(i + 1)
                    && !matches!(x, '/' | ' ' | '\t' | '\'' | '"' | '\\')
                {
                    i += 1;
                }
            }
            (Q::Unknown, '#') => {
                out.push(Sh::Any);
                break;
            }
            (Q::Unknown, _) => out.push(Sh::Ch(c)),
        }
        i += 1;
    }
    (!matches!(q, Q::Single | Q::Double)).then_some(out)
}

/// An expansion of a shell at a `$` or a `` ` `` (shell_pieces).
enum Exp {
    /// a variable's value: `$NAME`, `${NAME}`
    Var(String),
    /// text fewer cannot know: `$(...)`, `$((...))`, `` `...` ``, `${X:-y}`, `$1`, `$'...'`
    Any,
    /// the same, up to where any text starts (a quote may be open or not after it)
    Lost,
    /// the `$` itself
    Dollar,
    /// nothing: the `$` of `$"..."`, whose double quotes are read after it
    Nothing,
    /// the text ends inside it: no plain command
    Open,
}

/// The expansion at `text[i]` (a `$` or a `` ` ``, `quoted` inside double quotes): what it gives,
/// and where what follows it starts.
fn expansion(text: &[Option<char>], i: usize, quoted: bool) -> (Exp, usize) {
    // (the first `close` from `from`, a `\` escaping the character after it: Err(Some(any text's
    // index)) when any text comes first, Err(None) when the end does)
    let find = |from: usize, close: char| -> Result<usize, Option<usize>> {
        let mut k = from;
        while k < text.len() {
            match text[k] {
                None => return Err(Some(k)),
                Some('\\') if text.get(k + 1) == Some(&None) => return Err(Some(k + 1)),
                Some('\\') => k += 2,
                Some(x) if x == close => return Ok(k),
                Some(_) => k += 1,
            }
        }
        Err(None)
    };
    let end = |r: Result<usize, Option<usize>>| match r {
        Ok(k) => (Exp::Any, k + 1),
        Err(Some(k)) => (Exp::Lost, k),
        Err(None) => (Exp::Open, text.len()),
    };
    if text[i] == Some('`') {
        return end(find(i + 1, '`'));
    }
    let name_char = |c: char| c.is_ascii_alphanumeric() || c == '_';
    match text.get(i + 1).copied() {
        None => (Exp::Dollar, i + 1),
        Some(None) => (Exp::Any, i + 1),
        Some(Some('{')) => match find(i + 2, '}') {
            Ok(k) => {
                let name: String = text[i + 2..k].iter().flatten().collect();
                let simple = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && name.chars().all(name_char);
                (if simple { Exp::Var(name) } else { Exp::Any }, k + 1)
            }
            r => end(r),
        },
        Some(Some('(')) => {
            // (to the `)` that closes it)
            let (mut depth, mut k) = (0usize, i + 1);
            loop {
                match text.get(k).copied() {
                    None => return (Exp::Open, text.len()),
                    Some(None) => return (Exp::Lost, k),
                    Some(Some('\\')) => k += 1,
                    Some(Some('(')) => depth += 1,
                    Some(Some(')')) => {
                        depth -= 1;
                        if depth == 0 {
                            return (Exp::Any, k + 1);
                        }
                    }
                    Some(Some(_)) => {}
                }
                k += 1;
            }
        }
        Some(Some('\'')) if !quoted => end(find(i + 2, '\'')),
        Some(Some('"')) if !quoted => (Exp::Nothing, i + 1),
        Some(Some(c)) if c.is_ascii_alphabetic() || c == '_' => {
            let mut k = i + 1;
            while text.get(k).copied().flatten().is_some_and(name_char) {
                k += 1;
            }
            // (a name that any text may go on)
            if text.get(k) == Some(&None) { (Exp::Any, k) } else { (Exp::Var(text[i + 1..k].iter().flatten().collect()), k) }
        }
        Some(Some(c)) if c.is_ascii_digit() || "@*#?-$!".contains(c) => (Exp::Any, i + 2),
        Some(Some(_)) => (Exp::Dollar, i + 1),
    }
}

/// A `[...]` or `{...}` at `text[i]` (shell_pieces): Whole (its last character's index) when the
/// shell may make file names or words of it (a `{...}` with a comma or `..` in it), Unsure when
/// fewer cannot tell (any text, a quote, `\` or an expansion inside), Not when it is itself.
enum Group {
    Whole(usize),
    Unsure,
    Not,
}

fn group(text: &[Option<char>], i: usize) -> Group {
    let open = text[i];
    let close = if open == Some('[') { ']' } else { '}' };
    let (mut depth, mut list) = (0usize, false);
    for k in i..text.len() {
        match text[k] {
            None | Some('\'' | '"' | '\\' | '$' | '`') => return Group::Unsure,
            Some(' ' | '\t' | '\n' | '|' | '&' | ';' | '<' | '>' | '(' | ')') => return Group::Not,
            x if x == open => depth += 1,
            Some(x) if x == close => {
                depth -= 1;
                if depth == 0 {
                    return if close == ']' || list { Group::Whole(k) } else { Group::Not };
                }
            }
            Some(',') if depth == 1 => list = true,
            Some('.') if depth == 1 && text.get(k + 1) == Some(&Some('.')) => list = true,
            Some(_) => {}
        }
    }
    Group::Not
}

/// A command's words written out the two other usual ways a shell reads them back (join's quotes
/// are the first): each character the shell would take apart after a `\`, and each word that needs
/// it in double quotes.
fn written(w: &[String]) -> [String; 2] {
    let special = |c: char| c.is_whitespace() || "'\"\\$`|&;<>()*?[]{}!#~".contains(c);
    let escaped = w.iter().map(|x| if x.is_empty() { "''".to_string() } else { x.chars().flat_map(|c| if special(c) { vec!['\\', c] } else { vec![c] }).collect() }).collect::<Vec<String>>().join(" ");
    let quoted = w
        .iter()
        .map(|x| if x.is_empty() || x.chars().any(special) { format!("\"{}\"", x.chars().flat_map(|c| if "\"\\$`".contains(c) { vec!['\\', c] } else { vec![c] }).collect::<String>()) } else { x.clone() })
        .collect::<Vec<String>>()
        .join(" ");
    [escaped, quoted]
}

/// Claude Code 2.1.332's wrappers (`Iqs` @319813300, read by `gdt`): a program that runs the
/// command after its options, each with its options that take a value.
const WRAPPERS: &[(&str, &[&str])] = &[
    ("env", &["-u", "-C", "--unset", "--chdir"]),
    ("sudo", &["-u", "-g", "-U", "-C", "-D", "-h", "-p", "-r", "-R", "-t", "-T", "--user", "--group", "--other-user", "--close-from", "--chdir", "--host", "--prompt", "--role", "--chroot", "--type", "--command-timeout", "-a", "--auth-type"]),
    ("doas", &["-a", "-u", "-C"]),
    ("pkexec", &["--user"]),
    ("watch", &["-n", "--interval", "--equexit"]),
    ("ionice", &["-c", "-n", "-p", "-P", "-u", "--class", "--classdata", "--pid", "--pgid", "--uid"]),
    ("setsid", &[]),
    ("taskset", &["-c", "--cpu-list"]),
    ("chrt", &["-p", "--pid", "-T", "-P", "-D", "--sched-runtime", "--sched-period", "--sched-deadline"]),
    (
        "strace",
        &["-e", "-o", "-p", "-s", "-E", "-P", "-S", "-a", "-b", "-I", "-u", "-X", "-O", "-U", "--output", "--trace", "--expr", "--attach", "--string-limit", "--env", "--trace-path", "--columns", "--user", "--interruptible", "--detach-on", "--const-print-style", "--summary-sort-by", "--summary-syscall-overhead", "--summary-columns"],
    ),
    ("ltrace", &["-a", "-A", "-e", "-l", "-n", "-o", "-p", "-s", "-u", "-x", "-D", "-F", "--align", "--config", "--debug", "--indent", "--library", "--output", "--string-max", "-w", "--where"]),
    ("flock", &["-w", "-E", "--timeout", "--wait", "--conflict-exit-code"]),
    ("script", &["-E", "-T", "-m", "-o", "-O", "-B", "-I", "--echo", "--log-timing", "--logging-format", "--output-limit", "--log-out", "--log-io", "--log-in"]),
    ("unshare", &["-R", "-w", "-S", "-G", "--setuid", "--setgid", "--root", "--wd", "--propagation", "--setgroups", "--monotonic", "--boottime"]),
    ("nsenter", &["-t", "-S", "-G", "--target", "--setuid", "--setgid"]),
    ("sandbox-exec", &["-f", "-n", "-p", "-D"]),
    ("exec", &["-a"]),
    ("command", &[]),
    ("builtin", &[]),
    ("noglob", &[]),
    ("nocorrect", &[]),
];

/// Their options whose value is the command itself, read apart at spaces (`Dqs`).
const SPLIT: &[(&str, &[&str])] = &[("env", &["-S", "--split-string"]), ("flock", &["-c", "--command"]), ("script", &["-c", "--command"])];

/// A program's name as Claude Code matches a rule to it (`GM`): its folders and `.exe` left out.
fn program(w: &str) -> &str {
    let base = w.rsplit(['/', '\\']).next().unwrap_or(w);
    match base.len().checked_sub(4).and_then(|n| base.get(n..).filter(|e| e.eq_ignore_ascii_case(".exe")).map(|_| n)) {
        Some(n) => &base[..n],
        None => base,
    }
}

/// NAME=value (`hdo`).
fn assignment(w: &str) -> bool {
    let name = w.split('=').next().unwrap_or("");
    let name = name.strip_suffix('+').unwrap_or(name);
    w.contains('=') && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Where timeout's duration is, after its options (`qIt`), when it is one (`bDt`).
fn timeout_duration(w: &[String]) -> Option<usize> {
    let value = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b));
    let mut n = 1;
    while n < w.len() {
        let (r, next) = (w[n].as_str(), w.get(n + 1).map(String::as_str));
        if ["--foreground", "--preserve-status", "--verbose", "-v"].contains(&r) || r.strip_prefix("--kill-after=").or_else(|| r.strip_prefix("--signal=")).is_some_and(value) {
            n += 1;
        } else if ["--kill-after", "--signal", "-k", "-s"].contains(&r) && next.is_some_and(value) {
            n += 2;
        } else if r == "--" {
            n += 1;
            break;
        } else if r.starts_with("--") {
            return None;
        } else if (r.starts_with("-k") || r.starts_with("-s")) && value(&r[2..]) {
            n += 1;
        } else if r.starts_with('-') {
            return None;
        } else {
            break;
        }
    }
    // (digits, a fraction, a unit: `^\d+(?:\.\d+)?[smhd]?$`)
    let d = w.get(n)?;
    let whole = d.strip_suffix(['s', 'm', 'h', 'd']).unwrap_or(d);
    let (int, frac) = whole.split_once('.').unwrap_or((whole, "0"));
    let num = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    (num(int) && num(frac)).then_some(n)
}

/// One of Claude Code's wrappers read off the head of `w` (`gdt`, `wide` its second reading):
/// the command it runs, None when it runs none that can be told.
fn wrapped(w: &[String], g: &str, opts: &[&str], wide: bool) -> Option<Vec<String>> {
    let split = SPLIT.iter().find(|(n, _)| *n == g).map(|(_, s)| *s);
    // (the first word that is no option, of chrt, taskset, flock and script: theirs, `Lqs`)
    let positional = |x: &str| match g {
        "chrt" => !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()),
        "taskset" => {
            let h = x.strip_prefix("0x").or_else(|| x.strip_prefix("0X"));
            h.map_or(!x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()), |h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()))
        }
        _ => true,
    };
    let has_positional = matches!(g, "chrt" | "taskset" | "flock" | "script");
    let (mut a, mut z) = (1, false);
    while a < w.len() {
        let y = w[a].as_str();
        if y == "--" {
            a += 1;
            if !z && has_positional && a + 1 < w.len() && positional(&w[a]) {
                z = true;
                a += 1;
                continue;
            }
            break;
        }
        if let Some(sp) = split {
            let value = if sp.contains(&y) && a + 1 < w.len() {
                Some((w[a + 1].trim(), 2))
            } else if let Some((_, v)) = y.split_once('=').filter(|(k, _)| sp.contains(k)) {
                Some((v.trim(), 1))
            } else {
                y.get(..2).filter(|p| y.len() > 2 && y.as_bytes()[1] != b'-' && sp.contains(p)).map(|p| (y[p.len()..].trim(), 1))
            };
            if let Some((v, n)) = value {
                if !v.is_empty() {
                    return Some(v.split_whitespace().map(str::to_string).collect());
                }
                a += n;
                continue;
            }
        }
        if y.starts_with('-') && (y != "-" || !has_positional) {
            // (`command -v x` runs nothing)
            if g == "command" && y.len() > 1 && y[1..].bytes().all(|b| b"pvV".contains(&b)) && y.contains(['v', 'V']) {
                return None;
            }
            let last = |c: char| opts.contains(&format!("-{c}").as_str());
            let takes = opts.contains(&y) || (wide && y.len() > 1 && y[1..].bytes().all(|b| b.is_ascii_alphabetic()) && y[1..].chars().position(last) == Some(y.len() - 2));
            a += if takes && a + 1 < w.len() { 2 } else { 1 };
            continue;
        }
        let set = if wide { (g == "env" || (g == "sudo" && !y.starts_with('/'))) && y.contains('=') } else { g == "env" && assignment(y) };
        if set {
            a += 1;
            continue;
        }
        if !z && has_positional && positional(y) && a + 1 < w.len() {
            z = true;
            a += 1;
            continue;
        }
        break;
    }
    (a < w.len()).then(|| w[a..].to_vec())
}

/// Whether Claude Code takes the wrapper at the head of `w` off before it matches a program by its
/// name alone (`gdt` @319815111, both readings, with `Mqs` @319812075): time and nohup (not
/// before an option), timeout with its duration, nice -n N, and the WRAPPERS when a command
/// follows. Measured against Claude Code 2.1.332: under Bash(nohup:*) and Bash(time:*) it runs
/// `/usr/bin/nohup cat ok.txt` and `/usr/bin/time cat ok.txt`, under Bash(nice:*) it denies
/// `/usr/bin/nice cat ok.txt`.
fn taken_off(w: &[String]) -> bool {
    let Some(first) = w.first() else { return false };
    let name = program(first);
    match name {
        "time" | "nohup" => {
            let g = if name == "time" && w.get(1).is_some_and(|x| x == "-p") { 2 } else { 1 };
            !w.get(g).is_some_and(|x| x.starts_with('-') && x != "--")
        }
        "timeout" => timeout_duration(w).is_some(),
        "nice" => {
            let int = |s: &str| {
                let d = s.strip_prefix('-').unwrap_or(s);
                !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
            };
            w.get(1).is_some_and(|x| x == "-n") && w.get(2).is_some_and(|x| int(x))
        }
        _ => WRAPPERS.iter().find(|(n, _)| *n == name).is_some_and(|(n, opts)| [false, true].iter().all(|&wide| wrapped(w, n, opts, wide).is_some())),
    }
}

/// The commands a wrapper at the head of `w` runs, as Claude Code reads them (`gdt` both ways,
/// `Mqs` and `zR` @319810159: a NAME=value first, time, nohup, timeout, nice, stdbuf, and the
/// WRAPPERS): none when it starts with none.
fn unwrapped(w: &[String]) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let Some(first) = w.first() else { return out };
    let at = |k: usize| w.get(k).map(String::as_str);
    let rest = |k: usize| (k < w.len()).then(|| w[k..].to_vec());
    let int = |s: &str| {
        let d = s.strip_prefix('-').unwrap_or(s);
        !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
    };
    let g = program(first);
    if assignment(first) {
        out.extend(rest(1));
    }
    match g {
        "time" | "nohup" => {
            let k = if g == "time" && at(1) == Some("-p") { 2 } else { 1 };
            match at(k) {
                Some("--") => out.extend(rest(k + 1)),
                Some(x) if x.starts_with('-') => {}
                _ => out.extend(rest(k)),
            }
        }
        "timeout" => out.extend(timeout_duration(w).and_then(|k| rest(k + 1))),
        "nice" => {
            let k = if at(1) == Some("-n") && at(2).is_some_and(int) {
                3
            } else if at(1).is_some_and(|x| x.len() > 1 && x.starts_with('-') && int(x)) {
                2
            } else {
                1
            };
            out.extend(rest(if at(k) == Some("--") { k + 1 } else { k }));
        }
        "stdbuf" => {
            // (-oL, -i0, -e100: `-[ioe][LN0-9]+`, as Claude Code reads them)
            let mut k = 1;
            while at(k).is_some_and(|x| x.len() > 2 && x.starts_with('-') && matches!(x.as_bytes()[1], b'i' | b'o' | b'e') && x.bytes().skip(2).all(|b| b == b'L' || b == b'N' || b.is_ascii_digit())) {
                k += 1;
            }
            if k > 1 {
                out.extend(rest(if at(k) == Some("--") { k + 1 } else { k }));
            }
        }
        _ => {}
    }
    if let Some(&(_, opts)) = WRAPPERS.iter().find(|(n, _)| *n == g) {
        for wide in [false, true] {
            if let Some(r) = wrapped(w, g, opts, wide).filter(|r| !out.contains(r)) {
                out.push(r);
            }
        }
    }
    out
}

/// The simple commands `argv` runs, as Claude Code checks them against its deny and ask rules
/// (`one` @319817390, all variables left out): the whole command line; each command a wrapper
/// runs, as fewer read wrappers before (env and its NAME=value words, nohup, nice, time, timeout)
/// and as Claude Code reads them (`unwrapped`); each of these with its program's name alone
/// (`/bin/cat x` as `cat x`, `GM`); and each part of a shell's `-c` script, as fewer checked it
/// before. Each command line also with its words' quotes left out, as Claude Code 2.1.332 matches
/// `cat 'x y'` to a rule `Bash(cat x*)` (the first, quoted, is the whole command: allows_command).
fn command_parts(argv: &[OsString]) -> Vec<String> {
    let words: Vec<String> = argv.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    let mut out = vec![join(&words), words.join(" ")];
    for w in command_words(&words) {
        for s in [join(&w), w.join(" ")] {
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    // a shell's -c script, part by part (of the command fewer's reading before runs)
    let w = read_before(&words).last().copied().unwrap_or(&words);
    if let Some(first) = w.first() {
        let name = first.rsplit('/').next().unwrap_or(first);
        if ["sh", "bash", "zsh", "dash", "ksh", "fish"].contains(&name)
            && let Some(i) = w.iter().position(|x| x == "-c" || (x.starts_with('-') && !x.starts_with("--") && x.contains('c')))
            && let Some(script) = w.get(i + 1)
        {
            for part in script.split(['\n', ';', '|', '&']) {
                let p = part.trim();
                if !p.is_empty() {
                    out.push(p.to_string());
                }
            }
        }
    }
    out
}

/// The simple commands `words` runs, each as its words (command_parts): as Claude Code reads them,
/// the whole command, what each wrapper at its head runs, wrapper after wrapper, and each of these
/// with its program's name alone; and as fewer read them before (read_before).
fn command_words(words: &[String]) -> Vec<Vec<String>> {
    let mut todo: Vec<Vec<String>> = vec![words.to_vec()];
    let mut seen: Vec<Vec<String>> = Vec::new();
    while let Some(w) = todo.pop() {
        if w.is_empty() || seen.contains(&w) || seen.len() >= 64 {
            continue;
        }
        // (not a wrapper Claude Code takes off first: it matches what that runs by its name alone,
        // not the wrapper, the second check's finding 6: `/usr/bin/env cat x` is `cat x`, never
        // `env cat x`)
        let name = program(&w[0]);
        if name != w[0] && !name.is_empty() && !taken_off(&w) {
            let mut b = w.clone();
            b[0] = name.to_string();
            todo.push(b);
        }
        todo.extend(unwrapped(&w));
        seen.push(w);
    }
    for w in read_before(words) {
        if !seen.iter().any(|s| s == w) {
            seen.push(w.to_vec());
        }
    }
    seen
}

/// The commands fewer took `words` to run before (1.2.13), wrapper after wrapper: env with its
/// options and NAME=value words, nohup, time, nice and timeout taken off.
fn read_before(words: &[String]) -> Vec<&[String]> {
    let mut out = Vec::new();
    let mut w: &[String] = words;
    while let Some(first) = w.first() {
        let name = first.rsplit('/').next().unwrap_or(first);
        let skip = match name {
            "env" => 1 + w[1..].iter().take_while(|x| x.starts_with('-') || x.contains('=')).count(),
            "nohup" | "time" => 1,
            "nice" => 1 + if w.get(1).is_some_and(|x| x == "-n") { 2 } else { usize::from(w.get(1).is_some_and(|x| x.starts_with('-'))) },
            "timeout" => {
                // (its options, -s and -k with a value of their own, then the duration)
                let mut i = 1;
                while w.get(i).is_some_and(|x| x.starts_with('-')) {
                    i += if ["-s", "--signal", "-k", "--kill-after"].contains(&w[i].as_str()) { 2 } else { 1 };
                }
                i + 1
            }
            _ => 0,
        };
        if skip == 0 || skip >= w.len() {
            break;
        }
        w = &w[skip..];
        out.push(w);
    }
    out
}

/// Words as one command line (a word with a space or a quote is quoted, as a shell would need it).
pub(crate) fn join(words: &[String]) -> String {
    words
        .iter()
        .map(|w| if w.is_empty() || w.chars().any(|c| c.is_whitespace() || "'\"\\$`".contains(c)) { format!("'{}'", w.replace('\'', "'\\''")) } else { w.clone() })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A path with the home folder shown as ~.
pub fn tilde(p: &Path) -> String {
    match crate::defaults::home_var().map(PathBuf::from) {
        Some(h) if p.starts_with(&h) => format!("~/{}", p.strip_prefix(&h).map(|r| r.display().to_string()).unwrap_or_default()),
        _ => p.display().to_string(),
    }
}

/// The line a refused read prints (the file as given).
pub fn refused_read(shown: &str, v: &Verdict) -> Option<String> {
    refused(shown, v, "not read")
}

/// The line a refused file prints, `not` saying what was not done with it.
pub fn refused(shown: &str, v: &Verdict, not: &str) -> Option<String> {
    match v {
        Verdict::Free => None,
        Verdict::Deny(rule, file) => Some(format!("{shown}: {not}: your permission rule {rule} (in {}) denies reading it", tilde(file))),
        Verdict::Ask(rule, file) => Some(format!(
            "{shown}: {not}: your permission rule {rule} (in {}) says Claude Code asks you first; read it with Claude Code's Read tool, which asks",
            tilde(file)
        )),
        Verdict::Outside(root) => Some(format!(
            "{shown}: {not}: it is outside this project ({}); read it with Claude Code's Read tool, which asks you first, as it does for files outside the project",
            tilde(root)
        )),
        Verdict::Unseen(why) => Some(format!("{shown}: {not}: fewer cannot see every permission rule of this Claude Code session ({why}); read it with Claude Code's Read tool, which holds to them")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    #[test]
    fn read_rules_follow_claude_codes_patterns() {
        let root = Path::new("/w/proj");
        let cwd = root;
        let r = Rules::of(&["Read(./.env)", "Read(./secrets/**)", "Read(*.pem)", "Read(//etc/shadow)", "Read(/config/prod.yml)"], &["Read(./notes/private.md)"], root);
        let v = |p: &str| r.read(Path::new(p), cwd);
        assert!(matches!(v(".env"), Verdict::Deny(ref t, _) if t == "Read(./.env)"));
        // (Claude Code 2.1.332 takes ./ off: a name alone matches at any depth, as Read(.env);
        // `X/**` is matched as `X`, so ./secrets/** takes a secrets folder at any depth too; a
        // slash before the end anchors the pattern to the folder)
        assert!(matches!(v("src/.env"), Verdict::Deny(..)), "./NAME at any depth, as in Claude Code");
        assert!(matches!(v("lib/secrets/a.txt"), Verdict::Deny(..)), "./NAME/** at any depth, as in Claude Code");
        assert!(matches!(v("secrets/a/b.txt"), Verdict::Deny(..)));
        assert!(matches!(v("deep/down/key.pem"), Verdict::Deny(..)), "no slash: any depth");
        assert!(matches!(v("/etc/shadow"), Verdict::Deny(..)));
        assert!(matches!(v("config/prod.yml"), Verdict::Deny(..)));
        assert_eq!(v("lib/config/prod.yml"), Verdict::Free, "/x anchored to the settings' folder");
        assert!(matches!(v("notes/private.md"), Verdict::Ask(..)));
        assert_eq!(v("src/main.rs"), Verdict::Free);
        assert!(matches!(v("./sub/../.env"), Verdict::Deny(..)), "dots worked out");
        // a folder named by a rule covers what is in it
        let f = Rules::of(&["Read(./build)"], &[], root);
        assert!(matches!(f.read(Path::new("build/out.txt"), cwd), Verdict::Deny(..)));
        // a bare Read rule: every file; deny wins over ask
        let all = Rules::of(&["Read"], &["Read(./x)"], root);
        assert!(matches!(all.read(Path::new("x"), cwd), Verdict::Deny(..)));
        // other tools' rules are not Read's
        let other = Rules::of(&["Edit(./.env)", "Bash(cat:*)"], &[], root);
        assert_eq!(other.read(Path::new(".env"), cwd), Verdict::Free);
        // ** in the middle, ? for one character
        let g = Rules::of(&["Read(./src/**/test_?.py)"], &[], root);
        assert!(matches!(g.read(Path::new("src/a/b/test_1.py"), cwd), Verdict::Deny(..)));
        assert_eq!(g.read(Path::new("src/test_10.py"), cwd), Verdict::Free);
    }

    #[test]
    fn deny_rules_ignore_letter_case_and_read_classes_and_escapes() {
        // (the second final check's findings 1 and 2, each as Claude Code 2.1.332's main chat took
        // it; paths that need not exist, so that this holds on a file system that keeps letter
        // case, as Linux's)
        let root = Path::new("/w/proj");
        let denied = |rule: &str, p: &str| matches!(Rules::of(&[rule], &[], root).with_home(Some(PathBuf::from("/home/me"))).read(Path::new(p), root), Verdict::Deny(..));
        for (rule, file) in [
            ("Read(claude.local.md)", "/w/proj/CLAUDE.local.md"),
            ("Read(./Claude.Local.md)", "/w/proj/CLAUDE.local.md"),
            ("Read(SECRET.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(**/Secret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(~/proj/.claude/rules/*.MD)", "/home/me/proj/.claude/rules/open.md"),
            ("Read(~/work/**/SECRET.md)", "/home/me/work/p/.claude/rules/secret.md"),
            ("Read(.claude/RULES/sub)", "/w/proj/.claude/rules/sub/deep.md"),
            ("Read(/.claude/rules/*.MD)", "/w/proj/.claude/rules/open.md"),
            ("Read(**/*.pem)", "/w/proj/keys/Prod.PEM"),
            ("Read(**/[s]ecret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(~/work/p/.claude/rules/[os]*.md)", "/home/me/work/p/.claude/rules/open.md"),
            ("Read(CLAUDE.[l]ocal.md)", "/w/proj/CLAUDE.local.md"),
            ("Read(/.claude/rules/s[e]cret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(~/work/p/.claude/rules/secret\\.md)", "/home/me/work/p/.claude/rules/secret.md"),
            ("Read(./rules/**)", "/w/proj/.claude/rules/open.md"),
            ("Read(#notes.md)", "/w/proj/#notes.md"),
            ("Read(CLAUDE.local.md\\ )", "/w/proj/CLAUDE.local.md "),
            ("Read(*)", "/elsewhere/x"),
            ("*", "/elsewhere/x"),
            ("Rea*", "/elsewhere/x"),
            ("Read( ./CLAUDE.local.md )", "/w/proj/CLAUDE.local.md"),
            ("Read(./a\\(b\\).md)", "/w/proj/a(b).md"),
            // (a class's `!` and `^` are themselves, no negation: [!s] takes `s` and `!`; a `\*`
            // that ends a deny rule is still a wildcard)
            ("Read(**/[!s]ecret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(**/[!x]ecret.md)", "/w/proj/!ecret.md"),
            ("Read(**/[^s]ecret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(./secret\\*)", "/w/proj/secretx"),
        ] {
            assert!(denied(rule, file), "{rule} {file}");
        }
        // what Claude Code does not take: the folder of a `/x` rule as another folder's name, a
        // class without the letter, a negation rule, other tools' rules
        for (rule, file) in [
            ("Read(/.claude/rules/*.md)", "/w/proj/x/.claude/rules/open.md"),
            ("Read(**/[!x]ecret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(**/[^x]ecret.md)", "/w/proj/.claude/rules/secret.md"),
            ("Read(!secret.md)", "/w/proj/secret.md"),
            ("Bash(secret.md)", "/w/proj/secret.md"),
            ("Bas*", "/w/proj/secret.md"),
        ] {
            assert!(!denied(rule, file), "{rule} {file}");
        }
        // ask rules the same way
        assert!(matches!(Rules::of(&[], &["Read(**/SECRET.MD)"], root).read(Path::new("/w/proj/a/secret.md"), root), Verdict::Ask(..)));
        // a bare deny rule whose name takes Bash denies every command; an allow rule never
        assert!(matches!(Rules::of(&["Ba*"], &[], root).command(&os(&["ls"])), Verdict::Deny(..)));
    }

    #[test]
    fn rules_with_more_than_one_working_folder() {
        // a relative pattern from the folders the settings add, and from every folder above this
        // one (Claude Code's start folder is this one or one above); the managed settings' `/x`
        // from there
        let root = Path::new("/w/proj");
        let mut r = Rules::of(&["Read(docs/secret.md)"], &[], Path::new("/home/me"));
        r.work = vec![PathBuf::from("/w/shared")];
        assert!(matches!(r.read(Path::new("/w/shared/docs/secret.md"), root), Verdict::Deny(..)), "an added folder");
        assert!(matches!(r.read(Path::new("/w/docs/secret.md"), &root.join("sub")), Verdict::Deny(..)), "a folder above this one");
        assert_eq!(r.read(Path::new("/w/proj/x/docs/secret.md"), root), Verdict::Free, "anchored below the folders");
        let managed = Rules::of(&["Read(/CLAUDE.local.md)"], &[], Path::new("/"));
        assert!(matches!(managed.read(Path::new("/w/proj/CLAUDE.local.md"), &root.join("sub")), Verdict::Deny(..)));
    }

    // (Mac and Linux: absolute paths written /w/proj)
    #[cfg(unix)]
    #[test]
    fn reads_keep_the_projects_bounds_in_a_claude_code_session() {
        let root = Path::new("/w/proj");
        let more = Path::new("/w/shared");
        let r = Rules::of(&["Read(./.env)"], &[], root).bounded_to(&[root, more], &["Read(~/notes/**)", "Read(//opt/docs/*.md)"]);
        let v = |p: &str| r.read(Path::new(p), root);
        assert_eq!(v("src/main.rs"), Verdict::Free);
        assert_eq!(v("/w/shared/a.txt"), Verdict::Free, "a folder the settings add");
        assert!(matches!(v(".env"), Verdict::Deny(..)), "deny first");
        assert_eq!(v("/etc/hosts"), Verdict::Outside(root.to_path_buf()));
        assert_eq!(v("../other/x.rs"), Verdict::Outside(root.to_path_buf()), "dots worked out");
        assert_eq!(v("/w/project2/x.rs"), Verdict::Outside(root.to_path_buf()), "a folder, not a prefix of its name");
        assert_eq!(v("/opt/docs/a.md"), Verdict::Free, "a Read allow rule names it");
        assert_eq!(v("/opt/docs/a.txt"), Verdict::Outside(root.to_path_buf()));
        assert_eq!(v("/opt/docs/A.MD"), Verdict::Outside(root.to_path_buf()), "an allow rule keeps letter case, as before");
        let all = Rules::of(&[], &[], root).bounded_to(&[root], &["Read"]);
        assert_eq!(all.read(Path::new("/etc/hosts"), root), Verdict::Free, "a bare Read allow rule: every file");
        let line = refused_read("/etc/hosts", &v("/etc/hosts")).unwrap();
        assert!(line.starts_with("/etc/hosts: not read: it is outside this project (/w/proj); read it with Claude Code's Read tool"), "{line}");
        // (an allow rule's ./path stays anchored to its folders, as before: a deny rule's ./NAME
        // matches at any depth, an allow rule's never allows more; the user's start from HOME)
        let user = Path::new("/home/me");
        let docs = Rules { allow: parse_rule("Read(./docs)", &user.join(".claude/settings.json"), user).into_iter().collect(), roots: vec![root.to_path_buf()], bounded: true, ..Rules::default() };
        assert_eq!(docs.read(Path::new("/home/me/docs/a.md"), root), Verdict::Free);
        assert_eq!(docs.read(Path::new("/home/me/x/docs/a.md"), root), Verdict::Outside(root.to_path_buf()));
        // the managed settings' allow rule `/docs/**`: from `/` as before, not from the folders
        // above this one (the second final check's finding 4)
        let managed = Rules { allow: parse_rule("Read(/docs/**)", Path::new("/m/managed-settings.json"), Path::new("/")).into_iter().collect(), roots: vec![root.to_path_buf()], bounded: true, ..Rules::default() };
        assert_eq!(managed.read(Path::new("/w/docs/a.md"), root), Verdict::Outside(root.to_path_buf()));
        assert_eq!(managed.read(Path::new("/docs/a.md"), root), Verdict::Free);
        // (outside a Claude Code session: no bounds, as before)
        assert_eq!(Rules::of(&[], &[], root).read(Path::new("/etc/hosts"), root), Verdict::Free);
    }

    // (Mac and Linux: links. Each case as Claude Code 2.1.332's main chat took it, run against
    // the program itself)
    #[cfg(unix)]
    #[test]
    fn deny_rules_through_links_as_claude_code_takes_them() {
        use std::os::unix::fs::symlink;
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-links", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let t = std::fs::canonicalize(&d).unwrap();
        let put = |p: &Path| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        };
        // HOME reached through a link (as /home -> /var/home, or /tmp -> /private/tmp); its project
        // p (by its real path), the same project through a linked folder, a project whose .claude
        // is a link, a rule file that is a link, and a chain of two links
        let real_home = t.join("var-home");
        let home = t.join("home");
        let p = real_home.join("work/p");
        for f in ["CLAUDE.md", "CLAUDE.local.md", ".claude/rules/secret.md", ".claude/rules/sub/deep.md", "store/linked.md", "store/chain.md", "../q/claude-store/rules/secret.md"] {
            put(&p.join(f));
        }
        symlink("var-home", &home).unwrap();
        symlink("p", real_home.join("work/plink")).unwrap();
        symlink("claude-store", real_home.join("work/q/.claude")).unwrap();
        symlink("../../store/linked.md", p.join(".claude/rules/linked.md")).unwrap();
        symlink("store/chain.md", p.join("mid.md")).unwrap();
        symlink("../../mid.md", p.join(".claude/rules/chain.md")).unwrap();
        let lp = home.join("work/p");
        let local = p.join("CLAUDE.local.md");
        let denied = |rule: &str, root: &Path, cwd: &Path, file: &Path| matches!(Rules::of(&[rule], &[], root).with_home(Some(home.clone())).read(file, cwd), Verdict::Deny(..));
        // ~/: the rule's folder and names where they really are (Claude Code's physical twin)
        for rule in ["Read(~/work/p/CLAUDE.local.md)", "Read(~/work/p)", "Read(~/work/**/CLAUDE.local.md)", "Read(~/work/p/*.local.md)", "Read(~/work/plink/CLAUDE.local.md)", "Read(~/WORK/P/claude.local.md)"] {
            assert!(denied(rule, &p, &p, &local), "{rule}");
        }
        assert!(denied("Read(~/work/plink/.claude/rules/**)", &p, &p, &p.join(".claude/rules/sub/deep.md")), "a linked project folder");
        let plink = real_home.join("work/plink");
        assert!(denied(&format!("Read(/{}/CLAUDE.local.md)", plink.display()), &p, &p, &local), "// through the project's link");
        assert!(denied("Read(/CLAUDE.local.md)", &plink, &plink, &local), "/ from the project's settings, reached through its link");
        assert!(denied("Read(./.claude/rules/secret.md)", &plink, &plink, &p.join(".claude/rules/secret.md")), "./ from the linked project folder");
        // (no twin for a pattern that starts with a wildcard, as in Claude Code; a file the rule
        // does not name stays free)
        assert_eq!(Rules::of(&["Read(~/**/CLAUDE.local.md)"], &[], &p).with_home(Some(home.clone())).read(&local, &p), Verdict::Free);
        assert!(!denied("Read(~/work/p/CLAUDE.local.md)", &p, &p, &p.join("CLAUDE.md")));
        // //: a path written through a link; /: a settings root reached through one
        assert!(denied(&format!("Read(/{}/CLAUDE.local.md)", lp.display()), &p, &p, &local));
        assert!(denied(&format!("Read(/{}/.claude/rules/sub/deep.md)", lp.display()), &p, &p, &p.join(".claude/rules/sub/deep.md")));
        assert!(denied("Read(/CLAUDE.local.md)", &lp, &p, &local));
        assert!(denied("Read(/.claude/rules/secret.md)", &lp, &p, &p.join(".claude/rules/secret.md")));
        // (a settings folder reached through a link, a pattern with no twin (a wildcard first):
        // from the folder as it really is, Claude Code's own)
        assert!(denied("Read(/**/secret.md)", &lp, &p, &p.join(".claude/rules/secret.md")));
        // ./ and a name: from the current folder's real path too, ./ taken off (any depth)
        assert!(denied("Read(./CLAUDE.local.md)", &lp, &lp, &local));
        assert!(denied("Read(./secret.md)", &lp, &lp, &p.join(".claude/rules/secret.md")));
        assert!(!denied("Read(./rules/secret.md)", &lp, &lp, &p.join(".claude/rules/secret.md")), "a slash anchors it");
        // a linked .claude: the rule by the link's path, the file by its real path
        let q = real_home.join("work/q");
        assert!(denied("Read(~/work/q/.claude/rules/secret.md)", &q, &q, &q.join("claude-store/rules/secret.md")));
        assert!(denied("Read(~/work/q/.claude)", &q, &q, &q.join("claude-store/rules/secret.md")));
        // a rule file that is a link: named by its own path or its target's
        let linked = p.join(".claude/rules/linked.md");
        assert!(denied("Read(~/work/p/.claude/rules/linked.md)", &p, &p, &linked));
        assert!(denied("Read(~/work/p/store/linked.md)", &p, &p, &linked));
        assert!(denied("Read(./store)", &p, &p, &linked));
        // a chain: by a link on the way (the paths a link at the end leads to)
        let chain = p.join(".claude/rules/chain.md");
        for rule in ["Read(./mid.md)", "Read(~/work/p/mid.md)", "Read(./store/chain.md)"] {
            assert!(denied(rule, &p, &p, &chain), "{rule}");
        }
        // ask rules as deny rules; an allow rule only as written
        assert!(matches!(Rules::of(&[], &["Read(~/work/p/CLAUDE.local.md)"], &p).with_home(Some(home.clone())).read(&local, &p), Verdict::Ask(..)));
        let out = t.join("out");
        let allow = Rules::of(&[], &[], &out).with_home(Some(home.clone())).bounded_to(&[&out], &["Read(~/work/p/**)"]);
        assert_eq!(allow.read(&local, &out), Verdict::Outside(out.clone()), "an allow rule is not taken through links");
        // the reverse: a rule written with the real path, the file reached through the link
        assert!(denied(&format!("Read(/{}/CLAUDE.local.md)", p.display()), &p, &p, &lp.join("CLAUDE.local.md")));
        let by_real = |rule: &str, file: &Path| matches!(Rules::of(&[rule], &[], &p).with_home(Some(real_home.clone())).read(file, &p), Verdict::Deny(..));
        assert!(by_real("Read(~/work/p/CLAUDE.local.md)", &lp.join("CLAUDE.local.md")));
        assert!(by_real("Read(~/work/p/store/linked.md)", &home.join("work/p/.claude/rules/linked.md")));
        // nothing more than Claude Code: the user's `/../` pattern names the file only through a
        // link (its twin), and none of a home folder without one
        let user = |h: &Path| Rules::of(&["Read(/../work/p/CLAUDE.local.md)"], &[], h).with_home(Some(h.to_path_buf()));
        assert!(matches!(user(&home).read(&local, &p), Verdict::Deny(..)));
        assert_eq!(user(&real_home).read(&local, &p), Verdict::Free);
        // the managed settings' `/`: from the folder Claude Code started in, this one or above
        let managed = Rules::of(&["Read(/CLAUDE.local.md)"], &[], Path::new("/"));
        assert!(matches!(managed.read(&local, &p), Verdict::Deny(..)));
        assert!(matches!(managed.read(&local, &p.join("sub")), Verdict::Deny(..)));
        assert_eq!(managed.read(&p.join("CLAUDE.md"), &p), Verdict::Free);
        std::fs::remove_dir_all(&d).unwrap();
    }

    // (Mac and Linux: links)
    #[cfg(unix)]
    #[test]
    fn the_file_a_dotdot_after_a_link_opens() {
        // (the second check's finding 1: `deeplink/../d.txt`, deeplink leading to a/b/c, opens
        // a/b/d.txt, which Read(./a/b/**) names; Claude Code's Read finds no d.txt there. And a
        // link to a folder outside the project, then `..`, opens a file outside it)
        use std::os::unix::fs::symlink;
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-dotdot", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let t = std::fs::canonicalize(&d).unwrap();
        let (proj, out) = (t.join("proj"), t.join("out"));
        for f in [proj.join("a/b/d.txt"), proj.join("a/b/real.txt"), proj.join("ok.txt"), out.join("far.txt"), out.join("sub/x.txt")] {
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(&f, "x").unwrap();
        }
        std::fs::create_dir_all(proj.join("a/b/c")).unwrap();
        symlink("a/b/c", proj.join("deeplink")).unwrap();
        symlink(out.join("sub"), proj.join("ext")).unwrap();
        // (a link at the end of the path the system opens: named by the rule, Read(./a/b/l.txt))
        symlink("real.txt", proj.join("a/b/l.txt")).unwrap();
        let r = Rules::of(&["Read(./a/b/**)"], &[], &proj);
        for p in ["deeplink/../d.txt", "./deeplink/../d.txt", "deeplink/../../b/d.txt"] {
            assert!(matches!(r.read(Path::new(p), &proj), Verdict::Deny(..)), "{p}");
        }
        assert!(matches!(r.read(&proj.join("deeplink/../d.txt"), &t), Verdict::Deny(..)), "absolute");
        assert_eq!(r.read(Path::new("deeplink/../../../ok.txt"), &proj), Verdict::Free);
        assert_eq!(r.read(Path::new("ok.txt"), &proj), Verdict::Free);
        let l = Rules::of(&["Read(./a/b/l.txt)"], &[], &proj);
        assert!(matches!(l.read(Path::new("deeplink/../l.txt"), &proj), Verdict::Deny(..)), "the link the system opens, by its own path");
        // (the old matcher too, a rule of the settings fewer read before)
        let mut old = Rules::of(&["Read(a/b/d.txt)"], &[], &proj);
        old.deny[0].cc = false;
        assert!(matches!(old.read(Path::new("deeplink/../d.txt"), &proj), Verdict::Deny(..)));
        // the project's bounds: by the file the system opens
        let b = Rules::of(&[], &[], &proj).bounded_to(&[&proj], &[]);
        assert_eq!(b.read(Path::new("ext/../far.txt"), &proj), Verdict::Outside(proj.clone()));
        assert_eq!(b.read(Path::new("deeplink/../d.txt"), &proj), Verdict::Free);
        assert_eq!(b.read(Path::new("ext/x.txt"), &proj), Verdict::Outside(proj.clone()), "as before: a link to a file outside");
        let allowed = Rules::of(&[], &[], &proj).bounded_to(&[&proj], &[&format!("Read(/{}/**)", out.display())]);
        assert_eq!(allowed.read(Path::new("ext/../far.txt"), &proj), Verdict::Free, "a Read allow rule names it");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_tools_left_out_and_rules_fewer_cannot_see() {
        // (the second check's findings 3 and 4: --tools without Read leaves the session no Read
        // tool, as Claude Code 2.1.332 measured; rules sent over the initialize request, or a
        // command line that cannot be read, leave nothing read or run; a deny rule still says
        // which)
        let root = Path::new("/w/proj");
        let rules = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            let mut r = Rules::of(&["Read(./.env)"], &[], root);
            r.add_line(&crate::web::line_of(&words, Some(root)), root);
            r
        };
        let read = |r: &Rules, p: &str| r.read(Path::new(p), root);
        for words in [&["claude", "--tools", "Bash,Edit"][..], &["claude", "--tools", ""], &["claude", "--tools", "read,Bash"], &["claude", "--tools", "default,Bash"], &["claude", "--tools=Bash", "Read"]] {
            let r = rules(words);
            assert!(matches!(read(&r, "src/a.rs"), Verdict::Deny(ref t, _) if t.starts_with("--tools")), "{words:?}");
        }
        for words in [&["claude", "--tools", "Read,Bash"][..], &["claude", "--tools", "Bash", "Read", "-p", "x"], &["claude", "--tools", "Bash", "--tools", "Read"], &["claude", "--tools", "DEFAULT"], &["claude", "--tools", " Read ", "Bash"], &["claude", "-p", "x"]] {
            let r = rules(words);
            assert_eq!(read(&r, "src/a.rs"), Verdict::Free, "{words:?}");
            assert!(matches!(read(&r, ".env"), Verdict::Deny(ref t, _) if t == "Read(./.env)"), "{words:?}");
        }
        // (Bash left out: no command run, read-ahead's neither)
        let r = rules(&["claude", "--tools", "Read"]);
        assert!(matches!(r.command(&os(&["ls"])), Verdict::Deny(ref t, _) if t == "--tools Read"));
        assert_eq!(read(&r, "src/a.rs"), Verdict::Free);
        assert_eq!(rules(&["claude", "--tools", "Read,Bash"]).command(&os(&["ls"])), Verdict::Free);
        // rules sent over the initialize request
        for words in [&["claude", "--await-initialize", "--input-format", "stream-json", "--initialize-fields=settings,disallowedTools"][..], &["claude", "--initialize-fields", "disallowedTools"], &["claude", "--managed-settings-in-initialize"]] {
            let r = rules(words);
            assert!(matches!(read(&r, "src/a.rs"), Verdict::Unseen(..)), "{words:?}");
            assert!(matches!(r.command(&os(&["ls"])), Verdict::Unseen(..)), "{words:?}");
            assert!(!r.allows_command(&os(&["ls"])), "{words:?}");
            assert!(matches!(read(&r, ".env"), Verdict::Deny(..)), "{words:?}");
            let line = refused_read("src/a.rs", &read(&r, "src/a.rs")).unwrap();
            assert!(line.starts_with("src/a.rs: not read: fewer cannot see every permission rule of this Claude Code session (its program sends it"), "{line}");
        }
        assert_eq!(rules(&["claude", "--await-initialize", "--input-format", "stream-json"]).read(Path::new("src/a.rs"), root), Verdict::Free, "MCP servers alone");
    }

    #[test]
    fn settings_claude_code_reads_refuse_and_allow_rules_stay_as_before() {
        // (the third final check's findings 1 and 3 for fewer read: settings JSON JavaScript reads
        // (a byte-order mark, a key given twice, a lone surrogate), and the local settings of a
        // worktree's main repository, refuse; allow rules only as before, never from those)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-json", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let put = |p: &Path, s: &str| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        };
        let rule = r#""permissions":{"deny":["Read(secret.txt)"],"allow":["Read(//opt/x/**)"],"additionalDirectories":["/opt/y"]}"#;
        for (k, text) in [format!("\u{feff}{{{rule}}}"), format!(r#"{{"permissions":{{"deny":[]}},{rule}}}"#), format!(r#"{{{rule},"x":"\ud800"}}"#)].iter().enumerate() {
            let p = d.join(format!("p{k}"));
            std::fs::create_dir_all(p.join(".git")).unwrap();
            put(&p.join(".claude/settings.json"), text);
            let r = Rules::load_files(&p, None);
            assert!(matches!(r.read(&p.join("secret.txt"), &p), Verdict::Deny(..)), "{text}");
            // (as before: no allow rule or folder from a file the strict reading refuses; the
            // first of a key given twice, which here has none)
            assert!(!r.allow.iter().any(|a| a.file.starts_with(&d)) && !r.roots.contains(&PathBuf::from("/opt/y")), "{text}");
        }
        // a worktree outside its main repository: the main repository's local deny rules, `/x`
        // from the worktree, as Claude Code's Read takes them there
        let main = d.join("main");
        let wt = d.join("wt");
        std::fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
        put(&main.join(".git/worktrees/wt/commondir"), "../..\n");
        put(&main.join(".git/worktrees/wt/gitdir"), &format!("{}\n", wt.join(".git").display()));
        put(&wt.join(".git"), &format!("gitdir: {}\n", main.join(".git/worktrees/wt").display()));
        put(&main.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(secret.txt)","Read(/top.md)"],"allow":["Read(//opt/z/**)"]}}"#);
        let r = Rules::load_files(&wt, None);
        assert!(matches!(r.read(&wt.join("secret.txt"), &wt), Verdict::Deny(..)));
        assert!(matches!(r.read(&wt.join("top.md"), &wt), Verdict::Deny(..)));
        assert_eq!(r.read(&wt.join("open.txt"), &wt), Verdict::Free);
        assert!(!r.allow.iter().any(|a| a.file.starts_with(&d)), "no allow rule from a file fewer did not read before");
        std::fs::remove_dir_all(&d).unwrap();
    }

    // (Mac and Linux: links)
    #[cfg(unix)]
    #[test]
    fn a_git_folder_that_is_a_link() {
        // (the fourth final check's finding: a .git that is a link. Claude Code 2.1.332 takes a
        // .git link that leads to a folder or a file as the repository's, and passes over one
        // that leads nowhere; fewer reads the settings of this folder and every one above it
        // whatever the search finds, as 1.2.13 did, and the main repository's local settings for
        // a worktree whose .git is its gitdir file, not a link to one)
        use std::os::unix::fs::symlink;
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-gitlink", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let put = |p: &Path, s: &str| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        };
        let deny = r#"{"permissions":{"deny":["Read(**/CLAUDE.local.md)","Read(/top.md)"]}}"#;
        // a repository whose .git is a link to a git folder (relative, absolute), or one that
        // leads nowhere with a real .git above; the rules in the root's local settings, the
        // session in a folder below the root
        std::fs::create_dir_all(d.join("store.git")).unwrap();
        for (k, how) in ["rel", "abs", "dangling"].iter().enumerate() {
            let outer = d.join(format!("c{k}"));
            let repo = outer.join("repo");
            std::fs::create_dir_all(repo.join("svc")).unwrap();
            match *how {
                "rel" => symlink("../../store.git", repo.join(".git")).unwrap(),
                "abs" => symlink(d.join("store.git"), repo.join(".git")).unwrap(),
                _ => {
                    symlink("../../nowhere.git", repo.join(".git")).unwrap();
                    std::fs::create_dir_all(outer.join(".git")).unwrap();
                }
            }
            let at = if *how == "dangling" { &outer } else { &repo };
            assert_eq!(git_root(&repo.join("svc")).as_deref(), Some(at.as_path()), "{how}");
            put(&at.join(".claude/settings.local.json"), deny);
            let r = Rules::load_files(&repo.join("svc"), None);
            assert!(matches!(r.read(&repo.join("svc/CLAUDE.local.md"), &repo.join("svc")), Verdict::Deny(..)), "{how}");
            assert!(matches!(r.read(&at.join("top.md"), &repo.join("svc")), Verdict::Deny(..)), "{how}");
            assert_eq!(r.read(&repo.join("svc/open.md"), &repo.join("svc")), Verdict::Free, "{how}");
        }
        // a worktree outside its main repository whose .git is a link to its gitdir file: not the
        // main repository's local deny rules, which Claude Code's Read does not take there (the
        // fifth check's finding 7)
        let main = d.join("main");
        let wt = d.join("wt");
        std::fs::create_dir_all(main.join(".git/worktrees/wt")).unwrap();
        std::fs::create_dir_all(&wt).unwrap();
        put(&main.join(".git/worktrees/wt/commondir"), "../..\n");
        put(&main.join(".git/worktrees/wt/gitdir"), &format!("{}\n", wt.join(".git").display()));
        put(&d.join("gitfile"), &format!("gitdir: {}\n", main.join(".git/worktrees/wt").display()));
        symlink(d.join("gitfile"), wt.join(".git")).unwrap();
        put(&main.join(".claude/settings.local.json"), r#"{"permissions":{"deny":["Read(secret.txt)"]}}"#);
        assert_eq!(canonical_git_root(&wt), Some(wt.clone()));
        let r = Rules::load_files(&wt, None);
        assert_eq!(r.read(&wt.join("secret.txt"), &wt), Verdict::Free);
        // (its .git the file itself: the main repository's)
        std::fs::remove_file(wt.join(".git")).unwrap();
        std::fs::copy(d.join("gitfile"), wt.join(".git")).unwrap();
        assert_eq!(canonical_git_root(&wt), Some(main.clone()));
        assert!(matches!(Rules::load_files(&wt, None).read(&wt.join("secret.txt"), &wt), Verdict::Deny(..)));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_folder_claude_code_started_in() {
        // (a command run in a folder --add-dir adds, Claude Code started in the project: the
        // project's settings, which Claude Code holds the session to, deny there too; `./x` from
        // the project; its allow rules and folders not taken, never wider)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-start", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (proj, other) = (d.join("proj"), d.join("other"));
        std::fs::create_dir_all(proj.join(".claude")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(proj.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(**/*.pem)","Read(./secret.txt)","Read(/top.md)"],"allow":["Read(//opt/x/**)"]}}"#).unwrap();
        let none = Rules::load_files(&other, None);
        assert_eq!(none.read(&other.join("key.pem"), &other), Verdict::Free, "without the start folder, as before");
        let r = Rules::load_files(&other, Some(&proj));
        for f in [other.join("key.pem"), proj.join("a/key.PEM"), proj.join("secret.txt"), proj.join("top.md")] {
            assert!(matches!(r.read(&f, &other), Verdict::Deny(..)), "{}", f.display());
        }
        assert_eq!(r.read(&other.join("open.txt"), &other), Verdict::Free);
        assert!(!r.allow.iter().any(|a| a.file.starts_with(&d)), "no allow rule from a file fewer did not read before");
        // (a folder above both, whose settings Claude Code does not read: its rules matched as
        // 1.2.13 matched them, letter case kept; when the start folder is not known, also as Claude
        // Code would, were it the start folder)
        std::fs::create_dir_all(d.join(".claude")).unwrap();
        std::fs::write(d.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(**/*.log)"]}}"#).unwrap();
        let r = Rules::load_files(&other, Some(&proj));
        assert!(matches!(r.read(&other.join("a.log"), &other), Verdict::Deny(..)));
        assert_eq!(r.read(&other.join("B.LOG"), &other), Verdict::Free);
        assert!(matches!(Rules::load_files(&other, None).read(&other.join("B.LOG"), &other), Verdict::Deny(..)));
        // (`./x` from the start folder, not from a folder above it, once that is known)
        std::fs::write(proj.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(proj/x.md)"]}}"#).unwrap();
        assert_eq!(Rules::load_files(&proj, Some(&proj)).read(&proj.join("x.md"), &proj), Verdict::Free);
        assert!(matches!(Rules::load_files(&proj, None).read(&proj.join("x.md"), &proj), Verdict::Deny(..)));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn many_rules_in_little_time() {
        // (the third final check's finding 8: 3,000 deny rules against 50 paths; and a rule of
        // 300 `**/`, which the old matcher took exponential time over)
        let root = Path::new("/w/proj");
        let shapes = |i: usize| match i % 5 {
            0 => format!("Read(**/nomatch-{i:04}/*.md)"),
            1 => format!("Read(~/w/p{i:04}/[a-z]*x?.md)"),
            2 => format!("Read(//opt/x{i:04}/**)"),
            3 => format!("Read(./a{i:04}/b/c/d.md)"),
            _ => format!("Read(**/Q{i:04}*\\d.md)"),
        };
        let rules: Vec<String> = (0..3000).map(shapes).collect();
        let mut deny: Vec<&str> = rules.iter().map(String::as_str).collect();
        let deep = format!("Read({}r07.md)", "**/".repeat(300));
        deny.push(&deep);
        // (a home folder that is not there: macOS's /home is the automounter's, slow to look in)
        let r = Rules::of(&deny, &[], root).with_home(Some(PathBuf::from("/nohome/me")));
        let at = std::time::Instant::now();
        for k in 0..50 {
            assert_eq!(r.read(&root.join(format!(".claude/rules/s{k:02}.md")), root), Verdict::Free);
        }
        assert!(matches!(r.read(&root.join(".claude/rules/r07.md"), root), Verdict::Deny(..)));
        // (0.1 s built for release; the old way took seconds)
        assert!(at.elapsed().as_secs_f64() < 20.0, "{:?}", at.elapsed());
    }

    #[test]
    fn bash_rules_follow_claude_codes_patterns() {
        let root = Path::new("/w/proj");
        let r = Rules::of(&["Bash(rm:*)", "Bash(git push *)", "Bash(curl http://evil.example/*)"], &["Bash(npm publish)"], root);
        let v = |a: &[&str]| r.command(&os(a));
        assert!(matches!(v(&["rm", "-rf", "build"]), Verdict::Deny(ref t, _) if t == "Bash(rm:*)"));
        assert!(matches!(v(&["rm"]), Verdict::Deny(..)));
        assert_eq!(v(&["rmdir", "x"]), Verdict::Free, "a word boundary after the prefix");
        assert!(matches!(v(&["git", "push", "origin", "main"]), Verdict::Deny(..)));
        assert!(matches!(v(&["git", "push"]), Verdict::Deny(..)), "`x *` takes x alone");
        assert_eq!(v(&["git", "pushx"]), Verdict::Free);
        assert!(matches!(v(&["curl", "http://evil.example/a/b"]), Verdict::Deny(..)));
        assert!(matches!(v(&["npm", "publish"]), Verdict::Ask(..)));
        assert_eq!(v(&["npm", "publish", "--dry-run"]), Verdict::Free, "an exact rule is the whole command");
        assert_eq!(v(&["python3", "-m", "pytest"]), Verdict::Free);
        // through wrappers and a shell's script
        assert!(matches!(v(&["env", "A=1", "rm", "x"]), Verdict::Deny(..)));
        assert!(matches!(v(&["timeout", "-s", "KILL", "30", "rm", "x"]), Verdict::Deny(..)));
        assert!(matches!(v(&["nice", "-n", "5", "git", "push"]), Verdict::Deny(..)));
        assert!(matches!(v(&["sh", "-c", "make && rm -rf /tmp/x"]), Verdict::Deny(..)));
        assert!(matches!(v(&["/bin/bash", "-lc", "echo hi; npm publish"]), Verdict::Ask(..)));
        assert_eq!(v(&["sh", "-c", "make test"]), Verdict::Free);
        // a bare Bash deny: every command
        let all = Rules::of(&["Bash"], &[], root);
        assert!(matches!(all.command(&os(&["ls"])), Verdict::Deny(..)));
        // a word with a space is quoted, as Claude Code sees the command line
        let q = Rules::of(&["Bash(echo 'a b')"], &[], root);
        assert!(matches!(q.command(&os(&["echo", "a b"])), Verdict::Deny(..)));
        // and its quotes left out, as Claude Code 2.1.332 matches `cat 'x y/z.txt'` to `cat x*`
        // (the differential run against real Claude Code); an allow rule still the whole command
        let u = Rules::of(&["Bash(cat x*)"], &[], root);
        assert!(matches!(u.command(&os(&["cat", "x y/z.txt"])), Verdict::Deny(..)));
        assert!(matches!(u.command(&os(&["env", "A=1", "cat", "x y"])), Verdict::Deny(..)));
        assert_eq!(u.command(&os(&["cat", "y x"])), Verdict::Free);
        assert_eq!(command_parts(&os(&["ls", "a b"]))[0], "ls 'a b'");
        // a program by its path, and the wrappers Claude Code 2.1.332 reads (the fifth check's
        // finding 2), each refused as Claude Code refuses it
        let c = Rules::of(&["Bash(cat:*)"], &[], root);
        for cmd in [
            &["/bin/cat", "ok.txt"][..],
            &["./cat", "ok.txt"],
            &["command", "cat", "ok.txt"],
            &["exec", "cat", "ok.txt"],
            &["sudo", "cat", "ok.txt"],
            &["sudo", "-u", "root", "cat", "x"],
            &["xargs", "cat"],
            &["stdbuf", "-o0", "cat", "ok.txt"],
            &["env", "/bin/cat", "ok.txt"],
            &["env", "-u", "HOME", "cat", "x"],
            &["env", "-S", "cat x"],
            &["nohup", "/bin/cat", "ok.txt"],
            &["timeout", "5", "/bin/cat", "ok.txt"],
            &["time", "-p", "nice", "-n", "5", "cat"],
            &["watch", "-n", "1", "cat", "x"],
            &["C:\\bin\\cat.exe", "x"],
        ] {
            assert!(matches!(c.command(&os(cmd)), Verdict::Deny(..)), "{cmd:?}");
        }
        // (a wrapper by its path: what it runs by its own name, not the wrapper, as Claude Code
        // runs `/usr/bin/env cat ok.txt` under Bash(env:*), the second check's finding 6; a
        // wrapper with nothing after it by its name, and one Claude Code does not take off)
        let e = Rules::of(&["Bash(env:*)", "Bash(sudo:*)", "Bash(nohup:*)", "Bash(time:*)", "Bash(nice:*)"], &[], root);
        for cmd in [
            &["/usr/bin/env", "cat", "ok.txt"][..],
            &["/usr/bin/sudo", "-n", "true"],
            &["/usr/bin/env", "/bin/cat", "x"],
            &["/usr/bin/nohup", "cat", "x"],
            &["/usr/bin/nohup", "/bin/cat", "x"],
            &["/usr/bin/time", "cat", "x"],
            &["/usr/bin/time", "-p", "cat", "x"],
            &["/usr/bin/nice", "-n", "5", "cat", "x"],
        ] {
            assert_eq!(e.command(&os(cmd)), Verdict::Free, "{cmd:?}");
        }
        for cmd in [&["env", "cat", "ok.txt"][..], &["/usr/bin/env"], &["nohup", "cat", "x"], &["sudo", "true"], &["/usr/bin/nice", "cat", "x"], &["/usr/bin/time", "-l", "cat", "x"], &["/usr/bin/env", "-i", "/usr/bin/nice", "cat", "x"]] {
            assert!(matches!(e.command(&os(cmd)), Verdict::Deny(..)), "{cmd:?}");
        }
        assert!(matches!(c.command(&os(&["/usr/bin/env", "cat", "ok.txt"])), Verdict::Deny(..)));
        assert!(matches!(Rules::of(&["Bash(git push:*)"], &[], root).command(&os(&["/usr/bin/git", "push"])), Verdict::Deny(..)));
        assert!(matches!(Rules::of(&["Bash(rm -rf:*)"], &[], root).command(&os(&["/bin/rm", "-rf", "x"])), Verdict::Deny(..)));
        assert!(matches!(Rules::of(&["Bash(python3 -m pytest:*)"], &[], root).command(&os(&["/usr/bin/python3", "-m", "pytest"])), Verdict::Deny(..)));
        // (what Claude Code runs: `command -v` runs nothing, an exact rule is not taken through
        // xargs, a program whose name only starts the same)
        for cmd in [&["command", "-v", "cat"][..], &["catalog", "x"], &["/bin/catx"]] {
            assert_eq!(c.command(&os(cmd)), Verdict::Free, "{cmd:?}");
        }
        assert_eq!(Rules::of(&["Bash(cat)"], &[], root).command(&os(&["xargs", "cat"])), Verdict::Free);
        // (an allow rule as before: the whole command)
        let a = Rules { allow: parse_rule("Bash(cat:*)", &root.join("s.json"), root).into_iter().collect(), ..Rules::default() };
        assert!(a.allows_command(&os(&["cat", "x"])) && !a.allows_command(&os(&["/bin/cat", "x"])) && !a.allows_command(&os(&["xargs", "cat"])));
    }

    #[test]
    fn the_command_lines_rules_start_where_claude_code_starts_them() {
        // (the fifth check's findings 1 and 7: --project-config-root's `/x` from the folder Claude
        // Code started in, not from that folder; --settings JSON's from Claude Code's folder for a
        // session's files; --managed-settings' and --disallowedTools' from the start folder alone
        // once it is known)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-line", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (proj, pcr, other) = (d.join("proj"), d.join("pcr"), d.join("proj").join("sub"));
        std::fs::create_dir_all(pcr.join(".claude")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(pcr.join(".claude/settings.json"), r#"{"permissions":{"deny":["Read(/a.txt)"]}}"#).unwrap();
        let json = |s: &str| json::parse_settings(s.as_bytes()).unwrap();
        let line = |settings: Vec<(Json, Option<PathBuf>)>, managed: Vec<Json>, disallowed: Vec<String>, pcr: Option<PathBuf>| crate::web::Line {
            settings: settings.into_iter().map(|(j, d)| (j, d, true)).collect(),
            managed: managed.into_iter().map(|j| (j, true)).collect(),
            project_config_root: pcr,
            held: disallowed.clone(),
            disallowed,
            add_dirs: Vec::new(),
            start: Some(proj.clone()),
            tools: None,
            unseen: None,
        };
        let rules = |l: &crate::web::Line, cwd: &Path| {
            let mut r = Rules::load_files(cwd, Some(&proj));
            r.add_line(l, cwd);
            r
        };
        let denied = |r: &Rules, f: &Path, cwd: &Path| matches!(r.read(f, cwd), Verdict::Deny(..));
        let r = rules(&line(Vec::new(), Vec::new(), Vec::new(), Some(pcr.clone())), &proj);
        assert!(denied(&r, &proj.join("a.txt"), &proj) && !denied(&r, &pcr.join("a.txt"), &proj) && !denied(&r, &pcr.join(".claude/a.txt"), &proj));
        let r = rules(&line(vec![(json(r#"{"permissions":{"deny":["Read(/b.txt)"]}}"#), None)], Vec::new(), Vec::new(), None), &proj);
        assert!(!denied(&r, &proj.join("b.txt"), &proj) && denied(&r, &claude_tmp().unwrap().join("b.txt"), &proj));
        let r = rules(&line(Vec::new(), vec![json(r#"{"permissions":{"deny":["Read(/c.txt)"]}}"#)], vec!["Read(/e.txt)".into()], None), &other);
        assert!(denied(&r, &proj.join("c.txt"), &other) && !denied(&r, &other.join("c.txt"), &other) && !denied(&r, &d.join("c.txt"), &other));
        assert!(denied(&r, &proj.join("e.txt"), &other) && !denied(&r, &other.join("e.txt"), &other) && !denied(&r, &d.join("e.txt"), &other));
        std::fs::remove_dir_all(&d).unwrap();
    }

    // (Mac and Linux: a name with a backslash)
    #[cfg(unix)]
    #[test]
    fn a_rule_written_decomposed() {
        // (the fifth check's finding 3: `Read(~/work/proj/\z..é.env)` with é decomposed, given on
        // the command line: Claude Code denies the file of that name by the rule's physical twin,
        // made of the file's real path in normalization form C, and reads `z..é.env`, which the
        // rule's expression names only decomposed)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-nfd", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let home = d.join("home");
        let proj = home.join("work/proj");
        std::fs::create_dir_all(&proj).unwrap();
        let (slash, plain) = (proj.join(["\\", "z..e\u{301}.env"].concat()), proj.join("z..e\u{301}.env"));
        for f in [&slash, &plain] {
            std::fs::write(f, "x").unwrap();
        }
        let mut r = Rules::of(&["Read(~/work/proj/\\z..e\u{301}.env)"], &[], &proj).with_home(Some(home.clone()));
        r.deny[0].old = false;
        assert!(matches!(r.read(&slash, &proj), Verdict::Deny(..)));
        assert_eq!(r.read(&plain, &proj), Verdict::Free);
        // (a name decomposed on the disk, the rule composed: as Claude Code, which tests the path
        // composed)
        let mut c = Rules::of(&["Read(**/caf\u{e9}.md)"], &[], &proj).with_home(Some(home.clone()));
        c.deny[0].old = false;
        assert!(matches!(c.read(&proj.join("cafe\u{301}.md"), &proj), Verdict::Deny(..)));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn rules_come_from_the_settings_files_claude_code_reads() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let proj = d.join("proj");
        let sub = proj.join("src").join("deep");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(proj.join(".git")).unwrap();
        std::fs::create_dir_all(proj.join(".claude")).unwrap();
        std::fs::write(proj.join(".claude").join("settings.json"), r#"{"permissions":{"deny":["Read(./.env)"],"allow":["Bash(ls:*)"]}}"#).unwrap();
        std::fs::write(proj.join(".claude").join("settings.local.json"), r#"{"permissions":{"ask":["Bash(git push:*)"]}}"#).unwrap();
        // (a file that is not JSON is passed over)
        std::fs::create_dir_all(sub.join(".claude")).unwrap();
        std::fs::write(sub.join(".claude").join("settings.json"), "not json").unwrap();
        let r = Rules::load(&sub);
        // (from a folder deep in the project: its root's rules, the paths from there)
        assert!(matches!(r.read(&proj.join(".env"), &sub), Verdict::Deny(..)));
        assert!(matches!(r.command(&os(&["git", "push"])), Verdict::Ask(..)));
        assert_eq!(r.command(&os(&["ls", "-la"])), Verdict::Free, "allow rules are Claude Code's own business");
        let line = refused_read(".env", &r.read(&proj.join(".env"), &proj)).unwrap();
        assert!(line.starts_with(".env: not read: your permission rule Read(./.env) (in ") && line.ends_with("denies reading it"), "{line}");
        // the server-managed settings Claude Code keeps in its folder: their deny rules (beside
        // this computer's own policy, if any)
        let claude = d.join("claude");
        std::fs::create_dir_all(&claude).unwrap();
        let before = policy(Some(&claude)).len();
        std::fs::write(claude.join("remote-settings.json"), r#"{"permissions":{"deny":["Read(**/*.key)"]}}"#).unwrap();
        let p = policy(Some(&claude));
        assert!(p.iter().any(|(j, f, was)| list(j, "deny") == ["Read(**/*.key)"] && f.ends_with("remote-settings.json") && *was), "{:?}", p.len());
        std::fs::write(claude.join("remote-settings.json"), "not json").unwrap();
        assert_eq!(policy(Some(&claude)).len(), before, "settings that are not JSON give no rules");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn settings_in_utf16_or_nested_deep_refuse_as_claude_code_reads_them() {
        // (the third check's findings 1 and 2: a settings file in UTF-16LE after FF FE, as Windows
        // PowerShell 5.1 writes one, and one nested 200,000 levels deep; Claude Code holds to both.
        // Their allow rules and folders as before: none, from a file the strict reading refuses)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-utf16", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let rules = r#""permissions":{"deny":["Read(secret.txt)","Read(./notes/)"],"ask":["Bash(rm:*)"],"allow":["Read(//opt/x/**)"],"additionalDirectories":["/opt/y"]}"#;
        let mut utf16 = vec![0xFF, 0xFE];
        utf16.extend(format!("{{{rules}}}\r\n").encode_utf16().flat_map(u16::to_le_bytes));
        let deep = format!("{{\"x\":{}{},{rules}}}", "[".repeat(200_000), "]".repeat(200_000)).into_bytes();
        let plain = format!("{{\"x\":{}{},{rules}}}", "[".repeat(900), "]".repeat(900)).into_bytes();
        for (k, (name, bytes)) in [("settings.json", &utf16), ("settings.local.json", &utf16), ("settings.json", &deep), ("settings.json", &plain)].into_iter().enumerate() {
            let p = d.join(format!("p{k}"));
            std::fs::create_dir_all(p.join(".git")).unwrap();
            std::fs::create_dir_all(p.join(".claude")).unwrap();
            std::fs::write(p.join(".claude").join(name), bytes).unwrap();
            std::fs::write(p.join("notes"), "x").unwrap();
            let r = Rules::load_files(&p, None);
            assert!(matches!(r.read(&p.join("secret.txt"), &p), Verdict::Deny(..)), "{k}");
            assert_eq!(r.read(&p.join("open.txt"), &p), Verdict::Free, "{k}");
            assert!(matches!(r.command(&os(&["rm", "x"])), Verdict::Ask(..)), "{k}");
            assert!(!r.allow.iter().any(|a| a.file.starts_with(&d)) && !r.roots.contains(&PathBuf::from("/opt/y")), "{k}");
            // (a rule for a folder, and a file of that name: Claude Code reads it. Fewer 1.2.14
            // also matched the rules of a file it read its own way, so it refused that file, and
            // still does; never by the rules of a file it read over)
            let notes = r.read(&p.join("notes"), &p);
            assert!(if k < 3 { notes == Verdict::Free } else { matches!(notes, Verdict::Deny(..)) }, "{k} {notes:?}");
        }
        assert_eq!((json::levels(&deep), json::levels(&plain), json::levels(br#"{"a":"[[{","b":[{}]}"#)), (200_001, 901, 3));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_path_with_blanks_at_its_ends_as_claude_code_takes_it() {
        // (the differential run against Claude Code 2.1.332: its Read takes the path given with
        // its blanks at the ends taken off, `trail.md ` as `trail.md`, and refuses those words by a
        // rule naming that path; the file read here, `trail.md `, is refused so too)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-blanks", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = std::fs::canonicalize(&d).unwrap();
        for f in ["trail.md ", " lead.md", "x .md", "open.md "] {
            std::fs::write(p.join(f), "x").unwrap();
        }
        let r = Rules::of(&["Read(*?Md)", "Read(lead.md)"], &[], &p);
        for f in [PathBuf::from("trail.md "), PathBuf::from(" lead.md"), p.join("trail.md "), PathBuf::from("\ttrail.md\n")] {
            assert!(matches!(r.read(&f, &p), Verdict::Deny(..)), "{f:?}");
        }
        // (through a link to its folder: where that path would be, as Claude Code's realpath finds
        // it, the second differential run's HOME reached through a link)
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&p, p.join("lnk")).unwrap();
            let dot = Rules::of(&["Read(./trail.md)"], &[], &p);
            assert!(matches!(dot.read(&p.join("lnk/trail.md "), &p), Verdict::Deny(..)));
            assert_eq!(dot.read(&p.join("lnk/x .md"), &p), Verdict::Free);
        }
        let x = Rules::of(&["Read(x.md)", "Read(lead.md)"], &[], &p);
        assert_eq!(x.read(Path::new("x .md"), &p), Verdict::Free, "blanks inside stay");
        assert_eq!(x.read(&p.join(" lead.md"), &p), Verdict::Free, "the name's own blank, not at the path's start");
        assert_eq!(Rules::of(&["Read(open.txt)"], &[], &p).read(Path::new("open.md "), &p), Verdict::Free);
        std::fs::remove_dir_all(&d).unwrap();
    }

    // (macOS: its firmlinks)
    #[cfg(target_os = "macos")]
    #[test]
    fn a_path_through_a_firmlink_is_named_both_ways() {
        // (the third check's finding 3: under Read(//System/Volumes/Data/private/tmp/.../fl2.md)
        // Claude Code denies /private/tmp/.../fl2.md, its realpath naming the data volume's path
        // from `/`; and the other way round)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-firm", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        let t = std::fs::canonicalize(&d).unwrap();
        let data = |p: &Path| PathBuf::from(format!("/System/Volumes/Data{}", p.display()));
        if !data(&t).is_dir() {
            eprintln!("{} is not on the data volume: the firmlink case not run", t.display());
            return;
        }
        for f in ["fl.md", "fl2.md", "fl3.md", "sub/x.md"] {
            std::fs::write(t.join(f), "x").unwrap();
        }
        assert_eq!(firmlinked(&data(&t.join("fl.md"))), Some(t.join("fl.md")));
        assert_eq!(firmlinked(Path::new("/System/Volumes/Data/private/tmp")).as_deref(), Some(Path::new("/private/tmp")));
        assert_eq!(firmlinked(&t.join("fl.md")), None);
        assert_eq!(firmlinked(Path::new("/System/Volumes/Data")), None);
        let r = Rules::of(&[&format!("Read(/{}/fl.md)", t.display()), &format!("Read(/{}/fl2.md)", data(&t).display()), &format!("Read(/{}/sub/**)", data(&t).display())], &[], &t);
        for f in [t.join("fl2.md"), data(&t.join("fl2.md")), t.join("fl.md"), data(&t.join("fl.md")), t.join("sub/x.md"), data(&t.join("sub/x.md"))] {
            assert!(matches!(r.read(&f, &t), Verdict::Deny(..)), "{}", f.display());
        }
        assert_eq!(r.read(&t.join("fl3.md"), &t), Verdict::Free);
        assert_eq!(r.read(&data(&t.join("fl3.md")), &t), Verdict::Free);
        // (a rule written with spaces, which Claude Code does not read, taken as fewer took it
        // before: by the path it spells, its twin with no firmlink worked out)
        let spaced = Rules::of(&[&format!("Read( /{}/fl3.md )", data(&t).display())], &[], &t);
        assert_eq!(spaced.read(&t.join("fl3.md"), &t), Verdict::Free);
        assert!(matches!(spaced.read(&data(&t.join("fl3.md")), &t), Verdict::Deny(..)));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_bash_rule_is_also_read_with_its_escapes_taken_off() {
        // (the third check's finding 4: under Bash(cat x\(1\).txt) Claude Code denies
        // `cat 'x(1).txt'`; the rule as written still refuses what it refused before)
        let root = Path::new("/w/proj");
        let r = Rules::of(&["Bash(cat x\\(1\\).txt)", "Bash(echo a\\\\b)", "Bash(grep y\\(:*)"], &["Bash(cat \\(z\\))"], root);
        let v = |a: &[&str]| r.command(&os(a));
        for cmd in [&["cat", "x(1).txt"][..], &["/bin/cat", "x(1).txt"], &["cat", "x\\(1\\).txt"], &["echo", "a\\b"], &["grep", "y(", "f"], &["sh", "-c", "cat x(1).txt"]] {
            assert!(matches!(v(cmd), Verdict::Deny(..)), "{cmd:?}");
        }
        assert!(matches!(v(&["cat", "(z)"]), Verdict::Ask(ref t, _) if t == "Bash(cat \\(z\\))"));
        for cmd in [&["cat", "x(2).txt"][..], &["echo", "a\\c"], &["grep", "y"], &["cat", "z"]] {
            assert_eq!(v(cmd), Verdict::Free, "{cmd:?}");
        }
        // (`echo a\b`, the command Claude Code reads there, runs echo with the word ab: refused, as
        // fewer run cannot tell it from `echo ab`)
        assert!(matches!(v(&["echo", "ab"]), Verdict::Deny(..)));
        // (an allow rule as before: as written)
        let a = Rules { allow: parse_rule("Bash(cat x\\(1\\).txt)", &root.join("s.json"), root).into_iter().collect(), ..Rules::default() };
        assert!(!a.allows_command(&os(&["cat", "x(1).txt"])));
    }

    #[test]
    fn the_windows_hosts_policy_in_wsl() {
        // (the third check's finding 5, from Claude Code's program: in WSL it reads the Windows
        // host's policy when HKLM's Settings value or a managed settings file of C:\Program
        // Files\ClaudeCode turns wslInheritsWindowsSettings on; HKCU's when it does so itself)
        let answer = |key: &str, json: &str| format!("\r\nHKEY_{key}\\SOFTWARE\\Policies\\ClaudeCode\r\n    Settings    REG_SZ    {json}\r\n\r\n");
        assert_eq!(reg_value(&answer("LOCAL_MACHINE", r#"{"a":1}"#)).as_deref(), Some(r#"{"a":1}"#));
        assert_eq!(reg_value("x\n\tsettings\treg_expand_sz\t{} \r\n").as_deref(), Some("{}"));
        for none in ["    Settings    REG_DWORD    0x1\r\n", "Settings    REG_SZ    {}\r\n", "    Settings    REG_SZ    \r\n", "    SettingsX    REG_SZ    {}", ""] {
            assert_eq!(reg_value(none), None, "{none:?}");
        }
        let deny = |rule: &str, more: &str| format!(r#"{{"permissions":{{"deny":["{rule}"]}}{more}}}"#);
        let file = |text: &str| (json::parse_settings(text.as_bytes()).unwrap(), PathBuf::from("/mnt/c/Program Files/ClaudeCode/managed-settings.json"));
        let hklm = |more: &str| answer("LOCAL_MACHINE", &deny("Read(a)", more));
        let hkcu = |more: &str| answer("CURRENT_USER", &deny("Read(c)", more));
        let got = |files: Vec<(Json, PathBuf)>, lm: Option<&str>, cu: Option<&str>| -> Vec<String> { wsl_docs(files, lm, cu).iter().flat_map(|(j, _)| all_lists(j, "deny")).collect() };
        // (not turned on, or turned off: nothing of the host's)
        for off in ["", r#","wslInheritsWindowsSettings":false"#, r#","wslInheritsWindowsSettings":"false""#, r#","wslInheritsWindowsSettings":null"#] {
            assert!(got(vec![file(&deny("Read(f)", off))], Some(&hklm(off)), Some(&hkcu(r#","wslInheritsWindowsSettings":true"#))).is_empty(), "{off}");
        }
        // (on in HKLM, in a file, or a value Claude Code cannot read: the host's; HKCU's only when on there too)
        for on in [r#","wslInheritsWindowsSettings":true"#, r#","wslInheritsWindowsSettings":"true""#, r#","wslInheritsWindowsSettings":1"#] {
            assert_eq!(got(Vec::new(), Some(&hklm(on)), Some(&hkcu(""))), ["Read(a)"], "{on}");
            assert_eq!(got(vec![file(&deny("Read(f)", on))], Some(&hklm("")), Some(&hkcu(r#","wslInheritsWindowsSettings":"true""#))), ["Read(f)", "Read(a)", "Read(c)"], "{on}");
            assert_eq!(got(vec![file(&deny("Read(f)", on))], None, Some(&hkcu(r#","wslInheritsWindowsSettings":1"#))), ["Read(f)"], "{on}");
        }
        let docs = wsl_docs(Vec::new(), Some(&hklm(r#","wslInheritsWindowsSettings":true"#)), Some(&hkcu(r#","wslInheritsWindowsSettings":true"#)));
        assert_eq!(docs.iter().map(|(_, f)| f.display().to_string()).collect::<Vec<_>>(), [WSL_HKLM, WSL_HKCU]);
        assert!(names_value("\r\nHKEY_X\r\n    Settings    REG_DWORD    0x1\r\n") && !names_value("Settings    REG_SZ    {}") && !names_value(""));
    }

    // (a made-up reg.exe: a shell script)
    #[cfg(unix)]
    #[test]
    fn reg_exe_is_asked_once_for_many_commands() {
        // (a check of this work found every reading command in WSL starting reg.exe twice; Claude
        // Code asks when it starts and every 30 minutes: the answer is noted, taken while under 30
        // minutes old, asked again at a session's start, and kept when reg.exe gives none. The
        // second check of this work: no answer is asked again a minute later, and one ask waits
        // 5 seconds at most in all. Each step that waits for an answer may wait a minute, and one
        // that must not get an answer sleeps two: the made-up reg.exe once took over 2 seconds on
        // a busy machine)
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, Instant};
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-reg", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let reg = d.join("reg.exe");
        // (its answers in DIR/hklm and DIR/hkcu, none when the file is not there; DIR/key answers
        // about the HKLM key itself, DIR/folder lists HKLM\SOFTWARE\Policies; DIR/X.code an exit
        // with nothing said, DIR/X.sleep no end; DIR/german its errors in German)
        let script = r#"#!/bin/sh
echo "$2 $3" >> 'DIR/asked'
case "$2|$3" in
  'HKLM\SOFTWARE\Policies|') [ -f 'DIR/folder' ] && { cat 'DIR/folder'; exit 0; }; exit 1 ;;
  'HKLM\SOFTWARE\Policies\ClaudeCode|') f='DIR/key' ;;
  HKLM*) f='DIR/hklm' ;;
  *) f='DIR/hkcu' ;;
esac
[ -f "$f.sleep" ] && exec sleep 120
[ -f "$f.code" ] && exit "$(cat "$f.code")"
if [ ! -f "$f" ]; then
  if [ -f 'DIR/german' ]; then echo 'FEHLER: Der angegebene Registrierungsschluessel oder Wert wurde nicht gefunden.' >&2
  else echo 'ERROR: The system was unable to find the specified registry key or value.' >&2; fi
  exit 1
fi
printf '\r\nHKEY_X\\SOFTWARE\\Policies\\ClaudeCode\r\n    Settings    REG_SZ    %s\r\n\r\n' "$(cat "$f")"
"#;
        std::fs::write(&reg, script.replace("DIR", &d.display().to_string())).unwrap();
        std::fs::set_permissions(&reg, std::fs::Permissions::from_mode(0o755)).unwrap();
        // (run once before: on Linux a program just written may not start while another test's
        // new process still holds it open)
        for _ in 0..200 {
            if std::process::Command::new(&reg).arg("ready").status().is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let note = d.join("windows-policy");
        // (the questions about the Settings value: two each time it is asked)
        let asked = || std::fs::read_to_string(d.join("asked")).map_or(0, |t| t.lines().filter(|l| l.ends_with("/v")).count());
        let value = |a: &(Option<String>, Option<String>)| (a.0.as_deref().and_then(reg_value), a.1.as_deref().and_then(reg_value));
        let noted = |n: &Path| {
            let j = json::parse(&std::fs::read(n).unwrap()).unwrap();
            let v = |k: &str| j.get(k).and_then(Json::str).and_then(reg_value);
            (v("hklm"), v("hkcu"), j.get("answered") == Some(&Json::Bool(true)))
        };
        let aged = |n: &Path, secs: i64| {
            let mut j = json::parse(&std::fs::read(n).unwrap()).unwrap();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
            j.set("asked", Json::from(now - secs));
            std::fs::write(n, j.to_string()).unwrap();
        };
        let limit = Duration::from_secs(60);
        std::fs::write(d.join("hklm"), r#"{"a":1}"#).unwrap();
        // (asked once, both keys; HKCU has none)
        let first = windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit);
        assert_eq!((value(&first), asked()), ((Some(r#"{"a":1}"#.into()), None), 2));
        assert!(note.is_file());
        // (taken from the note while under 30 minutes old, whatever reg.exe would say now)
        std::fs::write(d.join("hklm"), r#"{"a":2}"#).unwrap();
        std::fs::write(d.join("hkcu"), r#"{"c":1}"#).unwrap();
        assert_eq!((value(&windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit)), asked()), ((Some(r#"{"a":1}"#.into()), None), 2));
        // (a session's start asks again)
        assert_eq!((value(&windows_registry(&reg, Some(&note), 0, limit)), asked()), ((Some(r#"{"a":2}"#.into()), Some(r#"{"c":1}"#.into())), 4));
        // (a note 30 minutes old, or from the future, is asked again)
        for at in [1800i64, -120] {
            aged(&note, at);
            let before = asked();
            windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit);
            assert_eq!(asked(), before + 2, "{at}");
        }
        // (no answer about HKLM, reg.exe failing or too slow: the noted answer kept, and noted
        // again as no answer, so that it is not asked again for a minute, and then is)
        let held = (Some(r#"{"a":2}"#.to_string()), Some(r#"{"c":1}"#.to_string()));
        std::fs::write(d.join("hklm"), r#"{"a":3}"#).unwrap();
        std::fs::write(d.join("hklm.code"), "5").unwrap();
        assert_eq!(value(&windows_registry(&reg, Some(&note), 0, limit)), held);
        assert_eq!(noted(&note), (held.0.clone(), held.1.clone(), false));
        aged(&note, 50);
        let before = asked();
        assert_eq!((value(&windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit)), asked()), (held.clone(), before));
        aged(&note, 70);
        assert_eq!((value(&windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit)), asked()), (held.clone(), before + 2));
        // (answered again: kept 30 minutes again)
        std::fs::remove_file(d.join("hklm.code")).unwrap();
        aged(&note, 70);
        assert_eq!(value(&windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit)).0.as_deref(), Some(r#"{"a":3}"#));
        aged(&note, 70);
        let before = asked();
        windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit);
        assert_eq!(asked(), before);
        // (too slow: the whole ask stopped at its time, the noted answer kept)
        std::fs::write(d.join("hklm"), r#"{"a":2}"#).unwrap();
        windows_registry(&reg, Some(&note), 0, limit);
        std::fs::write(d.join("hklm.sleep"), "").unwrap();
        let t0 = Instant::now();
        assert_eq!(value(&windows_registry(&reg, Some(&note), 0, Duration::from_secs(1))), held);
        assert!(t0.elapsed() < Duration::from_secs(60), "{:?}", t0.elapsed());
        assert_eq!(noted(&note), (held.0.clone(), held.1.clone(), false));
        std::fs::remove_file(d.join("hklm.sleep")).unwrap();
        // (with none noted: none of HKLM's, HKCU's as given; noted so)
        let other = d.join("other-note");
        std::fs::write(d.join("hklm.code"), "5").unwrap();
        assert_eq!(value(&windows_registry(&reg, Some(&other), REG_KEPT_SECS, limit)), (None, Some(r#"{"c":1}"#.into())));
        std::fs::remove_file(d.join("hklm.code")).unwrap();
        // (in Claude Code's sandbox, a note of any age as it is, one of no answer too)
        let mut j = json::parse(&std::fs::read(&other).unwrap()).unwrap();
        j.set("asked", Json::from(1i64));
        std::fs::write(&other, j.to_string()).unwrap();
        let before = asked();
        assert_eq!((value(&windows_registry(&reg, Some(&other), u64::MAX, limit)), asked()), ((None, Some(r#"{"c":1}"#.into())), before));
        assert_eq!(noted(&other), (None, Some(r#"{"c":1}"#.into()), false));
        // (no value there, as reg.exe says, in English or, the key and its folder asked, in German:
        // an answer, noted; a folder that lists the key leaves no answer)
        std::fs::remove_file(d.join("hklm")).unwrap();
        for (german, folder, answered) in [(false, None, true), (true, Some("HKEY_LOCAL_MACHINE\\SOFTWARE\\Policies\\Google\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Policies\\Microsoft\r\n"), true), (true, Some("HKEY_LOCAL_MACHINE\\SOFTWARE\\Policies\\ClaudeCode\r\n"), false), (true, None, false)] {
            let _ = std::fs::remove_file(&note);
            std::fs::write(&note, r#"{"asked":1,"hklm":"    Settings    REG_SZ    {\"held\":1}","hkcu":null}"#).unwrap();
            let _ = std::fs::remove_file(d.join("german"));
            let _ = std::fs::remove_file(d.join("folder"));
            if german {
                std::fs::write(d.join("german"), "").unwrap();
            }
            if let Some(f) = folder {
                std::fs::write(d.join("folder"), f).unwrap();
            }
            let got = windows_registry(&reg, Some(&note), REG_KEPT_SECS, limit);
            assert_eq!(value(&got).0, if answered { None } else { Some(r#"{"held":1}"#.into()) }, "{german} {folder:?}");
            assert_eq!(noted(&note).2, answered, "{german} {folder:?}");
        }
        // (in German, the key asked after it taking too long: one time for the whole ask, not one
        // for each question)
        std::fs::write(d.join("german"), "").unwrap();
        let _ = std::fs::remove_file(d.join("folder"));
        std::fs::write(d.join("key.sleep"), "").unwrap();
        let t0 = Instant::now();
        assert_eq!(value(&windows_registry(&reg, Some(&note), 0, Duration::from_secs(2))).0.as_deref(), Some(r#"{"held":1}"#));
        assert!(t0.elapsed() < Duration::from_secs(60), "{:?}", t0.elapsed());
        assert!(reg_query(&reg, &["query", WSL_HKLM], Instant::now()).is_none(), "no question once the time has passed");
        std::fs::remove_file(d.join("key.sleep")).unwrap();
        std::fs::remove_file(d.join("german")).unwrap();
        // (no store: asked each time)
        let before = asked();
        windows_registry(&reg, None, REG_KEPT_SECS, limit);
        windows_registry(&reg, None, REG_KEPT_SECS, limit);
        assert_eq!(asked(), before + 4);
        assert_eq!(reg_query(&d.join("none"), &["query", WSL_HKLM], Instant::now() + limit), None);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn bash_rules_as_claude_code_matches_them() {
        // (a check of this work, against Claude Code 2.1.332: under Bash(cat \*) and Bash(cat \\*)
        // in JSON it denies `cat \*`, under Bash(cat  m.txt) `cat  m.txt`, under
        // Bash(cat ./**/m.txt) `cat ./m.txt`; fewer run ran each. It sees the words alone: the
        // same words written another way, which Claude Code runs, are refused too)
        let root = Path::new("/w/proj");
        let r = Rules::of(&["Bash(cat \\*)", "Bash(head  m.txt)", "Bash(tail ./**/m.txt)", "Bash(grep  -r *)", "Bash(sed  -n:*)", "Bash(echo \\* *)"], &["Bash(less \\\\*)"], root);
        let v = |a: &[&str]| r.command(&os(a));
        for cmd in [
            &["cat", "*"][..],
            &["cat", "\\*"],
            &["head", "m.txt"],
            &["tail", "./m.txt"],
            &["tail", "./a/b/m.txt"],
            &["grep", "-r", "x"],
            &["grep", "-r"],
            &["sed", "-n", "1p"],
            &["echo", "*", "x"],
            &["echo", "*"],
            &["env", "A=1", "cat", "*"],
            &["xargs", "tail", "./m.txt"],
        ] {
            assert!(matches!(v(cmd), Verdict::Deny(..)), "{cmd:?}");
        }
        assert!(matches!(v(&["less", "*"]), Verdict::Ask(ref t, _) if t == "Bash(less \\\\*)"));
        for cmd in [&["cat", "m.txt"][..], &["head", "ok.txt"], &["tail", "m.txt"], &["tail", "./am.txt"], &["grep", "x"], &["sed", "x"], &["less", "x"], &["printf", "a", "x"]] {
            assert_eq!(v(cmd), Verdict::Free, "{cmd:?}");
        }
        // (the second check of this work: `echo * x`, which Bash(echo \* *) covers, is `echo a x`
        // once the shell makes file names of the star; so `echo *`, the pattern's `P *` alone)
        for cmd in [&["echo", "a", "x"][..], &["echo", "a"]] {
            assert!(matches!(v(cmd), Verdict::Deny(..)), "{cmd:?}");
        }
        // (a rule of settings Claude Code does not read: as fewer matched it before)
        let mut old = Rules::of(&["Bash(tail ./**/m.txt)"], &[], root);
        old.deny[0].cc = false;
        assert_eq!(old.command(&os(&["tail", "./m.txt"])), Verdict::Free);
        assert!(matches!(old.command(&os(&["tail", "./a/m.txt"])), Verdict::Deny(..)));
        // (`~/` in an exact rule: the home folder, as the shell reads it)
        if let Some(home) = crate::defaults::home_var().and_then(|h| h.into_string().ok()) {
            let t = Rules::of(&["Bash(cat ~/.ssh/id_x)"], &[], root);
            assert!(matches!(t.command(&os(&["cat", &format!("{home}/.ssh/id_x")])), Verdict::Deny(..)));
        }
    }

    #[test]
    fn claude_codes_bash_matcher() {
        // (`iX` and `$yt` @306212529, as Claude Code 2.1.332's Bash deny and ask rules use them)
        for (p, t, hit) in [
            ("cat *", "cat", true),
            ("cat *", "cat x y", true),
            ("cat *", "catx", false),
            ("a/**/b", "a/b", true),
            ("a/**/b", "a/x/y/b", true),
            ("a/**/b", "ab", false),
            ("a/**/**/b", "a/b", true),
            ("a/**/b/**/c", "a/b/c", true),
            ("a/**/b/**/c", "a/x/b/y/c", true),
            ("/**/x", "/x", true),
            ("*.txt", "x.txt", true),
            ("x\\*", "x*", true),
            ("x\\*", "xy", false),
            ("x\\\\*", "x\\abc", true),
            ("x\\*y*", "x*yz", true),
            ("x\\y*", "x\\yz", true),
            ("  ls   -la  *", "ls -la x", true),
            ("git push *", "git  push \t origin", true),
            ("a*b*c", "abc", true),
            ("a*b*c", "aXbYc", true),
            ("a*b*c", "acb", false),
            ("a*b", "ab b", true),
            ("rm -rf /*", "rm -rf /", true),
            ("*", "anything", true),
            ("*x", "x", true),
            ("x*", "y", false),
            ("a\0*", "a", false),
        ] {
            assert_eq!(cc_wildcard(p, t), hit, "{p:?} {t:?}");
            // (its quick test never says no where the whole one says yes)
            assert!(may_start(p, t) || !hit, "{p:?} {t:?}");
        }
        assert!(may_start("cat *", "cat") && may_start(" ls  -la *", "ls\t-la x") && may_start("\\*x", "y") && may_start("cat\u{a0} *", "cat\u{a0}"));
        assert!(!may_start("git push *", "git pull") && !may_start("cat *", "catx") && !may_start("a b*", "ab"));
        assert_eq!(cc_bash_kind("x:*"), CcBash::Prefix("x"));
        assert_eq!(cc_bash_kind(":*"), CcBash::Exact(":*"));
        assert_eq!(cc_bash_kind("a\nb:*"), CcBash::Exact("a\nb:*"));
        assert_eq!(cc_bash_kind("cat \\*"), CcBash::Exact("cat \\*"));
        assert_eq!(cc_bash_kind("cat \\\\*"), CcBash::Wildcard("cat \\\\*"));
        assert_eq!(cc_bash_kind("cat *:*"), CcBash::Prefix("cat *"));
        assert_eq!(one_blank("a  b\tc \t d "), "a b c d ");
        assert!(cc_bash_text(&CcBash::Prefix("git  push"), "git push origin") && cc_bash_text(&CcBash::Prefix("git push"), "xargs git push x") && !cc_bash_text(&CcBash::Prefix("git push"), "git pushx"));
        // (what a shell reads from a text a rule covers: word_patterns, quotes and `\` out)
        let var = |n: &str| match n {
            "X" => Some("x1".to_string()),
            "SP" => Some("a  b".to_string()),
            "G" => Some("*.txt".to_string()),
            _ => None,
        };
        let pats = |t: &str, home: Option<&str>| word_patterns(&cc_bash_kind(t), home, &var);
        let one = |t: &str| pats(t, Some("/h")).into_iter().next();
        for (t, p) in [
            ("cat \\*", "cat \\*"),
            ("cat  m.txt", "cat m.txt"),
            ("cat 'x y' \"a\\\"b\\c\" a\\ b ''", "cat x y abc a b "),
            ("cat ~/x ~ a~ ~u", "cat /h/x /h a~ *"),
            ("a#b x\\\ny # c", "a#b xy "),
            ("echo $X \"$SP\" $SP ${X} $G $NONE $1 $(date) `id` $'\\t' $ x$", "echo x1 a  b a  b x1 * * * * * * $ x$"),
            ("cat m.tx?", "cat m.tx*"),
            ("cat m.t[x]t [ab", "cat m.t*t [ab"),
            ("cat {m,n}.txt {1..3} {} {a} test [ x ]", "cat *.txt * {} {a} test [ x ]"),
            ("cat {a,'b c'}", "cat *a*b c*"),
        ] {
            assert_eq!(one(t).as_deref(), Some(p), "{t:?}");
        }
        for none in ["x | y", "a; b", "x > y", "(x)", "cat 'open", "cat x\\", "echo $(date", "echo `id", "echo ${X", " cat x", "cat x "] {
            assert_eq!(pats(none, Some("/h")), Vec::<String>::new(), "{none:?}");
        }
        assert_eq!(one("cat ~/x").as_deref(), Some("cat /h/x"));
        assert_eq!(pats("cat ~/x", None), ["cat */x"]);
        assert_eq!(pats("git push:*", None), ["xargs git push", "git push", "xargs git push *", "git push *"]);
        assert_eq!(pats("git status :*", None), Vec::<String>::new());
        assert_eq!(pats("echo \"a:*", None), ["xargs echo a *", "echo a *"]);
        // (a wildcard pattern: its `*` any text, and after it, where a quote may be open or not,
        // quotes out and each expansion any text)
        assert_eq!(pats("nohup  \"cat\" * ", None), ["xargs nohup cat *", "nohup cat *", "xargs nohup cat", "nohup cat"]);
        assert_eq!(pats("cat * \"$HOME\" 'a' x? {b,c} ~ \\*", None), ["xargs cat * * a x* *b*c* * *", "cat * * a x* *b*c* * *"]);
        assert_eq!(pats("tail ./**/m.txt", None)[1], "tail ./**/m.txt");
        assert_eq!(unquoted("cat 'a b' \"c\\\"d\""), "cat a b cd");
        assert_eq!(written(&["cat".into(), "x (1).txt".into(), "*".into()]), ["cat x\\ \\(1\\).txt \\*".to_string(), "cat \"x (1).txt\" \"*\"".to_string()]);
    }

    #[test]
    fn bash_rules_cover_the_words_the_shell_makes() {
        // (the second check of this work's finding 3, against Claude Code 2.1.332: under
        // Bash(nohup "cat" *) it denies `nohup "cat"  ./\*`, under Bash(cat m.tx?), Bash(cat
        // m.t[x]t), Bash(cat {m,n}.txt) and Bash(cat $PWD/m.txt) that text; fewer run sees the words
        // the shell makes of it)
        let root = Path::new("/w/proj");
        let r = Rules::of(&["Bash(nohup \"cat\" *)", "Bash(cat m.tx?)", "Bash(head m.t[x]t)", "Bash(tail {m,n}.txt)", "Bash(less $PWD/m.txt)"], &[], root);
        let v = |a: &[&str]| r.command(&os(a));
        let pwd = shell_var("PWD").unwrap();
        for cmd in [&["nohup", "cat", "./*"][..], &["nohup", "cat"], &["cat", "m.txt"], &["head", "m.txt"], &["tail", "m.txt", "n.txt"], &["less", &format!("{pwd}/m.txt")]] {
            assert!(matches!(v(cmd), Verdict::Deny(..)), "{cmd:?}");
        }
        for cmd in [&["nohup", "tail", "x"][..], &["cat", "a.md"], &["head", "m.md"], &["less", "/elsewhere/m.md"], &["tail", "m.md"]] {
            assert_eq!(v(cmd), Verdict::Free, "{cmd:?}");
        }
        // (a common rule: as before)
        let c = Rules::of(&["Bash(rm -rf:*)", "Bash(git push:*)", "Bash(curl *)", "Bash(npm publish)"], &[], root);
        for cmd in [&["rm", "-rf", "x"][..], &["git", "push", "origin"], &["curl", "https://x"], &["npm", "publish"], &["xargs", "rm", "-rf"]] {
            assert!(matches!(c.command(&os(cmd)), Verdict::Deny(..)), "{cmd:?}");
        }
        for cmd in [&["rm", "x"][..], &["git", "pull"], &["npm", "publish", "--dry-run"], &["npm", "test"], &["git", "pushx"]] {
            assert_eq!(c.command(&os(cmd)), Verdict::Free, "{cmd:?}");
        }
    }

    #[test]
    fn a_rule_fewer_did_not_hold_is_matched_as_claude_code_matches_it() {
        // (the second check of this work's finding 4: Bash(git status :*), which Claude Code never
        // matches (it takes the blanks off a command's ends), refused `git status` when it came from
        // a file fewer 1.2.14 read over, as 1.2.14 matched the rules of the files it read; and a
        // --disallowedTools rule Claude Code does not hold, as fewer 1.2.14 matched it alone)
        let root = Path::new("/w/proj");
        let mut r = Rules::of(&["Bash(git status :*)", "Bash", "Bash(cat x\\(1\\).txt)"], &[], root);
        assert!(matches!(r.command(&os(&["git", "status"])), Verdict::Deny(ref t, _) if t == "Bash(git status :*)"));
        for x in r.deny.iter_mut() {
            x.was = false;
        }
        assert!(matches!(r.command(&os(&["git", "status"])), Verdict::Deny(ref t, _) if t == "Bash"), "a bare Bash rule: every command");
        r.deny.remove(1);
        assert_eq!(r.command(&os(&["git", "status"])), Verdict::Free);
        assert!(matches!(r.command(&os(&["cat", "x(1).txt"])), Verdict::Deny(..)));
        let mut d = Rules::of(&["Bash(cat y\\(2\\) z.txt)"], &[], root);
        assert!(matches!(d.command(&os(&["cat", "y(2) z.txt"])), Verdict::Deny(..)));
        d.deny[0].cc = false;
        assert_eq!(d.command(&os(&["cat", "y(2) z.txt"])), Verdict::Free);
        assert!(matches!(d.command(&os(&["cat", "y\\(2\\)", "z.txt"])), Verdict::Deny(..)), "as written, as 1.2.14");
        // (from a settings file in UTF-16LE: Claude Code's matcher alone)
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-perms-was", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::create_dir_all(dir.join(".claude")).unwrap();
        let text = r#"{"permissions":{"deny":["Bash(git status :*)","Bash(rm -rf:*)"]}}"#;
        let mut utf16 = vec![0xFF, 0xFE];
        utf16.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        for (bytes, refused) in [(text.as_bytes().to_vec(), true), (utf16, false)] {
            std::fs::write(dir.join(".claude").join("settings.json"), bytes).unwrap();
            let f = Rules::load_files(&dir, None);
            assert_eq!(matches!(f.command(&os(&["git", "status"])), Verdict::Deny(..)), refused);
            assert!(matches!(f.command(&os(&["rm", "-rf", "x"])), Verdict::Deny(..)));
        }
        // (--disallowedTools: a Bash rule only fewer's readings before give, as written alone)
        let line = crate::web::line_of(&["claude".to_string(), "--disallowedTools".into(), "Bash(cat y\\(2\\) z.txt),Read(a(b) c)".into()], Some(&dir));
        let mut l = Rules::load_files(&dir, Some(&dir));
        l.add_line(&line, &dir);
        assert_eq!(l.command(&os(&["cat", "y(2) z.txt"])), Verdict::Free);
        assert!(matches!(l.command(&os(&["cat", "y\\(2\\)", "z.txt"])), Verdict::Deny(..)));
        std::fs::write(dir.join("a(b) c"), "x").unwrap();
        assert!(matches!(l.read(&dir.join("a(b) c"), &dir), Verdict::Deny(..)));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
