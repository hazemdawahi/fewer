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
//! other policy (its MDM profile, the server-managed settings Claude Code keeps: `policy`), the user's (Claude Code's folder: FEWER_CLAUDE_DIR, else
//! its usual place), the project's (.claude/settings.json and settings.local.json of the folder
//! Claude Code started in, the repository root's settings.local.json for a session started below
//! it, and in a worktree its main repository's, which Claude Code 2.1.332 reads for it), and in a
//! Claude Code session its own command line (the last --settings and --managed-settings, which it
//! holds to, --disallowedTools, --tools, a tool it leaves out (Read, Bash) as good as denied,
//! --project-config-root, --add-dir: web::session_line, read from the process CLAUDE_PID names,
//! whose own folder is the one it started in: its Bash tool's `cd` does not move it, so a command
//! run in a folder --add-dir adds is still held to the start folder's rules; in Claude Code's
//! sandbox, which keeps a command from reading it, as fewer's SessionStart hook noted it; its allow
//! rules count only for `test` and read-ahead, as before). When fewer cannot see every rule of a
//! session (that command line cannot be read and no note of it was made, or the session's program
//! sends rules over the initialize request), nothing is read or run (Verdict::Unseen). Deny and ask
//! rules come from each file as Claude Code reads it (json::parse_settings: a byte-order mark, a
//! lone surrogate, every value of a key given twice); allow rules and the project's bounds only as
//! before (the strict reading, a key's first value, the files fewer read before), never wider.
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
//!   real path too).
//! - The file the system opens: a path with a `..` is opened with a link to a folder before the
//!   `..` followed first (`deeplink/../d.txt` with deeplink leading to a/b/c opens a/b/d.txt, where
//!   Claude Code's Read, which works the `..` out on paper, finds no file), so that file is
//!   checked too, by the rules (its path, the paths a link at its end leads to, where it really
//!   is) and by the project's bounds.
//! - Each deny and ask rule of the settings fewer read before (1.2.13: the managed and the user's
//!   settings, those of this folder and every folder above it, and the command line as read-ahead
//!   and `test` read it) is also matched as fewer matched it then (its own globs, letter case
//!   kept), so that no file fewer refused before is read now; a rule of a folder above the one
//!   Claude Code started in, which Claude Code does not read, only so.
//! - An allow rule (which only lets a file outside the project's bounds be read) is matched as
//!   before, never wider: as written, letter case kept, `/path` of the managed settings from `/`.
//! - Bash(COMMAND): `cmd:*` and `cmd *` a command that is cmd or starts with cmd and a space;
//!   another `*` stands for any text; else the whole command. Bare `Bash` (or `Bash(*)`, or a bare
//!   deny or ask rule whose name takes Bash) is every command. As Claude Code 2.1.332 checks a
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
}

/// A deny or an ask rule as a Read rule: every file, or its patterns, each with where it starts.
#[derive(Debug)]
struct ReadRule {
    all: bool,
    pats: Vec<(From, Pattern)>,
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
/// Windows: the Settings value of HKLM's and HKCU's SOFTWARE\Policies\ClaudeCode) and the
/// server-managed settings Claude Code keeps in its folder `config` (remote-settings.json, or
/// CLAUDE_CODE_REMOTE_SETTINGS_PATH; and state/hybrid-settings*.json). Each document read, with
/// where it came from (one that cannot be read gives no rules).
fn policy(config: Option<&Path>) -> Vec<(Json, PathBuf)> {
    let mut docs: Vec<(Json, PathBuf)> = Vec::new();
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
                    docs.push((j, f));
                    continue;
                }
                let out = std::process::Command::new("/usr/bin/plutil")
                    .args(["-convert", "json", "-o", "-", "--"])
                    .arg(&f)
                    .stdin(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .output();
                if let Some(j) = out.ok().filter(|o| o.status.success()).and_then(|o| json::parse_settings(&o.stdout).ok()) {
                    docs.push((j, f));
                }
            }
        }
    }
    #[cfg(windows)]
    for (hive, name) in [(registry::HKLM, "HKLM"), (registry::HKCU, "HKCU")] {
        if let Some(j) = registry::settings(hive).ok().flatten().and_then(|text| json::parse_settings(text.as_bytes()).ok()) {
            docs.push((j, PathBuf::from(format!("{name}\\SOFTWARE\\Policies\\ClaudeCode"))));
        }
    }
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
        if let Some(j) = std::fs::read(&f).ok().and_then(|b| json::parse_settings(&b).ok()) {
            // (the settings, or a document that holds them)
            if let Some(s) = j.get("settings").filter(|s| matches!(s, Json::Obj(_))) {
                docs.push((s.clone(), f.clone()));
            }
            docs.push((j, f));
        }
    }
    docs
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
    Some(Rule { raw: text.to_string(), text: t.to_string(), tool, spec, file: file.to_path_buf(), root: root.to_path_buf(), also: None, at_start: root.parent().is_none(), old: true, cc: true })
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
    let mut contents: Vec<String> = Vec::new();
    match ccignore::split_rule(&r.raw) {
        (tool, None) if ccignore::names_tool(&tool, "Read") => all = true,
        (tool, Some(c)) if tool == "Read" => contents.push(c),
        _ => {}
    }
    if r.old && r.tool == "Read" {
        match r.spec.as_deref() {
            None | Some("" | "*") => all = true,
            Some(s) => {
                let c = ccignore::split_rule(&format!("Read({s})")).1.unwrap_or_else(|| s.to_string());
                if !contents.contains(&c) {
                    contents.push(c);
                }
            }
        }
    }
    let pats: Vec<(From, Pattern)> = contents
        .iter()
        .filter_map(|c| {
            let (from, pattern) = ccignore::split_pattern(c);
            Pattern::deny(&pattern).map(|p| (from, p))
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
            // (deny and ask rules: the file as Claude Code reads it, a byte-order mark, a lone
            // surrogate, every value of a key given twice; allow rules and the project's bounds
            // as before, never wider: the strict reading, a key's first value)
            if let Ok(s) = json::parse_settings(&bytes) {
                for (key, into) in [("deny", &mut r.deny), ("ask", &mut r.ask)] {
                    into.extend(all_lists(&s, key).iter().filter_map(|t| parse_rule(t, &file, &root)).map(|mut x| {
                        x.old = old;
                        x.cc = cc;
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
        for (s, file) in policy(claude.as_deref()) {
            for (key, into) in [("deny", &mut r.deny), ("ask", &mut r.ask)] {
                into.extend(all_lists(&s, key).iter().filter_map(|t| parse_rule(t, &file, Path::new("/"))).map(new_rule));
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
        let settings = line.settings.iter().map(|(j, d)| (j, d.clone().or_else(claude_tmp)));
        let docs = settings.chain(line.managed.iter().map(|j| (j, None)));
        for (s, dir) in docs {
            for (key, into) in [("deny", &mut self.deny), ("ask", &mut self.ask)] {
                into.extend(all_lists(s, key).iter().filter_map(|t| parse_rule(t, &file, &base)).map(|mut r| {
                    r.at_start = dir.is_none();
                    r.also = dir.clone();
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
                let Some(s) = std::fs::read(&f).ok().and_then(|b| json::parse_settings(&b).ok()) else { continue };
                for (key, into) in [("deny", &mut self.deny), ("ask", &mut self.ask)] {
                    into.extend(all_lists(&s, key).iter().filter_map(|t| parse_rule(t, &f, &base)).map(|mut r| {
                        r.at_start = true;
                        new_rule(r)
                    }));
                }
            }
        }
        self.deny.extend(line.disallowed.iter().filter_map(|t| parse_rule(t, &file, &base)).map(|mut r| {
            r.at_start = true;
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

    /// Rules given directly (tests).
    #[cfg(test)]
    fn of(deny: &[&str], ask: &[&str], root: &Path) -> Rules {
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
        // normalizes it (NFC); and as fewer checked it before: as given and where it really is;
        // the file the system opens, each way too)
        let mut names: Vec<PathBuf> = Vec::new();
        for p in [abs.clone()].into_iter().chain(hops(&abs)).chain(real.clone()).chain(opened.iter().cloned()) {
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
        for (k, (from, pat)) in rr.pats.iter().enumerate() {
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
                if *from != From::Working && self.twin_covers((at.0, at.1, k), pat, f, names) {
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
    fn twin_covers(&self, key: (usize, usize, usize), pat: &Pattern, folder: &Path, names: &[(&PathBuf, ccignore::Parts)]) -> bool {
        let root = ccignore::parts(Path::new("/"));
        let k = (key.0, key.1, key.2, folder.to_path_buf());
        if let Some(t) = self.twins.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&k) {
            return t.as_ref().is_some_and(|t| names.iter().any(|(_, p)| t.covers_parts(&root, p)));
        }
        let t = pat.twin(folder, &|p| self.real_far(p));
        let hit = t.as_ref().is_some_and(|t| names.iter().any(|(_, p)| t.covers_parts(&root, p)));
        self.twins.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(k, t);
        hit
    }

    /// What the Bash rules say about running `argv` (as `fewer run` would, with no shell).
    pub fn command(&self, argv: &[OsString]) -> Verdict {
        let parts = command_parts(argv);
        let hit = |r: &Rule| is_bash(r) && parts.iter().any(|c| bash_covers(r.spec.as_deref(), c));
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
    /// rules (thousands of rules under the same folders).
    fn real_far(&self, p: &Path) -> PathBuf {
        if let Some(r) = self.found.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(p) {
            return r.clone();
        }
        let r = match crate::test::real(p) {
            Some(r) => r,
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
    // (Claude Code's reading: each command, its program's name alone, and what each wrapper at
    // its head runs, wrapper after wrapper)
    let mut todo: Vec<Vec<String>> = vec![words.clone()];
    let mut seen: Vec<Vec<String>> = Vec::new();
    while let Some(w) = todo.pop() {
        if w.is_empty() || seen.contains(&w) || seen.len() >= 64 {
            continue;
        }
        for s in [join(&w), w.join(" ")] {
            if !out.contains(&s) {
                out.push(s);
            }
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
    // (fewer's reading before)
    let mut w: &[String] = &words;
    loop {
        let Some(first) = w.first() else { break };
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
        out.push(join(w));
        out.push(w.join(" "));
    }
    // a shell's -c script, part by part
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
            settings,
            managed,
            project_config_root: pcr,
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
        assert!(p.iter().any(|(j, f)| list(j, "deny") == ["Read(**/*.key)"] && f.ends_with("remote-settings.json")), "{:?}", p.len());
        std::fs::write(claude.join("remote-settings.json"), "not json").unwrap();
        assert_eq!(policy(Some(&claude)).len(), before, "settings that are not JSON give no rules");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
