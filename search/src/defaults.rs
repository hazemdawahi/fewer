//! Where fewer finds things when a FEWER_ setting is not given: the memory
//! store ~/.fewer, Claude Code's folder ~/.claude (or $CLAUDE_CONFIG_DIR) and its config file
//! ~/.claude.json, the `claude` program on PATH (else the one that comes with a code editor's
//! Claude Code extension), the system's opener for a page (`open`,
//! `xdg-open`), each agent's own folder where it is. In development (FEWER_DEV set, as the checks
//! set it, and every unit test) a setting comes from its variable only, so that no check or test
//! ever reads or writes the real home folder, or starts the real claude or a browser by itself.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Whether fewer runs in development: FEWER_DEV set, or a unit test.
pub fn dev() -> bool {
    cfg!(test) || var("FEWER_DEV").is_some()
}

fn var(k: &str) -> Option<OsString> {
    std::env::var_os(k).filter(|v| !v.is_empty())
}

/// The home folder's variable: HOME; on Windows USERPROFILE first, as Claude Code finds its
/// folder there (Node's os.homedir), then HOME (cmd and PowerShell have no HOME).
pub fn home_var() -> Option<OsString> {
    #[cfg(windows)]
    if let Some(h) = var("USERPROFILE") {
        return Some(h);
    }
    std::env::var_os("HOME")
}

/// A setting: its variable, else (not in development) its usual value on this machine.
pub fn setting(k: &str) -> Option<OsString> {
    var(k).or_else(|| if dev() { None } else { usual(k) })
}

/// The usual value of a setting (None: none known, or an agent's folder not there).
fn usual(k: &str) -> Option<OsString> {
    if k == "FEWER_CLAUDE_BIN" {
        // (a name: looked for on PATH, as a shell finds it)
        return Some("claude".into());
    }
    let home = home_var().filter(|v| !v.is_empty()).map(PathBuf::from).filter(|h| h.is_absolute())?;
    let claude = var("CLAUDE_CONFIG_DIR").map(PathBuf::from).filter(|d| d.is_absolute());
    let p = match k {
        "FEWER_HOME" => home.join(".fewer"),
        "FEWER_CLAUDE_DIR" => claude.unwrap_or_else(|| home.join(".claude")),
        // (an agent's folder only where it is: the sessions question names the agents found)
        "FEWER_CODEX_DIR" => var("CODEX_HOME").map(PathBuf::from).filter(|d| d.is_absolute()).unwrap_or_else(|| home.join(".codex")),
        "FEWER_CLINE_DIR" => editor_storage(&home, "Code").join("saoudrizwan.claude-dev"),
        "FEWER_CURSOR_DIR" => editor_storage(&home, "Cursor"),
        "FEWER_AIDER_DIR" => {
            let root = crate::store::project_root(&std::env::current_dir().ok()?);
            return root.join(".aider.chat.history.md").is_file().then(|| root.into_os_string());
        }
        _ => return None,
    };
    if matches!(k, "FEWER_CODEX_DIR" | "FEWER_CLINE_DIR" | "FEWER_CURSOR_DIR") && !p.is_dir() {
        return None;
    }
    Some(p.into_os_string())
}

/// An editor's globalStorage folder (VS Code's, Cursor's), where its extensions keep their data.
fn editor_storage(home: &Path, app: &str) -> PathBuf {
    let base = if cfg!(target_os = "macos") { home.join("Library/Application Support") } else { var("XDG_CONFIG_HOME").map(PathBuf::from).filter(|d| d.is_absolute()).unwrap_or_else(|| home.join(".config")) };
    base.join(app).join("User").join("globalStorage")
}

/// The code editors whose Claude Code extension comes with a claude of its own, for its panel,
/// and puts none on PATH: each with its folder in the home folder (on Windows %USERPROFILE%),
/// whose `extensions` folder holds the extensions the editor installed. Their servers too (a
/// remote machine, WSL or a container the editor works in), where fewer may run.
pub const EDITORS: [(&str, &str); 9] = [
    ("VS Code", ".vscode"),
    ("VS Code Insiders", ".vscode-insiders"),
    ("Cursor", ".cursor"),
    ("Windsurf", ".windsurf"),
    ("VSCodium", ".vscode-oss"),
    ("VS Code", ".vscode-server"),
    ("VS Code Insiders", ".vscode-server-insiders"),
    ("Cursor", ".cursor-server"),
    ("Windsurf", ".windsurf-server"),
];

/// The claude that comes with an editor's Claude Code extension, and the editor's name. As the
/// extension's packages hold it (Open VSX and the VS Code Marketplace, 2.1.333), it is
/// resources/native-binary/claude (claude.exe on Windows) in the folder the editor installed the
/// extension into: anthropic.claude-code-VERSION, then the platform it was built for
/// (anthropic.claude-code-2.1.333-darwin-arm64). Among every editor's: a build for this machine
/// first, then the newest version; only a program (a file that cannot run, or a folder, is passed
/// over: the old builds' Node script, resources/claude-code/cli.js, is not looked at).
pub fn editor_claude(home: &Path) -> Option<(PathBuf, &'static str)> {
    let name = if cfg!(windows) { "claude.exe" } else { "claude" };
    let here = platform();
    let first = binaries_dir();
    let mut found = Vec::new();
    for (i, (_, dir)) in EDITORS.iter().enumerate() {
        let Ok(rd) = std::fs::read_dir(home.join(dir).join("extensions")) else { continue };
        for e in rd.flatten() {
            let folder = e.file_name();
            let Some((version, built_for)) = folder.to_str().and_then(extension_build) else { continue };
            let elsewhere = !built_for.is_empty() && !built_for.eq_ignore_ascii_case(&here);
            let resources = e.path().join("resources");
            // (in one extension's folder, where the extension itself looks first: native-binaries,
            // then native-binary, where every package so far holds it)
            found.push((elsewhere, std::cmp::Reverse(version.clone()), i, 0, resources.join("native-binaries").join(&first).join(name)));
            found.push((elsewhere, std::cmp::Reverse(version), i, 1, resources.join("native-binary").join(name)));
        }
    }
    found.sort();
    found.into_iter().find(|f| crate::install::is_program(&f.4)).map(|(_, _, i, _, p)| (p, EDITORS[i].0))
}

/// Whether this Linux machine's C library is musl (Alpine), as the extension itself decides it:
/// musl's loader /lib/libc.musl-x86_64.so.1 (or -aarch64) is there. fewer's own Linux builds are
/// musl programs on every Linux, so how fewer was built says nothing about the machine.
fn musl_system() -> bool {
    ["/lib/libc.musl-x86_64.so.1", "/lib/libc.musl-aarch64.so.1"].iter().any(|p| Path::new(p).exists())
}

/// The folder the extension itself looks in first for its program, under
/// resources/native-binaries (darwin-arm64, linux-x64-musl, win32-x64...): no package holds it
/// yet (2.1.333), so a later one that moves the program there is still found.
fn binaries_dir() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        os => os,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        arch => arch,
    };
    format!("{os}-{arch}{}", if os == "linux" && musl_system() { "-musl" } else { "" })
}

/// In the name of the folder an editor installed Claude Code's extension into: its version, as
/// numbers, and the platform it was built for ("" when the name has none); None for another folder.
fn extension_build(folder: &str) -> Option<(Vec<u64>, &str)> {
    const NAME: &str = "anthropic.claude-code-";
    let rest = folder.get(NAME.len()..).filter(|_| folder[..NAME.len()].eq_ignore_ascii_case(NAME))?;
    let (version, built_for) = rest.split_once('-').unwrap_or((rest, ""));
    Some((version.split('.').map(|n| n.parse().ok()).collect::<Option<Vec<u64>>>()?, built_for))
}

/// The version of the Claude Code program `program`, read from where it lies, its links followed
/// (nothing is run, so what fewer asks of claude stays as it was): the native installer's
/// claude/versions/VERSION (claude.ai/install.sh links ~/.local/bin/claude to
/// ~/.local/share/claude/versions/2.1.332, as the benchmarks install it), a code editor's extension
/// folder (anthropic.claude-code-VERSION-platform), Homebrew's cask
/// (Caskroom/claude-code@latest/VERSION/claude) and npm's package (the package.json of
/// @anthropic-ai/claude-code in one of the four folders above it). None where it lies anywhere
/// else: never a guess.
pub fn claude_version(program: &Path) -> Option<String> {
    let real = std::fs::canonicalize(program).ok()?;
    let name = |p: &Path| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let numbers = |v: &str| {
        let parts: Vec<&str> = v.split('.').collect();
        (parts.len() == 3 && parts.iter().all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))).then(|| v.to_string())
    };
    let folder = real.parent()?;
    let above = folder.parent();
    if name(folder) == "versions" && above.is_some_and(|a| name(a) == "claude") {
        let file = name(&real);
        return numbers(file.strip_suffix(".exe").unwrap_or(&file));
    }
    if let Some(cask) = above
        && (name(cask) == "claude-code" || name(cask).starts_with("claude-code@"))
        && cask.parent().is_some_and(|c| name(c) == "Caskroom")
    {
        return numbers(&name(folder));
    }
    for dir in real.ancestors().skip(1).take(4) {
        if let Some((v, _)) = extension_build(&name(dir)) {
            return numbers(&v.iter().map(u64::to_string).collect::<Vec<_>>().join("."));
        }
        if let Ok(text) = std::fs::read(dir.join("package.json"))
            && let Ok(j) = crate::json::parse(&text)
            && j.get("name").and_then(crate::json::Json::str) == Some("@anthropic-ai/claude-code")
        {
            return j.get("version").and_then(crate::json::Json::str).and_then(numbers);
        }
    }
    None
}

/// This machine as VS Code names the platform of an extension's build (darwin-arm64, linux-x64,
/// alpine-x64, win32-x64...): its system and processor, Alpine for a Linux whose C library is
/// musl (musl_system).
fn platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        "linux" if musl_system() => "alpine",
        os => os,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "arm" => "armhf",
        arch => arch,
    };
    format!("{os}-{arch}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portable::PermissionsExt;

    /// A made-up home folder for a test, inside this crate's target folder.
    fn made_up_home(name: &str) -> PathBuf {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-defaults-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A file in a made-up Claude Code extension: `dir` the editor's folder in the home folder,
    /// `folder` the extension's, `rel` the file in it (`/` between its parts); `run` whether it
    /// can run (Mac and Linux: its execute bit). Its path.
    fn put(home: &Path, dir: &str, folder: &str, rel: &str, run: bool) -> PathBuf {
        let p = rel.split('/').fold(home.join(dir).join("extensions").join(folder), |p, c| p.join(c));
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(if run { 0o755 } else { 0o644 })).unwrap();
        p
    }

    #[test]
    fn claude_codes_version_from_where_it_lies() {
        let h = made_up_home("claude-version");
        let file = |rel: &str, text: &str| {
            let p = rel.split('/').fold(h.clone(), |p, c| p.join(c));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
            p
        };
        // the native installer's, its link followed; Homebrew's cask; an editor's extension;
        // npm's package
        let native = file(".local/share/claude/versions/2.1.332", "#!/bin/sh\n");
        assert_eq!(claude_version(&native).as_deref(), Some("2.1.332"));
        #[cfg(unix)]
        {
            std::fs::create_dir_all(h.join(".local").join("bin")).unwrap();
            let link = h.join(".local").join("bin").join("claude");
            std::os::unix::fs::symlink(&native, &link).unwrap();
            assert_eq!(claude_version(&link).as_deref(), Some("2.1.332"));
        }
        assert_eq!(claude_version(&file(".local/share/claude/versions/2.1.333.exe", "")).as_deref(), Some("2.1.333"));
        assert_eq!(claude_version(&file("Caskroom/claude-code@latest/2.1.332/claude", "")).as_deref(), Some("2.1.332"));
        assert_eq!(claude_version(&file("Caskroom/claude-code/2.1.331/claude", "")).as_deref(), Some("2.1.331"));
        assert_eq!(claude_version(&file(".vscode/extensions/anthropic.claude-code-2.1.332-darwin-arm64/resources/native-binary/claude", "")).as_deref(), Some("2.1.332"));
        file("lib/node_modules/@anthropic-ai/claude-code/package.json", "{\"name\":\"@anthropic-ai/claude-code\",\"version\":\"2.1.332\"}");
        assert_eq!(claude_version(&file("lib/node_modules/@anthropic-ai/claude-code/cli.js", "")).as_deref(), Some("2.1.332"));
        // anywhere else, or a name that is not a version: none
        file("lib/node_modules/other/package.json", "{\"name\":\"other\",\"version\":\"2.1.332\"}");
        for rel in ["lib/node_modules/other/cli.js", "bin/claude", "real-claude/claude", "elsewhere/versions/2.1.332", ".local/share/claude/versions/latest", "Caskroom/claude-code@latest/latest/claude"] {
            assert_eq!(claude_version(&file(rel, "")), None, "{rel}");
        }
        assert_eq!(claude_version(&h.join("none")), None);
        std::fs::remove_dir_all(&h).unwrap();
    }

    #[test]
    fn the_claude_of_an_editors_extension() {
        // (Windows: claude.exe; a claude without .exe does not run there)
        let (exe, other_name) = if cfg!(windows) { ("resources/native-binary/claude.exe", "resources/native-binary/claude") } else { ("resources/native-binary/claude", "resources/native-binary/claude.exe") };
        let here = platform();
        let ext = |v: &str| format!("anthropic.claude-code-{v}-{here}");
        // each editor's folder
        for (i, (name, dir)) in EDITORS.iter().enumerate() {
            let h = made_up_home(&format!("editor-{i}"));
            let p = put(&h, dir, &ext("2.1.333"), exe, true);
            assert_eq!(editor_claude(&h), Some((p, *name)), "{dir}");
            std::fs::remove_dir_all(&h).unwrap();
        }
        let h = made_up_home("versions");
        assert_eq!(editor_claude(&h), None);
        // the newest version by its numbers (2.1.100 after 2.1.99), whichever editor holds it
        let old = put(&h, ".vscode", &ext("2.1.99"), exe, true);
        assert_eq!(editor_claude(&h), Some((old.clone(), "VS Code")));
        let newest = put(&h, ".cursor", &ext("2.1.100"), exe, true);
        assert_eq!(editor_claude(&h), Some((newest.clone(), "Cursor")));
        // passed over: newer ones that are not a program (a folder; on Mac and Linux a file that
        // cannot run), the old builds' Node script, a claude named for another system, other
        // extensions and folders
        std::fs::create_dir_all(exe.split('/').fold(h.join(".vscode").join("extensions").join(ext("2.1.200")), |p, c| p.join(c))).unwrap();
        #[cfg(unix)]
        put(&h, ".windsurf", &ext("2.1.201"), exe, false);
        put(&h, ".vscode-insiders", "anthropic.claude-code-2.1.202", "resources/claude-code/cli.js", true);
        put(&h, ".vscode-oss", &ext("2.1.203"), other_name, true);
        for folder in ["anthropic.claude-code-insiders-2.1.204", "anthropic.claude-codex-2.1.205", "anthropic.claude-code-2.1.x", "ms-python.python-2026.1.0", ".obsolete"] {
            put(&h, ".vscode", folder, exe, true);
        }
        assert_eq!(editor_claude(&h), Some((newest.clone(), "Cursor")));
        // a build for another machine: only when there is none for this one
        let elsewhere = put(&h, ".vscode", &format!("anthropic.claude-code-2.1.300-{}", if here == "linux-x64" { "win32-arm64" } else { "linux-x64" }), exe, true);
        assert_eq!(editor_claude(&h), Some((newest.clone(), "Cursor")));
        // the name in other letters, a build with no platform named, and the same version in two
        // editors: the first in EDITORS' order
        let plain = put(&h, ".vscode-server", "Anthropic.claude-code-2.1.150", exe, true);
        assert_eq!(editor_claude(&h), Some((plain.clone(), "VS Code")));
        let first = put(&h, ".vscode", &ext("2.1.150"), exe, true);
        assert_eq!(editor_claude(&h), Some((first.clone(), "VS Code")));
        for p in [&old, &newest, &plain, &first] {
            std::fs::remove_file(p).unwrap();
        }
        assert_eq!(editor_claude(&h), Some((elsewhere, "VS Code")));
        std::fs::remove_dir_all(&h).unwrap();
        // in one extension's folder, where the extension itself looks first: native-binaries/<this
        // machine>, a later package's place, before native-binary; one for another machine there
        // is passed over
        let h = made_up_home("binaries");
        let program = if cfg!(windows) { "claude.exe" } else { "claude" };
        let usual = put(&h, ".vscode", &ext("2.1.333"), exe, true);
        put(&h, ".vscode", &ext("2.1.333"), &format!("resources/native-binaries/{}-elsewhere/{program}", binaries_dir()), true);
        assert_eq!(editor_claude(&h), Some((usual, "VS Code")));
        let later = put(&h, ".vscode", &ext("2.1.333"), &format!("resources/native-binaries/{}/{program}", binaries_dir()), true);
        assert_eq!(editor_claude(&h), Some((later, "VS Code")));
        std::fs::remove_dir_all(&h).unwrap();
    }

    #[test]
    fn platforms_as_vs_code_names_them() {
        assert_eq!(extension_build("anthropic.claude-code-2.1.333-darwin-arm64"), Some((vec![2, 1, 333], "darwin-arm64")));
        assert_eq!(extension_build("anthropic.claude-code-2.1.89"), Some((vec![2, 1, 89], "")));
        assert_eq!(extension_build("anthropic.claude-code-2.1.333-win32-x64"), Some((vec![2, 1, 333], "win32-x64")));
        for other in ["anthropic.claude-code-", "anthropic.claude-code-insiders-2.1.89", "anthropic.claude-codex-2.1.89", "anthropic.claude-code", "é"] {
            assert_eq!(extension_build(other), None, "{other}");
        }
        let want = match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "aarch64") => "darwin-arm64",
            ("macos", "x86_64") => "darwin-x64",
            ("linux", "x86_64") => if musl_system() { "alpine-x64" } else { "linux-x64" },
            ("linux", "aarch64") => if musl_system() { "alpine-arm64" } else { "linux-arm64" },
            ("windows", "x86_64") => "win32-x64",
            ("windows", "aarch64") => "win32-arm64",
            _ => return,
        };
        assert_eq!(platform(), want);
    }

    #[test]
    fn development_has_no_usual_places() {
        // (every unit test runs as development: no setting comes from the real home folder)
        assert!(dev());
        if std::env::var_os("FEWER_HOME").is_none() {
            assert_eq!(setting("FEWER_HOME"), None);
        }
        assert_eq!(setting("FEWER_NOT_A_SETTING"), None);
    }
}
