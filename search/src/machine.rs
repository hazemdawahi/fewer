//! The machine line (1.3; SkillsBench, 2026-12-09: Claude spent requests finding out what the
//! container had: `pip install` refused without --break-system-packages in 3 of 20 trials,
//! python-pptx missing, pdftotext missing). For a message whose first reply read-ahead gives a
//! data, office or media file, or a table in a message that surely orders a change (not a
//! question about a table alone, nor a job fewer cannot tell from one: ahead.rs data_named_in),
//! two lines on python3 and the programs a data job asks for, found by looking only: nothing is
//! run (not python3, not a shell), so the hook starts no program nobody allowed. Each part is
//! there only when fewer is sure of it:
//! - python3: the first file named python3 in a folder of the hook's PATH that is a regular file
//!   with an execute bit, as a shell finds it, and the file it leads to; a venv (pyvenv.cfg beside
//!   it or one folder up, as python3 finds one) named as one.
//! - its packages: in the package folders of a layout fewer knows, PACKAGES found or not found
//!   there, the folders named. Known: a venv (but one that takes the system's packages too); on
//!   Linux, Debian's and Ubuntu's (lib/python3/dist-packages) and the upstream one (python.org's
//!   images, conda, and any prefix laid out as they are: bin/python3.X beside lib/python3.X/os.py,
//!   as Homebrew's on Linux), but Fedora's lib64. Any other (macOS's, Homebrew's on macOS,
//!   PYTHONHOME set): no package part and no pip part. A venv's one lib/python3.X must be the
//!   version its python3 leads to; a compiled module counts with no tag, abi3, or this version's
//!   cpython tag only; a pip name in brackets after a module found only where its record
//!   (dist-info, egg-info) is in the same folder.
//! - pip: EXTERNALLY-MANAGED in its standard library's folder (not a venv), its pip 23 or later,
//!   and no pip setting that could change that: pip install into it needs --break-system-packages.
//! - PROGRAMS on the hook's PATH or not.
//!
//! Every folder looked in, every config file read (pyvenv.cfg, pip.conf) and the file a link
//! leads to pass the caller's `may` (read-ahead's: the session's Read rules). The line runs to
//! MAX_LINE characters at most.
//! `machine_line = off` in Fewer's config: no line; `machine_line = tables`: for every message
//! that names a CSV or TSV read-ahead tables too, whatever it asks (ahead.rs).
#![cfg_attr(not(unix), allow(dead_code))]

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The packages the line looks for: the name python3 imports, and the one pip installs when
/// they differ.
const PACKAGES: [(&str, &str); 14] = [
    ("pandas", ""),
    ("numpy", ""),
    ("openpyxl", ""),
    ("xlrd", ""),
    ("pptx", "python-pptx"),
    ("docx", "python-docx"),
    ("pypdf", ""),
    ("PyPDF2", ""),
    ("pdfplumber", ""),
    ("fitz", "PyMuPDF"),
    ("PIL", "Pillow"),
    ("pytesseract", ""),
    ("cv2", ""),
    ("lxml", ""),
];

/// The programs the line looks for on PATH.
const PROGRAMS: [&str; 10] = ["pdftotext", "pdfinfo", "qpdf", "tesseract", "soffice", "libreoffice", "tshark", "tcpdump", "ffmpeg", "fc-list"];

/// A PATH of more folders than this: no line.
const MAX_PATH_DIRS: usize = 100;
/// A package folder of more names than this: no package part.
const MAX_ENTRIES: usize = 20_000;
/// The most bytes of a pyvenv.cfg or a pip config read.
const MAX_CONFIG: u64 = 65_536;
/// More XDG_CONFIG_DIRS folders than this: no pip part.
const MAX_CONFIG_DIRS: usize = 20;
/// The most characters of the machine line: past it, the line without its package and pip part;
/// still past it, none.
pub(crate) const MAX_LINE: usize = 1_500;

/// The variables that change where python3 looks for packages or what pip does.
const VARS: [&str; 7] = ["PYTHONHOME", "PYTHONNOUSERSITE", "PYTHONUSERBASE", "PIP_BREAK_SYSTEM_PACKAGES", "PIP_CONFIG_FILE", "XDG_CONFIG_HOME", "XDG_CONFIG_DIRS"];

/// What the line looks from: the hook's PATH, HOME and VARS; `etc`: /etc (a made-up one in the
/// tests); the project's folder (a relative folder of PATH is in it); `linux`: Debian's and the
/// upstream layout known.
#[derive(Clone, Debug)]
pub(crate) struct Seen {
    pub path: Option<OsString>,
    pub home: Option<PathBuf>,
    pub vars: Vec<(String, OsString)>,
    pub etc: PathBuf,
    pub cwd: PathBuf,
    pub linux: bool,
}

impl Seen {
    /// This hook's.
    pub(crate) fn real(cwd: &Path) -> Seen {
        Seen {
            path: std::env::var_os("PATH"),
            home: crate::defaults::home_var().map(PathBuf::from),
            vars: VARS.iter().filter_map(|k| std::env::var_os(k).map(|v| (k.to_string(), v))).collect(),
            etc: PathBuf::from("/etc"),
            cwd: cwd.to_path_buf(),
            linux: cfg!(target_os = "linux"),
        }
    }

    /// The one read-ahead looks from: this hook's.
    #[cfg(not(test))]
    pub(crate) fn here(cwd: &Path) -> Seen {
        Seen::real(cwd)
    }

    /// In the unit tests, TEST_SEEN's, else none: no PATH, no line.
    #[cfg(test)]
    pub(crate) fn here(cwd: &Path) -> Seen {
        TEST_SEEN.with(|t| t.borrow().clone()).unwrap_or(Seen { path: None, home: None, vars: Vec::new(), etc: PathBuf::from("/etc"), cwd: cwd.to_path_buf(), linux: false })
    }

    fn var(&self, k: &str) -> Option<&OsString> {
        self.vars.iter().find(|(n, _)| n == k).map(|(_, v)| v)
    }
}

#[cfg(test)]
thread_local! {
    /// The Seen read-ahead's unit tests give Seen::here.
    pub(crate) static TEST_SEEN: std::cell::RefCell<Option<Seen>> = const { std::cell::RefCell::new(None) };
}

/// Whether a file is data, office or media by its first bytes: an Office zip (.xlsx, .docx,
/// .pptx), an older Office file, a PDF, a picture, a pcap, sound or video.
pub(crate) fn data_file(p: &Path) -> bool {
    use std::io::Read;
    let mut b = Vec::with_capacity(4096);
    let Ok(f) = std::fs::File::open(p) else { return false };
    if f.take(4096).read_to_end(&mut b).is_err() {
        return false;
    }
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let at = |i: usize, m: &[u8]| b.len() >= i + m.len() && &b[i..i + m.len()] == m;
    let office = at(0, b"PK\x03\x04") && (matches!(ext.as_str(), "xlsx" | "xlsm" | "docx" | "pptx") || b.windows(19).any(|w| w == b"[Content_Types].xml"));
    let pcap = [[0xd4, 0xc3, 0xb2, 0xa1], [0xa1, 0xb2, 0xc3, 0xd4], [0x4d, 0x3c, 0xb2, 0xa1], [0xa1, 0xb2, 0x3c, 0x4d]].iter().any(|m| at(0, m))
        || at(0, &[0x0a, 0x0d, 0x0d, 0x0a]) && (at(8, &[0x1a, 0x2b, 0x3c, 0x4d]) || at(8, &[0x4d, 0x3c, 0x2b, 0x1a]));
    let picture = at(0, b"\x89PNG\r\n\x1a\n") || at(0, &[0xff, 0xd8, 0xff]) || at(0, b"GIF87a") || at(0, b"GIF89a") || at(0, b"II*\0") || at(0, b"MM\0*");
    let media = at(0, b"RIFF") && (at(8, b"WEBP") || at(8, b"WAVE") || at(8, b"AVI ")) || at(4, b"ftyp") || at(0, b"OggS") || at(0, b"fLaC") || at(0, &[0x1a, 0x45, 0xdf, 0xa3]) || at(0, b"ID3") && b.len() > 4 && b[3] < 10;
    // (first bytes that are text, as "%PDF-1.4 is the header" or "GIF89a notes" in a .md: data only
    // with a name of its kind)
    let binary = b.contains(&0) || std::str::from_utf8(&b).is_err_and(|e| e.error_len().is_some());
    let named = matches!(
        ext.as_str(),
        "pdf" | "png" | "jpg" | "jpeg" | "gif" | "tif" | "tiff" | "webp" | "wav" | "avi" | "mp4" | "m4a" | "m4v" | "mov" | "3gp" | "heic" | "avif" | "ogg" | "oga" | "opus" | "flac" | "mkv" | "webm" | "mp3" | "pcap" | "pcapng" | "cap" | "xls" | "doc" | "ppt" | "msg"
    );
    office || (binary || named) && (at(0, &[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) || at(0, b"%PDF-") || pcap || picture || media)
}

/// The machine line: its two lines, each ending in a line end; "" when fewer is not sure of the
/// folders of PATH (not set, more than MAX_PATH_DIRS, one `may` refuses) or on Windows.
#[cfg(unix)]
pub(crate) fn lines(s: &Seen, may: &dyn Fn(&Path) -> bool) -> String {
    let Some(dirs) = path_dirs(s) else { return String::new() };
    if !dirs.iter().all(|d| may(d)) {
        return String::new();
    }
    let (head, more) = match which("python3", &dirs) {
        None => ("no python3 on the hook's PATH".to_string(), String::new()),
        Some(exe) => python(s, &exe, may),
    };
    let (on, off): (Vec<&str>, Vec<&str>) = PROGRAMS.iter().copied().partition(|p| which(p, &dirs).is_some());
    // (the hook runs on each message: what it saw as this one came in)
    let line = |python: &str| format!("fewer's hook looked at this machine as this message came in (it ran nothing): {python}\nprograms on the hook's PATH: {}; not on it: {}\n", list(&on), list(&off));
    let full = line(&format!("{head}{more}"));
    if full.len() <= MAX_LINE {
        return full;
    }
    let short = line(&head);
    if short.len() <= MAX_LINE { short } else { String::new() }
}

/// lines, on Windows: none (its layouts are not known here).
#[cfg(not(unix))]
pub(crate) fn lines(_: &Seen, _: &dyn Fn(&Path) -> bool) -> String {
    String::new()
}

fn list(v: &[&str]) -> String {
    if v.is_empty() { "none".to_string() } else { v.join(", ") }
}

/// The folders of PATH, in order, as a shell takes them: an empty or relative one in the
/// project's folder. None: no PATH, or more than MAX_PATH_DIRS.
#[cfg(unix)]
fn path_dirs(s: &Seen) -> Option<Vec<PathBuf>> {
    let dirs: Vec<PathBuf> = std::env::split_paths(s.path.as_ref()?).map(|d| if d.is_relative() { s.cwd.join(d) } else { d }).collect();
    (dirs.len() <= MAX_PATH_DIRS).then_some(dirs)
}

/// The first `name` in `dirs` that is a regular file (through a link) with an execute bit.
#[cfg(unix)]
fn which(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    dirs.iter().map(|d| d.join(name)).find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}

/// Where python3's packages are looked for: the folders there, in python3's order; its standard
/// library's folder (none for a venv); its prefix.
struct Layout {
    folders: Vec<PathBuf>,
    stdlib: Option<PathBuf>,
    prefix: PathBuf,
    /// Its version ("3.12").
    x: String,
}

/// The python3 part: its path, the file it leads to, a venv named; and apart, its packages and
/// pip where the layout is known ("" else).
#[cfg(unix)]
fn python(s: &Seen, exe: &Path, may: &dyn Fn(&Path) -> bool) -> (String, String) {
    let mut t = format!("python3 first on the hook's PATH: {}", exe.display());
    let Ok(real) = std::fs::canonicalize(exe) else { return (t, String::new()) };
    if real != exe {
        // (the file it leads to, named only where `may` lets fewer look)
        if !(may(&real) && real.parent().is_some_and(may)) {
            return (t, String::new());
        }
        t.push_str(&format!(" (it leads to {})", real.display()));
    }
    let venv = venv_of(exe, may);
    if let Ok(Some((root, _))) = &venv {
        t.push_str(&format!(", a venv: {}", root.display()));
    }
    let Ok(venv) = venv else { return (t, String::new()) };
    if s.var("PYTHONHOME").is_some() {
        return (t, String::new());
    }
    let Some(l) = layout(s, &real, venv.as_ref(), may) else { return (t, String::new()) };
    let Some((mut part, names)) = packages(&l, may) else { return (t, String::new()) };
    if let Some(pip) = pip(s, &l, &names, may) {
        part.push_str(&pip);
    }
    (t, part)
}

/// The venv `exe` is in, as python3 finds one: pyvenv.cfg in its folder or the one above; its
/// folder and the file's text. Err: a folder or file `may` refuses, or a pyvenv.cfg not read.
fn venv_of(exe: &Path, may: &dyn Fn(&Path) -> bool) -> Result<Option<(PathBuf, String)>, ()> {
    let Some(bin) = exe.parent() else { return Ok(None) };
    for root in [Some(bin), bin.parent()].into_iter().flatten() {
        if !may(root) {
            return Err(());
        }
        if let Some(t) = config_text(&root.join("pyvenv.cfg"), may)? {
            return Ok(Some((root.to_path_buf(), t)));
        }
    }
    Ok(None)
}

/// A config file's text, read only where `may` lets fewer read it and the file it leads to.
/// Ok(None): not there; Err: not read.
fn config_text(p: &Path, may: &dyn Fn(&Path) -> bool) -> Result<Option<String>, ()> {
    if std::fs::symlink_metadata(p).is_err() {
        return Ok(None);
    }
    if !may(p) {
        return Err(());
    }
    let real = std::fs::canonicalize(p).map_err(|_| ())?;
    if !(may(&real) && real.parent().is_some_and(may)) {
        return Err(());
    }
    small_text(&real).map(Some).ok_or(())
}

/// A file's text, MAX_CONFIG bytes at most; None when it cannot be read or is longer.
fn small_text(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    if !m.is_file() || m.len() > MAX_CONFIG {
        return None;
    }
    std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// A `key = value` line's value in a pyvenv.cfg.
fn cfg_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim().eq_ignore_ascii_case(key)).then(|| v.trim())
    })
}

/// A folder that is there, looked at only where `may` lets.
fn seen_dir(p: &Path, may: &dyn Fn(&Path) -> bool) -> bool {
    p.parent().is_some_and(may) && p.is_dir()
}

/// "3.12" from a folder or file name's version after "python" ("3.12", "3.13t"), checked.
fn version(x: &str) -> Option<&str> {
    let rest = x.strip_prefix("3.")?;
    let digits = rest.strip_suffix('t').unwrap_or(rest);
    (!digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit())).then_some(x)
}

/// The layout of the python3 that leads to `real` (`venv`: the one it is in), when fewer knows it.
fn layout(s: &Seen, real: &Path, venv: Option<&(PathBuf, String)>, may: &dyn Fn(&Path) -> bool) -> Option<Layout> {
    if let Some((root, cfg)) = venv {
        // (a venv that takes the system's packages too: the base's layout is not looked at)
        if cfg_value(cfg, "include-system-site-packages").is_none_or(|v| !v.eq_ignore_ascii_case("false")) {
            return None;
        }
        let lib = root.join("lib");
        if !may(&lib) {
            return None;
        }
        // (its one lib/python3.X folder)
        let mut xs: Vec<String> = Vec::new();
        for e in std::fs::read_dir(&lib).ok()?.take(MAX_ENTRIES) {
            let name = e.ok()?.file_name().into_string().ok()?;
            if name.strip_prefix("python").and_then(version).is_some() {
                xs.push(name);
            }
        }
        let [x] = xs.as_slice() else { return None };
        // (the version its python3 leads to: another's packages are not the ones it imports)
        let v = version(real.file_name()?.to_str()?.strip_prefix("python")?)?;
        if x.strip_prefix("python") != Some(v) {
            return None;
        }
        let site = lib.join(x).join("site-packages");
        return seen_dir(&site, may).then(|| Layout { folders: vec![site], stdlib: None, prefix: root.clone(), x: v.to_string() });
    }
    if !s.linux {
        return None;
    }
    let x = version(real.file_name()?.to_str()?.strip_prefix("python")?)?;
    let bin = real.parent()?;
    if bin.file_name()? != "bin" {
        return None;
    }
    let prefix = bin.parent()?;
    let lib = prefix.join("lib");
    let stdlib = lib.join(format!("python{x}"));
    if !(may(prefix) && may(&lib) && may(&stdlib) && stdlib.join("os.py").is_file()) {
        return None;
    }
    // (Fedora's and openSUSE's lib64: not known here)
    if prefix.join("lib64").exists() && (!may(&prefix.join("lib64")) || prefix.join("lib64").join(format!("python{x}")).exists()) {
        return None;
    }
    let mut look: Vec<PathBuf> = Vec::new();
    if s.var("PYTHONNOUSERSITE").is_none_or(|v| v.is_empty()) {
        let base = match s.var("PYTHONUSERBASE") {
            Some(b) if !b.is_empty() => PathBuf::from(b),
            Some(_) => return None,
            None => s.home.as_ref()?.join(".local"),
        };
        look.push(base.join("lib").join(format!("python{x}")).join("site-packages"));
    }
    let debian = lib.join("python3").join("dist-packages");
    if seen_dir(&debian, may) {
        look.push(prefix.join("local").join("lib").join(format!("python{x}")).join("dist-packages"));
        look.push(debian);
        look.push(stdlib.join("dist-packages"));
    } else {
        look.push(stdlib.join("site-packages"));
    }
    let mut folders = Vec::new();
    for f in look {
        if !f.parent().is_some_and(may) {
            return None;
        }
        if f.is_dir() {
            folders.push(f);
        }
    }
    Some(Layout { folders, stdlib: Some(stdlib), prefix: prefix.to_path_buf(), x: x.to_string() })
}

/// The package part: the folders looked in and PACKAGES found or not found there; with each
/// folder's names, in python3's order. None: no folder, or one not listed whole.
fn packages(l: &Layout, may: &dyn Fn(&Path) -> bool) -> Option<(String, Vec<HashSet<String>>)> {
    if l.folders.is_empty() {
        return None;
    }
    let mut names: Vec<HashSet<String>> = Vec::new();
    for f in &l.folders {
        if !may(f) {
            return None;
        }
        let mut n = HashSet::new();
        for e in std::fs::read_dir(f).ok()? {
            n.insert(e.ok()?.file_name().into_string().unwrap_or_default());
            if n.len() > MAX_ENTRIES {
                return None;
            }
        }
        names.push(n);
    }
    let mut found: Vec<String> = Vec::new();
    let mut not: Vec<String> = Vec::new();
    for (module, pip_name) in PACKAGES {
        let mut there = false;
        // (the project pip installs as this name: said for a module found only where its record is
        // beside it; the unrelated `fitz` or the old `docx` hold the same name)
        let mut recorded = false;
        for (f, n) in l.folders.iter().zip(&names) {
            match has_module(f, n, module, &l.x, may) {
                Some(true) => {
                    there = true;
                    recorded |= has_record(n, pip_name);
                }
                Some(false) => {}
                None => return None,
            }
        }
        let shown = if pip_name.is_empty() || there && !recorded { module.to_string() } else { format!("{module} ({pip_name})") };
        if there { found.push(shown) } else { not.push(shown) }
    }
    let folders: Vec<String> = l.folders.iter().map(|f| f.display().to_string()).collect();
    let word = if folders.len() == 1 { "folder" } else { "folders" };
    let f: Vec<&str> = found.iter().map(String::as_str).collect();
    let n: Vec<&str> = not.iter().map(String::as_str).collect();
    Some((format!("; in its package {word} {}: found {}; not found there: {}", folders.join(", "), list(&f), list(&n)), names))
}

/// Whether a folder's names `n` hold the record (dist-info, egg-info) of the project pip installs
/// as `pip_name`.
fn has_record(n: &HashSet<String>, pip_name: &str) -> bool {
    let norm = |s: &str| s.to_lowercase().replace(['-', '.'], "_");
    let want = norm(pip_name);
    n.iter().any(|x| {
        let Some(stem) = x.strip_suffix(".dist-info").or_else(|| x.strip_suffix(".egg-info")) else { return false };
        stem.split_once('-').is_some_and(|(name, _)| norm(name) == want)
    })
}

/// Whether folder `f` (its names `n`) holds `module` for python `x` ("3.12"): a package folder
/// with its __init__.py, a module file, or a compiled one with no tag, abi3, or x's cpython tag
/// (another version's is not imported). None: a package folder `may` refuses.
fn has_module(f: &Path, n: &HashSet<String>, module: &str, x: &str, may: &dyn Fn(&Path) -> bool) -> Option<bool> {
    let tag = format!("cpython-{}-", x.replace('.', ""));
    let compiled = |r: &str| r == "so" || r == "abi3.so" || r.starts_with(&tag) && r.ends_with(".so");
    if n.contains(&format!("{module}.py")) || n.iter().any(|x| x.strip_prefix(module).and_then(|r| r.strip_prefix('.')).is_some_and(compiled)) {
        return Some(true);
    }
    if !n.contains(module) {
        return Some(false);
    }
    let dir = f.join(module);
    if !may(&dir) {
        return None;
    }
    Some(dir.join("__init__.py").is_file())
}

/// The pip part, only when sure: EXTERNALLY-MANAGED in its standard library's folder, the pip
/// python3 imports first 23 or later, and no pip variable or pip config that could say otherwise.
fn pip(s: &Seen, l: &Layout, names: &[HashSet<String>], may: &dyn Fn(&Path) -> bool) -> Option<String> {
    let stdlib = l.stdlib.as_ref()?;
    let mark = stdlib.join("EXTERNALLY-MANAGED");
    if !(may(stdlib) && mark.is_file()) || s.var("PIP_BREAK_SYSTEM_PACKAGES").is_some() || s.var("PIP_CONFIG_FILE").is_some() {
        return None;
    }
    // (pip's config files: global, user, site; one that says "break" anywhere, or is not read: not sure)
    let mut configs: Vec<PathBuf> = vec![s.etc.join("pip.conf")];
    match s.var("XDG_CONFIG_DIRS") {
        Some(d) if !d.is_empty() => {
            let dirs: Vec<PathBuf> = std::env::split_paths(d).collect();
            if dirs.len() > MAX_CONFIG_DIRS {
                return None;
            }
            configs.extend(dirs.iter().map(|d| d.join("pip").join("pip.conf")));
        }
        _ => configs.push(s.etc.join("xdg").join("pip").join("pip.conf")),
    }
    let home = s.home.as_ref()?;
    match s.var("XDG_CONFIG_HOME") {
        Some(d) if !d.is_empty() => configs.push(PathBuf::from(d).join("pip").join("pip.conf")),
        _ => configs.push(home.join(".config").join("pip").join("pip.conf")),
    }
    configs.push(home.join(".pip").join("pip.conf"));
    configs.push(l.prefix.join("pip.conf"));
    for c in &configs {
        let dir = c.parent()?;
        if dir.exists() && !may(dir) {
            return None;
        }
        // (the file itself, and the one a link leads to, read only where `may` lets)
        match config_text(c, may) {
            Ok(None) => {}
            Ok(Some(t)) if !t.to_lowercase().contains("break") => {}
            _ => return None,
        }
    }
    // (the pip python3 imports: the first folder that holds it, its one dist-info's version)
    let at = l.folders.iter().zip(names).position(|(f, n)| has_module(f, n, "pip", &l.x, may) == Some(true))?;
    let mut infos = names[at].iter().filter_map(|x| x.strip_prefix("pip-")?.strip_suffix(".dist-info").or_else(|| x.strip_prefix("pip-")?.strip_suffix(".egg-info")));
    let ver = infos.next()?;
    if infos.next().is_some() {
        return None;
    }
    let major: u32 = ver.split('.').next()?.parse().ok()?;
    (major >= 23).then(|| format!("; {} is there: pip install into it (its pip {ver}) needs --break-system-packages", mark.display()))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A made-up machine's folder, real (macOS's temp folder is behind a link).
    fn root(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fewer-machine-{tag}-{}-{}", std::process::id(), crate::times::now_ms()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::canonicalize(&d).unwrap()
    }

    fn put(r: &Path, f: &str, text: &str, exec: bool) {
        let p = r.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        if exec {
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    fn link(r: &Path, from: &str, to: &str) {
        let p = r.join(from);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(to, p).unwrap();
    }

    /// A Debian or Ubuntu machine: python3 a link to python3.12, numpy from apt, pandas in
    /// /usr/local, cv2 in the user's site, pip 24.0 from apt; pdftotext on PATH, qpdf there but
    /// not executable.
    fn debian(r: &Path, mark: bool) {
        put(r, "usr/bin/python3.12", "", true);
        link(r, "usr/bin/python3", "python3.12");
        put(r, "usr/bin/pdftotext", "", true);
        put(r, "usr/bin/qpdf", "", false);
        put(r, "usr/lib/python3.12/os.py", "", false);
        if mark {
            put(r, "usr/lib/python3.12/EXTERNALLY-MANAGED", "[externally-managed]\n", false);
        }
        put(r, "usr/lib/python3/dist-packages/numpy/__init__.py", "", false);
        put(r, "usr/lib/python3/dist-packages/pip/__init__.py", "", false);
        put(r, "usr/lib/python3/dist-packages/pip-24.0.dist-info/METADATA", "", false);
        // (a folder of the name without its __init__.py: not the package)
        std::fs::create_dir_all(r.join("usr/lib/python3/dist-packages/lxml")).unwrap();
        put(r, "usr/local/lib/python3.12/dist-packages/pandas/__init__.py", "", false);
        put(r, "home/.local/lib/python3.12/site-packages/cv2.cpython-312-x86_64-linux-gnu.so", "", false);
        std::fs::create_dir_all(r.join("etc")).unwrap();
    }

    fn seen(r: &Path, path: &str) -> Seen {
        Seen { path: Some(OsString::from(path)), home: Some(r.join("home")), vars: Vec::new(), etc: r.join("etc"), cwd: r.join("proj"), linux: true }
    }

    fn all(_: &Path) -> bool {
        true
    }
    const ALL: &dyn Fn(&Path) -> bool = &all;

    #[test]
    fn this_machine_s_line_is_made_by_looking_only() {
        // (this machine's PATH: a line on any machine the tests run on, made in milliseconds)
        let start = std::time::Instant::now();
        let got = lines(&Seen::real(&std::env::temp_dir()), ALL);
        assert!(got.starts_with("fewer's hook looked at this machine as this message came in (it ran nothing): ") && got.contains("\nprograms on the hook's PATH: "), "{got}");
        assert!(start.elapsed() < std::time::Duration::from_secs(2), "{:?}", start.elapsed());
    }

    #[test]
    fn a_debian_machine_with_the_mark_says_where_it_looked_and_that_pip_needs_the_flag() {
        let r = root("debian");
        debian(&r, true);
        // (a folder of PATH that is not there: passed over, as a shell does)
        let s = seen(&r, &format!("{}:{}", r.join("nowhere/bin").display(), r.join("usr/bin").display()));
        let d = r.display();
        let want = format!(
            "fewer's hook looked at this machine as this message came in (it ran nothing): python3 first on the hook's PATH: {d}/usr/bin/python3 (it leads to {d}/usr/bin/python3.12); in its package folders {d}/home/.local/lib/python3.12/site-packages, {d}/usr/local/lib/python3.12/dist-packages, {d}/usr/lib/python3/dist-packages: found pandas, numpy, cv2; not found there: openpyxl, xlrd, pptx (python-pptx), docx (python-docx), pypdf, PyPDF2, pdfplumber, fitz (PyMuPDF), PIL (Pillow), pytesseract, lxml; {d}/usr/lib/python3.12/EXTERNALLY-MANAGED is there: pip install into it (its pip 24.0) needs --break-system-packages\nprograms on the hook's PATH: pdftotext; not on it: pdfinfo, qpdf, tesseract, soffice, libreoffice, tshark, tcpdump, ffmpeg, fc-list\n"
        );
        assert_eq!(lines(&s, ALL), want);
        // (a pip config that says "break": not sure, no pip part; nor with the variable set)
        put(&r, "etc/pip.conf", "[global]\nbreak-system-packages = true\n", false);
        let got = lines(&s, ALL);
        assert!(got.contains("not found there: openpyxl") && !got.contains("EXTERNALLY-MANAGED"), "{got}");
        std::fs::write(r.join("etc/pip.conf"), "[global]\nindex-url = https://example.org/simple\n").unwrap();
        assert_eq!(lines(&s, ALL), want, "a pip config that says nothing of it");
        let mut v = s.clone();
        v.vars.push(("PIP_BREAK_SYSTEM_PACKAGES".into(), "1".into()));
        assert!(!lines(&v, ALL).contains("EXTERNALLY-MANAGED"));
        // (no user site: PYTHONNOUSERSITE; no package part: PYTHONHOME)
        let mut v = s.clone();
        v.vars.push(("PYTHONNOUSERSITE".into(), "1".into()));
        assert!(lines(&v, ALL).contains(&format!("in its package folders {d}/usr/local/lib/python3.12/dist-packages, {d}/usr/lib/python3/dist-packages: found pandas, numpy; not found there: openpyxl")));
        let mut v = s.clone();
        v.vars.push(("PYTHONHOME".into(), "/x".into()));
        assert!(lines(&v, ALL).starts_with(&format!("fewer's hook looked at this machine as this message came in (it ran nothing): python3 first on the hook's PATH: {d}/usr/bin/python3 (it leads to {d}/usr/bin/python3.12)\nprograms")));
        // (pip older than 23, or none: no pip part)
        std::fs::rename(r.join("usr/lib/python3/dist-packages/pip-24.0.dist-info"), r.join("usr/lib/python3/dist-packages/pip-22.0.2.dist-info")).unwrap();
        assert!(!lines(&s, ALL).contains("EXTERNALLY-MANAGED"));
        // (a package folder the Read rules refuse: no package part, no pip part; a folder of PATH: no line)
        let refuse = |p: &Path| !p.ends_with("dist-packages");
        assert!(!lines(&s, &refuse).contains("package"));
        let refuse = |p: &Path| !p.ends_with("usr/bin");
        assert_eq!(lines(&s, &refuse), "");
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn without_the_mark_no_pip_part_and_an_unknown_layout_no_package_part() {
        let r = root("nomark");
        debian(&r, false);
        let s = seen(&r, &r.join("usr/bin").display().to_string());
        let got = lines(&s, ALL);
        assert!(got.contains("found pandas, numpy, cv2;") && !got.contains("pip") && !got.contains("EXTERNALLY"), "{got}");
        // (not Linux: macOS's and Homebrew's layouts are not known here)
        let mut mac = s.clone();
        mac.linux = false;
        let d = r.display();
        assert_eq!(
            lines(&mac, ALL),
            format!("fewer's hook looked at this machine as this message came in (it ran nothing): python3 first on the hook's PATH: {d}/usr/bin/python3 (it leads to {d}/usr/bin/python3.12)\nprograms on the hook's PATH: pdftotext; not on it: pdfinfo, qpdf, tesseract, soffice, libreoffice, tshark, tcpdump, ffmpeg, fc-list\n")
        );
        // (Fedora's lib64; a python3 that is no python3.X; no standard library: not known)
        for (tag, how) in [("lib64", 0), ("plain", 1), ("nostd", 2)] {
            let r = root(tag);
            debian(&r, true);
            match how {
                0 => put(&r, "usr/lib64/python3.12/os.py", "", false),
                1 => {
                    std::fs::remove_file(r.join("usr/bin/python3")).unwrap();
                    put(&r, "usr/bin/python3", "", true);
                }
                _ => std::fs::remove_file(r.join("usr/lib/python3.12/os.py")).unwrap(),
            }
            let got = lines(&seen(&r, &r.join("usr/bin").display().to_string()), ALL);
            assert!(got.contains("python3 first on the hook's PATH") && !got.contains("package") && !got.contains("pip"), "{tag}: {got}");
            let _ = std::fs::remove_dir_all(&r);
        }
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn the_upstream_layout_on_linux() {
        // (python.org's images: /usr/local/bin/python3 -> python3.12, its own site-packages)
        let r = root("upstream");
        put(&r, "usr/local/bin/python3.12", "", true);
        link(&r, "usr/local/bin/python3", "python3.12");
        put(&r, "usr/local/lib/python3.12/os.py", "", false);
        put(&r, "usr/local/lib/python3.12/site-packages/openpyxl/__init__.py", "", false);
        put(&r, "usr/local/lib/python3.12/site-packages/xlrd/__init__.py", "", false);
        let d = r.display();
        let got = lines(&seen(&r, &format!("{d}/usr/local/bin:{d}/usr/bin")), ALL);
        assert!(got.contains(&format!("; in its package folder {d}/usr/local/lib/python3.12/site-packages: found openpyxl, xlrd; not found there: pandas, numpy, pptx")), "{got}");
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn a_venv_is_named_and_its_own_folder_looked_in() {
        let r = root("venv");
        debian(&r, true);
        let d = r.display();
        link(&r, "proj/.venv/bin/python3", &format!("{d}/usr/bin/python3.12"));
        put(&r, "proj/.venv/pyvenv.cfg", &format!("home = {d}/usr/bin\ninclude-system-site-packages = false\nversion = 3.12.3\n"), false);
        put(&r, "proj/.venv/lib/python3.12/site-packages/pptx/__init__.py", "", false);
        put(&r, "proj/.venv/lib/python3.12/site-packages/PIL/__init__.py", "", false);
        put(&r, "proj/.venv/lib/python3.12/site-packages/python_pptx-1.0.2.dist-info/METADATA", "", false);
        put(&r, "proj/.venv/lib/python3.12/site-packages/pillow-11.0.0.dist-info/METADATA", "", false);
        // (a relative folder of PATH: in the project's folder)
        let s = seen(&r, &format!(".venv/bin:{d}/usr/bin"));
        assert_eq!(
            lines(&s, ALL),
            format!("fewer's hook looked at this machine as this message came in (it ran nothing): python3 first on the hook's PATH: {d}/proj/.venv/bin/python3 (it leads to {d}/usr/bin/python3.12), a venv: {d}/proj/.venv; in its package folder {d}/proj/.venv/lib/python3.12/site-packages: found pptx (python-pptx), PIL (Pillow); not found there: pandas, numpy, openpyxl, xlrd, docx (python-docx), pypdf, PyPDF2, pdfplumber, fitz (PyMuPDF), pytesseract, cv2, lxml\nprograms on the hook's PATH: pdftotext; not on it: pdfinfo, qpdf, tesseract, soffice, libreoffice, tshark, tcpdump, ffmpeg, fc-list\n"),
            "a venv's pip is not refused: no pip part"
        );
        // (one that takes the system's packages too: no package part; the venv still named)
        put(&r, "proj/.venv/pyvenv.cfg", "include-system-site-packages = true\n", false);
        let got = lines(&s, ALL);
        assert!(got.contains(&format!(", a venv: {d}/proj/.venv\n")) && !got.contains("package"), "{got}");
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn what_the_review_found_is_said_true_or_not_at_all() {
        // (the review of 2026-12-09)
        let r = root("review");
        debian(&r, true);
        let d = r.display();
        // (a venv whose one lib/python3.11 is not the 3.12 its python3 leads to: no package part)
        link(&r, "proj/.venv/bin/python3", &format!("{d}/usr/bin/python3.12"));
        put(&r, "proj/.venv/pyvenv.cfg", "include-system-site-packages = false\n", false);
        put(&r, "proj/.venv/lib/python3.11/site-packages/pandas/__init__.py", "", false);
        let venv = seen(&r, &format!(".venv/bin:{d}/usr/bin"));
        let got = lines(&venv, ALL);
        assert!(got.contains(", a venv: ") && !got.contains("package"), "{got}");
        // (its pyvenv.cfg refused as a file: not read, no venv said)
        let got = lines(&venv, &|p: &Path| !p.ends_with("pyvenv.cfg"));
        assert!(got.contains("python3 first on the hook's PATH: ") && !got.contains("a venv"), "{got}");
        // (another version's compiled module: not found; a pip name only beside its record)
        let site = r.join("home/.local/lib/python3.12/site-packages");
        std::fs::rename(site.join("cv2.cpython-312-x86_64-linux-gnu.so"), site.join("cv2.cpython-311-x86_64-linux-gnu.so")).unwrap();
        put(&r, "usr/lib/python3/dist-packages/fitz/__init__.py", "", false);
        put(&r, "usr/lib/python3/dist-packages/docx/__init__.py", "", false);
        put(&r, "usr/lib/python3/dist-packages/python_docx-1.1.0.dist-info/METADATA", "", false);
        let s = seen(&r, &format!("{d}/usr/bin"));
        let got = lines(&s, ALL);
        assert!(got.contains(": found pandas, numpy, docx (python-docx), fitz; not found there: ") && got.contains(", cv2, lxml; ") && got.contains("EXTERNALLY-MANAGED"), "{got}");
        // (a pip.conf refused as a file, its folder free: not read, no pip part)
        put(&r, "home/.config/pip/pip.conf", "[global]\nindex-url = https://example.invalid/simple\n", false);
        assert!(lines(&s, ALL).contains("EXTERNALLY-MANAGED"));
        let got = lines(&s, &|p: &Path| !p.ends_with("pip.conf"));
        assert!(got.contains("found pandas") && !got.contains("EXTERNALLY-MANAGED"), "{got}");
        // (a link that leads into a folder refused: where it leads not named)
        put(&r, "opt/py/bin/python3.12", "", true);
        link(&r, "bin3/python3", &format!("{d}/opt/py/bin/python3.12"));
        let opt = r.join("opt");
        let got = lines(&seen(&r, &format!("{d}/bin3")), &|p: &Path| !p.starts_with(&opt));
        assert!(got.contains(&format!("python3 first on the hook's PATH: {d}/bin3/python3\n")) && !got.contains("/opt/"), "{got}");
        // (a line past MAX_LINE: without its package and pip part)
        let long = r.join("x".repeat(200)).join("y".repeat(200));
        debian(&long, true);
        let got = lines(&seen(&long, &format!("{}/usr/bin", long.display())), ALL);
        assert!(got.len() <= MAX_LINE && got.contains("(it leads to ") && !got.contains("package"), "{got}");
        let _ = std::fs::remove_dir_all(&r);
    }

    #[test]
    fn no_python3_no_path_and_the_first_bytes_of_data() {
        let r = root("nopython");
        put(&r, "bin/ffmpeg", "", true);
        // (a folder named python3 is no program)
        std::fs::create_dir_all(r.join("bin2/python3")).unwrap();
        let s = seen(&r, &format!("{}:{}", r.join("bin2").display(), r.join("bin").display()));
        assert_eq!(lines(&s, ALL), "fewer's hook looked at this machine as this message came in (it ran nothing): no python3 on the hook's PATH\nprograms on the hook's PATH: ffmpeg; not on it: pdftotext, pdfinfo, qpdf, tesseract, soffice, libreoffice, tshark, tcpdump, fc-list\n");
        let mut none = s.clone();
        none.path = None;
        assert_eq!(lines(&none, ALL), "");
        for (f, b, data) in [
            ("a.pdf", &b"%PDF-1.7\n"[..], true),
            ("a.xlsx", b"PK\x03\x04rest", true),
            ("a.zip", b"PK\x03\x04..[Content_Types].xml", true),
            ("b.zip", b"PK\x03\x04plain", false),
            ("a.png", b"\x89PNG\r\n\x1a\n", true),
            ("a.jpg", b"\xff\xd8\xff\xe0", true),
            ("a.pcap", b"\xd4\xc3\xb2\xa1\x02\x00", true),
            ("a.pcapng", b"\x0a\x0d\x0d\x0a\x1c\x00\x00\x00\x4d\x3c\x2b\x1a", true),
            ("a.mp4", b"\x00\x00\x00\x18ftypmp42", true),
            ("a.xls", b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1", true),
            ("a.csv", b"a,b\n1,2\n", false),
            ("a.rs", b"fn main() {}\n", false),
            ("ID3.md", b"ID3 notes\n", false),
            // (text whose first bytes look like a kind's: no data file)
            ("ftyp.md", b"### ftyp boxes\n", false),
            ("id3.txt", b"ID3\tframes\n", false),
            ("gif.md", b"GIF89a header notes\n", false),
            ("pdf.md", b"%PDF-1.4 is the header\n", false),
            ("b.gif", b"GIF89a\x10\x00\x10\x00", true),
        ] {
            std::fs::write(r.join(f), b).unwrap();
            assert_eq!(data_file(&r.join(f)), data, "{f}");
        }
        assert!(!data_file(&r.join("missing.pdf")));
        let _ = std::fs::remove_dir_all(&r);
    }
}
