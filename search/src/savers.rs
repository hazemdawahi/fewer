//! The token savers in Claude Code's settings.json: install adds them at the developer's
//! yes, uninstall takes them away. What is added:
//! - a PostToolUse hook on Bash, `<fewer> hook post-bash`: after a build, test, lint or
//!   install command (or a log) with a long output, Claude reads its short view and the whole
//!   output is saved (hook.rs); the command itself runs as always, with the user's own approvals;
//! - a SessionStart hook, `<fewer> hook start`: the start card in new, resumed, cleared
//!   and compacted sessions;
//! - a UserPromptSubmit hook, `<fewer> hook ahead`: read-ahead, what a message names (files, a
//!   table, the last commit, a web page, a test run the user's rules allow) read and run before
//!   Claude's first reply (ahead.rs). Its "timeout" gives it ahead::HOOK_SECS (120 seconds, past
//!   read-ahead's own budgets): Claude Code's own limit on this event is 30, and a hook stopped at
//!   its limit gives nothing. The other three keep Claude Code's own (600 seconds). As 1.2.0 to
//!   1.2.3 wrote it, with no "timeout", it is given its time; a time the person set on it is
//!   kept, also through `fewer off` and on again (own_time).
//!
//! Nothing the developer set is changed: a hook of ours already there is not added again (one
//! from fewer in another place is pointed at this one). Every other key stays as it was, numbers
//! as written. Claude Code compacts long chats as it does without fewer: no `autoCompactWindow`
//! is written. Versions 1.0.0 to 1.2.0 wrote one (100,000: Claude Code then compacted near 67,000
//! tokens, not near the model's own limit); install, an update and `fewer on` take that line back
//! out, as `fewer off` and uninstall do, only while it is still fewer's own (take_back_window).
//! Uninstall takes away our hooks (wherever their fewer is). In development the settings file is
//! only the one in the folder set in FEWER_CLAUDE_DIR, never ~/.claude by itself.

use std::fs;
use std::io::Write;
use crate::portable::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::json::{self, Json};
use crate::sessions::Places;

/// The setting Claude Code's /autocompact writes, the developer's own: fewer writes none.
pub const WINDOW_KEY: &str = "autoCompactWindow";
/// The autoCompactWindow 1.0.0 to 1.2.0 wrote, with "lean:window" in fewer's record (savers.lean).
/// Taken back, never written now.
pub const LEAN_WINDOW: u64 = 100_000;
/// Every autoCompactWindow a version of fewer wrote: LEAN_WINDOW, and before 1.0.0 120,000 and
/// 150,000 (with no record of it). Where fewer's record is gone (no savers.lean in the store),
/// only these exact values are taken back as fewer's.
const PAST_WINDOWS: [u64; 3] = [LEAN_WINDOW, 120_000, 150_000];

/// Our hooks: (event, matcher, the argument after `hook`, the time given to it in seconds, its
/// "timeout": None for Claude Code's own).
const HOOKS: [(&str, Option<&str>, &str, Option<u64>); 13] = [
    ("PostToolUse", Some("Bash"), "post-bash", None),
    ("SessionStart", None, "start", None),
    ("PreCompact", None, "precompact", None),
    ("UserPromptSubmit", None, "ahead", Some(crate::ahead::HOOK_SECS)),
    // (1.2.8: which chat a /clear ended, for the handoff in the card after it)
    ("SessionEnd", None, "end", None),
    // (read-ahead's next parts, ahead::MORE: a long file the message names given whole, each hook
    // its own 10,000 characters in Claude Code; they read a file or two, Claude Code's own time)
    ("UserPromptSubmit", None, "ahead-2", None),
    ("UserPromptSubmit", None, "ahead-3", None),
    // (1.2.16: two more, a named file up to ~35,000 characters given whole)
    ("UserPromptSubmit", None, "ahead-4", None),
    ("UserPromptSubmit", None, "ahead-5", None),
    // (1.2.15: fewer's tool lines for helpers of Claude Code's own kinds; a helper's handoff past
    // its handoff point (60K, or 40K past its own start; ~100K before 1.3), checked after its
    // tools, out at once outside a helper)
    ("SubagentStart", None, "subagent-start", None),
    ("PostToolUse", Some(AGENT_SIZE_TOOLS), "agent-size", None),
    // (the main chat, as a helper's result comes back: Claude Code 2.1.332 runs a hook on the
    // Agent tool for the matcher "Agent" alone, not for it in a list such as "Read|Agent")
    ("PostToolUse", Some("Agent"), "agent-done", None),
    // (1.2.16: fewer's recipe for fewer steps added to a helper's job before it starts, with
    // read-ahead's view of what the job names: read-ahead's time, as it may run the tests)
    ("PreToolUse", Some("Agent"), "agent-job", Some(crate::ahead::HOOK_SECS)),
];

/// The tools after which a helper's size is checked: by name, never the web's (WebFetch,
/// WebSearch). A hook that could watch a web tool sends `fewer web` through a Claude Code helper
/// (web.rs watches: the person's hooks must run on it); with no matcher this one did, and every
/// `fewer web` lost its own reading (2026-12-03: T21, T22 "no page read").
pub const AGENT_SIZE_TOOLS: &str = "Bash|Read|Edit|MultiEdit|Write|Grep|Glob|NotebookEdit";

/// A word as a shell reads it back: quoted when it needs it. On Windows a Windows path (a
/// drive or a `\` in it) is written with `/` in double quotes, which Claude Code's two shells
/// for hooks there, cmd and Git Bash, read alike (Windows names never hold a `"`).
fn quoted(w: &str) -> String {
    #[cfg(windows)]
    if w.contains(':') || w.contains('\\') {
        return format!("\"{}\"", w.replace('\\', "/"));
    }
    let safe = !w.is_empty() && w.bytes().all(|c| c.is_ascii_alphanumeric() || b"/._-+@%:,=".contains(&c));
    if safe { w.to_string() } else { format!("'{}'", w.replace('\'', "'\\''")) }
}

/// A hook command of ours: "[FEWER_HOME=<store>] <program> hook <which>". Claude Code runs a
/// hook with its own environment, which has no FEWER_HOME (in development the store is found
/// only through it), so the store install was given is named in the command itself.
pub fn command(home: Option<&str>, me: &str, which: &str) -> String {
    match home {
        Some(h) => format!("FEWER_HOME={} {} hook {which}", quoted(h), quoted(me)),
        None => format!("{} hook {which}", quoted(me)),
    }
}

/// Whether a hook command is ours for `which`: fewer (in any folder, after settings
/// such as FEWER_HOME=...) with `hook <which>` and nothing else.
fn ours(cmd: &str, which: &str) -> bool {
    let Some(rest) = cmd.strip_suffix(&format!(" hook {which}")) else { return false };
    match &crate::hook::pipelines(rest)[..] {
        [pipe] if pipe.len() == 1 => crate::hook::program(&pipe[0]).is_some_and(|(name, args)| matches!(name, "fewer" | "fewer.exe") && args.is_empty()),
        _ => false,
    }
}

fn field<'a>(o: &'a mut Vec<(String, Json)>, key: &str, empty: Json) -> &'a mut Json {
    let i = match o.iter().position(|(k, _)| k == key) {
        Some(i) => i,
        None => {
            o.push((key.to_string(), empty));
            o.len() - 1
        }
    };
    &mut o[i].1
}

/// Our hook in an entry of a hooks list, as its command's place: (index in "hooks", command).
fn our_hook<'a>(entry: &'a Json, which: &str) -> Option<(usize, &'a str)> {
    let Some(Json::Arr(h)) = entry.get("hooks") else { return None };
    h.iter().enumerate().find_map(|(i, x)| x.get("command").and_then(Json::str).filter(|c| ours(c, which)).map(|c| (i, c)))
}

/// Our hook in a list of hook entries, the first: (its entry's index, its index in that entry's
/// "hooks", its command).
fn ours_in<'a>(list: &'a [Json], which: &str) -> Option<(usize, usize, &'a str)> {
    list.iter().enumerate().find_map(|(e, entry)| our_hook(entry, which).map(|(i, c)| (e, i, c)))
}

/// Whether our hook `h` is to be given its time: it has none (1.2.0 to 1.2.3 gave the read-ahead
/// hook none, so Claude Code stopped it at its own 30 seconds). A time there is kept, whatever it
/// is: no fewer before this one wrote one, so it is the person's.
fn untimed(h: &Json) -> bool {
    h.get("timeout").is_none()
}

/// Whether one of our hooks in `settings` is there without the time this version gives it (an
/// install of 1.2.0 to 1.2.3): add gives it, so an update changes the settings.
pub fn hook_time_missing(settings: &Json) -> bool {
    let Some(hooks) = settings.get("hooks") else { return false };
    HOOKS.iter().any(|(event, _, which, secs)| {
        let Some(Json::Arr(list)) = hooks.get(event) else { return false };
        secs.is_some() && ours_in(list, which).is_some_and(|(e, i, _)| list[e].get("hooks").and_then(Json::arr).is_some_and(|h| untimed(&h[i])))
    })
}

/// The time the person set on our read-ahead hook in `settings`, as JSON text: None when it has
/// none or ahead::HOOK_SECS (the one this version gives it), or is not there. `fewer off` and
/// uninstall take the hook out whole, so they keep this one in fewer's record
/// (savers.ahead_time), and add_with_time gives it back.
pub fn own_time(settings: &Json) -> Option<String> {
    let hooks = settings.get("hooks")?;
    HOOKS.iter().find_map(|(event, _, which, secs)| {
        let secs = (*secs)?;
        let Some(Json::Arr(list)) = hooks.get(event) else { return None };
        let (e, i, _) = ours_in(list, which)?;
        let t = list[e].get("hooks")?.arr()?.get(i)?.get("timeout")?;
        (*t != Json::from(secs)).then(|| t.to_string())
    })
}

/// add_with_time with no time kept (the tests').
#[cfg(test)]
pub fn add(settings: &mut Json, home: Option<&str>, me: &str) -> Result<Vec<String>, String> {
    add_with_time(settings, home, me, None)
}

/// Add the savers to `settings` (an object; anything else is an error, and nothing is changed),
/// the hooks naming this fewer (`me`) and the store (`home`, FEWER_HOME as install was
/// given it). `own`: the time the person set on our read-ahead hook, which `fewer off` or
/// uninstall kept (own_time, as JSON text), given to it in place of ahead::HOOK_SECS. What was
/// done, one line each.
pub fn add_with_time(settings: &mut Json, home: Option<&str>, me: &str, own: Option<&str>) -> Result<Vec<String>, String> {
    let mut after = settings.clone();
    let Json::Obj(top) = &mut after else { return Err("it does not hold a JSON object".into()) };
    let mut said = Vec::new();
    let Json::Obj(hooks) = field(top, "hooks", Json::Obj(Vec::new())) else { return Err("its \"hooks\" is not an object".into()) };
    let own = own.and_then(|t| json::parse(t.as_bytes()).ok());
    for (event, matcher, which, secs) in HOOKS {
        let cmd = command(home, me, which);
        // (the time a hook of ours gets where it has none: the person's own, kept, for the
        // read-ahead hook they set it on; else this version's)
        let secs = secs.map(|s| own.clone().filter(|_| which == "ahead").unwrap_or_else(|| Json::from(s)));
        let Json::Arr(list) = field(hooks, event, Json::Arr(Vec::new())) else { return Err(format!("its hooks.{event} is not a list")) };
        match ours_in(list, which).map(|(e, i, c)| (e, i, c == cmd)) {
            Some((e, i, same)) => {
                // (ours there: pointed at this fewer, and given its time where it has none)
                let mut done = Vec::new();
                if let Some(Json::Arr(mut h)) = list[e].get("hooks").cloned() {
                    if !same {
                        h[i].set("command", Json::from(cmd.as_str()));
                        done.push("pointed at this fewer".to_string());
                    }
                    if let Some(s) = &secs
                        && untimed(&h[i])
                    {
                        h[i].set("timeout", s.clone());
                        done.push(format!("given {s} seconds"));
                    }
                    if !done.is_empty() {
                        list[e].set("hooks", Json::Arr(h));
                    }
                }
                said.push(if done.is_empty() { format!("{event} hook there already: {cmd}") } else { format!("{event} hook {}: {cmd}", done.join(" and ")) });
            }
            None => {
                let mut entry = Vec::new();
                if let Some(m) = matcher {
                    entry.push(("matcher".to_string(), Json::from(m)));
                }
                let mut hook = Json::o(vec![("type", "command".into()), ("command", cmd.as_str().into())]);
                if let Some(s) = secs {
                    hook.set("timeout", s);
                }
                entry.push(("hooks".to_string(), Json::Arr(vec![hook])));
                list.push(Json::Obj(entry));
                said.push(format!("{event} hook added: {cmd}"));
            }
        }
    }
    *settings = after;
    Ok(said)
}

/// Take our hooks away (wherever their fewer is); lists and objects left empty by it are
/// removed. fewer's old autoCompactWindow line is take_back_window's. What was done.
pub fn remove(settings: &mut Json) -> Vec<String> {
    let mut said = Vec::new();
    let Json::Obj(top) = settings else { return said };
    if let Some(i) = top.iter().position(|(k, _)| k == "hooks")
        && let Json::Obj(hooks) = &mut top[i].1
    {
            for (event, _, which, _) in HOOKS {
                let Some(j) = hooks.iter().position(|(k, _)| k == event) else { continue };
                let Json::Arr(list) = &mut hooks[j].1 else { continue };
                for entry in list.iter_mut() {
                    let Some(Json::Arr(h)) = entry.get("hooks") else { continue };
                    let keep: Vec<Json> = h.iter().filter(|x| !x.get("command").and_then(Json::str).is_some_and(|c| ours(c, which))).cloned().collect();
                    if keep.len() < h.len() {
                        said.push(format!("{event} hook removed"));
                        entry.set("hooks", Json::Arr(keep));
                    }
                }
                // an entry left with no hook is removed, and a list left empty
                list.retain(|e| !matches!(e.get("hooks"), Some(Json::Arr(h)) if h.is_empty()));
                if list.is_empty() {
                    hooks.remove(j);
                }
            }
        if hooks.is_empty() {
            top.remove(i);
        }
    }
    said
}

/// Whether one of our hooks is in `settings`, naming fewer in any folder (the mark every
/// version of fewer left; install's on_already reads it too).
pub fn hooked(settings: &Json) -> bool {
    let Some(hooks) = settings.get("hooks") else { return false };
    HOOKS.iter().any(|(event, _, which, _)| matches!(hooks.get(event), Some(Json::Arr(list)) if list.iter().any(|e| our_hook(e, which).is_some())))
}

/// Take fewer's own old autoCompactWindow line back out of `settings`, which this version never
/// writes (install, an update and `fewer on`; `fewer off` and uninstall too). `record` is
/// savers.lean as fewer's store holds it (not full_records), None when the store holds no
/// savers.lean at all. Call it before fewer's hooks are taken out or added: it looks at the
/// ones there.
/// - "lean:window" in the record (1.0.0 to 1.2.0): the line goes while it is still LEAN_WINDOW;
///   a value the developer changed it to since is theirs, kept.
/// - no record at all (None: an install older than the record, or the store removed): the line
///   goes only where fewer's hooks or marks are there, and only at a value fewer wrote, exactly.
/// - a record without "lean:window", an empty one too (1.0.0 to 1.2.0 record what they wrote,
///   nothing when the developer had their own agent and the env values set, and the window was
///   there before fewer), or no mark of fewer: the window is the developer's, kept.
///
/// The record's claim is RETIRED, so the caller drops it from the record either way. Whether
/// the line was taken out.
pub fn take_back_window(settings: &mut Json, record: Option<&str>) -> bool {
    let claimed = record.is_some_and(|r| r.split(',').any(|p| p == "lean:window"));
    let marks = record.is_none() && (hooked(settings) || marked(settings));
    let Json::Obj(top) = settings else { return false };
    let Some(i) = top.iter().position(|(k, _)| k == WINDOW_KEY) else { return false };
    let is = |w: u64| top[i].1 == Json::Num(w.to_string());
    let fewers = if claimed { is(LEAN_WINDOW) } else { marks && PAST_WINDOWS.into_iter().any(is) };
    if fewers {
        top.remove(i);
    }
    fewers
}

/// Whether any of the savers is in `settings` (the tests').
#[cfg(test)]
pub fn present(settings: &Json) -> bool {
    let mut copy = settings.clone();
    !remove(&mut copy).is_empty()
}

/// The text of `v` as people write settings.json: two spaces a level, one field a line.
pub fn pretty(v: &Json) -> String {
    fn go(v: &Json, depth: usize, out: &mut String) {
        let pad = |n: usize, out: &mut String| out.extend(std::iter::repeat_n(' ', 2 * n));
        match v {
            Json::Arr(items) if !items.is_empty() => {
                out.push('[');
                for (k, x) in items.iter().enumerate() {
                    out.push_str(if k > 0 { ",\n" } else { "\n" });
                    pad(depth + 1, out);
                    go(x, depth + 1, out);
                }
                out.push('\n');
                pad(depth, out);
                out.push(']');
            }
            Json::Obj(fields) if !fields.is_empty() => {
                out.push('{');
                for (k, (key, x)) in fields.iter().enumerate() {
                    out.push_str(if k > 0 { ",\n" } else { "\n" });
                    pad(depth + 1, out);
                    json::write_str(key, out);
                    out.push_str(": ");
                    go(x, depth + 1, out);
                }
                out.push('\n');
                pad(depth, out);
                out.push('}');
            }
            _ => json::write(v, out),
        }
    }
    let mut out = String::new();
    go(v, 0, &mut out);
    out.push('\n');
    out
}

/// Claude Code's user settings file. In development only the one in the folder set in
/// FEWER_CLAUDE_DIR: never ~/.claude by itself.
pub fn settings_file(places: &Places) -> Result<PathBuf, String> {
    places.claude.as_ref().map(|d| d.join("settings.json")).map_err(|why| format!("Claude Code's folder is not known ({why})"))
}

/// The file's bytes (None when there is no file) and its settings ({} for no file).
pub fn read(file: &Path) -> Result<(Option<Vec<u8>>, Json), String> {
    match fs::read(file) {
        Ok(b) if b.iter().all(u8::is_ascii_whitespace) => Ok((Some(b), Json::Obj(Vec::new()))),
        Ok(b) => {
            let j = json::parse(&b).map_err(|e| format!("it is not JSON fewer can read ({e}), so it is left as it is"))?;
            Ok((Some(b), j))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((None, Json::Obj(Vec::new()))),
        Err(e) => Err(e.to_string()),
    }
}

/// How fewer names its copies of settings.json (every version since 1.0.0), in the file's folder
/// (beside the link when settings.json is one): this, then the time the copy was made,
/// YYYYMMDD-HHMMSS in local time, and -N for the Nth made in that second.
const COPY: &str = "settings.json.before-fewer-";

/// Write `new` over the file read as `was`: refused when the file changed since; the old file
/// kept next to it first, in a new copy only when no copy there holds it already (copy_of), the
/// copy's name returned either way; the new one written whole, then put in place.
pub fn write(file: &Path, was: Option<&[u8]>, new: &Json) -> Result<Option<PathBuf>, String> {
    let now = fs::read(file).ok();
    if now.as_deref() != was {
        return Err("it changed while fewer was reading it; nothing was written, run this again".into());
    }
    // (a file its owner made read-only, itself or the file a link names: theirs, never written
    // over; no copy made either)
    if fs::metadata(file).is_ok_and(|m| m.permissions().readonly()) {
        return Err("it is read-only, so nothing was written (make it writable, then run this again)".into());
    }
    let dir = file.parent().ok_or("it has no folder")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mode = fs::metadata(file).map(|m| m.permissions().mode() & 0o777).unwrap_or(0o600);
    // (a settings.json that is a link, as dotfiles keep it: the file it names is written, and the
    // link stays; the copy below is kept beside the link)
    let link = fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink());
    let target = if link { fs::canonicalize(file).map_err(|e| format!("it is a link fewer cannot follow ({e})"))? } else { file.to_path_buf() };
    // (fewer off and on make the same two files again and again: a copy that holds the file as it
    // is now is named, and no other made; never the file a link names, which is written now)
    let kept = was.and_then(|b| copy_of(dir, b, link.then_some(target.as_path())));
    let backup = match was {
        Some(b) if kept.is_none() => {
            // (named in local time, as answers show times)
            let (y, mo, d, h, mi, s, _) = crate::sys::local(crate::times::now_ms().div_euclid(1000));
            let mut name = format!("{COPY}{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}");
            let mut n = 1;
            while dir.join(&name).exists() {
                n += 1;
                name = format!("{COPY}{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}-{n}");
            }
            let p = dir.join(name);
            put(&p, b, mode)?;
            Some(p)
        }
        _ => kept,
    };
    let tdir = target.parent().ok_or("it has no folder")?;
    let tmp = tdir.join(format!(".settings.json.fewer-{}", std::process::id()));
    put(&tmp, pretty(new).as_bytes(), mode)?;
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        e.to_string()
    })?;
    Ok(backup)
}

/// The copy in `dir` that holds exactly `bytes`, if there is one: a regular file named as fewer
/// names its copies. A link or a folder with such a name is no copy, nor is `written` (the file a
/// settings.json that is a link names, written next), and a copy that cannot be read is passed
/// over. Sizes are compared first, so only a copy of the same size is read. Of several (versions
/// before this one made a new copy at every change), the oldest by its name, its time and then its
/// number: the first one made of that file, which is the original from before fewer when the file
/// is back as it was then, and the one people keep when they clear the others out by hand (the
/// founder kept the first of five), so the name fewer prints stays good. Copies are only read
/// here: never changed, renamed or removed.
fn copy_of(dir: &Path, bytes: &[u8], written: Option<&Path>) -> Option<PathBuf> {
    let mut same_size: Vec<(String, PathBuf)> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok().filter(|n| n.starts_with(COPY))?;
            // (the entry itself: a link is not followed)
            e.metadata().ok().filter(|m| m.is_file() && m.len() == bytes.len() as u64)?;
            Some((name, e.path()))
        })
        .collect();
    same_size.sort_by(|a, b| copy_order(&a.0).cmp(&copy_order(&b.0)).then_with(|| a.0.cmp(&b.0)));
    same_size.into_iter().find(|(_, p)| written.is_none_or(|w| fs::canonicalize(p).ok().as_deref() != Some(w)) && fs::read(p).is_ok_and(|c| c == bytes)).map(|(_, p)| p)
}

/// Where a copy's name puts it in time: its stamp, then its number (none is 1), so that -10
/// comes after -9; a name of another shape, by its text.
fn copy_order(name: &str) -> (&str, u64) {
    let rest = name.strip_prefix(COPY).unwrap_or(name);
    match (rest.get(..15), rest.get(15..).and_then(|n| n.strip_prefix('-')).and_then(|n| n.parse().ok())) {
        (Some(stamp), Some(n)) => (stamp, n),
        _ => (rest, 1),
    }
}

/// A new file with these bytes and this mode, on disk before it returns.
fn put(p: &Path, b: &[u8], mode: u32) -> Result<(), String> {
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(|e| format!("{}: {e}", p.display()))?;
    f.set_permissions(fs::Permissions::from_mode(mode)).map_err(|e| e.to_string())?;
    f.write_all(b).and_then(|()| f.sync_all()).map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_developers_own_agent_keeps_their_add_ons() {
        let own = json::parse(br#"{"agent":"my-agent"}"#).unwrap();
        let plan = lean_plan(&own, Some("/s"));
        assert!(!plan.iter().any(|p| ["agent", "deny-own"].contains(&p.as_str())), "{plan:?}");
        assert!(plan.iter().any(|p| p == "env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER"), "{plan:?}");
        // (the session titles are the developer's own switch: never set)
        assert!(!plan.iter().any(|p| p == "env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE"), "{plan:?}");
        // (no agent of their own: all of it; every add-on stays on but fewer's own)
        let plan = lean_plan(&Json::Obj(Vec::new()), Some("/s"));
        assert!(["agent", "deny-own"].iter().all(|k| plan.iter().any(|p| p == k)), "{plan:?}");
        assert!(!plan.iter().any(|p| ["connectors", "deny-web", "allow-none"].contains(&p.as_str()) || p.contains("MCP")), "{plan:?}");
    }

    #[test]
    fn the_smaller_start_leaves_out_the_tools_the_chats_never_used() {
        let three: Vec<String> = ["ScheduleWakeup", "ReportFindings", "ListAgents"].map(String::from).to_vec();
        // the lean agent's file: the tools in its disallowedTools line, after fewer's own, and one
        // rule saying tools were left out and the command that brings them back (not by name: as
        // short however many); none left out: neither
        let main = lean_agent_text("fewer", &three, Window::Default);
        assert!(main.contains("\ndisallowedTools: mcp__fewer, ScheduleWakeup, ReportFindings, ListAgents\n") && !main.contains("\ntools:"), "{main}");
        let rule = " Some of Claude Code's tools are left out by fewer, as the user's chats of the last 30 days never used them; a job that needs one: tell the user `fewer tools all` brings them back in a new chat.";
        assert!(main.contains(rule) && tools_rule("fewer", &three) == rule && tools_rule("fewer", &tools_to_leave_out(50, &[])) == rule, "{main}");
        assert_eq!(main.replacen(", ScheduleWakeup, ReportFindings, ListAgents\n", "\n", 1).replacen(rule, "", 1), lean_agent_text("fewer", &[], Window::Default));
        assert!(!lean_agent_text("fewer", &[], Window::Default).contains("are left out by fewer"));
        assert!(lean_agent_text("'/opt/my tools/fewer'", &three, Window::Default).contains("`'/opt/my tools/fewer' tools all`"));
        // the store's config: not decided yet (no line, an empty one), decided (`none` or names),
        // or every tool kept (`tools = all`, any case, a comment after it); only RARE_TOOLS' names,
        // in their order
        let left = |c: &str| tools_left_out(c);
        assert_eq!(left(""), None);
        assert_eq!(left("savers.tools = \n"), None);
        assert_eq!(left("savers.tools = none\n"), Some(vec![]));
        assert_eq!(left("savers.tools = ListAgents, ScheduleWakeup\n").unwrap(), ["ScheduleWakeup", "ListAgents"]);
        assert_eq!(left("savers.tools = Bash, Read\n"), Some(vec![]));
        assert_eq!(left("tools = ALL   # every tool\nsavers.tools = Workflow\n"), Some(vec![]));
        assert_eq!(left("tools = lean\nsavers.tools = Workflow\n").unwrap(), ["Workflow"]);
        assert_eq!(left("tools = all\n"), Some(vec![]));
        // what to leave out: the never-used ones; Workflow, the worktree tools and NotebookEdit only
        // after TOOLS_HISTORY chats
        // (TaskStop never, since 1.3.0: kept with Bash, which names it for a command it moved to
        // the background; a record an earlier version wrote with it leaves it out no more)
        let fresh = ["ScheduleWakeup", "ReportFindings", "ListAgents", "Monitor", "SendMessage", "CronCreate", "CronDelete", "CronList", "RemoteTrigger", "PushNotification", "DesignSync"];
        assert_eq!(left("savers.tools = Monitor, CronList, TaskStop, RemoteTrigger\n").unwrap(), ["Monitor", "CronList", "RemoteTrigger"]);
        assert!(RARE_TOOLS.iter().all(|t| t.name != "TaskStop"));
        let later = ["Workflow", "EnterWorktree", "ExitWorktree", "NotebookEdit"];
        assert_eq!(tools_to_leave_out(0, &[]), fresh);
        assert_eq!(tools_to_leave_out(TOOLS_HISTORY - 1, &["ListAgents", "Monitor"]), fresh.iter().filter(|n| !["ListAgents", "Monitor"].contains(n)).map(|n| n.to_string()).collect::<Vec<_>>());
        let all: Vec<&str> = RARE_TOOLS.iter().map(|t| t.name).collect();
        assert_eq!(tools_to_leave_out(TOOLS_HISTORY, &[]), all);
        assert!(all.len() == fresh.len() + later.len() && later.iter().all(|n| all.contains(n)));
        assert_eq!(tools_to_leave_out(50, &all), Vec::<String>::new());
        // (the tokens of a usual chat: the tools it does not defer; a deferred one's name alone is
        // there)
        assert_eq!(tools_tokens(&three), 2_520);
        assert_eq!(tools_tokens(&tools_to_leave_out(TOOLS_HISTORY, &[])), 2_520 + 1_530);
        assert!(RARE_TOOLS.iter().filter(|t| !t.deferred).map(|t| t.name).eq(["ScheduleWakeup", "ReportFindings", "ListAgents", "Workflow"]));
        // the chats: each chat's own file in projects/ changed in those days; a call split between
        // two pieces found; an older chat, a helper's file, a file not .jsonl not counted; and the
        // tool list Claude Code 2.1.332 writes into every chat (its api-request-shape and
        // prompt_snapshot lines: every tool's "name" then "description") is no call (12-03: with it
        // counted, a computer with any chats left nothing out)
        let call = |n: &str| format!("{{\"type\":\"tool_use\",\"id\":\"toolu_1\",\"name\":\"{n}\",\"input\":{{}}}}\n");
        let listed = |n: &str| format!("{{\"type\":\"api-request-shape\",\"tools\":[{{\"name\":\"{n}\",\"description\":\"Schedule when to resume\"}}]}}\n");
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-tools", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let p = d.join("projects").join("-w-proj");
        fs::create_dir_all(p.join("s1").join("subagents")).unwrap();
        fs::write(p.join("a.jsonl"), format!("{}{}{}", listed("ScheduleWakeup"), listed("ReportFindings"), call("ListAgents"))).unwrap();
        let mut split = vec![b'x'; (1 << 22) - 10];
        split.extend_from_slice(call("Workflow").as_bytes());
        fs::write(p.join("b.jsonl"), &split).unwrap();
        fs::write(p.join("old.jsonl"), call("ScheduleWakeup")).unwrap();
        let month = std::time::Duration::from_secs(40 * 86_400);
        fs::File::options().write(true).open(p.join("old.jsonl")).unwrap().set_modified(std::time::SystemTime::now() - month).unwrap();
        fs::write(p.join("s1").join("subagents").join("agent-1.jsonl"), call("ReportFindings")).unwrap();
        fs::write(p.join("notes.txt"), call("ReportFindings")).unwrap();
        let since = std::time::SystemTime::now() - std::time::Duration::from_secs(TOOLS_DAYS * 86_400);
        let (chats, mut used) = tools_used(&d, since);
        used.sort();
        assert_eq!((chats, used), (2, vec!["ListAgents", "Workflow"]));
        assert_eq!(tools_to_leave_out(chats, &tools_used(&d, since).1), fresh.iter().filter(|n| **n != "ListAgents").map(|n| n.to_string()).collect::<Vec<_>>());
        assert_eq!(tools_used(&d.join("none"), since), (0, vec![]));
        // (the tools Fewer's plugin may send by name only: Workflow called in b.jsonl, Agent in
        // none of the chats of those days, only in the older one and a helper's file)
        fs::write(p.join("old.jsonl"), call("Agent")).unwrap();
        fs::File::options().write(true).open(p.join("old.jsonl")).unwrap().set_modified(std::time::SystemTime::now() - month).unwrap();
        fs::write(p.join("s1").join("subagents").join("agent-1.jsonl"), call("Agent")).unwrap();
        let (chats, used) = calls_since(&d, since, &DEFER_TOOLS);
        assert_eq!((chats, used.clone()), (2, vec!["Workflow"]));
        assert_eq!(tools_to_defer(&used), "Agent");
        assert_eq!(tools_to_defer(&[]), "Agent, Workflow");
        assert_eq!(tools_to_defer(&["Workflow", "Agent"]), "none");
        assert_eq!(calls_since(&d.join("none"), since, &DEFER_TOOLS), (0, vec![]));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_lean_agent_keeps_claude_codes_tools_and_the_add_ons() {
        // (the main agent names what it leaves out: then Claude Code gives it the add-ons' tools,
        // which a `tools` list takes only by server name; the probes of 2026-11-26, 2.1.332)
        let main = lean_agent_text("fewer", &[], Window::Default);
        assert!(main.contains("\ndisallowedTools: mcp__fewer\n") && !main.contains("\ntools:"), "{main}");
        // (every one of Claude Code's own tools as the developer has it: "the switch belongs to the
        // user", 2026-11-26; only fewer's own server's tools left out)
        for kept in ["Bash", "Read", "Edit", "Write", "ToolSearch", "Agent", "Workflow", "Skill", "Glob", "Grep", "WebFetch", "WebSearch", "AskUserQuestion", "TodoWrite", "TaskCreate", "EnterPlanMode", "ExitPlanMode", "Artifact", "NotebookEdit"] {
            assert!(!LEAN_LEAVES_OUT.split(", ").any(|t| t == kept), "{kept} is left out");
        }
        assert_eq!(LEAN_LEAVES_OUT, "mcp__fewer");
        assert!(!main.contains("mcp__*"), "every add-on but fewer's own stays: {main}");
        // (the agents it starts are lean; a tool the user turned off stays off)
        assert!(main.contains("subagent_type 'fewer-worker'") && main.contains("agentType: 'fewer-worker' for every"), "{main}");
        // (a helper's handoff, hook.rs agent-size: the main chat starts a new helper from it; its
        // own words may be handed on as a finding, so the main chat's rules say it)
        assert!(main.contains("A helper's result that starts with HANDOFF: is not the answer: start a new helper of its kind with the Agent tool, giving it the original job and that note."), "{main}");
        assert!(main.contains("A tool the user turned off is off"), "{main}");
        // (every file change through Edit and Write: rewind and the permission rules cover it)
        assert!(main.contains("Change files only with Edit and Write, never with python3 or the shell"), "{main}");
        assert!(main.contains("ToolSearch loads them") && !main.contains("not with fewer on"), "{main}");
        let worker = worker_agent_text("fewer", false, None, None);
        assert!(worker.contains("\ntools: Bash, Read, Edit, Write\nomitClaudeMd: true\n---\n"), "{worker}");
        assert!(workflow_agent_text("fewer", Window::Default).contains("\ntools: Bash, Read, Edit, Write, Workflow, Skill\n---\n"));
        // (the split rule, 1.3: one sentence between the agents' types and the handoff, once, the
        // same bytes in every chat: it names no path. It says how many helpers, and leaves a
        // number the person names as asked. A worker and the workflow agent, whose rules are for
        // one job and one script, do not have it. Taken out, the rules are as they were before
        // it: what bench.py's control setup fewer-nosplit does to the installed file, with these
        // bytes as its SPLIT_RULE)
        assert_eq!(SPLIT_RULE, " When helpers do a job: one helper unless the user says how many or its files do not fit in one (each costs a start and a report).");
        assert!(main.contains(&format!("agent() with no schema).{SPLIT_RULE} A helper's result that starts with HANDOFF: is not the answer:")) && main.matches(SPLIT_RULE).count() == 1, "{main}");
        assert!(main.replacen(SPLIT_RULE, "", 1).contains("agent() with no schema). A helper's result that starts with HANDOFF: is not the answer:") && SPLIT_RULE.len() == 130, "{main}");
        assert_eq!(lean_agent_text("/opt/my tools/fewer", &[], Window::Default).matches(SPLIT_RULE).count(), 1);
        assert!(!worker.contains("When helpers do a job") && !workflow_agent_text("fewer", Window::Default).contains("When helpers do a job"), "{worker}");
        let bench = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../bench/bench.py")).unwrap();
        assert!(bench.contains(&format!("\nSPLIT_RULE = \"{SPLIT_RULE}\"\n")), "bench.py's SPLIT_RULE is not the rules' sentence: fewer-nosplit would not find it");
        // (the Read rule, 1.3: right after the sentence that reads files whole with fewer read and
        // its "never cut its output with head or tail" (so that "its" is still fewer read's),
        // once, in all three agents' rules, the same bytes whatever the path; only for when the
        // user asks for the Read tool. Taken out, the rules are as they were before it)
        assert_eq!(READ_ONE, " where the user asks for the Read tool instead, every Read call in one message;");
        assert_eq!(READ_ONE.len(), 79);
        let workflow = workflow_agent_text("fewer", Window::Default);
        for (who, text) in [("main", &main), ("workflow", &workflow), ("worker", &worker), ("main, a path", &lean_agent_text("/opt/my tools/fewer", &[], Window::Default))] {
            assert!(text.contains(&format!("(read them together, then answer about each); never cut its output with head or tail;{READ_ONE} never print long files;")) && text.matches(READ_ONE).count() == 1, "{who}: {text}");
            assert!(text.replacen(READ_ONE, "", 1).contains("(read them together, then answer about each); never cut its output with head or tail; never print long files;"), "{who}: {text}");
        }
        // (fewer's own MCP server, the one add-on fewer keeps off: its registered name)
        assert_eq!(OWN_SERVER, crate::install::NAME);
    }

    #[test]
    fn the_claude_md_switch_gives_the_agents_the_claude_md_files() {
        // (GitHub issue #1; 1.3, the founder, 2026-12-09: on by default) no line counts: on.
        // `claude_md` (or, with no claude_md line, its old name `subagents_claude_md`, the
        // person's own choice of 1.2.13 to 1.2.x): on by "on" in any case, as the other switches
        // read it, a `# comment` after it allowed (the issue's own line); anything else, off.
        // 1.2.x's cases keep their place: those with a line that counts mean what they meant; ""
        // and "dna = off", and a comment alone, were off and are on now, the default; a line meant
        // for it that is not read (another key like it, no `=`) stays off, as 1.2.x had it: a typo
        // never turns it on (the review of 2026-12-09)
        for on in ["", "dna = off\n", "claude_md = on\n", "  claude_md=ON  \r\n", "claude_md = on    # mine\n", "claude_md = on#mine\n", "claude_md = On\nclaude_md = off\n", "subagents_claude_md = on\n", "  subagents_claude_md=ON  \r\n", "subagents_claude_md = on    # off by default\n", "subagents_claude_md = on#mine\n", "subagents_claude_md = On\nsubagents_claude_md = off\n", "# subagents_claude_md = on\n", "# claude_md = off\n", "subagents_claude_md = off\nclaude_md = on\n", "SUBAGENTS_CLAUDE_MD = off\nsubagents_claude_md = on\n"] {
            assert!(claude_md_on(on), "{on:?}");
        }
        for off in ["subagents_claude_md = off\n", "subagents_claude_md = off # on later\n", "subagents_claude_md = yes\n", "subagents_claude_md =\n", "subagents_claude_md = # on\n", "subagents_claude_md = off\nsubagents_claude_md = on\n", "claude_md = off\n", "claude_md = OFF # mine\n", "claude_md = yes\n", "claude_md =\n", "claude_md = off\nclaude_md = on\n", "claude_md = off\nsubagents_claude_md = on\n", "subagents_claude_md = on\nclaude_md = off\n", "subagents_claude_md.x = on\n", "Subagents_Claude_Md = on\n", "subagents_claude_md: on\n", "subagents_claude_md on\n", "CLAUDE_MD = off\n", "claude_md: off\n", "SUBAGENTS_CLAUDE_MD = off\n", "subagents_claude_md: off\n", "dna = off\nClaude-MD = on\n"] {
            assert!(!claude_md_on(off), "{off:?}");
        }
        // which line decides: the new name's, else the old one's, else none (the default)
        assert_eq!([claude_md_line(""), claude_md_line("# claude_md = off\nCLAUDE_MD = off\n"), claude_md_line("subagents_claude_md = off\n"), claude_md_line("subagents_claude_md = off\nclaude_md = on\n")], [None, None, Some(OLD_CLAUDE_MD_SWITCH), Some(CLAUDE_MD_SWITCH)]);
        // a line meant for it that does not say what it seems to: a note each, for `fewer on` to
        // say (never left unsaid); none for what reads as it seems
        let notes = |t: &str| claude_md_switch(t).1;
        for quiet in ["", "dna = off\n", "claude_md = on\n", "claude_md = OFF # mine\n", "claude_md = on\nclaude_md = On # again\n", "# claude_md = yes\n", "# claude_md: off\n", "#claude_md off\n", "subagents_claude_md = on\n", "subagents_claude_md = OFF # mine\n", "subagents_claude_md = on\nsubagents_claude_md = On # again\n", "# subagents_claude_md = yes\n", "# subagents_claude_md: on\n", "#subagents_claude_md on\n"] {
            assert!(notes(quiet).is_empty(), "{quiet:?}: {:?}", notes(quiet));
        }
        // (each names the command that turns it the other way, by its new name: never the file
        // to edit. 1.2.x named the command only while the switch was off, the cheaper default
        // then; with on the default, a line not read may be meant to turn it off, so a note while
        // it is on names that command too)
        assert_eq!(notes("subagents_claude_md = yes\n"), ["`subagents_claude_md = yes` is neither on nor off, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("subagents_claude_md = \"on\" # mine\n"), ["`subagents_claude_md = \"on\" # mine` is neither on nor off, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("claude_md = yes\n"), ["`claude_md = yes` is neither on nor off, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("subagents_claude_md = off\ndna = off\nsubagents_claude_md = on\n"), ["subagents_claude_md is set 2 times; only the first line counts (off)"]);
        assert_eq!(notes("subagents_claude_md = on\nsubagents_claude_md = no\n"), ["subagents_claude_md is set 2 times; only the first line counts (on)"]);
        assert_eq!(notes("claude_md = off\ndna = off\nclaude_md = on\n"), ["claude_md is set 2 times; only the first line counts (off)"]);
        // (both names: the new one counts, one plain note, however many old lines)
        let both = |s: &str| format!("both claude_md and subagents_claude_md (its old name) are set; only claude_md counts ({s}), and fewer claude-md {s} takes the old line out");
        assert_eq!(notes("subagents_claude_md = off\nclaude_md = on\nsubagents_claude_md = on\n"), [both("on")]);
        assert_eq!(notes("subagents_claude_md = on\nclaude_md = off\n"), [both("off")]);
        // (a key like it that is not it: off with no line that counts, else the switch as that
        // line says)
        assert_eq!(notes("SUBAGENTS_CLAUDE_MD = on\n"), ["`SUBAGENTS_CLAUDE_MD = on` is not read: the switch is written claude_md, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("subagent_claude_md = on\n"), ["`subagent_claude_md = on` is not read: the switch is written claude_md, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("CLAUDE_MD = off\n"), ["`CLAUDE_MD = off` is not read: the switch is written claude_md, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("subagents-claude-md = on\n").len(), 1);
        assert_eq!(notes("claude-md = off\n").len(), 1);
        assert_eq!(notes("SUBAGENTS_CLAUDE_MD = off\nsubagents_claude_md = on\n"), ["`SUBAGENTS_CLAUDE_MD = off` is not read: the switch is written claude_md (to turn it off: fewer claude-md off)"]);
        assert_eq!(notes("claude_md = off\nClaude_MD = on\n"), ["`Claude_MD = on` is not read: the switch is written claude_md (to turn it on: fewer claude-md on)"]);
        // (a line about it with no `=`, which the config's readers skip)
        assert_eq!(notes("subagents_claude_md: on\n"), ["`subagents_claude_md: on` is not read: the switch is written claude_md = on or off, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("dna = off\r\n  SUBAGENTS_CLAUDE_MD on  \r\n"), ["`SUBAGENTS_CLAUDE_MD on` is not read: the switch is written claude_md = on or off, so it is off (to turn it on: fewer claude-md on)"]);
        assert_eq!(notes("subagents_claude_md = on\nsubagents_claude_md: off\n"), ["`subagents_claude_md: off` is not read: the switch is written claude_md = on or off (to turn it off: fewer claude-md off)"]);
        assert_eq!(notes("subagents_claude_md = off\nclaude_md: on\n"), ["`claude_md: on` is not read: the switch is written claude_md = on or off (to turn it on: fewer claude-md on)"]);
        // (hidden characters: a byte-order mark; UTF-16 text appended to a UTF-8 file, as
        // config::text reads its bytes)
        let hidden = ["a subagents_claude_md line holds hidden characters (a byte-order mark, or UTF-16 text), so it is not read, and the switch is off (to turn it on: fewer claude-md on)"];
        assert_eq!(notes("\u{feff}subagents_claude_md = on\n"), hidden);
        assert!(!claude_md_on("\u{feff}subagents_claude_md = on\n"));
        assert_eq!(notes("\u{feff}subagents_claude_md = off\nsubagents_claude_md = on\n"), ["a subagents_claude_md line holds hidden characters (a byte-order mark, or UTF-16 text), so it is not read (to turn it off: fewer claude-md off)"]);
        assert_eq!(notes("\u{feff}claude_md = on\nsubagents_claude_md = off\n"), ["a claude_md line holds hidden characters (a byte-order mark, or UTF-16 text), so it is not read (to turn it on: fewer claude-md on)"]);
        let utf16: Vec<u8> = b"dna = off\n".iter().copied().chain([0xff, 0xfe]).chain("subagents_claude_md = on\r\n".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        let read = String::from_utf8_lossy(&utf16);
        assert!(!claude_md_on(&read) && claude_md_switch(&read).1 == hidden, "{read:?}");
        let utf16: Vec<u8> = b"dna = off\n".iter().copied().chain([0xff, 0xfe]).chain("claude_md = off\r\n".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        let read = String::from_utf8_lossy(&utf16);
        assert!(!claude_md_on(&read) && claude_md_switch(&read).1 == ["a claude_md line holds hidden characters (a byte-order mark, or UTF-16 text), so it is not read, and the switch is off (to turn it on: fewer claude-md on)"], "{read:?}");
        // the main session's rules say to put the rules each agent must keep into its job, for the
        // Agent tool's agents and a Workflow script's alike (not inside the Workflow script's part),
        // whatever the switch says: an open chat keeps the rules it began with when the switch
        // changes. 47 characters more than 1.2.12's rules, ~12 tokens a step
        let words = ", its job with the CLAUDE.md rules it must keep";
        let main = lean_agent_text("fewer", &[], Window::Default);
        assert!(main.contains("then every agent lean, its job with the CLAUDE.md rules it must keep: the Agent tool's subagent_type 'fewer-worker', and in a Workflow script agentType: 'fewer-worker' for every agent() call (each agent's job as the facts to find; agent() with no schema)."), "{main}");
        assert!(main.replacen(words, "", 1).contains("then every agent lean: the Agent tool's") && words.len() == 47, "{main}");
        // the worker: with the CLAUDE.md files unless the switch is off (no omitClaudeMd: the
        // agents get the files their session loaded), by default too; off, the line 1.2.x wrote
        // by default, byte for byte; nothing else changes
        let (worker_off, worker_on) = (worker_agent_text("fewer", false, None, None), worker_agent_text("fewer", true, None, None));
        assert!(worker_off.contains("\ntools: Bash, Read, Edit, Write\nomitClaudeMd: true\n---\n"), "{worker_off}");
        assert!(worker_on.contains("\ntools: Bash, Read, Edit, Write\n---\n") && !worker_on.contains("omitClaudeMd"), "{worker_on}");
        assert_eq!(worker_off.replacen("omitClaudeMd: true\n", "", 1), worker_on);
        assert_eq!(worker_agent_text("fewer", claude_md_on(""), None, None), worker_on);
        assert_eq!(worker_agent_text("fewer", claude_md_on("subagents_claude_md = off\n"), None, None), worker_off);
        // (off: the worker's file 1.2.x wrote by default, byte for byte, held here as a fixed text
        // and not made by this version's code (a024575's agent_text; the review of 2026-12-09):
        // its head, then the rules, the same in both states as checked above; with helper_model
        // and helper_window too)
        let head_1_2 = "---\nname: fewer-worker\ndescription: fewer: one job\ntools: Bash, Read, Edit, Write\nomitClaudeMd: true\n---\n<!-- fewer's lean mode: written by fewer install; uninstall removes it -->\n";
        assert_eq!(worker_off, format!("{head_1_2}{}\n", core_rules("fewer", WORKER_WHO)));
        assert!(worker_agent_text("fewer", false, Some("haiku"), Some(100_000)).starts_with("---\nname: fewer-worker\ndescription: fewer: one job\ntools: Bash, Read, Edit, Write\nomitClaudeMd: true\nmodel: haiku\nautoCompactWindow: 100000\n---\n<!-- fewer's lean mode: written by fewer install; uninstall removes it -->\nYou are a helper of Claude Code doing one job"));
        // (bench.py's setups fewer-rules and fewer-norules write the switch's line by this name)
        let bench = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("bench").join("bench.py")).unwrap();
        assert!(bench.contains(&format!("\"{CLAUDE_MD_SWITCH} = %s\\n\" % (\"on\" if rules else \"off\")")), "bench.py's config line");
        // the files follow the switch: there as written only with the same switch (the worker's
        // file alone differs); taken out whichever text they have
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-claude-md", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for md in [false, true] {
            write_lean_agent(&d, "fewer", md, None, None, &[]).unwrap();
            assert!(agents_there(&d, "fewer", md, None, None, &[]) && !agents_there(&d, "fewer", !md, None, None, &[]), "{md}");
            assert_eq!(fs::read_to_string(worker_agent_file(&d)).unwrap(), worker_agent_text("fewer", md, None, None));
            assert_eq!(fs::read_to_string(lean_agent_file(&d)).unwrap(), main);
            assert_eq!(fs::read_to_string(workflow_agent_file(&d)).unwrap(), workflow_agent_text("fewer", Window::Default));
            write_lean_agent(&d, "fewer", !md, None, None, &[]).unwrap();
            assert!(agents_there(&d, "fewer", !md, None, None, &[]) && !agents_there(&d, "fewer", md, None, None, &[]), "{md}");
            write_lean_agent(&d, "fewer", md, None, None, &[]).unwrap();
            assert!(remove_lean_agent(&d) && !lean_agent_file(&d).exists() && !workflow_agent_file(&d).exists() && !worker_agent_file(&d).exists(), "{md}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_helper_model_line_names_the_workers_model() {
        // `helper_model = <model>` in the store's config: the model fewer's helpers and workflow
        // agents run on, as it is written (an alias, or a model's id), a `# comment` after it
        // allowed, the first line counting (a switch's word only as the whole value)
        for (text, model) in [
            ("helper_model = haiku\n", "haiku"),
            ("  helper_model=sonnet  \r\n", "sonnet"),
            ("helper_model = haiku    # the cheaper one\n", "haiku"),
            ("helper_model = opus#mine\n", "opus"),
            ("dna = off\nhelper_model = claude-haiku-4-5-20251001\n", "claude-haiku-4-5-20251001"),
            ("helper_model = us.anthropic.claude-haiku-4-5-20251001-v1\n", "us.anthropic.claude-haiku-4-5-20251001-v1"),
            ("helper_model = Haiku\nhelper_model = opus\n", "Haiku"),
            ("helper_model = inherit\n", "inherit"),
            ("helper_model = offline\n", "offline"),
        ] {
            assert_eq!(worker_model(text).as_deref(), Some(model), "{text:?}");
        }
        // never a default, and no model of fewer's own: none with no line, or nothing after its
        // `=`; none for a word a switch is turned on or off with (a person will write
        // `helper_model = off`, and `model: off` would break every helper); none for anything but
        // letters, digits, dots and dashes after a first letter, which goes into an agent's front
        // matter as it is; none for a key that is not it, or a line the config's readers skip
        for none in [
            "",
            "dna = off\n",
            "helper_model =\n",
            "helper_model = # haiku\n",
            "# helper_model = haiku\n",
            "helper_model = off\n",
            "helper_model = OFF # later\n",
            "helper_model = on\n",
            "helper_model = yes\n",
            "helper_model = No\n",
            "helper_model = true\n",
            "helper_model = False\n",
            "helper_model = none\n",
            "helper_model = NULL\n",
            "helper_model = off\nhelper_model = haiku\n",
            "helper_model = claude haiku\n",
            "helper_model = \"haiku\"\n",
            "helper_model = 'haiku'\n",
            "helper_model = haiku: x\n",
            "helper_model = haiku:latest\n",
            "helper_model = sonnet[1m]\n",
            "helper_model = haiku_4\n",
            "helper_model = a/b\n",
            "helper_model = hàiku\n",
            "helper_model = 4-5\n",
            "helper_model = -haiku\n",
            "helper_model = .haiku\n",
            "helper_model = --model\n",
            "Helper_Model = haiku\n",
            "helper_model.x = haiku\n",
            "helper-model = haiku\n",
            "helper_model: haiku\n",
            "helper_model haiku\n",
        ] {
            assert_eq!(worker_model(none), None, "{none:?}");
        }
        // the worker's file: the line the last of its front matter, with the CLAUDE.md switch on
        // or off, and nothing else changes; without a model no line, so the file is byte for byte
        // what it was before the switch
        let front = |t: &str| t.split("---\n").nth(1).unwrap_or_default().to_string();
        for md in [false, true] {
            let (plain, haiku) = (worker_agent_text("fewer", md, None, None), worker_agent_text("fewer", md, Some("haiku"), None));
            let before = if md { "" } else { "omitClaudeMd: true\n" };
            assert!(haiku.contains(&format!("\ntools: Bash, Read, Edit, Write\n{before}model: haiku\n---\n")), "{haiku}");
            assert!(plain.contains(&format!("\ntools: Bash, Read, Edit, Write\n{before}---\n")) && !front(&plain).contains("model"), "{plain}");
            assert_eq!(haiku.replacen("model: haiku\n", "", 1), plain);
        }
        // only the worker: the main chat's agent and a workflow session's own name no model (a
        // workflow's agents are workers, so they get the line)
        let (main, workflow) = (lean_agent_text("fewer", &[], Window::Default), workflow_agent_text("fewer", Window::Default));
        assert!(!front(&main).contains("model") && !front(&workflow).contains("model"), "{main}\n{workflow}");
        // the files follow the model: there as written only for the same one (the worker's file
        // alone differs); written back without it; taken out whichever text they have
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-helper-model", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for md in [false, true] {
            write_lean_agent(&d, "fewer", md, Some("haiku"), None, &[]).unwrap();
            assert!(agents_there(&d, "fewer", md, Some("haiku"), None, &[]), "{md}");
            assert!(!agents_there(&d, "fewer", md, None, None, &[]) && !agents_there(&d, "fewer", md, Some("sonnet"), None, &[]) && !agents_there(&d, "fewer", !md, Some("haiku"), None, &[]), "{md}");
            assert_eq!(fs::read_to_string(worker_agent_file(&d)).unwrap(), worker_agent_text("fewer", md, Some("haiku"), None));
            assert_eq!(fs::read_to_string(lean_agent_file(&d)).unwrap(), main);
            assert_eq!(fs::read_to_string(workflow_agent_file(&d)).unwrap(), workflow);
            write_lean_agent(&d, "fewer", md, None, None, &[]).unwrap();
            assert!(agents_there(&d, "fewer", md, None, None, &[]) && !agents_there(&d, "fewer", md, Some("haiku"), None, &[]), "{md}");
            assert_eq!(fs::read_to_string(worker_agent_file(&d)).unwrap(), worker_agent_text("fewer", md, None, None));
            write_lean_agent(&d, "fewer", md, Some("haiku"), None, &[]).unwrap();
            assert!(remove_lean_agent(&d) && !lean_agent_file(&d).exists() && !workflow_agent_file(&d).exists() && !worker_agent_file(&d).exists(), "{md}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_helper_window_line_gives_the_worker_its_compaction_point() {
        // `helper_window = N` in the store's config: a whole number of tokens in digits alone,
        // 100000 or more (the least Claude Code takes in an agent's front matter), a `# comment`
        // after it allowed, the first line counting
        for (text, n) in [
            ("helper_window = 100000\n", 100_000),
            ("  helper_window=150000  \r\n", 150_000),
            ("helper_window = 200000    # the agents' own point\n", 200_000),
            ("helper_window = 0100000\n", 100_000),
            ("dna = off\nhelper_model = haiku\nhelper_window = 400000\n", 400_000),
            ("helper_window = 120000\nhelper_window = 5\n", 120_000),
            ("helper_window = 9007199254740991\n", 9_007_199_254_740_991),
        ] {
            assert_eq!(helper_window(text), Ok(Window::Own(n)), "{text:?}");
        }
        // Fewer's default unless set: no line, or a key that is not it, or a line the config's
        // readers skip
        for none in ["", "dna = off\n", "# helper_window = 100000\n", "Helper_Window = 100000\n", "helper-window = 100000\n", "helper_window.x = 100000\n", "helper_window: 100000\n"] {
            assert_eq!(helper_window(none), Ok(Window::Default), "{none:?}");
        }
        // off, in any case, a comment after it allowed (1.3: no longer a value refused)
        for off in ["helper_window = off\n", "helper_window = OFF   # no compaction of fewer's own\n", "helper_window=Off\r\n"] {
            assert_eq!(helper_window(off), Ok(Window::Off), "{off:?}");
        }
        // anything else is refused, with one plain note that names the line as written
        for bad in [
            "helper_window =\n",
            "helper_window = # 100000\n",
            "helper_window = 99999\n",
            "helper_window = 0\n",
            "helper_window = offf\n",
            "helper_window = on\n",
            "helper_window = 100k\n",
            "helper_window = 100K\n",
            "helper_window = 100_000\n",
            "helper_window = 100,000\n",
            "helper_window = 1e5\n",
            "helper_window = -100000\n",
            "helper_window = +100000\n",
            "helper_window = 100000.0\n",
            "helper_window = 100000 tokens\n",
            "helper_window = \"100000\"\n",
            "helper_window = 9007199254740992\n",
            "helper_window = 99999999999999999999\n",
            "helper_window = ５00000\n",
            "helper_window = 99999\nhelper_window = 100000\n",
        ] {
            let note = helper_window(bad).unwrap_err();
            let shown = bad.split('\n').next().unwrap().split('=').nth(1).unwrap().split('#').next().unwrap().trim();
            assert_eq!(note, format!("`helper_window = {shown}` is not a whole number of tokens of 100000 or more, so a Workflow script's agents get no compaction point (autoCompactWindow) of their own"), "{bad:?}");
        }
        // the worker's file: the line the last of its front matter, after the CLAUDE.md switch's
        // and the model's; nothing else changes; without it the file is byte for byte what it was
        let front = |t: &str| t.split("---\n").nth(1).unwrap_or_default().to_string();
        for md in [false, true] {
            let before = if md { "" } else { "omitClaudeMd: true\n" };
            let plain = worker_agent_text("fewer", md, None, None);
            let with = worker_agent_text("fewer", md, None, Some(100_000));
            assert!(with.contains(&format!("\ntools: Bash, Read, Edit, Write\n{before}autoCompactWindow: 100000\n---\n")), "{with}");
            assert!(!front(&plain).contains("autoCompactWindow"), "{plain}");
            assert_eq!(with.replacen("autoCompactWindow: 100000\n", "", 1), plain);
            let both = worker_agent_text("fewer", md, Some("haiku"), Some(250_000));
            assert!(both.contains(&format!("\ntools: Bash, Read, Edit, Write\n{before}model: haiku\nautoCompactWindow: 250000\n---\n")), "{both}");
            assert_eq!(both.replacen("autoCompactWindow: 250000\n", "", 1), worker_agent_text("fewer", md, Some("haiku"), None));
        }
        // only the worker: the main chat's agent and a workflow session's own have no such line
        let (main, workflow) = (lean_agent_text("fewer", &[], Window::Default), workflow_agent_text("fewer", Window::Default));
        assert!(!main.contains("autoCompactWindow") && !workflow.contains("autoCompactWindow"));
        // the files follow the line: fewer-flow's file at that point, and the rules naming it;
        // fewer-worker's never with the line (the Agent tool's helpers: Fewer's handoff makes them
        // small, and a point below 200,000 compacts them before it); an install's files from
        // before the line brought to it; written back without it byte for byte, fewer-flow's taken
        // out; taken out whichever text they have
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-helper-window", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let read = |p: PathBuf| fs::read_to_string(p).unwrap();
        for md in [false, true] {
            write_lean_agent(&d, "fewer", md, None, None, &[]).unwrap();
            assert!(!agents_there(&d, "fewer", md, None, Some(100_000), &[]) && !flow_agent_file(&d).exists(), "{md}");
            write_lean_agent(&d, "fewer", md, None, Some(100_000), &[]).unwrap();
            assert!(agents_there(&d, "fewer", md, None, Some(100_000), &[]), "{md}");
            assert!(!agents_there(&d, "fewer", md, None, None, &[]) && !agents_there(&d, "fewer", md, None, Some(150_000), &[]) && !agents_there(&d, "fewer", md, Some("haiku"), Some(100_000), &[]), "{md}");
            assert_eq!((read(worker_agent_file(&d)), read(flow_agent_file(&d))), (worker_agent_text("fewer", md, None, None), flow_agent_text("fewer", md, None, 100_000)));
            assert!(!read(worker_agent_file(&d)).contains("autoCompactWindow") && read(flow_agent_file(&d)).contains("\nautoCompactWindow: 100000\n---\n"), "{md}");
            assert_eq!((read(lean_agent_file(&d)), read(workflow_agent_file(&d))), (lean_agent_text("fewer", &[], Window::Own(100_000)), workflow_agent_text("fewer", Window::Own(100_000))));
            write_lean_agent(&d, "fewer", md, None, None, &[]).unwrap();
            assert_eq!((read(worker_agent_file(&d)), read(lean_agent_file(&d)), read(workflow_agent_file(&d))), (worker_agent_text("fewer", md, None, None), main.clone(), workflow.clone()));
            assert!(!flow_agent_file(&d).exists(), "{md}");
            write_lean_agent(&d, "fewer", md, Some("haiku"), Some(100_000), &[]).unwrap();
            assert!(agents_there(&d, "fewer", md, Some("haiku"), Some(100_000), &[]), "{md}");
            assert!(remove_lean_agent(&d) && !lean_agent_file(&d).exists() && !workflow_agent_file(&d).exists() && !worker_agent_file(&d).exists() && !flow_agent_file(&d).exists(), "{md}");
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_workflows_agents_get_a_type_of_their_own_with_its_compaction_point() {
        // (1.3) off unless set: no line and `helper_window = off` alike, the files byte for byte
        // as before the type (no fewer-flow, an earlier one of Fewer's taken out, the rules naming
        // fewer-worker); a person's own number: fewer-flow, the worker's file under its own name
        // with `autoCompactWindow: N` and flow_rule's rule after the worker's, the rules naming it
        // for a Workflow script's agents, and fewer-worker still with no line
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-flow", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let left = ["CronCreate".to_string()];
        let read = |p: PathBuf| fs::read_to_string(p).unwrap();
        assert_eq!((Window::Default.flow(), Window::Off.flow(), Window::Own(150_000).flow()), (None, None, Some(150_000)));
        assert_eq!((Window::Default.flow_type(), Window::Off.flow_type(), Window::Own(150_000).flow_type()), (WORKER_AGENT, WORKER_AGENT, FLOW_AGENT));
        for md in [false, true] {
            for model in [None, Some("haiku")] {
                let worker = worker_agent_text("fewer", md, model, None);
                let flow = flow_agent_text("fewer", md, model, FLOW_WINDOW);
                assert!(flow.starts_with("---\nname: fewer-flow\ndescription: fewer: one job of a Workflow script\ntools: Bash, Read, Edit, Write\n") && flow.contains("autoCompactWindow: 200000\n---\n"), "{flow}");
                assert!(flow.ends_with(&format!("{}\n", flow_rule("fewer"))) && flow_rule("fewer").contains("read again with `fewer read FILE...` whatever you need word for word") && !worker.contains("read again"), "{flow}");
                assert_eq!(flow.replacen("name: fewer-flow\ndescription: fewer: one job of a Workflow script\n", "name: fewer-worker\ndescription: fewer: one job\n", 1).replacen("autoCompactWindow: 200000\n", "", 1).replacen(&flow_rule("fewer"), "", 1), worker);
                // the person's own number
                write_lean_agent(&d, "fewer", md, model, Some(FLOW_WINDOW), &left).unwrap();
                assert!(agents_there(&d, "fewer", md, model, Some(FLOW_WINDOW), &left) && !agents_there(&d, "fewer", md, model, None, &left) && !agents_there(&d, "fewer", md, model, Window::Off, &left), "{md}");
                assert_eq!((read(worker_agent_file(&d)), read(flow_agent_file(&d))), (worker.clone(), flow.clone()));
                let (main, workflow) = (read(lean_agent_file(&d)), read(workflow_agent_file(&d)));
                assert!(main.contains("and in a Workflow script agentType: 'fewer-flow' for every agent() call") && main.contains("the Agent tool's subagent_type 'fewer-worker'"), "{main}");
                assert_eq!((main.matches("'fewer-flow'").count(), workflow.matches("'fewer-flow'").count(), workflow.matches("fewer-worker").count()), (1, 2, 0), "{workflow}");
                // no line, and off: the three files of before, fewer-flow's taken out
                for none in [Window::Default, Window::Off] {
                    write_lean_agent(&d, "fewer", md, model, Some(FLOW_WINDOW), &left).unwrap();
                    write_lean_agent(&d, "fewer", md, model, none, &left).unwrap();
                    assert!(!flow_agent_file(&d).exists() && agents_there(&d, "fewer", md, model, Window::Off, &left) && agents_there(&d, "fewer", md, model, None, &left) && !agents_there(&d, "fewer", md, model, Some(FLOW_WINDOW), &left), "{md}");
                    let (main_off, workflow_off) = (read(lean_agent_file(&d)), read(workflow_agent_file(&d)));
                    assert_eq!((main_off.clone(), workflow_off.clone(), read(worker_agent_file(&d))), (main.replace("'fewer-flow'", "'fewer-worker'"), workflow.replace("'fewer-flow'", "'fewer-worker'"), worker.clone()));
                    assert!(!main_off.contains("fewer-flow") && !workflow_off.contains("fewer-flow") && workflow_off.contains("`await agent(prompt, { agentType: 'fewer-worker', label: 'x' })`"), "{workflow_off}");
                    assert_eq!((main_off, workflow_off), (lean_agent_text("fewer", &left, none), workflow_agent_text("fewer", none)));
                    assert_eq!(fs::read_dir(d.join("agents")).unwrap().count(), 3);
                }
                assert!(remove_lean_agent(&d) && !flow_agent_file(&d).exists() && !worker_agent_file(&d).exists(), "{md}");
            }
        }
        // someone else's fewer-flow: left as it is; a number errs, no line and off leave it there
        fs::create_dir_all(d.join("agents")).unwrap();
        fs::write(flow_agent_file(&d), "---\nname: fewer-flow\n---\nmine\n").unwrap();
        assert!(write_lean_agent(&d, "fewer", false, None, Some(FLOW_WINDOW), &[]).unwrap_err().contains("someone else's agent"));
        for none in [Window::Default, Window::Off] {
            write_lean_agent(&d, "fewer", false, None, none, &[]).unwrap();
            assert!(agents_there(&d, "fewer", false, None, none, &[]) && read(flow_agent_file(&d)).ends_with("mine\n"));
        }
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_output_switches_add_their_sentence_to_the_main_chats_rules_alone() {
        // one_message and one_copy: off unless set. No line, `off` or any other word after `=`:
        // the rules and every file the install writes byte for byte as before. least_code and
        // work_in_programs, built and taken out again (the studies refuted them), are no switches
        let none = Asks::default();
        for config in ["", "one_message = off\none_copy = off\n", "one_message = yes\none_copy = onn\n", "one_message =\none_copy = true\none_message_x = on\n", "one_copy = enabled # on\n", "least_code = on\nwork_in_programs = on\n"] {
            assert_eq!(Asks::of(config), none, "{config}");
        }
        // the skeptics' conditions stay in the words: several files only unless the job asks
        // otherwise (one fix at a time, when asked, stays); a copy only of a program this chat wrote
        // (a data file's new version under a new name, when the job asks for it, stays)
        assert!(ONE_MESSAGE.contains(", unless the job asks otherwise:") && ONE_COPY.starts_with(" A program you wrote in this chat "));
        // (the review of rel13-o: a copy the job asks for is made, as "unless asked" says
        // elsewhere in the rules; Claude Code 2.1.332 runs read-only calls side by side (one batch
        // of the calls in a row whose tool is concurrency-safe), so the sentence says only what
        // holds of an Edit or a Write; the Write tool's folders are no word against a program's
        // mkdir. The sizes the README gives: 282 and 170 characters, ~78 and ~47 tokens)
        assert!(ONE_COPY.ends_with(" never a copy of it under a new name, unless the job asks for one or the old one is still running."));
        assert!(ONE_MESSAGE.contains(": Claude Code starts the call after an Edit or a Write only when that one has ended (") && !ONE_MESSAGE.contains("calls in order"));
        assert!(ONE_MESSAGE.ends_with("; the Write tool makes missing folders (no mkdir before a Write).") && !ONE_MESSAGE.contains("no mkdir first"));
        assert_eq!((ONE_MESSAGE.len(), ONE_COPY.len()), (282, 170));
        let left = vec!["NotebookEdit".to_string()];
        let plain = lean_agent_text("fewer", &left, Window::Default);
        assert_eq!(main_agent_text("fewer", &left, Window::Default, none), plain);
        assert_eq!(rules_asking("fewer", MAIN_WHO, none), core_rules("fewer", MAIN_WHO));
        assert_eq!(rules_asking("fewer", WORKER_WHO, none), core_rules("fewer", WORKER_WHO));
        // each alone: its one sentence, once, right after the rule it belongs to; nothing else
        let each = [
            (ONE_MESSAGE_SWITCH, Asks { one_message: true, ..none }, ONE_MESSAGE, "the command that checks them last in that same message."),
            (ONE_COPY_SWITCH, Asks { one_copy: true, ..none }, ONE_COPY, "the command that tests it in the same message."),
        ];
        for (name, asks, sentence, after) in each {
            assert_eq!(Asks::of(&format!("{name} = on\n")), asks, "{name}");
            assert_eq!(Asks::of(&format!("{name} = ON   # being measured\n")), asks, "{name}");
            assert!(sentence.starts_with(' ') && sentence.ends_with('.') && !core_rules("fewer", MAIN_WHO).contains(sentence.trim()), "{name}");
            for (c, window) in [("fewer", Window::Default), ("'/opt/my tools/fewer'", Window::Own(FLOW_WINDOW))] {
                let text = main_agent_text(c, &left, window, asks);
                assert_eq!(text.matches(sentence).count(), 1, "{name}");
                assert!(text.contains(&format!("{after}{sentence} ")), "{name}: {text}");
                assert_eq!(text.replacen(sentence, "", 1), lean_agent_text(c, &left, window), "{name}");
            }
        }
        // both: the two sentences, nothing else
        let all = Asks { one_message: true, one_copy: true };
        assert_eq!(Asks::of("one_message = on\none_copy = on\n"), all);
        let text = main_agent_text("fewer", &left, Window::Default, all);
        assert_eq!([ONE_MESSAGE, ONE_COPY].iter().fold(text.clone(), |t, s| t.replacen(s, "", 1)), plain);
        // the files: off, as before; on, the main chat's file alone changes, and a helper's, a
        // Workflow script's agent's and a workflow session's are as without the switches
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-output-switches", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let files = || [lean_agent_file(&d), workflow_agent_file(&d), worker_agent_file(&d), flow_agent_file(&d)].map(|p| fs::read_to_string(p).unwrap());
        for md in [false, true] {
            write_lean_agent(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left).unwrap();
            let before = files();
            for asks in [none, Asks::of("one_message = off\none_copy = maybe\nleast_code = on\n")] {
                assert!(agents_there_asking(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left, asks));
                write_lean_agent_asking(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left, asks).unwrap();
                assert_eq!(files(), before);
            }
            for asks in [Asks { one_message: true, ..none }, Asks { one_copy: true, ..none }, all] {
                assert!(!agents_there_asking(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left, asks));
                write_lean_agent_asking(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left, asks).unwrap();
                let after = files();
                assert_eq!(after[0], main_agent_text("fewer", &left, Window::Own(FLOW_WINDOW), asks));
                assert_ne!(after[0], before[0]);
                assert_eq!(after[1..], before[1..]);
                assert!(agents_there_asking(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left, asks) && !agents_there(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left));
            }
            write_lean_agent(&d, "fewer", md, Some("haiku"), Some(FLOW_WINDOW), &left).unwrap();
            assert_eq!(files(), before);
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn with_the_output_switches_off_the_rules_are_the_bytes_before_them() {
        // the rules before one_message and one_copy (80694b8's core_rules), held here as a fixed
        // text and not made by this version's code (the review of rel13-o: core_rules against
        // rules_asking compares a function with itself). With the switches off the main chat's,
        // the workflow agent's and a helper's rules are these bytes, whatever the path, and no
        // agent's text has a word of the two sentences. A change of the rules on purpose changes
        // this text with it
        let before = |c: &str, who: &str| {
            format!(
                "{who} Check facts with commands; never guess. \
Change only what was asked (fix code, not tests); look before you change; never delete data, force-push or reset unless asked; \
never print secrets. Take the shortest path to a working result: the least change that does all that was asked, \
reusing what is there; no extras nobody asked for, no rewriting what works. Before you finish, make sure it works (run the tests \
or try the examples given) and fix what fails. Every step re-reads everything, so: for a question, one Bash call that gets every fact at once (a command, \
or a small python3 program printing only the facts), then answer. Read only the files a job needs, whole: `{c} read FILE...` (nothing \
lost, a repeated block once; one file shows a folder's style), several in one call, also to go through them one at a time (read them \
together, then answer about each); never cut its output with head or tail;{READ_ONE} never print long files; list a project's files with git \
ls-files, a folder's with ls (not ls -l, find or ls -R: they list ignored caches too). A CSV, TSV or log question: `{c} table FILE` \
first (sums and counts by category: usually the answer). One python3 program rather than a chain of shell commands, a heredoc \
alone in its command and each command under 10,000 characters (Claude Code refuses the rest: write a long file in parts); in it \
never write a {{ with a quote before its }} ({{'a': 1}}, f\"{{', '.join(x)}}\"): Claude Code asks about such a command (in -p refuses \
it), heredocs included, so use dict(...) and set([...]), keep quotes out of an f-string's braces (sep = ', ' then f\"{{sep.join(x)}}\"); \
and no $(...) in a command (asked about too). Tests: `{c} test [the runner's own test names]` (it finds the project's runner; \
each failure with the code it points at; Bash and PowerShell alike). Builds and lints: the command itself, ending in ` 2>&1 || true` \
in Bash (a long output comes back short, all of it saved; PowerShell: the command alone); a commit's changes: `{c} changes [REV]`. \
Change files only with Edit and Write, never with python3 or the shell, so the user's rewind and permission rules cover every change; \
many changes to one file: all its Edits in one message, or one Write of the whole file when most of it changes, and the command that \
checks them last in that same message. New code: Write each file once, the command that tests it in the same message. A change: Edit with an exact piece of text you have seen, never a \
whole file again, no Read first (only if Edit says to, Read just the lines you change, with offset and limit). A fix: the failing \
test and the code it uses in one step, the Edit and `{c} test` again in one step, then answer. Answer briefly: exact names, \
numbers, paths, errors."
            )
        };
        let words = ["several files likewise", "only when that one has ended", "mkdir", "under a new name", "still running"];
        for c in ["fewer", "'/opt/my tools/fewer'"] {
            for who in [MAIN_WHO, WORKER_WHO] {
                assert_eq!(core_rules(c, who), before(c, who), "{c}");
                assert_eq!(rules_asking(c, who, Asks::default()), before(c, who), "{c}");
            }
            let mut texts = vec![(worker_agent_text(c, true, None, None), WORKER_WHO), (worker_agent_text(c, false, Some("haiku"), Some(100_000)), WORKER_WHO)];
            for window in [Window::Default, Window::Own(FLOW_WINDOW)] {
                texts.extend([(lean_agent_text(c, &[], window), MAIN_WHO), (lean_agent_text(c, &["NotebookEdit".to_string()], window), MAIN_WHO), (workflow_agent_text(c, window), MAIN_WHO)]);
            }
            for (text, who) in texts {
                assert!(text.contains(&before(c, who)) && words.iter().all(|w| !text.contains(w)), "{c}: {text}");
            }
        }
    }

    #[test]
    fn an_update_takes_back_what_1_0_0_turned_off() {
        // an early version's record and settings: the add-ons off in four ways
        let v1 = "lean:agent,lean:env:ENABLE_CLAUDEAI_MCP_SERVERS,lean:env:CLAUDE_CODE_SKIP_PLUGIN_MCP_SERVERS,lean:env:CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:env:FEWER_HOME,lean:connectors,lean:deny-web,lean:allow-none,lean:window";
        let (old, kept) = retired_parts(v1);
        // (the session titles too, since 1.2.0; the autoCompactWindow line, since 1.2.1)
        assert_eq!(old, "lean:env:ENABLE_CLAUDEAI_MCP_SERVERS,lean:env:CLAUDE_CODE_SKIP_PLUGIN_MCP_SERVERS,lean:env:CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH,lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE,lean:connectors,lean:deny-web,lean:allow-none,lean:window");
        assert_eq!(kept, "lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:env:FEWER_HOME");
        let mut s = json::parse(br#"{"model":"opus","env":{"ENABLE_CLAUDEAI_MCP_SERVERS":"false","CLAUDE_CODE_SKIP_PLUGIN_MCP_SERVERS":"1","CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH":"1","CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_DISABLE_TERMINAL_TITLE":"1","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off","FEWER_HOME":"/w/store"},"agent":"fewer-lean","disableClaudeAiConnectors":true,"deniedMcpServers":[{"serverUrl":"https://*"}],"allowedMcpServers":[{"serverName":"fewer-10x-none"}],"autoCompactWindow":100000}"#).unwrap();
        assert!(hides_own_server(&s));
        // (as install does it: the window line first, by the record as it was)
        assert!(take_back_window(&mut s, Some(v1)));
        let said = remove_lean(&mut s, &old);
        assert_eq!(said.len(), 7, "{said:?}");
        // then this version's plan: only fewer's own server off
        assert_eq!(lean_plan(&s, Some("/w/store")), ["deny-own"]);
        let rec = add_lean(&mut s, &["deny-own".to_string()], Some("/w/store")).unwrap();
        assert_eq!(rec, "lean:deny-own");
        assert_eq!(s.to_string(), r#"{"model":"opus","env":{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off","FEWER_HOME":"/w/store"},"agent":"fewer-lean","deniedMcpServers":[{"serverName":"fewer"}]}"#);
        assert!(hides_own_server(&s) && lean_plan(&s, Some("/w/store")).is_empty());
        // a value the developer changed since an early version wrote it is theirs: kept
        let mut t = json::parse(br#"{"env":{"CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH":"500"}}"#).unwrap();
        assert!(remove_lean(&mut t, "lean:env:CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH").is_empty());
        // nothing retired in a record of this version
        assert_eq!(retired_parts("lean:agent,lean:deny-own"), (String::new(), "lean:agent,lean:deny-own".to_string()));
    }

    use super::*;

    const ME: &str = "/opt/fewer/fewer";

    #[test]
    fn a_read_only_settings_file_is_never_written() {
        // (made read-only by its owner, itself or the file a link names: refused, nothing
        // written, no copy made)
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-read-only", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("dotfiles")).unwrap();
        fs::create_dir_all(d.join("claude")).unwrap();
        let target = d.join("dotfiles").join("settings.json");
        fs::write(&target, "{}").unwrap();
        let link = d.join("claude").join("settings.json");
        crate::portable::symlink(target.clone(), &link).unwrap();
        let read_only = |ro: bool| {
            let mut p = fs::metadata(&target).unwrap().permissions();
            p.set_readonly(ro);
            fs::set_permissions(&target, p).unwrap();
        };
        read_only(true);
        let new = json::parse(br#"{"a":1}"#).unwrap();
        for f in [&link, &target] {
            let e = write(f, Some(b"{}"), &new).unwrap_err();
            assert!(e.contains("read-only"), "{e}");
        }
        assert_eq!(fs::read(&target).unwrap(), b"{}");
        assert_eq!((fs::read_dir(d.join("claude")).unwrap().count(), fs::read_dir(d.join("dotfiles")).unwrap().count()), (1, 1));
        // writable again: written through the link as before
        read_only(false);
        assert!(write(&link, Some(b"{}"), &new).is_ok());
        assert_eq!(fs::read_to_string(&target).unwrap(), "{\n  \"a\": 1\n}\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_linked_settings_file_stays_a_link() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-link", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("dotfiles")).unwrap();
        fs::create_dir_all(d.join("claude")).unwrap();
        fs::write(d.join("dotfiles").join("settings.json"), "{}").unwrap();
        let link = d.join("claude").join("settings.json");
        crate::portable::symlink(d.join("dotfiles").join("settings.json"), &link).unwrap();
        let copy = write(&link, Some(b"{}"), &json::parse(br#"{"a":1}"#).unwrap()).unwrap().unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(d.join("dotfiles").join("settings.json")).unwrap(), "{\n  \"a\": 1\n}\n");
        assert_eq!(copy.parent(), Some(d.join("claude").as_path()));
        // fewer on and off through the link, again and again: a copy of each different file it
        // held, each once, all beside the link (none in the folder of the file it names)
        let theirs = change(&link, on);
        let fewers = change(&link, off);
        for _ in 0..2 {
            assert_eq!(change(&link, on), theirs);
            assert_eq!(change(&link, off), fewers);
        }
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(fs::read_to_string(d.join("dotfiles").join("settings.json")).unwrap(), "{\n  \"a\": 1\n}\n");
        let kept = copies(&d.join("claude"));
        assert_eq!(kept.len(), 3, "{kept:?}");
        assert!([&copy, &theirs, &fewers].iter().all(|p| p.parent() == Some(d.join("claude").as_path()) && kept.iter().any(|(n, _)| p.file_name().unwrap() == n.as_str())));
        assert_eq!(fs::read(&copy).unwrap(), b"{}");
        assert_eq!(fs::read_to_string(&theirs).unwrap(), "{\n  \"a\": 1\n}\n");
        assert!(fs::read_to_string(&fewers).unwrap().contains("hook post-bash"));
        assert_eq!(fs::read_dir(d.join("dotfiles")).unwrap().count(), 1);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn added_once_kept_apart_removed_cleanly() {
        let theirs = r#"{"model":"opus","cleanupPeriodDays":30.0,"hooks":{"PostToolUse":[{"matcher":"Edit","hooks":[{"type":"command","command":"fmt"}]}]}}"#;
        let mut s = json::parse(theirs.as_bytes()).unwrap();
        let said = add(&mut s, None, ME).unwrap();
        assert_eq!(said, [
            "PostToolUse hook added: /opt/fewer/fewer hook post-bash",
            "SessionStart hook added: /opt/fewer/fewer hook start",
            "PreCompact hook added: /opt/fewer/fewer hook precompact",
            "UserPromptSubmit hook added: /opt/fewer/fewer hook ahead",
            "SessionEnd hook added: /opt/fewer/fewer hook end",
            "UserPromptSubmit hook added: /opt/fewer/fewer hook ahead-2",
            "UserPromptSubmit hook added: /opt/fewer/fewer hook ahead-3",
            "UserPromptSubmit hook added: /opt/fewer/fewer hook ahead-4",
            "UserPromptSubmit hook added: /opt/fewer/fewer hook ahead-5",
            "SubagentStart hook added: /opt/fewer/fewer hook subagent-start",
            "PostToolUse hook added: /opt/fewer/fewer hook agent-size",
            "PostToolUse hook added: /opt/fewer/fewer hook agent-done",
            "PreToolUse hook added: /opt/fewer/fewer hook agent-job",
        ]);
        let t = s.to_string();
        assert!(t.contains(r#""SessionEnd":[{"hooks":[{"type":"command","command":"/opt/fewer/fewer hook end"}]}],"SubagentStart":[{"hooks":[{"type":"command","command":"/opt/fewer/fewer hook subagent-start"}]}]"#), "{t}");
        // (the handoff's entry after post-bash's, its tools named, never the web's)
        assert!(t.contains(r#""PostToolUse":[{"matcher":"Edit","hooks":[{"type":"command","command":"fmt"}]},{"matcher":"Bash","hooks":[{"type":"command","command":"/opt/fewer/fewer hook post-bash"}]},{"matcher":"Bash|Read|Edit|MultiEdit|Write|Grep|Glob|NotebookEdit","hooks":[{"type":"command","command":"/opt/fewer/fewer hook agent-size"}]},{"matcher":"Agent","hooks":[{"type":"command","command":"/opt/fewer/fewer hook agent-done"}]}]"#), "{t}");
        // (no autoCompactWindow: Claude Code compacts as it does without fewer)
        assert!(!t.contains(WINDOW_KEY), "{t}");
        assert!(t.contains(r#""matcher":"Edit""#) && t.contains(r#""cleanupPeriodDays":30.0"#), "{t}");
        assert!(t.contains(r#"{"matcher":"Bash","hooks":[{"type":"command","command":"/opt/fewer/fewer hook post-bash"}]}"#), "{t}");
        // (the read-ahead hook given its time, Claude Code's own 30 seconds being too short for
        // it; the other three keep Claude Code's own)
        // (and read-ahead's next parts after it, Claude Code's own time: they read a file or two)
        assert!(t.contains(&format!(r#""UserPromptSubmit":[{{"hooks":[{{"type":"command","command":"/opt/fewer/fewer hook ahead","timeout":120}}]}}{}]"#, super::window_tests::more_parts(ME))), "{t}");
        // (1.2.16: the hook on a helper's job given read-ahead's time too, as it may run the tests)
        assert!(t.matches("timeout").count() == 2 && t.contains(&super::window_tests::agent_job(ME)), "{t}");
        assert!(present(&s));
        // a second install adds nothing again
        let again = add(&mut s, None, ME).unwrap();
        assert!(again[0].starts_with("PostToolUse hook there already") && again[1].starts_with("SessionStart hook there already"), "{again:?}");
        assert!(again[2].starts_with("PreCompact hook there already") && again[3].starts_with("UserPromptSubmit hook there already"), "{again:?}");
        assert!(again[4].starts_with("SessionEnd hook there already") && again[5..9].iter().all(|l| l.starts_with("UserPromptSubmit hook there already")), "{again:?}");
        assert!(again[9].starts_with("SubagentStart hook there already") && again[10..12].iter().all(|l| l.starts_with("PostToolUse hook there already")), "{again:?}");
        assert!(again[12].starts_with("PreToolUse hook there already"), "{again:?}");
        assert_eq!(again.len(), HOOKS.len(), "{again:?}");
        assert_eq!(s.to_string(), t);
        // fewer moved: our hooks follow it, nothing is added twice
        let moved = add(&mut s, None, "/new place/fewer").unwrap();
        assert_eq!(moved[0], "PostToolUse hook pointed at this fewer: '/new place/fewer' hook post-bash");
        assert_eq!(s.to_string().matches("hook post-bash").count(), 1);
        // the store named in the command (Claude Code's own environment has no FEWER_HOME)
        let with_home = add(&mut s, Some("/w/my store"), ME).unwrap();
        assert_eq!(with_home[1], "SessionStart hook pointed at this fewer: FEWER_HOME='/w/my store' /opt/fewer/fewer hook start");
        assert_eq!(crate::hook::pipelines("FEWER_HOME='/w/my store' /opt/fewer/fewer hook start"), [vec![vec!["FEWER_HOME=/w/my store", "/opt/fewer/fewer", "hook", "start"]]]);
        // uninstall: ours away (wherever fewer is), the developer's own hook kept
        let gone = remove(&mut s);
        assert_eq!(gone, ["PostToolUse hook removed", "SessionStart hook removed", "PreCompact hook removed", "UserPromptSubmit hook removed", "SessionEnd hook removed", "UserPromptSubmit hook removed", "UserPromptSubmit hook removed", "UserPromptSubmit hook removed", "UserPromptSubmit hook removed", "SubagentStart hook removed", "PostToolUse hook removed", "PostToolUse hook removed", "PreToolUse hook removed"]);
        assert_eq!(s.to_string(), theirs);
        assert!(!present(&s));
        // a window the developer set is theirs: add and remove leave it as it is (fewer's own old
        // line is take_back_window's)
        let mut w = json::parse(br#"{"autoCompactWindow":300000}"#).unwrap();
        assert_eq!(add(&mut w, None, ME).unwrap().len(), HOOKS.len());
        assert_eq!(remove(&mut w).len(), HOOKS.len());
        assert_eq!(w.to_string(), r#"{"autoCompactWindow":300000}"#);
        // an empty settings file: everything added, then everything removed
        let mut e = Json::Obj(Vec::new());
        add(&mut e, None, "/a b/fewer").unwrap();
        assert!(e.to_string().contains(r#""command":"'/a b/fewer' hook start""#), "{e}");
        remove(&mut e);
        assert_eq!(e.to_string(), "{}");
        // not an object, or hooks of another shape: an error, and nothing changed
        for bad in ["[]", r#"{"hooks":[]}"#, r#"{"hooks":{"PostToolUse":{}}}"#] {
            let mut b = json::parse(bad.as_bytes()).unwrap();
            assert!(add(&mut b, None, ME).is_err(), "{bad}");
            assert_eq!(b.to_string(), bad);
        }
        assert!(ours("fewer hook start", "start") && ours("'/x y/fewer' hook start", "start") && ours("FEWER_HOME='/a b' /x/fewer hook start", "start"));
        assert!(!ours("/x/fewerer hook start", "start") && !ours("/x/fewer hook post-bash", "start"));
        assert!(!ours("echo x; /x/fewer hook start", "start") && !ours("/x/fewer --v hook start", "start"));
    }

    #[test]
    fn written_readably_with_a_copy_kept() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-savers", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let file = d.join("settings.json");
        // no file: written new, no copy
        let (was, mut j) = read(&file).unwrap();
        assert_eq!((was.as_deref(), j.to_string().as_str()), (None, "{}"));
        add(&mut j, None, ME).unwrap();
        assert_eq!(write(&file, None, &j).unwrap(), None);
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.starts_with("{\n  \"hooks\": {\n    \"PostToolUse\": [\n      {\n        \"matcher\": \"Bash\",\n"), "{text}");
        assert!(text.contains("hook ahead\",\n            \"timeout\": 120\n          }\n        ]\n      },\n") && text.contains("hook ahead-5\"\n          }\n        ]\n      }\n    ],\n"), "{text}");
        assert!(text.contains("hook end\"\n          }\n        ]\n      }\n    ],\n    \"SubagentStart\": [\n") && !text.contains(WINDOW_KEY), "{text}");
        assert!(text.contains("hook subagent-start\"\n          }\n        ]\n      }\n    ],\n    \"PreToolUse\": [\n"), "{text}");
        assert!(text.ends_with("hook agent-job\",\n            \"timeout\": 120\n          }\n        ]\n      }\n    ]\n  }\n}\n"), "{text}");
        assert_eq!(json::parse(text.as_bytes()).unwrap(), j);
        #[cfg(unix)]
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        // a file there: the old one kept next to it, its mode kept
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        let (was, mut j) = read(&file).unwrap();
        remove(&mut j);
        let copy = write(&file, was.as_deref(), &j).unwrap().unwrap();
        assert_eq!(fs::read_to_string(&copy).unwrap(), text);
        assert!(copy.file_name().unwrap().to_str().unwrap().starts_with("settings.json.before-fewer-"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{}\n");
        #[cfg(unix)]
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o644);
        // changed since it was read: nothing written
        let (was, j) = read(&file).unwrap();
        fs::write(&file, "{\"theirs\": 1}\n").unwrap();
        assert!(write(&file, was.as_deref(), &j).unwrap_err().contains("changed while fewer was reading it"));
        assert_eq!(fs::read_to_string(&file).unwrap(), "{\"theirs\": 1}\n");
        // not JSON: left as it is
        fs::write(&file, "{ // a comment\n}").unwrap();
        assert!(read(&file).unwrap_err().contains("left as it is"));
        // nothing but our files in the folder (no temporary file left)
        let mut names: Vec<String> = fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        assert_eq!(names.len(), 2, "{names:?}");
        fs::remove_dir_all(&d).unwrap();
    }

    /// A test's own folder, made new.
    fn folder(name: &str) -> PathBuf {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// The copies of settings.json in `d` as fewer counts them (regular files with a copy's
    /// name), by name: (name, bytes).
    fn copies(d: &Path) -> Vec<(String, Vec<u8>)> {
        let mut v: Vec<(String, Vec<u8>)> = fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap())
            .filter(|e| e.file_name().to_string_lossy().starts_with(COPY) && e.file_type().unwrap().is_file())
            .map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap()))
            .collect();
        v.sort();
        v
    }

    /// One change of the file as install, an update, `fewer on` or `fewer off` makes it: read,
    /// changed by `f`, written; the copy of the file before it named.
    fn change(file: &Path, f: fn(&mut Json)) -> PathBuf {
        let (was, mut j) = read(file).unwrap();
        f(&mut j);
        write(file, was.as_deref(), &j).unwrap().unwrap()
    }

    fn on(j: &mut Json) {
        add(j, None, ME).unwrap();
    }

    fn off(j: &mut Json) {
        remove(j);
    }

    const THEIRS: &str = "{\n  \"model\": \"opus\"\n}\n";

    #[test]
    fn a_new_copy_only_of_a_file_no_copy_holds() {
        let d = folder("copies");
        let file = d.join("settings.json");
        fs::write(&file, THEIRS).unwrap();
        // install: a copy of the file as it was (the original, from before fewer); off: one of
        // fewer's file
        let original = change(&file, on);
        let fewers_file = fs::read(&file).unwrap();
        let fewers = change(&file, off);
        assert_eq!(fs::read_to_string(&original).unwrap(), THEIRS);
        assert_eq!(fs::read(&fewers).unwrap(), fewers_file);
        assert_eq!(fs::read_to_string(&file).unwrap(), THEIRS);
        let two = copies(&d);
        assert_eq!(two.len(), 2);
        // on, off, on, off: the file as a copy holds it already each time, so that copy is named
        // (the original, for on) and no other made; every copy as it was
        for _ in 0..2 {
            assert_eq!(change(&file, on), original);
            assert_eq!(fs::read(&file).unwrap(), fewers_file);
            assert_eq!(change(&file, off), fewers);
            assert_eq!(fs::read_to_string(&file).unwrap(), THEIRS);
            assert_eq!(copies(&d), two);
        }
        // the person changes the file while fewer is off: on keeps a new copy of it, and off a new
        // one of fewer's file over their change; then on and off again make none
        let mine = "{\n  \"model\": \"opus\",\n  \"theme\": \"dark\"\n}\n";
        fs::write(&file, mine).unwrap();
        let mine_copy = change(&file, on);
        let mine_fewers = change(&file, off);
        assert_eq!(fs::read_to_string(&mine_copy).unwrap(), mine);
        assert!(fs::read_to_string(&mine_fewers).unwrap().contains("\"theme\": \"dark\"") && fs::read_to_string(&mine_fewers).unwrap().contains("hook post-bash"));
        assert_eq!(copies(&d).len(), 4);
        assert_eq!((change(&file, on), change(&file, off)), (mine_copy.clone(), mine_fewers.clone()));
        // their file back by hand as it was before fewer: the original named again
        fs::write(&file, THEIRS).unwrap();
        assert_eq!(change(&file, on), original);
        let all = copies(&d);
        assert_eq!(all.len(), 4, "{all:?}");
        assert!(two.iter().all(|c| all.contains(c)), "the first two as they were");
        assert_eq!(all.iter().map(|(_, b)| b).collect::<std::collections::BTreeSet<_>>().len(), 4, "each a different file");
        // changed while fewer was reading it: refused first, as before; nothing made or written
        let (was, j) = read(&file).unwrap();
        fs::write(&file, THEIRS).unwrap();
        assert!(write(&file, was.as_deref(), &j).unwrap_err().contains("changed while fewer was reading it"));
        assert_eq!((copies(&d), fs::read_to_string(&file).unwrap()), (all, THEIRS.to_string()));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn only_a_copy_with_the_same_bytes_is_named() {
        let d = folder("not-copies");
        let file = d.join("settings.json");
        // (as long as the name "settings.json": a link that names it so has the file's size)
        let text = "{\"a\": \"xyz\"}\n";
        assert_eq!(text.len(), "settings.json".len());
        fs::write(&file, text).unwrap();
        // the same bytes in files that are not copies: other names, a link with a copy's name (to
        // settings.json itself: after the write it would hold the new file), and to another file;
        // a folder with a copy's name; and a copy of the same size that holds another file
        let not_copies = ["theirs.json", "settings.json.bak", "settings.local.json", "my-settings.json.before-fewer-20260101-000000", "settings.json.before-fewe-20260101-000000"];
        for n in not_copies {
            fs::write(d.join(n), text).unwrap();
        }
        crate::portable::symlink("settings.json", d.join(format!("{COPY}20000101-000000"))).unwrap();
        crate::portable::symlink("theirs.json", d.join(format!("{COPY}20000101-000001"))).unwrap();
        fs::create_dir_all(d.join(format!("{COPY}20000101-000002"))).unwrap();
        let other = text.replace("xyz", "xyw");
        let other_copy = d.join(format!("{COPY}20000101-000003"));
        fs::write(&other_copy, &other).unwrap();
        let fewers_file = {
            let mut j = json::parse(text.as_bytes()).unwrap();
            on(&mut j);
            pretty(&j)
        };
        // so a copy is made, as fewer always did
        let copy = change(&file, on);
        let name = copy.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with(COPY) && !name.starts_with(&format!("{COPY}2000")), "{name}");
        assert_eq!(fs::read_to_string(&copy).unwrap(), text);
        assert_eq!(fs::read_to_string(&file).unwrap(), fewers_file);
        // (each left as it was: the links still links, the folder a folder)
        for n in not_copies {
            assert_eq!(fs::read_to_string(d.join(n)).unwrap(), text, "{n}");
        }
        for n in ["20000101-000000", "20000101-000001"] {
            assert!(fs::symlink_metadata(d.join(format!("{COPY}{n}"))).unwrap().file_type().is_symlink(), "{n}");
        }
        assert!(d.join(format!("{COPY}20000101-000002")).is_dir());
        assert_eq!(fs::read_to_string(&other_copy).unwrap(), other);
        assert_eq!(copies(&d).len(), 2);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn of_several_copies_of_the_file_the_oldest_is_named() {
        const TAKEN: i64 = 120;
        let d = folder("numbered");
        let file = d.join("settings.json");
        fs::write(&file, THEIRS).unwrap();
        // as versions before this one left them, a copy at every change (-N: the Nth made in one
        // second): the oldest that holds the file is -2 of 10:10:10 (-10 came after -9, though
        // its name sorts before -2's), the one before it holds another file of the same size
        let opux = THEIRS.replace("opus", "opux");
        for (stamp, text) in [("20261031-235959", opux.as_str()), ("20261101-101010", "{}\n"), ("20261101-101010-10", THEIRS), ("20261101-101010-2", THEIRS), ("20261101-101011", THEIRS), ("20261102-090000-3", THEIRS)] {
            fs::write(d.join(format!("{COPY}{stamp}")), text).unwrap();
        }
        let old = copies(&d);
        assert_eq!(change(&file, on), d.join(format!("{COPY}20261101-101010-2")));
        assert_eq!(copies(&d), old);
        // a new copy is named as before: -N when its second's name is taken (the next two
        // minutes' names taken, so a slow machine still finds its second's name taken)
        let t = crate::times::now_ms().div_euclid(1000);
        for s in t..t + TAKEN {
            let (y, mo, dd, h, mi, sec, _) = crate::sys::local(s);
            fs::write(d.join(format!("{COPY}{y:04}{mo:02}{dd:02}-{h:02}{mi:02}{sec:02}")), "taken").unwrap();
        }
        let fewers_file = fs::read(&file).unwrap();
        let copy = change(&file, off);
        let name = copy.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with(COPY) && name.ends_with("-2") && name.len() == COPY.len() + 17, "{name}");
        assert_eq!(fs::read(&copy).unwrap(), fewers_file);
        assert_eq!(copies(&d).len(), old.len() + TAKEN as usize + 1);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_copy_that_cannot_be_read_is_passed_over() {
        let d = folder("unreadable");
        let file = d.join("settings.json");
        fs::write(&file, THEIRS).unwrap();
        let locked = d.join(format!("{COPY}20261101-101010"));
        fs::write(&locked, THEIRS).unwrap();
        #[cfg(unix)]
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        // (Windows: open with no sharing, so that no one else can read it)
        #[cfg(windows)]
        let held = {
            use std::os::windows::fs::OpenOptionsExt;
            fs::OpenOptions::new().read(true).share_mode(0).open(&locked).unwrap()
        };
        // (as root it is read all the same: then it is named, as any copy)
        let readable = fs::read(&locked).is_ok();
        let copy = change(&file, on);
        if readable {
            assert_eq!(copy, locked);
        } else {
            assert_ne!(copy, locked);
            assert_eq!(fs::read_to_string(&copy).unwrap(), THEIRS);
        }
        #[cfg(windows)]
        drop(held);
        #[cfg(unix)]
        {
            assert_eq!(fs::metadata(&locked).unwrap().permissions().mode() & 0o777, 0);
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(fs::read_to_string(&locked).unwrap(), THEIRS);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_copy_a_linked_settings_file_names_is_not_its_copy() {
        // (a copy put back as a link: the file the link names is written, as always, so it keeps
        // no copy of the file before the change; a new copy is made)
        let d = folder("link-to-copy");
        let back = d.join(format!("{COPY}20261101-101010"));
        fs::write(&back, THEIRS).unwrap();
        let link = d.join("settings.json");
        crate::portable::symlink(format!("{COPY}20261101-101010"), &link).unwrap();
        let copy = change(&link, on);
        assert_ne!(copy, back);
        assert_eq!(fs::read_to_string(&copy).unwrap(), THEIRS);
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        // off and on again: the copies made are named, none more
        let fewers = change(&link, off);
        assert_ne!(fewers, back);
        assert_eq!((change(&link, on), change(&link, off)), (copy.clone(), fewers.clone()));
        assert_eq!(copies(&d).len(), 3);
        fs::remove_dir_all(&d).unwrap();
    }
}

// ---------------------------------------------------------------------------------------------
// A smaller start. Every reply re-reads Claude Code's start; one part of it is shortened at the
// developer's yes, and only what fewer put there is taken back by uninstall (the store's config
// `savers.start` lists it):
// - the skills in Claude Code's folder (skills/**/SKILL.md) listed by name only, without their
//   descriptions: skillOverrides.<name> = "name-only" (each still works, /name still types;
//   Claude Code does not apply overrides to plugins' skills, so those are left as they are);
//   and so Claude Code's own bundled skills, in no folder: as its newest chat listed them, else
//   (no chat yet) as BUNDLED_SKILLS names them for the version of Claude Code install found.
//   `skills = all` in the store's config (SKILLS_SWITCH) keeps every skill whole.
// Claude Code's own switches are the developer's (the founder, 2026-11-26: "the switch belongs to
// the user"): versions before 1.2.0 also turned workflows off (env CLAUDE_CODE_DISABLE_WORKFLOWS =
// 1) and the Artifact tool (enableArtifact = false); an update takes those back (RETIRED_START),
// only where they are still at fewer's own values.

/// A skill found in Claude Code's folder: its name and the length of its description.
#[derive(Clone, Debug, PartialEq)]
pub struct Skill {
    pub name: String,
    pub description: usize,
}

/// The skills in `<claude_dir>/skills`, up to 4 folders down: each SKILL.md's `name:` (else
/// its folder's name) and the length of its `description:`; sorted by name, each name once.
pub fn skills_found(claude_dir: &Path) -> Vec<Skill> {
    fn walk(dir: &Path, depth: u32, out: &mut Vec<Skill>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        let mut entries: Vec<_> = rd.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let Ok(t) = e.file_type() else { continue };
            let p = e.path();
            if t.is_dir() && depth > 0 && !e.file_name().to_string_lossy().starts_with('.') {
                walk(&p, depth - 1, out);
            } else if t.is_file() && e.file_name() == "SKILL.md" {
                let Ok(text) = fs::read_to_string(&p) else { continue };
                let front = text.strip_prefix("---\n").and_then(|r| r.split("\n---").next()).unwrap_or("");
                let field = |k: &str| front.lines().find_map(|l| l.strip_prefix(k).map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string()));
                let folder = p.parent().and_then(|d| d.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let name = field("name:").filter(|n| !n.is_empty()).unwrap_or(folder);
                let description = field("description:").map_or(0, |d| d.len());
                if !name.is_empty() {
                    out.push(Skill { name, description });
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(&claude_dir.join("skills"), 4, &mut out);
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.dedup_by(|a, b| a.name == b.name);
    out
}

/// How much of each of the newest chats is read for Claude Code's skill listing (it comes with a
/// chat's first message), and how many of the newest chats are looked at.
const LISTING_BYTES: u64 = 2 << 20;
const LISTING_CHATS: usize = 5;

/// The skills Claude Code listed to Claude in the person's newest chat (its `skill_listing` line:
/// every skill it shows, its own bundled ones too, which are in no folder; 2.1.332 listed 14 of
/// them in 7,040 characters of every request's first message, by name only 3,409 with
/// skillOverrides, S/probes/skills_probe2.py), each with the length of its description there; a
/// plugin's skills ("plugin:name") left out, as Claude Code applies no override to them. Only the
/// start of the newest chats is read. None found: none.
pub fn skills_listed(claude_dir: &Path) -> Vec<Skill> {
    use std::io::Read;
    let mut chats: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for project in fs::read_dir(claude_dir.join("projects")).into_iter().flatten().flatten() {
        for f in fs::read_dir(project.path()).into_iter().flatten().flatten() {
            let p = f.path();
            if p.extension().is_some_and(|e| e == "jsonl")
                && let Ok(m) = f.metadata()
                && m.is_file()
            {
                chats.push((m.modified().unwrap_or(std::time::UNIX_EPOCH), p));
            }
        }
    }
    chats.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, p) in chats.into_iter().take(LISTING_CHATS) {
        let mut head = Vec::new();
        if fs::File::open(&p).and_then(|f| f.take(LISTING_BYTES).read_to_end(&mut head)).is_err() {
            continue;
        }
        let text = String::from_utf8_lossy(&head);
        for line in text.lines().filter(|l| l.contains("\"skill_listing\"")) {
            let Ok(j) = json::parse(line.as_bytes()) else { continue };
            let Some(a) = j.get("attachment").filter(|a| a.get("type").and_then(Json::str) == Some("skill_listing")) else { continue };
            let Some(Json::Arr(names)) = a.get("names") else { continue };
            let content = a.get("content").and_then(Json::str).unwrap_or("");
            let described = |n: &str| content.lines().find_map(|l| l.strip_prefix("- ").and_then(|r| r.strip_prefix(n)).and_then(|r| r.strip_prefix(": "))).map_or(0, str::len);
            return names.iter().filter_map(Json::str).filter(|n| !n.is_empty() && !n.contains(':')).map(|n| Skill { name: n.to_string(), description: described(n) }).collect();
        }
    }
    Vec::new()
}

/// The skills a smaller start lists by name only: those in Claude Code's folder (skills_found) and
/// those Claude Code listed in the newest chat (skills_listed: its own bundled ones too), each once,
/// sorted by name.
pub fn start_skills(claude_dir: &Path) -> Vec<Skill> {
    start_skills_of(claude_dir, None)
}

/// Claude Code's own skills, bundled in its program and in no folder, by the version of Claude
/// Code that lists them in every chat's first message (skillOverrides lists each by name only, as
/// a skill of the folder; it still loads by its name, with the Skill tool and as /name). Only
/// the versions named here: for any other none, never a guess (a later version may add, drop or
/// rename one). 2.1.332: the 14 its first message listed in the SkillsBench trials of 2026-12-09;
/// 13 of them in a fresh made-up home against a made-up API (schedule is not listed there), where
/// an override for a name Claude Code does not have changed nothing (probed 2026-12-09).
pub const BUNDLED_SKILLS: [(&str, &[&str]); 1] = [(
    "2.1.332",
    &["claude-api", "code-review", "dataviz", "fewer-permission-prompts", "init", "keybindings-help", "loop", "plugin-authoring", "run", "schedule", "security-review", "simplify", "update-config", "workflow-authoring"],
)];

/// The bundled skills of this version of Claude Code (BUNDLED_SKILLS); none for a version not
/// named there, or none known.
pub fn bundled_skills(version: Option<&str>) -> &'static [&'static str] {
    version.and_then(|v| BUNDLED_SKILLS.iter().find(|(k, _)| *k == v)).map_or(&[], |(_, names)| names)
}

/// start_skills, and where no chat shows Claude Code's listing (a machine with no chat yet: a
/// fresh install, a benchmark's container, a CI runner), Claude Code's own bundled skills of
/// `version`, the Claude Code that runs (defaults::claude_version), each with a description of
/// length 0 (not known here); with a listing in the chats, start_skills' own.
pub fn start_skills_of(claude_dir: &Path, version: Option<&str>) -> Vec<Skill> {
    let mut all = skills_found(claude_dir);
    let mut listed = skills_listed(claude_dir);
    if listed.is_empty() {
        listed = bundled_skills(version).iter().map(|n| Skill { name: n.to_string(), description: 0 }).collect();
    }
    for s in listed {
        if !all.iter().any(|a| a.name == s.name) {
            all.push(s);
        }
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

pub const WORKFLOWS_ENV: &str = "CLAUDE_CODE_DISABLE_WORKFLOWS";

/// The parts of a smaller start that versions before 1.2.0 wrote and this one takes back by
/// itself (`fewer install`, `fewer update`, `fewer on`): workflows and the Artifact tool off.
pub const RETIRED_START: [&str; 2] = ["workflows", "artifact"];

/// The parts of `record` (savers.start) this version no longer writes (RETIRED_START), and the
/// rest: (retired, kept), each a record.
pub fn retired_start(record: &str) -> (String, String) {
    let (old, kept): (Vec<&str>, Vec<&str>) = record.split(',').filter(|p| !p.is_empty()).partition(|p| RETIRED_START.contains(p));
    (old.join(","), kept.join(","))
}

/// What a smaller start would change in `settings` now: the skills to list by name only (those
/// the developer set an override for are left out).
pub fn start_plan(settings: &Json, skills: &[Skill]) -> Vec<String> {
    let overrides = settings.get("skillOverrides");
    skills.iter().filter(|s| overrides.and_then(|o| o.get(&s.name)).is_none()).map(|s| s.name.clone()).collect()
}

/// The store's config switch for the smaller start's skills: `all` keeps every skill whole, none
/// listed by name only (install, `fewer update` and `fewer on` take back those fewer listed so,
/// as its record says, the developer's own left as they are); no line, or another value, lists
/// them by name only.
pub const SKILLS_SWITCH: &str = "skills";

/// Whether the store's config (`settings`, as config::read gives it) keeps every skill whole:
/// `skills = all` (SKILLS_SWITCH).
pub fn skills_whole(settings: &[(String, String)]) -> bool {
    crate::config::get(settings, SKILLS_SWITCH).is_some_and(|v| v.split('#').next().unwrap_or_default().trim().eq_ignore_ascii_case("all"))
}

/// The skills `record` (savers.start) says fewer listed by name only, and the rest: (skills,
/// rest), each a record.
pub fn recorded_skills(record: &str) -> (String, String) {
    let (skills, rest): (Vec<&str>, Vec<&str>) = record.split(',').filter(|p| !p.is_empty()).partition(|p| p.starts_with("skill:"));
    (skills.join(","), rest.join(","))
}

/// Make the start smaller as planned; the record of what was put there (for `savers.start`).
pub fn add_start(settings: &mut Json, skills: &[String]) -> Result<String, String> {
    let mut after = settings.clone();
    let Json::Obj(top) = &mut after else { return Err("it does not hold a JSON object".into()) };
    let mut record = Vec::new();
    if !skills.is_empty() {
        let Json::Obj(o) = field(top, "skillOverrides", Json::Obj(Vec::new())) else { return Err("its \"skillOverrides\" is not an object".into()) };
        for n in skills {
            o.push((n.clone(), Json::from("name-only")));
            record.push(format!("skill:{n}"));
        }
    }
    *settings = after;
    Ok(record.join(","))
}

/// Take back what `record` says fewer put there, while it is still as fewer set it; objects left
/// empty by it are removed. What was taken back, one line each.
pub fn remove_start(settings: &mut Json, record: &str) -> Vec<String> {
    let mut said = Vec::new();
    let Json::Obj(top) = settings else { return said };
    let (mut skills, mut n_skills) = (Vec::new(), 0);
    for part in record.split(',').filter(|p| !p.is_empty()) {
        match part {
            "workflows" => {
                if let Some(i) = top.iter().position(|(k, _)| k == "env")
                    && let Json::Obj(env) = &mut top[i].1
                    && let Some(j) = env.iter().position(|(k, v)| k == WORKFLOWS_ENV && v.str() == Some("1"))
                {
                    env.remove(j);
                    said.push(format!("{WORKFLOWS_ENV} removed"));
                    if env.is_empty() {
                        top.remove(i);
                    }
                }
            }
            "artifact" => {
                if let Some(i) = top.iter().position(|(k, v)| k == "enableArtifact" && *v == Json::Bool(false)) {
                    top.remove(i);
                    said.push("enableArtifact removed".into());
                }
            }
            p => {
                if let Some(n) = p.strip_prefix("skill:") {
                    skills.push(n.to_string());
                }
            }
        }
    }
    if !skills.is_empty()
        && let Some(i) = top.iter().position(|(k, _)| k == "skillOverrides")
        && let Json::Obj(o) = &mut top[i].1
    {
        o.retain(|(k, v)| {
            let ours = skills.contains(k) && v.str() == Some("name-only");
            n_skills += usize::from(ours);
            !ours
        });
        if o.is_empty() {
            top.remove(i);
        }
    }
    if n_skills > 0 {
        said.push(format!("{n_skills} skills listed in full again"));
    }
    said
}

#[cfg(test)]
mod start_tests {
    use super::*;

    #[test]
    fn the_skills_claude_code_listed_in_the_newest_chat() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-listed", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        // no chats: none
        assert!(skills_listed(&d).is_empty());
        let p = d.join("projects").join("-w-proj");
        fs::create_dir_all(&p).unwrap();
        let listing = |names: &[&str], content: &str| {
            let names: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
            format!("{{\"type\":\"attachment\",\"attachment\":{{\"type\":\"skill_listing\",\"content\":{},\"skillCount\":{},\"isInitial\":true,\"names\":[{}]}}}}\n", json::Json::from(content), names.len(), names.join(","))
        };
        // an older chat's listing, then the newest one's: the newest counts; a plugin's skill left
        // out; each with its description's length where the listing gives it
        fs::write(p.join("old.jsonl"), listing(&["old-only"], "- old-only: gone")).unwrap();
        let month = std::time::Duration::from_secs(40 * 86_400);
        fs::File::options().write(true).open(p.join("old.jsonl")).unwrap().set_modified(std::time::SystemTime::now() - month).unwrap();
        let newest = format!(
            "{{\"type\":\"user\",\"message\":{{}}}}\n{}{{\"type\":\"assistant\"}}\n",
            listing(&["dataviz", "code-review", "expo:native-ui", "loop"], "- dataviz: Use this skill for charts\n- code-review: Review the diff\n- expo:native-ui: a plugin's\n- loop")
        );
        fs::write(p.join("new.jsonl"), newest).unwrap();
        assert_eq!(skills_listed(&d), [
            Skill { name: "dataviz".into(), description: "Use this skill for charts".len() },
            Skill { name: "code-review".into(), description: 15 },
            Skill { name: "loop".into(), description: 0 },
        ]);
        // the smaller start's skills: the folder's and the listed ones, each once, by name
        let put = |rel: &str, text: &str| {
            let f = d.join(rel);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, text).unwrap();
        };
        put("skills/loop/SKILL.md", "---\nname: loop\ndescription: My own loop.\n---\n");
        put("skills/verify/SKILL.md", "---\nname: verify\ndescription: Checks.\n---\n");
        let names: Vec<String> = start_skills(&d).into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["code-review", "dataviz", "loop", "verify"]);
        // with a listing in the chats, Claude Code's version changes nothing
        assert_eq!(start_skills_of(&d, Some("2.1.332")), start_skills(&d));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn claude_codes_own_skills_with_no_chat_yet() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-bundled", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let put = |rel: &str, text: &str| {
            let f = d.join(rel);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, text).unwrap();
        };
        put("skills/verify/SKILL.md", "---\nname: verify\ndescription: Checks.\n---\n");
        let names = |v: Option<&str>| start_skills_of(&d, v).into_iter().map(|s| s.name).collect::<Vec<String>>();
        // no chat: the folder's own skills and, for 2.1.332, its 14 bundled ones
        let mut want: Vec<String> = bundled_skills(Some("2.1.332")).iter().map(|n| n.to_string()).chain(["verify".to_string()]).collect();
        want.sort();
        assert_eq!((bundled_skills(Some("2.1.332")).len(), names(Some("2.1.332"))), (14, want));
        // a version fewer does not know, or none: the folder's alone, as before
        for v in [None, Some("2.1.333"), Some("2.1.33"), Some("")] {
            assert_eq!(names(v), ["verify"], "{v:?}");
        }
        assert_eq!(start_skills(&d), start_skills_of(&d, None));
        // a name the developer set an override for is left out; what is put is recorded, and
        // taken back exactly
        let theirs = r#"{"skillOverrides":{"dataviz":"on","verify":"off"}}"#;
        let mut s = json::parse(theirs.as_bytes()).unwrap();
        let plan = start_plan(&s, &start_skills_of(&d, Some("2.1.332")));
        assert_eq!(plan.len(), 13);
        assert!(!plan.iter().any(|n| n == "dataviz" || n == "verify"), "{plan:?}");
        let record = add_start(&mut s, &plan).unwrap();
        assert_eq!(record, plan.iter().map(|n| format!("skill:{n}")).collect::<Vec<_>>().join(","));
        assert_eq!(remove_start(&mut s, &record), ["13 skills listed in full again"]);
        assert_eq!(s.to_string(), theirs);
        // a chat whose listing names other bundled skills (and a plugin's): today's result, the
        // table not used
        let listing = r#"{"type":"attachment","attachment":{"type":"skill_listing","content":"- dataviz: Charts\n- debug: Debug\n- batch\n- x:y: a plugin's","skillCount":4,"isInitial":true,"names":["dataviz","debug","batch","x:y"]}}"#;
        put("projects/-w-proj/chat.jsonl", &format!("{listing}\n"));
        assert_eq!(names(Some("2.1.332")), ["batch", "dataviz", "debug", "verify"]);
        assert_eq!(start_skills_of(&d, Some("2.1.332")), start_skills(&d));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_smaller_start_added_and_taken_back() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-start", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let put = |rel: &str, text: &str| {
            let p = d.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        put("skills/verify/SKILL.md", "---\nname: verify\ndescription: Use when coding: run the checks.\n---\nbody\n");
        put("skills/synced/abc/docx/SKILL.md", "---\nname: \"docx\"\ndescription: Word files.\n---\n");
        put("skills/plain/SKILL.md", "no front matter\n");
        put("skills/a/b/c/d/e/deep/SKILL.md", "---\nname: too-deep\n---\n");
        put("skills/.hidden/x/SKILL.md", "---\nname: hidden\n---\n");
        let skills = skills_found(&d);
        assert_eq!(skills, [
            Skill { name: "docx".into(), description: 11 },
            Skill { name: "plain".into(), description: 0 },
            Skill { name: "verify".into(), description: 32 },
        ]);
        // the developer's own override and env value stay theirs; Claude Code's own switches
        // (workflows, the Artifact tool) are not touched
        let theirs = r#"{"env":{"A":"1"},"skillOverrides":{"verify":"off"}}"#;
        let mut s = json::parse(theirs.as_bytes()).unwrap();
        let names = start_plan(&s, &skills);
        assert_eq!(names, ["docx", "plain"]);
        let record = add_start(&mut s, &names).unwrap();
        assert_eq!(record, "skill:docx,skill:plain");
        assert_eq!(s.to_string(), r#"{"env":{"A":"1"},"skillOverrides":{"verify":"off","docx":"name-only","plain":"name-only"}}"#);
        // nothing left to do a second time
        assert!(start_plan(&s, &skills).is_empty());
        // a skill the developer changed since is theirs now: kept
        if let Json::Obj(top) = &mut s
            && let Some((_, Json::Obj(o))) = top.iter_mut().find(|(k, _)| k == "skillOverrides")
        {
            o[2].1 = Json::from("off");
        }
        let said = remove_start(&mut s, &record);
        assert_eq!(said, ["1 skills listed in full again"]);
        assert_eq!(s.to_string(), r#"{"env":{"A":"1"},"skillOverrides":{"verify":"off","plain":"off"}}"#);
        // an empty start: everything added, everything taken back
        let mut e = Json::Obj(Vec::new());
        let r = add_start(&mut e, &["x".to_string()]).unwrap();
        remove_start(&mut e, &r);
        assert_eq!(e.to_string(), "{}");
        // a version before 1.2.0 turned workflows and the Artifact tool off: an update takes
        // fewer's own values back (the developer's own values stay), and they leave the record
        assert_eq!(retired_start("workflows,artifact,skill:docx"), ("workflows,artifact".to_string(), "skill:docx".to_string()));
        assert_eq!(retired_start("skill:docx"), (String::new(), "skill:docx".to_string()));
        let mut old = json::parse(br#"{"env":{"A":"1","CLAUDE_CODE_DISABLE_WORKFLOWS":"1"},"enableArtifact":false}"#).unwrap();
        assert_eq!(remove_start(&mut old, "workflows,artifact"), ["CLAUDE_CODE_DISABLE_WORKFLOWS removed", "enableArtifact removed"]);
        assert_eq!(old.to_string(), r#"{"env":{"A":"1"}}"#);
        let mut theirs_now = json::parse(br#"{"env":{"CLAUDE_CODE_DISABLE_WORKFLOWS":"0"},"enableArtifact":true}"#).unwrap();
        assert!(remove_start(&mut theirs_now, "workflows,artifact").is_empty());
        assert_eq!(theirs_now.to_string(), r#"{"env":{"CLAUDE_CODE_DISABLE_WORKFLOWS":"0"},"enableArtifact":true}"#);
        fs::remove_dir_all(&d).unwrap();
    }
}

// ---------------------------------------------------------------------------------------------
// fewer's lean agents (measured with Claude Code 2.1.332: 87% fewer tokens on nine jobs against
// Claude Code as it is, every answer kept, no less safe). Claude Code's `agent` setting makes fewer's lean
// agent the main session's agent: short rules with the safety rules (they replace Claude Code's
// own instructions, which is what an agent's prompt does), a question in one call plus the
// answer, tests through `fewer test` (one plain command, the same in Bash and PowerShell, which
// holds to the user's Bash deny and ask rules itself: test.rs; since 2026-11-28), builds and lints
// run as Claude Code runs any command (in Bash ` 2>&1 || true` at the end, so that a failing run
// ends well and fewer's PostToolUse hook may shorten it: Claude Code lets a hook replace only a
// successful command's output, 2.1.332; PowerShell has no `true`: the command alone), each one
// under the user's own Bash rules as usual, with no wrapper around it. It keeps what people rely
// on: Claude Code's own Read, Edit and Write tools, through which every file change goes (rewind
// undoes it, the developer's Read, Edit and Write rules apply, each change is shown as usual), and
// the developer's add-ons (MCP servers) and claude.ai's connectors as
// normal. The agent names the tools it leaves out (`disallowedTools`) rather than the ones it
// keeps: only then does Claude Code give it the add-ons' tools (a `tools` list takes an add-on
// only by its server's name, never mcp__*; read from its code and probed, 2.1.332), and
// ToolSearch loads one when a job needs it. Since 1.2.0 it leaves out none of Claude Code's own
// (the founder, 2026-11-26: "the switch belongs to the user"): workflows, subagents, skills, plan
// mode, the to-do list and the rest are as the developer has them, on or off. fewer makes the
// agents it starts lean, and keeps its cheaper ways first:
// - subagents and workflows: the rules give every agent fewer-worker as its type (the Agent
//   tool's subagent_type, a Workflow script's agentType): Claude Code's own workflow agents get
//   every tool and a long start, and nothing but a script's agentType changes that (read from its
//   code, 2.1.287); the worker starts with the CLAUDE.md files, as Claude Code's own agents do,
//   unless `claude_md = off` is in the store's config (CLAUDE_MD_SWITCH; 1.2.13 to 1.2.x: without
//   them unless `subagents_claude_md = on`);
// - skills: `fewer skill NAME` prints one's instructions, whole since 1.3 (`safe_skills = part` or
//   `off` in the store's config gives a long one in part, and that output names `--all` itself, so
//   the rules say nothing of parts);
// - helpers: `fewer helper "<job>"`, and workflows: `fewer workflow "<job>"` (fewer's second agent,
//   fewer-lean-workflow), stay as commands, for a terminal and for earlier versions' habits.
// Only fewer's own MCP server is off with fewer on (a `deniedMcpServers` entry): its tools are
// fewer's commands, which the lean agents run, and its instructions would cost every step about
// 600 tokens. CLAUDE.md files stay: the developer's own rules keep applying.

pub const LEAN_AGENT: &str = "fewer-lean";
/// The agent of a workflow's own session (`fewer workflow`).
pub const WORKFLOW_AGENT: &str = "fewer-lean-workflow";
/// The agent of helpers and workflow agents: the lean rules for one job, without the features
/// (a helper starts no skill, helper or workflow of its own).
pub const WORKER_AGENT: &str = "fewer-worker";
/// The agent of a Workflow script's agents (1.3), only with `helper_window = N` in the store's
/// config (Window::Own): the worker's file under a name of its own, with Claude Code's own
/// compaction point N as the last line of its front matter and one rule more (flow_agent_text). A
/// type of its own because Claude Code reads that line per agent type, for the Agent tool's helpers
/// and a workflow's agents alike, and one point cannot serve both: below 200,000 it compacts the
/// Agent tool's helpers before Fewer's handoff (at 60,000) reaches them, which only adds a
/// compaction's cost (GitHub, A2 at 100,000: 31-33% more dollars), while a workflow's agents, which
/// no handoff reaches, re-read their whole chat at every step (lanes/AGENTS_WINDOW_FACTS.md: 2.1.332
/// against a made-up API, 2026-12-09). With a number the rules name it for every agent() call of a
/// Workflow script (a script that names fewer-worker works as before); without one (Fewer's
/// default, and `helper_window = off`) no such file, and the rules name fewer-worker for
/// workflows: the agents' files byte for byte as before the type.
pub const FLOW_AGENT: &str = "fewer-flow";
/// The compaction point Fewer suggests for fewer-flow (`helper_window = 200000`: the token card's
/// advice, the benchmark's fewer-window), never written unless the config says so. Claude Code
/// compacts near N less 33,000 on 2.1.332. In the probes against a made-up API no workflow agent
/// ended unfinished at 200,000; at 100,000 and 120,000 Claude Code's breaker (a chat that refills
/// within 3 requests of each of 3 compactions in a row) ended jobs of two or three 22K reads a
/// message unfinished, the workflow's result null, and at 150,000 one came one compaction short.
/// No margin is shown: those probes counted tokens as characters/4, while real code counts about
/// 1.2 to 1.33 times more, so 200,000 acts there about as 158,000 to 172,000 did in the probes,
/// close to 150,000; and their made-up summary kept every fact word for word, as a real one need
/// not. Hence no default until a run with the real model (the benchmark's A2W and M2, fewer-window
/// against fewer-plugin) shows it safe.
pub const FLOW_WINDOW: u64 = 200_000;

/// What HELPER_WINDOW_SWITCH says (helper_window): no line, a value it refuses, or `off`: Fewer's
/// default, no fewer-flow and every agent's file as before workflows had a type of their own; a
/// number: the person's own, fewer-flow's compaction point (fewer-worker never gets one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Window {
    #[default]
    Default,
    Own(u64),
    Off,
}

impl Window {
    /// fewer-flow's compaction point: the person's own number alone; None, and then no fewer-flow
    /// file, otherwise.
    pub fn flow(self) -> Option<u64> {
        if let Window::Own(n) = self { Some(n) } else { None }
    }

    /// The type fewer's rules name for a Workflow script's agents: fewer-flow with a number,
    /// fewer-worker otherwise.
    pub fn flow_type(self) -> &'static str {
        if self.flow().is_some() { FLOW_AGENT } else { WORKER_AGENT }
    }
}

/// The person's own number (Some), or none: Fewer's default.
impl From<Option<u64>> for Window {
    fn from(n: Option<u64>) -> Window {
        n.map_or(Window::Default, Window::Own)
    }
}

/// How the main session's agent starts its rules, and how a worker's start.
const MAIN_WHO: &str = "You are Claude Code, working in the user's repository.";
/// (Between tool calls nothing, and a report of facts alone: a helper's every word out is billed at
/// five times a word in, and its report is written twice, by it and by the main chat passing it on;
/// A1, 12-05: 10,867 words out for 10 fixes)
const WORKER_WHO: &str = "You are a helper of Claude Code doing one job in the user's repository; answer only what the job asks. Between tool calls write nothing; your last message is the report: only the facts the job asks for, one line each, no headings and no account of your steps.";
/// The config line that says whether subagents, workflow agents and helpers start with the
/// CLAUDE.md files (GitHub issue #1): `claude_md = on` or `off` in the store's config, set by
/// CLAUDE_MD_COMMAND (or its slash commands) or by hand. On, the default since 1.3 (the founder,
/// 2026-12-09: they read the files, as Claude Code's own helpers do), fewer-worker is written
/// without omitClaudeMd (by that command with fewer on, and at `fewer on`, install and update),
/// and `fewer helper` and `fewer workflow` sessions start with the files (read as they start);
/// off (a line whose first value is anything but on), without them, as before 1.3 by default.
/// With no claude_md line, OLD_CLAUDE_MD_SWITCH's line counts, read as 1.2.13 read it: the
/// person's own choice, off kept off. On or off, the main session's rules say to put the
/// CLAUDE.md rules each agent must keep into its job (feature_rules). Measured on 1.2.13 with a
/// 3 KB CLAUDE.md in the project: four helpers at once 56% fewer tokens with the files against
/// 63% without, a workflow of four agents 8% against 16%; a project with no CLAUDE.md, the same.
pub const CLAUDE_MD_SWITCH: &str = "claude_md";
/// The switch's name from 1.2.13 to 1.2.x (`subagents_claude_md = on`, then off by default):
/// still read when no CLAUDE_MD_SWITCH line is there; CLAUDE_MD_COMMAND takes its lines out.
pub const OLD_CLAUDE_MD_SWITCH: &str = "subagents_claude_md";
/// The command that sets CLAUDE_MD_SWITCH (then " on" or " off"; alone: which it is), as fewer's
/// screens name it (install.rs, cmd_claude_md); `fewer subagents claude-md`, its name from 1.2.13
/// to 1.2.x, still works the same (cmd_subagents).
pub const CLAUDE_MD_COMMAND: &str = "fewer claude-md";
/// The config line that names the model fewer's helpers and workflow agents run on (1.3):
/// `helper_model = haiku` in the store's config, written by hand. Never a default: with no line
/// (or a value worker_model does not take) fewer-worker's file names no model, as before the
/// switch, and its agents run on the model Claude Code gives them; fewer names no model of its
/// own. With it, `fewer on`, install and update write fewer-worker's file with a `model:` line
/// (worker_agent_text). Only that file: the main chat's agent (fewer-lean) and a workflow
/// session's own (fewer-lean-workflow, whose agents are workers) stay on the chat's model.
pub const HELPER_MODEL_SWITCH: &str = "helper_model";

/// The model HELPER_MODEL_SWITCH names in the store's config (its text, `config`), as it is
/// written: its first line's value, a `# comment` after it allowed, as the other switches read
/// theirs. Taken only when it starts with a letter and holds only ASCII letters, digits, dots and
/// dashes (an alias such as haiku, or a model's id), since it goes into an agent's front matter as
/// it is; and never one of the words a switch is turned on or off with (on, off, yes, no, true,
/// false, none, null, in any case): a person will write `helper_model = off`, and `model: off`
/// would break every helper. Anything else names no model (None): no line in the file.
pub fn worker_model(config: &str) -> Option<String> {
    let settings = crate::store::read_settings(config);
    let v = crate::config::get(&settings, HELPER_MODEL_SWITCH)?.split('#').next().unwrap_or_default().trim();
    let named = v.starts_with(|c: char| c.is_ascii_alphabetic()) && v.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'));
    let a_switch_word = ["on", "off", "yes", "no", "true", "false", "none", "null"].iter().any(|w| v.eq_ignore_ascii_case(w));
    (named && !a_switch_word).then(|| v.to_string())
}

/// The config line that gives a Workflow script's agents a compaction point of their own (1.3),
/// written by hand, off unless set: `helper_window = N` (FLOW_WINDOW the suggested N). With it,
/// `fewer on`, install and update write fewer-flow's file (FLOW_AGENT) with the line
/// `autoCompactWindow: N`, the last of its front matter (flow_agent_text), and the rules name that
/// type for a Workflow script's agents: Claude Code (2.1.296 and later) compacts such an agent's
/// own chat once it nears N tokens (N less 33,000 on 2.1.332), as it compacts the main chat. Seen
/// with 2.1.332 against a made-up API (lane H, 2026-12-09): a workflow's agents started with that
/// agentType follow it, message threads on or off; one started without a type (workflow-subagent)
/// does not. fewer-worker, the Agent tool's helpers' type, never gets the line: Fewer's handoff
/// makes those small, and a point below 200,000 compacts them before it. No line, a value it
/// refuses, or `helper_window = off`: no fewer-flow, the agents' files as before (Window). The main
/// chat's agent and a workflow session's own never get the line.
pub const HELPER_WINDOW_SWITCH: &str = "helper_window";

/// The lowest compaction point Claude Code takes in an agent's front matter (autoCompactWindow:
/// 100,000 tokens or more), and the highest (a whole number JavaScript holds exactly).
pub const HELPER_WINDOW_MIN: u64 = 100_000;
const HELPER_WINDOW_MAX: u64 = 9_007_199_254_740_991;

/// What HELPER_WINDOW_SWITCH says in the store's config (its text, `config`): its first line's
/// value, a `# comment` after it allowed, as the other switches read theirs. Ok(Window::Default)
/// with no line; Ok(Window::Off) for `off`, in any case; Ok(Window::Own(n)) for a whole number of
/// tokens written in digits alone, HELPER_WINDOW_MIN or more (as Claude Code takes it); anything
/// else is refused, Err with the note that says so (then the default holds).
pub fn helper_window(config: &str) -> Result<Window, String> {
    let settings = crate::store::read_settings(config);
    let Some(raw) = crate::config::get(&settings, HELPER_WINDOW_SWITCH) else { return Ok(Window::Default) };
    let v = raw.split('#').next().unwrap_or_default().trim();
    if v.eq_ignore_ascii_case("off") {
        return Ok(Window::Off);
    }
    let n = (!v.is_empty() && v.len() <= 16 && v.bytes().all(|b| b.is_ascii_digit())).then(|| v.parse::<u64>().ok()).flatten();
    match n {
        Some(n) if (HELPER_WINDOW_MIN..=HELPER_WINDOW_MAX).contains(&n) => Ok(Window::Own(n)),
        _ => {
            let shown: String = v.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{feff}' | '\u{fffd}')).collect();
            Err(format!("`{HELPER_WINDOW_SWITCH} = {shown}` is not a whole number of tokens of {HELPER_WINDOW_MIN} or more, so a Workflow script's agents get no compaction point (autoCompactWindow) of their own"))
        }
    }
}

/// Whether the store's config (its text, `config`) turns CLAUDE_MD_SWITCH on (claude_md_switch).
pub fn claude_md_on(config: &str) -> bool {
    claude_md_switch(config).0
}

/// The key of the line that decides CLAUDE_MD_SWITCH in the store's config (its text, `config`):
/// CLAUDE_MD_SWITCH when it has a line, else OLD_CLAUDE_MD_SWITCH when that has one; None with
/// neither: the default (on).
pub fn claude_md_line(config: &str) -> Option<&'static str> {
    let settings = crate::store::read_settings(config);
    [CLAUDE_MD_SWITCH, OLD_CLAUDE_MD_SWITCH].into_iter().find(|key| settings.iter().any(|(k, _)| k == key))
}

/// CLAUDE_MD_SWITCH as the store's config (its text, `config`) says it: with no line for it (nor
/// for OLD_CLAUDE_MD_SWITCH, read when CLAUDE_MD_SWITCH has none: claude_md_line), on, the
/// default; with one, on when its first line's value is "on" in any case, as the other switches
/// read theirs, a `# comment` after it allowed (the line GitHub issue #1 suggests:
/// `subagents_claude_md = on    # off by default`), and off for any other value (as 1.2.13 read
/// the old line, and as a session's switch reads a value neither on nor off). With no line that
/// counts but one meant for it that is not read (a key like it, hidden characters, no `=`; a
/// `# comment` is not one), off, as 1.2.x had it: a typo never turns it on. And a note for each
/// line that does not say what it seems to, which `fewer on`, install and update show, so that the
/// switch is never left unsaid: a value neither on nor off; the key again with another value (the
/// first line counts); both names set (one note: the new one counts); a key like it that is not it
/// (another case, a misspelling; a byte-order mark or UTF-16 text before it, as Windows
/// PowerShell 5.1's `>>` writes); a line about it with no `=`, which the config's readers skip
/// (`claude_md: off`). Each note names the command that turns it the other way (CLAUDE_MD_COMMAND):
/// a line not read may be meant for either.
pub fn claude_md_switch(config: &str) -> (bool, Vec<String>) {
    let settings = crate::store::read_settings(config);
    // (a value before its `#`, in small letters)
    let value = |v: &str| v.split('#').next().unwrap_or_default().trim().to_ascii_lowercase();
    // (a key or value as a note shows it: without the characters a screen does not show)
    let shown = |s: &str| s.chars().filter(|c| !c.is_control() && !matches!(*c, '\u{feff}' | '\u{fffd}')).collect::<String>().trim().to_string();
    // (a key, or a line, about the switch: "claudemd" in its letters, any case)
    let about = |s: &str| s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase().contains("claudemd");
    let key = claude_md_line(config);
    let name = key.unwrap_or(CLAUDE_MD_SWITCH);
    let values: Vec<&str> = settings.iter().filter(|(k, _)| k == name).map(|(_, v)| v.as_str()).collect();
    let first = values.first().map(|v| value(v));
    // (no line that counts, but one meant for the switch that is not read: a key like it, hidden
    // characters before it, no `=`. Off, as 1.2.x had it and as a value neither on nor off reads:
    // a typo never gives the agents the files, nor costs more tokens, unsaid; a `# comment` is
    // not such a line)
    let lines_about = |l: &str| !l.is_empty() && !l.starts_with('#') && !l.contains('=') && about(l);
    let unread = key.is_none() && (settings.iter().any(|(k, _)| about(k)) || config.lines().map(str::trim).any(lines_about));
    let on = !unread && first.as_deref().is_none_or(|v| v == "on");
    let so = if unread { ", so it is off" } else { "" };
    let (state, other) = if on { ("on", "off") } else { ("off", "on") };
    let turn = format!(" (to turn it {other}: {CLAUDE_MD_COMMAND} {other})");
    let mut notes = Vec::new();
    if let Some(v) = values.first()
        && !matches!(first.as_deref(), Some("on" | "off"))
    {
        notes.push(format!("`{name} = {}` is neither on nor off, so it is off{turn}", shown(v)));
    }
    if values.iter().any(|v| Some(value(v)) != first) {
        notes.push(format!("{name} is set {} times; only the first line counts ({state})", values.len()));
    }
    if key == Some(CLAUDE_MD_SWITCH) && settings.iter().any(|(k, _)| k == OLD_CLAUDE_MD_SWITCH) {
        notes.push(format!("both {CLAUDE_MD_SWITCH} and {OLD_CLAUDE_MD_SWITCH} (its old name) are set; only {CLAUDE_MD_SWITCH} counts ({state}), and {CLAUDE_MD_COMMAND} {state} takes the old line out"));
    }
    for (k, v) in &settings {
        if k != CLAUDE_MD_SWITCH && k != OLD_CLAUDE_MD_SWITCH && about(k) {
            let hidden = shown(k);
            notes.push(if hidden == CLAUDE_MD_SWITCH || hidden == OLD_CLAUDE_MD_SWITCH {
                format!("a {hidden} line holds hidden characters (a byte-order mark, or UTF-16 text), so it is not read{}{turn}", if unread { ", and the switch is off" } else { "" })
            } else {
                format!("`{hidden} = {}` is not read: the switch is written {CLAUDE_MD_SWITCH}{so}{turn}", shown(v))
            });
        }
    }
    for l in config.lines().map(str::trim) {
        if lines_about(l) {
            notes.push(format!("`{}` is not read: the switch is written {CLAUDE_MD_SWITCH} = on or off{so}{turn}", shown(l)));
        }
    }
    (on, notes)
}
/// What the main session's agent leaves out (its `disallowedTools`): only fewer's own MCP
/// server's tools, should its server run all the same (`deny_own` below keeps it off). Every other
/// tool comes as the developer has it in Claude Code, on or off (the founder, 2026-11-26: "the
/// switch belongs to the user"); fewer's rules make the agents it starts lean. Versions before
/// 1.2.0 left most built-in tools out (the Agent, Workflow, Skill, web, plan-mode and to-do tools).
pub const LEAN_LEAVES_OUT: &str = "mcp__fewer";

/// The smaller start's tools (1.2.16; the founder, 2026-12-03: on by default, the way out said in
/// the README): Claude Code's built-in tools many people never use, whose descriptions every step
/// reads again (Claude Code fixes per tool whether a description can wait for ToolSearch: these
/// four never do), each with about the tokens it adds to every step (2.1.332, a chat's first
/// request with fewer on, S/probes/tools_probe.py: 9,633 tokens; without the first three 7,115;
/// without all four 5,587). The lean agent leaves out those the person's chats of the last
/// TOOLS_DAYS days never called, Workflow only after TOOLS_HISTORY chats (a new person may yet want
/// workflows); `fewer tools all` brings them back. Only the lean agent's file says it (its
/// `disallowedTools`): the person's own settings stay as they are. A general-purpose helper has
/// none of the four either way (8 tools, the same with and without the line).
/// 1.2.16: also the tools Claude Code defers in a usual chat (their names alone until ToolSearch
/// loads one) but loads in full wherever its tool search is off (CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS,
/// as SlopCodeBench's harness sets, and some providers): there a request's start held 21 tools in
/// full, ~61,000 characters (S/probes/scb_start_probe.py, 2.1.332). Those a new person may want
/// soon (the worktree tools, NotebookEdit for notebooks) wait for TOOLS_HISTORY chats, as Workflow.
/// 1.3.0: not TaskStop, kept in the lean agent (the main chat) whatever its history: Claude Code's
/// Bash names it when it moves a command past its time limit to the background ("If it is no
/// longer needed, stop it with TaskStop"; a SkillsBench trial without it searched for it). Its
/// cost: its name (10 characters) where tool search is on, 790 characters (~210 tokens) a request
/// where it is off (2.1.332, S/lane-T3/tool_probe.py). Not in a helper's or a workflow agent's
/// own list (WORKER_TOOLS, workflow_agent_text), though Claude Code names it to them too: they
/// have no ToolSearch, so there it would load in full in every request, tool search on or off,
/// +790 characters each (2.1.332, S/lane-T3/repair/hprobe.py), on every helper job Fewer measures. Monitor stays here: its name (9 characters) where tool search is on,
/// but 7,569 characters (~2,000 tokens) a request where it is off, and which a session has, Claude
/// Code decides at its start (its environment, settings, provider and model): only its requests
/// show it, after this file has fixed the agent's tools, so no list written here can tell.
pub const RARE_TOOLS: [RareTool; 15] = [
    RareTool { name: "ScheduleWakeup", tokens: 1_320, deferred: false, history: false },
    RareTool { name: "ReportFindings", tokens: 670, deferred: false, history: false },
    RareTool { name: "ListAgents", tokens: 530, deferred: false, history: false },
    RareTool { name: "Workflow", tokens: 1_530, deferred: false, history: true },
    RareTool { name: "Monitor", tokens: 2_030, deferred: true, history: false },
    RareTool { name: "SendMessage", tokens: 1_660, deferred: true, history: false },
    RareTool { name: "CronCreate", tokens: 1_310, deferred: true, history: false },
    RareTool { name: "CronDelete", tokens: 120, deferred: true, history: false },
    RareTool { name: "CronList", tokens: 80, deferred: true, history: false },
    // (seen in a logged-in account's tool list, not measured: 0)
    RareTool { name: "RemoteTrigger", tokens: 0, deferred: true, history: false },
    RareTool { name: "PushNotification", tokens: 0, deferred: true, history: false },
    RareTool { name: "DesignSync", tokens: 0, deferred: true, history: false },
    RareTool { name: "EnterWorktree", tokens: 1_070, deferred: true, history: true },
    RareTool { name: "ExitWorktree", tokens: 770, deferred: true, history: true },
    RareTool { name: "NotebookEdit", tokens: 440, deferred: true, history: true },
];

/// One of the smaller start's tools: its name; about the tokens its description and schema add to
/// every step where Claude Code loads it in full (characters / 3.8); whether a usual chat defers
/// it (then only its name is there); whether it is left out only after TOOLS_HISTORY chats.
pub struct RareTool {
    pub name: &'static str,
    pub tokens: u64,
    pub deferred: bool,
    pub history: bool,
}

/// The days of chats the smaller start looks at.
pub const TOOLS_DAYS: u64 = 30;

/// The chats in those days before Workflow may be left out.
pub const TOOLS_HISTORY: usize = 10;

/// The store's config switch for the smaller start's tools: `all` leaves none out (`fewer tools
/// all`); `lean`, or no line, leaves out the never-used ones.
pub const TOOLS_SWITCH: &str = "tools";

/// fewer's record in the store's config of the tools left out, as decided from the person's chats
/// (`none`: nothing to leave out); no line, or an empty one: not decided yet, and `fewer on`
/// decides (`fewer off` empties it).
pub const TOOLS_LEFT_OUT: &str = "savers.tools";

/// The tools the lean agent leaves out as the store's config (its text, `config`) says: none with
/// `tools = all`; else the list decided (TOOLS_LEFT_OUT: RARE_TOOLS' names in it, in their order, so
/// a name written by hand that is not one of them leaves nothing out). None: not decided yet.
pub fn tools_left_out(config: &str) -> Option<Vec<String>> {
    let settings = crate::store::read_settings(config);
    let value = |k: &str| crate::config::get(&settings, k).map(|v| v.split('#').next().unwrap_or_default().trim().to_string());
    if value(TOOLS_SWITCH).is_some_and(|v| v.eq_ignore_ascii_case("all")) {
        return Some(Vec::new());
    }
    let list = value(TOOLS_LEFT_OUT).filter(|v| !v.is_empty())?;
    Some(RARE_TOOLS.iter().map(|t| t.name.to_string()).filter(|n| list.split(',').any(|w| w.trim() == n)).collect())
}

/// The chats in Claude Code's folder (`claude_dir`: each chat's own file in projects/, not its
/// helpers') changed since `since`, and which of RARE_TOOLS they called (a tool call's
/// `"name":"X","input"`, as Claude Code writes it; never its tool list, which 2.1.332 writes into
/// every chat too, `"name":"X","description"`, in its api-request-shape and prompt_snapshot lines;
/// a chat changed in those days counts whole, so a tool is kept when in doubt). The files are read
/// in pieces, and no further once every tool is found.
pub fn tools_used(claude_dir: &Path, since: std::time::SystemTime) -> (usize, Vec<&'static str>) {
    let names: Vec<&'static str> = RARE_TOOLS.iter().map(|t| t.name).collect();
    calls_since(claude_dir, since, &names)
}

/// The tools Fewer's plugin may send by name only (1.3, with `defer_tools = on` in the store's
/// config: Claude Code's own tool.describe hook puts the tool behind ToolSearch, nothing removed).
pub const DEFER_TOOLS: [&str; 2] = ["Agent", "Workflow"];

/// The store's config line of the DEFER_TOOLS the person's chats of the last TOOLS_DAYS days never
/// called (`none`: they called each), written by fewer on and install when there is none (`fewer
/// off` empties it, so it is decided again); no line, or an empty one: none goes by name.
pub const DEFER_LINE: &str = "savers.defer";

/// The DEFER_TOOLS none of the chats called (`used`, from calls_since with DEFER_TOOLS), as
/// DEFER_LINE says them.
pub fn tools_to_defer(used: &[&str]) -> String {
    let left: Vec<&str> = DEFER_TOOLS.iter().copied().filter(|n| !used.contains(n)).collect();
    if left.is_empty() { "none".to_string() } else { left.join(", ") }
}

/// tools_used for any tools (`names`): the chats changed since `since` and which of `names` they
/// called.
pub fn calls_since(claude_dir: &Path, since: std::time::SystemTime, names: &[&'static str]) -> (usize, Vec<&'static str>) {
    let needles: Vec<(&'static str, String)> = names.iter().map(|n| (*n, format!("\"name\":\"{n}\",\"input\""))).collect();
    let (mut chats, mut used) = (0, Vec::new());
    let Ok(projects) = fs::read_dir(claude_dir.join("projects")) else { return (0, used) };
    for project in projects.flatten() {
        let Ok(files) = fs::read_dir(project.path()) else { continue };
        for f in files.flatten() {
            let path = f.path();
            let Ok(meta) = f.metadata() else { continue };
            if !meta.is_file() || path.extension().is_none_or(|e| e != "jsonl") || meta.modified().is_ok_and(|m| m < since) {
                continue;
            }
            chats += 1;
            let left: Vec<&(&'static str, String)> = needles.iter().filter(|(n, _)| !used.contains(n)).collect();
            if !left.is_empty() {
                used.extend(calls_in(&path, &left));
            }
        }
    }
    (chats, used)
}

/// Which of `needles` (a tool, and the text of a call to it) the file at `path` holds.
fn calls_in(path: &Path, needles: &[&(&'static str, String)]) -> Vec<&'static str> {
    use std::io::Read;
    let mut found = Vec::new();
    let Ok(mut f) = fs::File::open(path) else { return found };
    // (a piece of 4 MB; its last bytes kept for the next, so a call split between two is found)
    let (mut buf, keep, mut have) = (vec![0u8; 1 << 22], 64, 0);
    loop {
        let n = match f.read(&mut buf[have..]) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        have += n;
        let text = String::from_utf8_lossy(&buf[..have]);
        for (name, needle) in needles {
            if !found.contains(name) && text.contains(needle.as_str()) {
                found.push(*name);
            }
        }
        if found.len() == needles.len() {
            break;
        }
        let from = have.saturating_sub(keep);
        buf.copy_within(from..have, 0);
        have -= from;
    }
    found
}

/// The tools to leave out, from the chats of those days (`chats`) and the tools they called
/// (`used`): RARE_TOOLS none called, those marked `history` only after TOOLS_HISTORY chats.
pub fn tools_to_leave_out(chats: usize, used: &[&str]) -> Vec<String> {
    RARE_TOOLS.iter().filter(|t| !used.contains(&t.name) && (!t.history || chats >= TOOLS_HISTORY)).map(|t| t.name.to_string()).collect()
}

/// About the tokens the tools `left` add to every step of a usual chat (RARE_TOOLS: a deferred
/// tool's name alone is there, a few tokens, not counted; where every tool is loaded in full, more).
pub fn tools_tokens(left: &[String]) -> u64 {
    RARE_TOOLS.iter().filter(|t| !t.deferred && left.iter().any(|l| l == t.name)).map(|t| t.tokens).sum()
}

/// The rule that says tools were left out (`left`; not by name, so that it is as short whatever
/// is left out), so that a job that needs one is told how to bring it back; none left out: no rule.
fn tools_rule(c: &str, left: &[String]) -> String {
    if left.is_empty() {
        return String::new();
    }
    format!(" Some of Claude Code's tools are left out by fewer, as the user's chats of the last {TOOLS_DAYS} days never used them; a job that needs one: tell the user `{c} tools all` brings them back in a new chat.")
}
/// The tools of a worker (a helper's or a workflow agent's): no add-ons (`fewer helper` starts
/// its session with none).
pub const WORKER_TOOLS: &str = "Bash, Read, Edit, Write";
/// The environment of fewer (only where the developer set nothing), nothing the developer sees
/// changed. Read from Claude Code 2.1.287 and measured (2026-11-24): the commit lines' note moved
/// into the Bash tool's text (ATTRIBUTION_ANNOUNCEMENT=0: ~180 tokens a step, the lines still
/// written), no token countdown note after each step.
pub const LEAN_ENV: [(&str, &str); 2] = [("CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT", "0"), ("CLAUDE_CODE_TOTAL_TOKENS_REMINDER", "off")];
/// What earlier versions set, still taken back as fewer's (at fewer's own values): before 1.0.0,
/// CLAUDE.md files off and add-ons off (claude.ai's connectors, plugins' MCP servers, add-ons'
/// instructions cut to one character); before 1.2.0, the AI-written session titles off (the
/// developer's own switch).
const OLD_LEAN_ENV: [(&str, &str); 5] = [
    ("CLAUDE_CODE_DISABLE_CLAUDE_MDS", "1"),
    ("ENABLE_CLAUDEAI_MCP_SERVERS", "false"),
    ("CLAUDE_CODE_SKIP_PLUGIN_MCP_SERVERS", "1"),
    ("CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH", "1"),
    ("CLAUDE_CODE_DISABLE_TERMINAL_TITLE", "1"),
];
/// The parts an earlier version of fewer wrote that this version takes back on its own when it
/// finds them (`fewer install`, `fewer on`): the add-ons off, in each of the ways it had; the
/// session titles off (before 1.2.0); the autoCompactWindow line (before 1.2.1: take_back_window
/// takes it back, not remove_lean).
pub const RETIRED: [&str; 9] = [
    "lean:connectors",
    "lean:deny-web",
    "lean:allow-none",
    "lean:env:ENABLE_CLAUDEAI_MCP_SERVERS",
    "lean:env:CLAUDE_CODE_SKIP_PLUGIN_MCP_SERVERS",
    "lean:env:CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH",
    "lean:env:CLAUDE_CODE_DISABLE_CLAUDE_MDS",
    "lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE",
    "lean:window",
];
/// An early version's entry in `deniedMcpServers`: Claude Code's connections to web add-ons off. Taken
/// back, never written now.
pub const DENY_WEB: &str = "https://*";
/// An early version's `allowedMcpServers` list whose one entry names no add-on, so that Claude Code
/// connected none of them. Taken back, never written now.
pub const ALLOW_NONE: &str = "fewer-10x-none";
/// The name fewer's own MCP server is registered under (install's `claude mcp add`): the one
/// add-on fewer keeps off.
pub const OWN_SERVER: &str = "fewer";
/// The entry's names in early versions (under the tool's earlier name, cmlog-search), taken out but
/// never written: Claude Code's settings check takes only letters, digits, '-' and '_' in a
/// serverName, and might warn about or skip a file that holds another.
const OLD_ALLOW_NONE: &[&str] = &["cmlog-10x: add-ons through cmlog-search", "cmlog-10x-none"];

/// Whether an entry of `allowedMcpServers` is fewer's own (its name now or before).
pub(crate) fn is_allow_none(e: &Json) -> bool {
    *e == allow_none() || OLD_ALLOW_NONE.iter().any(|n| *e == Json::Obj(vec![("serverName".to_string(), Json::from(*n))]))
}
/// The first line of an agent's file after its front matter: fewer's mark, so only a file of
/// fewer's is ever replaced or removed.
const LEAN_MARK: &str = "<!-- fewer's lean mode: written by fewer install; uninstall removes it -->";

/// The lean rules every lean agent has; `c` is how a command names fewer (its name
/// when the one on PATH is this one, else its whole path: Claude Code's permission rules match
/// a command as it is written, so a plain name can be allowed once).
pub fn core_rules(c: &str, who: &str) -> String {
    rules_asking(c, who, Asks::default())
}

/// core_rules with the sentences the output switches ask for (`asks`), each after the rule it
/// belongs to: one_message's after the one-file rule's, one_copy's after New code's. With none
/// on, core_rules' bytes (each placeholder is "").
fn rules_asking(c: &str, who: &str, asks: Asks) -> String {
    let message = if asks.one_message { ONE_MESSAGE } else { "" };
    let copy = if asks.one_copy { ONE_COPY } else { "" };
    format!(
        "{who} Check facts with commands; never guess. \
Change only what was asked (fix code, not tests); look before you change; never delete data, force-push or reset unless asked; \
never print secrets. Take the shortest path to a working result: the least change that does all that was asked, \
reusing what is there; no extras nobody asked for, no rewriting what works. Before you finish, make sure it works (run the tests \
or try the examples given) and fix what fails. Every step re-reads everything, so: for a question, one Bash call that gets every fact at once (a command, \
or a small python3 program printing only the facts), then answer. Read only the files a job needs, whole: `{c} read FILE...` (nothing \
lost, a repeated block once; one file shows a folder's style), several in one call, also to go through them one at a time (read them \
together, then answer about each); never cut its output with head or tail;{READ_ONE} never print long files; list a project's files with git \
ls-files, a folder's with ls (not ls -l, find or ls -R: they list ignored caches too). A CSV, TSV or log question: `{c} table FILE` \
first (sums and counts by category: usually the answer). One python3 program rather than a chain of shell commands, a heredoc \
alone in its command and each command under 10,000 characters (Claude Code refuses the rest: write a long file in parts); in it \
never write a {{ with a quote before its }} ({{'a': 1}}, f\"{{', '.join(x)}}\"): Claude Code asks about such a command (in -p refuses \
it), heredocs included, so use dict(...) and set([...]), keep quotes out of an f-string's braces (sep = ', ' then f\"{{sep.join(x)}}\"); \
and no $(...) in a command (asked about too). Tests: `{c} test [the runner's own test names]` (it finds the project's runner; \
each failure with the code it points at; Bash and PowerShell alike). Builds and lints: the command itself, ending in ` 2>&1 || true` \
in Bash (a long output comes back short, all of it saved; PowerShell: the command alone); a commit's changes: `{c} changes [REV]`. \
Change files only with Edit and Write, never with python3 or the shell, so the user's rewind and permission rules cover every change; \
many changes to one file: all its Edits in one message, or one Write of the whole file when most of it changes, and the command that \
checks them last in that same message.{message} New code: Write each file once, the command that tests it in the same message.{copy} A change: Edit with an exact piece of text you have seen, never a \
whole file again, no Read first (only if Edit says to, Read just the lines you change, with offset and limit). A fix: the failing \
test and the code it uses in one step, the Edit and `{c} test` again in one step, then answer. Answer briefly: exact names, \
numbers, paths, errors."
    )
}

/// The Read rule (1.3), one sentence of every lean agent's rules (the main chat's, the workflow
/// agent's and fewer-worker's: all hold the reading sentence it follows, after that sentence's
/// "never cut its output with head or tail", so "its" stays `fewer read`'s): where the user asks for
/// the Read tool, all its calls in one message. Asked to read files with the Read tool, Claude sent
/// the calls four at a time, so a growing chat was re-read at each batch (16 files: about 190,000
/// tokens of one job's first message). It says nothing of which tool to use ("instead": the
/// sentence before it, `fewer read`, stays the first way), only how to send Read when the person
/// names it. 79 characters, ~18 tokens a request. Taken out (this name out of core_rules, or ""),
/// the rules are byte for byte as they were before it (the test holds that).
const READ_ONE: &str = " where the user asks for the Read tool instead, every Read call in one message;";

/// The split rule (1.3), one sentence of the main session's rules, after the agents' types: how
/// many helpers a job gets when the person does not say. One, unless its files do not fit in one:
/// every helper more is one more start (its own rules and tools) and one more report, which the
/// main chat pays for again. The mock (bench.py M1A and M1B, 510b1fb; fewer-plugin, measured
/// twice): the same 20-file review with four helpers $0.251 and $0.252, with two $0.206 and
/// $0.202, with one $0.177 and $0.176 (30% less than with four: the one helper read all twenty
/// with one program in one step, and the main chat took 32.8K tokens, not 54.4K). A number the
/// person names stays as asked (M1's four helpers stay four), and the sentence says how many, not
/// whether: helpers still only when the person asks or a job needs them (feature_rules). 130
/// characters, ~30 tokens a step, the same bytes in every chat. Measured on bench.py's M1C (the
/// same review, "Use helpers", no number) against its setup fewer-nosplit, which takes this
/// sentence out of the installed file: bench.py's SPLIT_RULE is these bytes (the test reads it).
const SPLIT_RULE: &str = " When helpers do a job: one helper unless the user says how many or its files do not fit in one (each costs a start and a report).";

/// The output switches (1.3, being measured): two lines of the store's config, written by hand,
/// each off unless set (`one_message = on`). Each adds one sentence to the main chat's rules (the
/// lean agent's file, rules_asking) and nothing else; a helper's, a Workflow script's agent's and
/// a workflow session's rules stay as they are. Fewer has cut what Claude reads; these ask for
/// fewer steps and less written, where a token costs most (on the JetBrains-style test,
/// SkillsBench, output was 49% of Fewer's side's bill). Two more were built and taken out again,
/// as the studies of that test's records refuted them: least_code (the least code: the rules'
/// shortest-path sentence already says it and both runs had it; Fewer still wrote 13.4% more in
/// one run and 3.7% less in the other, and its code was shorter than the reference in 8 of 10
/// tasks) and work_in_programs (a program, not thinking: one task's one think, the median task 0,
/// and words about thinking reach every task: measure first). Read where Fewer writes its agents' files (install, update, `fewer on`, `fewer claude-md`,
/// `fewer tools`), as HELPER_MODEL_SWITCH is: a changed line counts from the first chat after the
/// next `fewer on`. Not at a chat's start: Claude Code (2.1.332, made-up API) reads the main
/// agent's file before its SessionStart hook runs, so a file written there reaches only the chat
/// after, and the start (tools and system, the same bytes in every chat) is never written by a
/// chat. Each sentence leaves the rules around it standing: what the job asks for is written, the
/// checks before finishing stay, files change only with Edit and Write.
pub const ONE_MESSAGE_SWITCH: &str = "one_message";
/// See ONE_MESSAGE_SWITCH.
pub const ONE_COPY_SWITCH: &str = "one_copy";
/// one_message's sentence, after the one-file rule: changes to several files likewise (SkillsBench:
/// pptx's slides, nine one-Edit requests; a mkdir before the Write in every azure and fjsp trial),
/// unless the job asks otherwise (bench.py's L2 asks for one fix at a time), with what the rules
/// never said: Claude Code 2.1.332 starts the call after an Edit or a Write only when that one has
/// ended, and a failed call does not stop the next one. (Read-only calls in a row, a Read, a Grep
/// or a command it knows reads only, go in one batch and run side by side: its tool-call batching
/// by isConcurrencySafe; the sentence says nothing of them.) The Write tool makes missing folders:
/// no mkdir before a Write, and only there (a program run with Bash still needs its folder made).
/// 282 characters, ~78 tokens a request (characters / 3.6).
const ONE_MESSAGE: &str = " Changes to several files likewise, unless the job asks otherwise: Claude Code starts the call after an Edit or a Write only when that one has ended (if an Edit fails, the command after it still runs, on the old file); the Write tool makes missing folders (no mkdir before a Write).";
/// one_copy's sentence: a program the chat wrote is changed, not copied under a new name
/// (SkillsBench: `calib2.py`, 98% the same as `calib.py`; `solve2.py`, 68%), unless the job asks
/// for a copy (a second version to compare, a backup), as "unless asked" says elsewhere in the
/// rules. Only a program written in this chat: a data file's new version under a new name is what
/// lab, paper and pptx ask for, and an input changed in place loses data. The other way out: bash
/// reads a running script as it goes. 170 characters, ~47 tokens a request.
const ONE_COPY: &str = " A program you wrote in this chat that needs changing: change that file, never a copy of it under a new name, unless the job asks for one or the old one is still running.";

/// What the output switches say (ONE_MESSAGE_SWITCH and ONE_COPY_SWITCH): each on only with
/// `on` (any case, a `# note` after it allowed); no line, `off` or any other word: off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asks {
    pub one_message: bool,
    pub one_copy: bool,
}

impl Asks {
    /// The switches as the store's config (its text, `config`) sets them.
    pub fn of(config: &str) -> Asks {
        let settings = crate::store::read_settings(config);
        let on = |k: &str| crate::config::get(&settings, k).is_some_and(|v| v.split('#').next().unwrap_or_default().trim().eq_ignore_ascii_case("on"));
        Asks { one_message: on(ONE_MESSAGE_SWITCH), one_copy: on(ONE_COPY_SWITCH) }
    }
}

/// Every feature as the developer has it, fewer's cheaper way first where there is one (the main
/// session's agent). Each agent's job carries the CLAUDE.md rules it must keep, said of every
/// agent, the Agent tool's and a Workflow script's alike (GitHub issue #1; 47 characters, ~12
/// tokens a step): the agents start without the CLAUDE.md files when CLAUDE_MD_SWITCH is off.
/// Said whatever the switch says, so that the rules of an open chat (which Claude Code keeps as the
/// chat began, /clear included) stay right when the switch changes: turned off, its next agents
/// start without the files (2.1.332, the end-to-end runs of 2026-12-02). `flow`: the type a
/// Workflow script's agents take (Window::flow_type).
pub fn feature_rules(c: &str, flow: &str) -> String {
    format!(
        " Claude Code's tools and features are all as the user has them; where fewer has a cheaper way, use it first: \
the web: `{c} web \"question, or a page's address and question\"` (before WebFetch and WebSearch); a picture or a scanned \
PDF: `{c} look FILE... \"question\"`; a skill: `{c} skill NAME \"the job\"`. \
Subagents and workflows only when the user asks or a job needs several agents at once, then every agent lean, its job with \
the CLAUDE.md rules it must keep: the Agent \
tool's subagent_type 'fewer-worker', and in a Workflow script agentType: '{flow}' for every agent() call (each \
agent's job as the facts to find; agent() with no schema).{SPLIT_RULE} A helper's result that starts with HANDOFF: is not the answer: \
start a new helper of its kind with the Agent tool, giving it the original job and that note. A tool the user turned off is off: use it no other way. An \
add-on (MCP server) or a claude.ai connector: its tools, as usual (ToolSearch loads them)."
    )
}

/// What the workflow agent adds (`flow`: the type a Workflow script's agents take).
pub fn workflow_rules(c: &str, flow: &str) -> String {
    format!(
        " This session runs a workflow for the job: write one Workflow script for it, and in the script give \
every agent() call the option agentType: '{flow}' (fewer's lean helper type), with as many agents as the job needs. Write each \
agent's prompt as the facts it must find; when the job says to read files whole, tell the agent to read all of them with one \
`{c} read FILE...`, never to print them. Give agent() no schema: ask each agent for a short plain answer (a schema costs every \
agent a step more), and combine the answers yourself, in the script's code or in your answer: never with one more agent (each agent is a session of its own); check a fact again yourself only when the agents' answers disagree or one is missing. Load no skill (not workflow-authoring either): a \
script is `export const meta = {{ name: 'x', description: 'y' }}` (plain literals only), then its code; \
`await agent(prompt, {{ agentType: '{flow}', label: 'x' }})` returns an agent's answer; \
`await parallel(items.map(i => () => agent(...)))` runs them at once; `return` what the workflow gives back. When the workflow \
ends, answer with its result: exact names, numbers, paths, errors."
    )
}

/// How a printed command names this fewer, as the lean rules do: `fewer` when PATH
/// finds this program, else its whole path (a read-on line naming a
/// program that is not there cost a step); Homebrew's link for Homebrew's install, never the
/// Cellar's folder that the next brew upgrade removes (install::brew_link).
pub fn me() -> String {
    let exe = crate::install::brew_link().or_else(|| std::env::current_exe().ok()).and_then(|p| p.to_str().map(str::to_string)).unwrap_or_else(|| "fewer".into());
    command_word(&exe, std::env::var_os("PATH").as_deref())
}

/// How the rules name fewer (`me`): `fewer` when that name on `path` is this
/// program, else its whole path, quoted when it needs it.
pub fn command_word(me: &str, path: Option<&std::ffi::OsStr>) -> String {
    let same = |p: &Path| fs::canonicalize(p).ok().zip(fs::canonicalize(me).ok()).is_some_and(|(a, b)| a == b);
    let on_path = path.into_iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).map(|d| d.join(format!("fewer{}", std::env::consts::EXE_SUFFIX))).find(|p| p.is_file());
    if on_path.is_some_and(|p| same(&p)) { "fewer".to_string() } else { quoted(me) }
}

/// An agent's file: front matter (`tools`: its lines naming tools; `more`: lines of its own),
/// fewer's mark, then its rules.
fn agent_text(name: &str, description: &str, tools: &str, more: &str, rules: &str) -> String {
    format!("---\nname: {name}\ndescription: {description}\n{tools}{more}---\n{LEAN_MARK}\n{rules}\n")
}

/// The lean agent's file (the main session's): every tool but those it leaves out (fewer's own,
/// and the smaller start's: `left`), so the developer's add-ons come as they do without fewer;
/// `window`: HELPER_WINDOW_SWITCH's, for the type its rules name for a Workflow script's agents.
pub fn lean_agent_text(c: &str, left: &[String], window: Window) -> String {
    main_agent_text(c, left, window, Asks::default())
}

/// lean_agent_text with the sentences the output switches ask for (`asks`) in its rules.
pub fn main_agent_text(c: &str, left: &[String], window: Window, asks: Asks) -> String {
    let out: Vec<&str> = std::iter::once(LEAN_LEAVES_OUT).chain(left.iter().map(String::as_str)).collect();
    agent_text(LEAN_AGENT, "fewer", &format!("disallowedTools: {}\n", out.join(", ")), "", &format!("{}{}{}", rules_asking(c, MAIN_WHO, asks), feature_rules(c, window.flow_type()), tools_rule(c, left)))
}

/// The workflow agent's file (`window`: as lean_agent_text's).
pub fn workflow_agent_text(c: &str, window: Window) -> String {
    // (with the Skill tool in its list, Claude Code gives the Workflow tool its short description,
    // 3,480 characters instead of 20,256 that every step of the workflow's session re-read; the
    // rules say what a script needs and to load no skill)
    agent_text(WORKFLOW_AGENT, "fewer: a workflow", "tools: Bash, Read, Edit, Write, Workflow, Skill\n", "", &format!("{}{}", core_rules(c, MAIN_WHO), workflow_rules(c, window.flow_type())))
}

/// The worker's file (helpers' and workflow agents'). With `claude_md` (CLAUDE_MD_SWITCH on, the
/// default since 1.3) no omitClaudeMd: a subagent or workflow agent gets the CLAUDE.md files its
/// session loaded, as Claude Code's general-purpose agent does; without it (the switch off) a
/// workflow agent leaves them out (omitClaudeMd: ~450 tokens a step; the main session writes the
/// job, and fewer's rules carry what it needs), and a helper, a session of its own, leaves them out
/// through its environment (ondemand.rs)
/// (2.1.332: omitClaudeMd leaves out the user's, the project's and the local files together, and
/// only for an agent started as a subagent; it does nothing for a session's main agent, such as a
/// helper's). A subfolder's CLAUDE.md, which Claude Code adds when an agent reads a file there,
/// comes either way: omitClaudeMd does not stop it (only CLAUDE_CODE_DISABLE_CLAUDE_MDS does).
/// With `model` (HELPER_MODEL_SWITCH's, as worker_model takes it) a `model:` line, the last of the
/// front matter: the model Claude Code runs the agent on. Without one no line, and the file is
/// byte for byte what it is without the switch. With `window` (HELPER_WINDOW_SWITCH's, as
/// worker_window takes it) an `autoCompactWindow:` line after it, the last: the agent's own
/// compaction point; without one no line.
pub fn worker_agent_text(c: &str, claude_md: bool, model: Option<&str>, window: Option<u64>) -> String {
    let more = format!(
        "{}{}{}",
        if claude_md { "" } else { "omitClaudeMd: true\n" },
        model.map(|m| format!("model: {m}\n")).unwrap_or_default(),
        window.map(|n| format!("autoCompactWindow: {n}\n")).unwrap_or_default()
    );
    agent_text(WORKER_AGENT, "fewer: one job", &format!("tools: {WORKER_TOOLS}\n"), &more, &core_rules(c, WORKER_WHO))
}

/// The file of a Workflow script's agents (FLOW_AGENT): the worker's (worker_agent_text: its front
/// matter, tools and rules as they are) under its own name and description, with `window` as its
/// compaction point, the last line of its front matter, and flow_rule's rule after the worker's.
pub fn flow_agent_text(c: &str, claude_md: bool, model: Option<&str>, window: u64) -> String {
    let worker = format!("---\nname: {WORKER_AGENT}\ndescription: fewer: one job\n");
    let text = worker_agent_text(c, claude_md, model, Some(window)).replacen(&worker, &format!("---\nname: {FLOW_AGENT}\ndescription: fewer: one job of a Workflow script\n"), 1);
    format!("{}{}\n", text.strip_suffix('\n').unwrap_or(&text), flow_rule(c))
}

/// fewer-flow's one rule more: a compaction summarizes the agent's reads, the files Fewer read for
/// its job before it started (read-ahead, whose words say they need not be read again) among them,
/// and Claude Code attaches again only a few small files read with Read; what the job needs word for
/// word is read again.
pub fn flow_rule(c: &str) -> String {
    format!(" Once your chat has been compacted (summarized), read again with `{c} read FILE...` whatever you need word for word: the summary keeps no file's exact text, nor that of the reads fewer did for your job.")
}

/// The lean agent's file in Claude Code's folder.
pub fn lean_agent_file(claude_dir: &Path) -> PathBuf {
    claude_dir.join("agents").join(format!("{LEAN_AGENT}.md"))
}

/// The workflow agent's file in Claude Code's folder.
pub fn workflow_agent_file(claude_dir: &Path) -> PathBuf {
    claude_dir.join("agents").join(format!("{WORKFLOW_AGENT}.md"))
}

/// The worker's file in Claude Code's folder.
pub fn worker_agent_file(claude_dir: &Path) -> PathBuf {
    claude_dir.join("agents").join(format!("{WORKER_AGENT}.md"))
}

/// The file of a Workflow script's agents in Claude Code's folder.
pub fn flow_agent_file(claude_dir: &Path) -> PathBuf {
    claude_dir.join("agents").join(format!("{FLOW_AGENT}.md"))
}

/// Whether the worker's file in Claude Code's folder is fewer's and leaves out the CLAUDE.md files
/// (omitClaudeMd, as every version before 1.3 wrote it by default).
pub fn worker_without_claude_md(claude_dir: &Path) -> bool {
    fs::read_to_string(worker_agent_file(claude_dir)).is_ok_and(|w| w.contains(LEAN_MARK) && w.contains("\nomitClaudeMd: true\n"))
}

/// Each agent's file and its text as this version writes it (`claude_md`: CLAUDE_MD_SWITCH on,
/// `model`: the model HELPER_MODEL_SWITCH names, which the worker's and fewer-flow's files follow,
/// and `window`: what HELPER_WINDOW_SWITCH says, Window; `left`: the tools the lean agent leaves
/// out, RARE_TOOLS; `asks`: the output switches, the main chat's file alone). fewer-flow's file
/// last, and only with a number (Window::flow); the worker's never with a compaction point.
fn agent_files(claude_dir: &Path, c: &str, claude_md: bool, model: Option<&str>, window: Window, left: &[String], asks: Asks) -> Vec<(PathBuf, String)> {
    let mut files = vec![(lean_agent_file(claude_dir), main_agent_text(c, left, window, asks)), (workflow_agent_file(claude_dir), workflow_agent_text(c, window)), (worker_agent_file(claude_dir), worker_agent_text(c, claude_md, model, None))];
    files.extend(window.flow().map(|n| (flow_agent_file(claude_dir), flow_agent_text(c, claude_md, model, n))));
    files
}

/// Whether fewer's own fewer-flow file is there (one that is not fewer's is not counted).
fn flow_file_ours(claude_dir: &Path) -> bool {
    fs::read_to_string(flow_agent_file(claude_dir)).is_ok_and(|t| t.contains(LEAN_MARK))
}

/// Whether every agent's file is there as this version writes it, with CLAUDE_MD_SWITCH as
/// `claude_md` says, the model as `model` says (HELPER_MODEL_SWITCH), the compaction points as
/// `window` says (HELPER_WINDOW_SWITCH: Window, or the person's own number as an Option) and `left`
/// the tools left out; without a number (Window::flow), and fewer's fewer-flow file gone.
pub fn agents_there(claude_dir: &Path, c: &str, claude_md: bool, model: Option<&str>, window: impl Into<Window>, left: &[String]) -> bool {
    agents_there_asking(claude_dir, c, claude_md, model, window, left, Asks::default())
}

/// agents_there, the main chat's file with the sentences the output switches ask for (`asks`).
pub fn agents_there_asking(claude_dir: &Path, c: &str, claude_md: bool, model: Option<&str>, window: impl Into<Window>, left: &[String], asks: Asks) -> bool {
    let window = window.into();
    agent_files(claude_dir, c, claude_md, model, window, left, asks).iter().all(|(p, t)| fs::read_to_string(p).is_ok_and(|a| a == *t)) && (window.flow().is_some() || !flow_file_ours(claude_dir))
}

/// Write the agents' files (a file there that is not fewer's is left alone: an error, and
/// nothing is written); without a number (Window::flow), fewer's fewer-flow file taken out.
pub fn write_lean_agent(claude_dir: &Path, c: &str, claude_md: bool, model: Option<&str>, window: impl Into<Window>, left: &[String]) -> Result<(), String> {
    write_lean_agent_asking(claude_dir, c, claude_md, model, window, left, Asks::default())
}

/// write_lean_agent, the main chat's file with the sentences the output switches ask for (`asks`).
pub fn write_lean_agent_asking(claude_dir: &Path, c: &str, claude_md: bool, model: Option<&str>, window: impl Into<Window>, left: &[String], asks: Asks) -> Result<(), String> {
    let window = window.into();
    let files = agent_files(claude_dir, c, claude_md, model, window, left, asks);
    for (p, _) in &files {
        if let Ok(old) = fs::read_to_string(p)
            && !old.contains(LEAN_MARK)
        {
            return Err(format!("{} is someone else's agent; it is left as it is", p.display()));
        }
    }
    for (p, text) in &files {
        fs::create_dir_all(p.parent().ok_or("no folder")?).map_err(|e| e.to_string())?;
        let tmp = p.with_extension(format!("md.fewer-{}", std::process::id()));
        put(&tmp, text.as_bytes(), 0o644)?;
        fs::rename(&tmp, p).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            e.to_string()
        })?;
    }
    if window.flow().is_none() && flow_file_ours(claude_dir) {
        fs::remove_file(flow_agent_file(claude_dir)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// fewer's mark in its slash commands' files (a file there without it is someone else's).
const SLASH_MARK: &str = "<!-- fewer's slash command: fewer uninstall takes it out -->";

/// fewer's slash commands in Claude Code (its commands/ folder): the name, what it does, the
/// words after fewer it runs. Install writes them, uninstall takes them out (off and on keep them,
/// so /fewer-on is there when fewer is off). Only the person runs them: Claude Code does not
/// list them to the model (disable-model-invocation), so a chat's start stays the same size.
/// Each runs fixed words: CLAUDE_MD_SWITCH has a command for its state and one for each word
/// (GitHub issue #1), since words typed after a command's name never reach its ! line (see
/// slash_text). Its three of 1.2.13 to 1.2.x (/fewer-subagents-claude-md[-on|-off]) stay, so that
/// an update leaves no dead command: each runs the command's old form, which does the same.
pub const SLASH: [(&str, &str, &str); 11] = [
    ("fewer-tokens", "fewer: how many tokens you saved", "tokens"),
    ("fewer-analyze", "fewer: the Fewer map, where your tokens go and what could save more", "analyze --no-open"),
    ("fewer-off", "fewer: turn it off (new chats; open and reopened ones keep Fewer's rules)", "off"),
    ("fewer-on", "fewer: turn it on (new and reopened chats; an open one keeps its setup)", "on"),
    ("fewer-memory", "fewer: what fewer saved, and the room it takes", "memory --total"),
    ("fewer-claude-md", "fewer: whether subagents, workflows and helpers start with your CLAUDE.md files", "claude-md"),
    ("fewer-claude-md-on", "fewer: subagents, workflows and helpers start with your CLAUDE.md files (the default)", "claude-md on"),
    ("fewer-claude-md-off", "fewer: subagents, workflows and helpers start without your CLAUDE.md files (fewer tokens)", "claude-md off"),
    ("fewer-subagents-claude-md", "fewer: the old name of /fewer-claude-md", "subagents claude-md"),
    ("fewer-subagents-claude-md-on", "fewer: the old name of /fewer-claude-md-on", "subagents claude-md on"),
    ("fewer-subagents-claude-md-off", "fewer: the old name of /fewer-claude-md-off", "subagents claude-md off"),
];

/// A slash command's file: Claude Code runs the command first (the ! line; allowed exactly as it
/// is written, as a hook's command is: the store named when install was given one), then Claude
/// shows its answer as it is. The file has no $ARGUMENTS (nor $0, $1...): Claude Code 2.1.332
/// then adds what the person typed after the name to Claude's text ("ARGUMENTS: ..."), never to
/// the ! line, so typed words run nothing in any permission mode. (Passed on with $ARGUMENTS and
/// a prefix rule, `on; rm FILE` typed after the name ran both commands in bypassPermissions and
/// acceptEdits modes: the end-to-end runs of 2026-12-02.)
pub fn slash_text(home: Option<&str>, me: &str, description: &str, words: &str) -> String {
    let run = match home {
        Some(h) => format!("FEWER_HOME={} {} {words}", quoted(h), quoted(me)),
        None => format!("{} {words}", quoted(me)),
    };
    format!(
        "---\ndescription: {description}\nallowed-tools: Bash({run})\ndisable-model-invocation: true\n---\n{SLASH_MARK}\n!`{run}`\n\nThe lines above are what `fewer {words}` said. Show them to the user as they are, in a code block, and add nothing.\n"
    )
}

/// Each slash command's file and its text as this version writes it.
pub fn slash_files(claude_dir: &Path, home: Option<&str>, me: &str) -> Vec<(PathBuf, String)> {
    SLASH.iter().map(|(name, what, words)| (claude_dir.join("commands").join(format!("{name}.md")), slash_text(home, me, what, words))).collect()
}

/// Write the slash commands' files (one there that is not fewer's is left alone, and said).
pub fn write_slash(claude_dir: &Path, home: Option<&str>, me: &str) -> Result<(), String> {
    let files = slash_files(claude_dir, home, me);
    for (p, _) in &files {
        if let Ok(old) = fs::read_to_string(p)
            && !old.contains(SLASH_MARK)
        {
            return Err(format!("{} is someone else's command; it is left as it is", p.display()));
        }
    }
    for (p, text) in &files {
        fs::create_dir_all(p.parent().ok_or("no folder")?).map_err(|e| e.to_string())?;
        let tmp = p.with_extension(format!("md.fewer-{}", std::process::id()));
        put(&tmp, text.as_bytes(), 0o644)?;
        fs::rename(&tmp, p).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            e.to_string()
        })?;
    }
    Ok(())
}

/// Remove the slash commands' files, each only when it is fewer's: whether any was removed.
pub fn remove_slash(claude_dir: &Path) -> bool {
    let mut any = false;
    for (name, _, _) in SLASH {
        let p = claude_dir.join("commands").join(format!("{name}.md"));
        if let Ok(t) = fs::read_to_string(&p)
            && t.contains(SLASH_MARK)
        {
            any |= fs::remove_file(&p).is_ok();
        }
    }
    // (the folder too, when nothing else is in it)
    let _ = fs::remove_dir(claude_dir.join("commands"));
    any
}

/// Remove the agents' files, each only when it is fewer's: whether any was removed.
pub fn remove_lean_agent(claude_dir: &Path) -> bool {
    let mut any = false;
    for p in [lean_agent_file(claude_dir), workflow_agent_file(claude_dir), worker_agent_file(claude_dir), flow_agent_file(claude_dir)] {
        if let Ok(t) = fs::read_to_string(&p)
            && t.contains(LEAN_MARK)
        {
            any |= fs::remove_file(&p).is_ok();
        }
    }
    any
}

/// What fewer would set in `settings` now (what the developer set is left out): the agent,
/// the environment's keys, and FEWER_HOME (the store `fewer run` needs inside Claude's commands, when install was
/// given one).
pub fn lean_plan(settings: &Json, home: Option<&str>) -> Vec<String> {
    let mut v = Vec::new();
    // (the developer's own agent stays the main one: the lean agent is not used, so fewer's own
    // MCP server stays on too, as their agent may use it)
    let own_agent = settings.get("agent").is_some_and(|a| a.str() != Some(LEAN_AGENT));
    if settings.get("agent").is_none() {
        v.push("agent".to_string());
    }
    let env = settings.get("env");
    for (k, _) in LEAN_ENV {
        if env.and_then(|e| e.get(k)).is_none() {
            v.push(format!("env:{k}"));
        }
    }
    if home.is_some() && env.and_then(|e| e.get("FEWER_HOME")).is_none() {
        v.push("env:FEWER_HOME".to_string());
    }
    if own_agent {
        return v;
    }
    // fewer's own MCP server off (its tools are fewer's commands), unless the developer's deny
    // list is not a list, or names it already
    match settings.get("deniedMcpServers") {
        None => v.push("deny-own".to_string()),
        Some(Json::Arr(a)) if !a.contains(&deny_own()) => v.push("deny-own".to_string()),
        _ => {}
    }
    v
}

/// fewer's reading commands, allowed with fewer on as Claude Code's own Read is: they only read,
/// and keep the user's Read deny and ask rules and the project's bounds themselves (perms.rs), so
/// they ask nothing Claude Code's Read would not ask.
pub const READS: [&str; 6] = ["read", "table", "look", "changes", "tool", "skill"];

/// The allow rules for them, fewer named as the rules name it (`word`).
pub fn read_rules(word: &str) -> Vec<String> {
    READS.iter().map(|c| format!("Bash({word} {c}:*)")).collect()
}

/// The reads' rules fewer would add to `permissions.allow` now: those not there yet (none with
/// the developer's own agent, or with `permissions` or its `allow` not as Claude Code reads them).
pub fn reads_plan(settings: &Json, word: &str) -> Vec<String> {
    // (a path with a comma or a quote: the record is comma-separated, and the rule would not name
    // the command as Claude writes it; Claude Code asks then, as before)
    if settings.get("agent").is_some_and(|a| a.str() != Some(LEAN_AGENT)) || word.contains([',', '\'', '"', '(', ')']) {
        return Vec::new();
    }
    let have: Vec<String> = match settings.get("permissions") {
        None => Vec::new(),
        Some(Json::Obj(_)) => match settings.get("permissions").and_then(|p| p.get("allow")) {
            None => Vec::new(),
            Some(Json::Arr(a)) => a.iter().filter_map(Json::str).map(str::to_string).collect(),
            Some(_) => return Vec::new(),
        },
        Some(_) => return Vec::new(),
    };
    read_rules(word).into_iter().filter(|r| !have.contains(r)).map(|r| format!("allow:{r}")).collect()
}

/// The parts of `record` (savers.lean) that this version no longer writes (RETIRED), and the
/// rest: (retired, kept), each a record.
pub fn retired_parts(record: &str) -> (String, String) {
    let (old, kept): (Vec<&str>, Vec<&str>) = record.split(',').filter(|p| !p.is_empty()).partition(|p| RETIRED.contains(p));
    (old.join(","), kept.join(","))
}

/// Whether fewer keeps fewer's own MCP server out of sight in these settings: an early version's allow
/// list (Claude Code then runs no MCP server at all) or this version's deny entry. Either way
/// `claude mcp get fewer` says there is none and `claude mcp add fewer` is refused as "blocked by
/// enterprise policy", while `claude mcp remove` still works (2.1.287, 2.1.332).
pub fn hides_own_server(settings: &Json) -> bool {
    matches!(settings.get("allowedMcpServers"), Some(Json::Arr(a)) if a.iter().any(is_allow_none))
        || matches!(settings.get("deniedMcpServers"), Some(Json::Arr(a)) if a.contains(&deny_own()))
}

/// Whether settings hold what only fewer writes: its agent as the main one, its entry
/// in `allowedMcpServers` (an early version), or FEWER_HOME in `env`.
pub fn marked(settings: &Json) -> bool {
    settings.get("agent").and_then(Json::str) == Some(LEAN_AGENT)
        || matches!(settings.get("allowedMcpServers"), Some(Json::Arr(a)) if a.iter().any(is_allow_none))
        || settings.get("env").and_then(|e| e.get("FEWER_HOME")).is_some()
}

/// The records of everything fewer may have written (the smaller start's and the lean
/// mode's), for settings whose record is gone: each part is taken back only at fewer's own value
/// (the reads' rules naming fewer by its name, or as `word` names it now). The old
/// autoCompactWindow line is not in them: take_back_window looks at the record as it was.
pub fn full_records(word: &str) -> (String, String) {
    let mut lean: Vec<String> = vec!["lean:agent".into()];
    lean.extend(LEAN_ENV.iter().chain(OLD_LEAN_ENV.iter()).map(|(k, _)| format!("lean:env:{k}")));
    lean.extend(["lean:env:FEWER_HOME", "lean:connectors", "lean:deny-web", "lean:allow-none", "lean:deny-own"].map(String::from));
    for w in if word == "fewer" { vec!["fewer"] } else { vec!["fewer", word] } {
        lean.extend(read_rules(w).into_iter().map(|r| format!("lean:allow:{r}")));
    }
    ("workflows,artifact".to_string(), lean.join(","))
}

/// fewer's entry in `deniedMcpServers`: fewer's own MCP server.
pub fn deny_own() -> Json {
    Json::Obj(vec![("serverName".to_string(), Json::from(OWN_SERVER))])
}

/// fewer's one entry in `allowedMcpServers`.
pub fn allow_none() -> Json {
    Json::Obj(vec![("serverName".to_string(), Json::from(ALLOW_NONE))])
}

/// fewer's entry in `deniedMcpServers`.
pub fn deny_web() -> Json {
    Json::Obj(vec![("serverUrl".to_string(), Json::from(DENY_WEB))])
}

/// Set fewer as planned (no autoCompactWindow: Claude Code compacts as it does without fewer).
/// The record of what was put there.
pub fn add_lean(settings: &mut Json, plan: &[String], home: Option<&str>) -> Result<String, String> {
    let mut after = settings.clone();
    let Json::Obj(top) = &mut after else { return Err("it does not hold a JSON object".into()) };
    let mut record = Vec::new();
    for part in plan {
        if part == "agent" {
            top.push(("agent".to_string(), Json::from(LEAN_AGENT)));
            record.push("lean:agent".to_string());
        } else if let Some(k) = part.strip_prefix("env:") {
            let v = if k == "FEWER_HOME" { home.unwrap_or("").to_string() } else { LEAN_ENV.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string()).unwrap_or_default() };
            let Json::Obj(env) = field(top, "env", Json::Obj(Vec::new())) else { return Err("its \"env\" is not an object".into()) };
            env.push((k.to_string(), Json::from(v.as_str())));
            record.push(format!("lean:env:{k}"));
        } else if part == "connectors" {
            top.push(("disableClaudeAiConnectors".to_string(), Json::Bool(true)));
            record.push("lean:connectors".to_string());
        } else if part == "deny-web" {
            let Json::Arr(list) = field(top, "deniedMcpServers", Json::Arr(Vec::new())) else { return Err("its \"deniedMcpServers\" is not a list".into()) };
            list.push(deny_web());
            record.push("lean:deny-web".to_string());
        } else if part == "allow-none" {
            top.push(("allowedMcpServers".to_string(), Json::Arr(vec![allow_none()])));
            record.push("lean:allow-none".to_string());
        } else if part == "deny-own" {
            let Json::Arr(list) = field(top, "deniedMcpServers", Json::Arr(Vec::new())) else { return Err("its \"deniedMcpServers\" is not a list".into()) };
            list.push(deny_own());
            record.push("lean:deny-own".to_string());
        } else if let Some(rule) = part.strip_prefix("allow:") {
            let Json::Obj(perms) = field(top, "permissions", Json::Obj(Vec::new())) else { return Err("its \"permissions\" is not an object".into()) };
            let Json::Arr(list) = field(perms, "allow", Json::Arr(Vec::new())) else { return Err("its \"permissions.allow\" is not a list".into()) };
            list.push(Json::from(rule));
            record.push(format!("lean:allow:{rule}"));
        }
    }
    *settings = after;
    Ok(record.join(","))
}

/// Take back what the record says fewer put there, while it is still as fewer set it. An old
/// record's "lean:window" is passed over: take_back_window takes that line back.
pub fn remove_lean(settings: &mut Json, record: &str) -> Vec<String> {
    let mut said = Vec::new();
    let Json::Obj(top) = settings else { return said };
    for part in record.split(',').filter_map(|p| p.strip_prefix("lean:")) {
        match part {
            "agent" => {
                if let Some(i) = top.iter().position(|(k, v)| k == "agent" && v.str() == Some(LEAN_AGENT)) {
                    top.remove(i);
                    said.push("agent removed".into());
                }
            }
            "connectors" => {
                if let Some(i) = top.iter().position(|(k, v)| k == "disableClaudeAiConnectors" && *v == Json::Bool(true)) {
                    top.remove(i);
                    said.push("disableClaudeAiConnectors removed".into());
                }
            }
            "allow-none" => {
                // (fewer's entry alone taken out: add-ons the developer allowed while fewer was
                // on stay allowed, and the list, now theirs, is said)
                if let Some(i) = top.iter().position(|(k, _)| k == "allowedMcpServers")
                    && let Json::Arr(list) = &mut top[i].1
                    && list.iter().any(is_allow_none)
                {
                    // (every copy of it: a list merged twice holds it twice)
                    list.retain(|e| !is_allow_none(e));
                    if list.is_empty() {
                        top.remove(i);
                        said.push("allowedMcpServers removed".into());
                    } else {
                        said.push(format!("allowedMcpServers: fewer's entry removed; the {} add-on(s) you allowed while fewer was on stay on the list, so Claude Code connects only those", list.len()));
                    }
                }
            }
            "deny-web" | "deny-own" => {
                let (entry, shown) = if part == "deny-web" { (deny_web(), DENY_WEB) } else { (deny_own(), OWN_SERVER) };
                if let Some(i) = top.iter().position(|(k, _)| k == "deniedMcpServers")
                    && let Json::Arr(list) = &mut top[i].1
                    && let Some(j) = list.iter().position(|e| *e == entry)
                {
                    list.remove(j);
                    said.push(format!("deniedMcpServers {shown} removed"));
                    if list.is_empty() {
                        top.remove(i);
                    }
                }
            }
            p if p.starts_with("allow:") => {
                let rule = &p["allow:".len()..];
                if let Some(i) = top.iter().position(|(k, _)| k == "permissions")
                    && let Json::Obj(perms) = &mut top[i].1
                    && let Some(j) = perms.iter().position(|(k, _)| k == "allow")
                    && let Json::Arr(list) = &mut perms[j].1
                    && let Some(x) = list.iter().position(|e| e.str() == Some(rule))
                {
                    list.remove(x);
                    said.push(format!("permissions.allow {rule} removed"));
                    if list.is_empty() {
                        perms.remove(j);
                    }
                    if perms.is_empty() {
                        top.remove(i);
                    }
                }
            }
            p => {
                if let Some(k) = p.strip_prefix("env:")
                    && let Some(i) = top.iter().position(|(n, _)| n == "env")
                    && let Json::Obj(env) = &mut top[i].1
                {
                    let want = LEAN_ENV.iter().chain(OLD_LEAN_ENV.iter()).find(|(n, _)| *n == k).map(|(_, v)| *v);
                    if let Some(j) = env.iter().position(|(n, v)| n == k && (want.is_none() || v.str() == want)) {
                        env.remove(j);
                        said.push(format!("{k} removed"));
                    }
                    if env.is_empty() {
                        top.remove(i);
                    }
                }
            }
        }
    }
    said
}

#[cfg(test)]
mod lean_tests {
    use super::*;

    #[test]
    fn the_slash_commands_written_and_taken_out() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-slash", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        write_slash(&d, None, "/opt/my tools/fewer").unwrap();
        let t = fs::read_to_string(d.join("commands").join("fewer-tokens.md")).unwrap();
        // only the person runs it (Claude is not told about it); it runs exactly this command, then
        // Claude shows the answer as it is
        assert_eq!(t, "---\ndescription: fewer: how many tokens you saved\nallowed-tools: Bash('/opt/my tools/fewer' tokens)\ndisable-model-invocation: true\n---\n<!-- fewer's slash command: fewer uninstall takes it out -->\n!`'/opt/my tools/fewer' tokens`\n\nThe lines above are what `fewer tokens` said. Show them to the user as they are, in a code block, and add nothing.\n");
        let names: Vec<String> = fs::read_dir(d.join("commands")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        assert_eq!(names, ["fewer-analyze.md", "fewer-claude-md-off.md", "fewer-claude-md-on.md", "fewer-claude-md.md", "fewer-memory.md", "fewer-off.md", "fewer-on.md", "fewer-subagents-claude-md-off.md", "fewer-subagents-claude-md-on.md", "fewer-subagents-claude-md.md", "fewer-tokens.md"]);
        assert!(fs::read_to_string(d.join("commands").join("fewer-memory.md")).unwrap().contains("!`'/opt/my tools/fewer' memory --total`"));
        // the map: its summary and its page's path, never a browser opened from a chat
        assert!(fs::read_to_string(d.join("commands").join("fewer-analyze.md")).unwrap().contains("!`'/opt/my tools/fewer' analyze --no-open`"));
        // (GitHub issue #1) the CLAUDE.md switch: its state, and a command for each word, each
        // running fixed words, allowed exactly; 1.3: by its new name, on the default, and its
        // three of 1.2.x still there, each running the old form (no dead command after an update)
        let md = fs::read_to_string(d.join("commands").join("fewer-claude-md-on.md")).unwrap();
        assert_eq!(md, "---\ndescription: fewer: subagents, workflows and helpers start with your CLAUDE.md files (the default)\nallowed-tools: Bash('/opt/my tools/fewer' claude-md on)\ndisable-model-invocation: true\n---\n<!-- fewer's slash command: fewer uninstall takes it out -->\n!`'/opt/my tools/fewer' claude-md on`\n\nThe lines above are what `fewer claude-md on` said. Show them to the user as they are, in a code block, and add nothing.\n");
        assert!(fs::read_to_string(d.join("commands").join("fewer-claude-md.md")).unwrap().contains("allowed-tools: Bash('/opt/my tools/fewer' claude-md)\n"));
        assert!(fs::read_to_string(d.join("commands").join("fewer-claude-md-off.md")).unwrap().starts_with("---\ndescription: fewer: subagents, workflows and helpers start without your CLAUDE.md files (fewer tokens)\nallowed-tools: Bash('/opt/my tools/fewer' claude-md off)\n"));
        let md = fs::read_to_string(d.join("commands").join("fewer-subagents-claude-md-on.md")).unwrap();
        assert_eq!(md, "---\ndescription: fewer: the old name of /fewer-claude-md-on\nallowed-tools: Bash('/opt/my tools/fewer' subagents claude-md on)\ndisable-model-invocation: true\n---\n<!-- fewer's slash command: fewer uninstall takes it out -->\n!`'/opt/my tools/fewer' subagents claude-md on`\n\nThe lines above are what `fewer subagents claude-md on` said. Show them to the user as they are, in a code block, and add nothing.\n");
        assert!(fs::read_to_string(d.join("commands").join("fewer-subagents-claude-md.md")).unwrap().contains("allowed-tools: Bash('/opt/my tools/fewer' subagents claude-md)\n"));
        // (no file passes on what the person types after its name: no $ARGUMENTS, $0..., hint or
        // prefix rule, so typed words never reach a ! line)
        for (name, _, words) in SLASH {
            let t = fs::read_to_string(d.join("commands").join(format!("{name}.md"))).unwrap();
            assert!(!t.contains('$') && !t.contains("argument") && !t.contains(":*") && t.contains(&format!(" {words})\n")) && t.contains(&format!(" {words}`\n")), "{t}");
        }
        // the store named, as a hook's command names it
        write_slash(&d, Some("/w/store"), "/opt/fewer").unwrap();
        assert!(fs::read_to_string(d.join("commands").join("fewer-off.md")).unwrap().contains("allowed-tools: Bash(FEWER_HOME=/w/store /opt/fewer off)\n"));
        let md = fs::read_to_string(d.join("commands").join("fewer-subagents-claude-md-off.md")).unwrap();
        assert!(md.contains("allowed-tools: Bash(FEWER_HOME=/w/store /opt/fewer subagents claude-md off)\n") && md.contains("\n!`FEWER_HOME=/w/store /opt/fewer subagents claude-md off`\n"), "{md}");
        // someone else's command of the same name: left alone, said, nothing written
        fs::write(d.join("commands").join("fewer-on.md"), "mine").unwrap();
        assert!(write_slash(&d, None, "/opt/fewer").unwrap_err().contains("fewer-on.md is someone else's command"));
        // taken out: ours only; the folder stays while something else is in it
        assert!(remove_slash(&d));
        assert_eq!(fs::read_to_string(d.join("commands").join("fewer-on.md")).unwrap(), "mine");
        fs::remove_file(d.join("commands").join("fewer-on.md")).unwrap();
        write_slash(&d, None, "/opt/fewer").unwrap();
        assert!(remove_slash(&d) && !d.join("commands").exists() && !remove_slash(&d));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_lean_mode_added_and_taken_back() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-lean", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        // the agents' files: written, rewritten, removed; someone else's is left alone
        write_lean_agent(&d, "fewer", false, None, None, &[]).unwrap();
        let text = fs::read_to_string(lean_agent_file(&d)).unwrap();
        // (tests through `fewer test`, the same in Bash and PowerShell; ` 2>&1 || true` is Bash's
        // ending for builds and lints, 2026-11-28)
        assert!(text.contains("Tests: `fewer test [the runner's own test names]` (it finds the project's runner;") && text.contains("ending in ` 2>&1 || true` in Bash (a long output comes back short, all of it saved; PowerShell: the command alone)") && text.contains("the Edit and `fewer test` again in one step") && !text.contains("Tests and builds"), "{text}");
        assert!(text.starts_with("---\nname: fewer-lean\n") && text.contains(&format!("disallowedTools: {LEAN_LEAVES_OUT}\n---\n")) && text.contains("ending in ` 2>&1 || true`") && text.contains("An add-on (MCP server) or a claude.ai connector: its tools, as usual (ToolSearch loads them)") && !text.contains("mcp list") && text.contains("the Agent tool's subagent_type 'fewer-worker'"), "{text}");
        let wf = fs::read_to_string(workflow_agent_file(&d)).unwrap();
        assert!(wf.starts_with("---\nname: fewer-lean-workflow\n") && wf.contains("tools: Bash, Read, Edit, Write, Workflow, Skill\n") && wf.contains("agentType: 'fewer-worker'") && wf.contains("Load no skill"), "{wf}");
        // (1.3: no fewer-flow unless helper_window gives a number: a Workflow script's agents keep
        // fewer-worker, as before the type)
        assert!(!flow_agent_file(&d).exists() && text.contains("in a Workflow script agentType: 'fewer-worker' for every agent() call"), "{text}");
        let wk = fs::read_to_string(worker_agent_file(&d)).unwrap();
        assert!(wk.starts_with("---\nname: fewer-worker\n") && wk.contains("tools: Bash, Read, Edit, Write\nomitClaudeMd: true\n---\n") && wk.contains("You are a helper of Claude Code doing one job") && !wk.contains("mcp ask") && wk.contains("`fewer changes [REV]`") && wk.contains("`fewer read FILE...`") && wk.contains("never write a { with a quote before its } ({'a': 1}, f\"{', '.join(x)}\"): Claude Code asks about such a command") && wk.contains("keep quotes out of an f-string's braces (sep = ', ' then f\"{sep.join(x)}\")") && wk.contains("no $(...) in a command"), "{wk}");
        assert!(wf.contains("tell the agent to read all of them with one `fewer read FILE...`"), "{wf}");
        assert!(agents_there(&d, "fewer", false, None, None, &[]) && !agents_there(&d, "/opt/x/fewer", false, None, None, &[]));
        write_lean_agent(&d, "'/opt/my tools/fewer'", false, None, None, &[]).unwrap();
        assert!(fs::read_to_string(lean_agent_file(&d)).unwrap().contains("`'/opt/my tools/fewer' changes [REV]`"));
        assert!(remove_lean_agent(&d) && !lean_agent_file(&d).exists() && !workflow_agent_file(&d).exists() && !worker_agent_file(&d).exists());
        fs::write(lean_agent_file(&d), "---\nname: fewer-lean\n---\nmine\n").unwrap();
        assert!(write_lean_agent(&d, "fewer", false, None, None, &[]).unwrap_err().contains("someone else's agent"));
        assert!(!workflow_agent_file(&d).exists(), "nothing written when one file is someone else's");
        assert!(!remove_lean_agent(&d) && lean_agent_file(&d).exists());
        // how the rules name fewer: its name when PATH finds this one, else its path
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let me = bin.join(format!("fewer{}", std::env::consts::EXE_SUFFIX));
        fs::write(&me, "#!/bin/sh\n").unwrap();
        let me = me.to_str().unwrap();
        assert_eq!(command_word(me, Some(bin.as_os_str())), "fewer");
        // (Windows: its path with / in double quotes)
        let me_path = if cfg!(windows) { format!("\"{}\"", me.replace('\\', "/")) } else { me.to_string() };
        assert_eq!(command_word(me, Some(std::ffi::OsStr::new("/nowhere"))), me_path);
        assert_eq!(command_word("/opt/my tools/fewer", None), "'/opt/my tools/fewer'");
        // the settings: the developer's own values stay; ours come back out
        let theirs = r#"{"env":{"ENABLE_CLAUDEAI_MCP_SERVERS":"true"},"autoCompactWindow":120000}"#;
        let mut s = json::parse(theirs.as_bytes()).unwrap();
        let plan = lean_plan(&s, Some("/w/store"));
        // (the developer's add-ons and claude.ai's connectors stay as they are: fewer's own server
        // alone is kept off)
        assert_eq!(plan, ["agent", "env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT", "env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER", "env:FEWER_HOME", "deny-own"]);
        let record = add_lean(&mut s, &plan, Some("/w/store")).unwrap();
        assert_eq!(record, "lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:env:FEWER_HOME,lean:deny-own");
        // (the developer's window as it was: fewer writes none)
        assert_eq!(s.to_string(), r#"{"env":{"ENABLE_CLAUDEAI_MCP_SERVERS":"true","CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off","FEWER_HOME":"/w/store"},"autoCompactWindow":120000,"agent":"fewer-lean","deniedMcpServers":[{"serverName":"fewer"}]}"#);
        assert!(lean_plan(&s, Some("/w/store")).is_empty() && hides_own_server(&s));
        let said = remove_lean(&mut s, &record);
        assert_eq!(said.len(), 5, "{said:?}");
        assert_eq!(s.to_string(), theirs);
        // the developer's own deny list: ours added at its end and taken back alone
        let mut d2 = json::parse(br#"{"deniedMcpServers":[{"serverName":"x"}]}"#).unwrap();
        let plan = lean_plan(&d2, None);
        assert_eq!(plan, ["agent", "env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT", "env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER", "deny-own"]);
        let record = add_lean(&mut d2, &plan, None).unwrap();
        assert_eq!(d2.to_string(), r#"{"deniedMcpServers":[{"serverName":"x"},{"serverName":"fewer"}],"agent":"fewer-lean","env":{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off"}}"#);
        let said = remove_lean(&mut d2, &record);
        assert!(said.contains(&"deniedMcpServers fewer removed".to_string()), "{said:?}");
        assert_eq!(d2.to_string(), r#"{"deniedMcpServers":[{"serverName":"x"}]}"#);
        // a deny list that is not a list, or one that names fewer already: left alone
        let odd = json::parse(br#"{"deniedMcpServers":"x","disableClaudeAiConnectors":false,"allowedMcpServers":[{"serverName":"mine"}]}"#).unwrap();
        assert!(!lean_plan(&odd, None).iter().any(|p| p == "deny-own" || p == "deny-web" || p == "connectors" || p == "allow-none"));
        let named = json::parse(br#"{"deniedMcpServers":[{"serverName":"fewer"}]}"#).unwrap();
        assert!(!lean_plan(&named, None).iter().any(|p| p == "deny-own"));
        // an add-on the developer allowed while fewer was on: fewer's entry alone taken out,
        // the list said
        let mut d3 = json::parse(br#"{"model":"opus","allowedMcpServers":[{"serverName":"cmlog-10x: add-ons through cmlog-search"},{"serverName":"github"}]}"#).unwrap();
        let said = remove_lean(&mut d3, "lean:allow-none");
        assert_eq!(d3.to_string(), r#"{"model":"opus","allowedMcpServers":[{"serverName":"github"}]}"#);
        assert!(said.len() == 1 && said[0].contains("stay on the list"), "{said:?}");
        // fewer's entry twice (a list merged twice): both taken out, nothing left said as the
        // developer's
        let mut d4 = json::parse(br#"{"allowedMcpServers":[{"serverName":"cmlog-10x: add-ons through cmlog-search"},{"serverName":"cmlog-10x: add-ons through cmlog-search"}]}"#).unwrap();
        assert_eq!(remove_lean(&mut d4, "lean:allow-none"), ["allowedMcpServers removed"]);
        assert_eq!(d4.to_string(), "{}");
        // an earlier version's CLAUDE.md switch is taken back too
        let mut old = json::parse(br#"{"env":{"CLAUDE_CODE_DISABLE_CLAUDE_MDS":"1"}}"#).unwrap();
        assert_eq!(remove_lean(&mut old, "lean:env:CLAUDE_CODE_DISABLE_CLAUDE_MDS"), ["CLAUDE_CODE_DISABLE_CLAUDE_MDS removed"]);
        assert_eq!(old.to_string(), "{}");
        // no window written or changed, whatever is there, nor any recorded
        for was in ["{}", r#"{"autoCompactWindow":300000}"#, r#"{"autoCompactWindow":100000}"#] {
            let before = json::parse(was.as_bytes()).unwrap();
            let mut w = before.clone();
            let mut plan = lean_plan(&w, None);
            plan.extend(reads_plan(&w, "fewer"));
            let r = add_lean(&mut w, &plan, None).unwrap();
            assert!(!r.contains("window") && !r.is_empty(), "{r}");
            assert_eq!(w.get(WINDOW_KEY), before.get(WINDOW_KEY), "{was}");
        }
        fs::remove_dir_all(&d).unwrap();
    }
}

/// fewer's old autoCompactWindow line, taken back from the settings and records that 1.0.0,
/// 1.1.0 and 1.2.0 left (their install_check and savers tests); and the read-ahead hook given its
/// time over them.
#[cfg(test)]
pub(crate) mod window_tests {
    use super::*;

    /// fewer on as 1.0.0 and 1.1.0 left it (alike), a minimal install (no FEWER_HOME, no read
    /// rules): the settings, savers.start and savers.lean.
    const SET_1_0: &str = r#"{"hooks":{"PostToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"/b/fewer hook post-bash"}]}],"SessionStart":[{"hooks":[{"type":"command","command":"/b/fewer hook start"}]}],"PreCompact":[{"hooks":[{"type":"command","command":"/b/fewer hook precompact"}]}]},"autoCompactWindow":100000,"env":{"CLAUDE_CODE_DISABLE_WORKFLOWS":"1","CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_DISABLE_TERMINAL_TITLE":"1","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off"},"enableArtifact":false,"agent":"fewer-lean","deniedMcpServers":[{"serverName":"fewer"}]}"#;
    const START_1_0: &str = "workflows,artifact";
    const LEAN_1_0: &str = "lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:deny-own,lean:window";
    /// As 1.2.0 left it, a fresh install or 1.0.0 and 1.1.0 brought up to it (savers.start empty).
    const SET_1_2: &str = r#"{"hooks":{"PostToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"/b/fewer hook post-bash"}]}],"SessionStart":[{"hooks":[{"type":"command","command":"/b/fewer hook start"}]}],"PreCompact":[{"hooks":[{"type":"command","command":"/b/fewer hook precompact"}]}],"UserPromptSubmit":[{"hooks":[{"type":"command","command":"/b/fewer hook ahead"}]}]},"autoCompactWindow":100000,"agent":"fewer-lean","env":{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off"},"deniedMcpServers":[{"serverName":"fewer"}]}"#;
    const LEAN_1_2: &str = "lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:deny-own,lean:window";
    /// 1.2.0 with FEWER_HOME and the reads' rules, a later update's rule after "lean:window".
    const SET_1_2_HOME: &str = r#"{"hooks":{"PostToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"FEWER_HOME=/h /b/fewer hook post-bash"}]}],"SessionStart":[{"hooks":[{"type":"command","command":"FEWER_HOME=/h /b/fewer hook start"}]}],"PreCompact":[{"hooks":[{"type":"command","command":"FEWER_HOME=/h /b/fewer hook precompact"}]}],"UserPromptSubmit":[{"hooks":[{"type":"command","command":"FEWER_HOME=/h /b/fewer hook ahead"}]}]},"autoCompactWindow":100000,"agent":"fewer-lean","env":{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off","FEWER_HOME":"/h"},"deniedMcpServers":[{"serverName":"fewer"}],"permissions":{"allow":["Bash(/b/fewer read:*)","Bash(/b/fewer skill:*)"]}}"#;
    const LEAN_1_2_HOME: &str = "lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:env:FEWER_HOME,lean:deny-own,lean:allow:Bash(/b/fewer read:*),lean:window,lean:allow:Bash(/b/fewer skill:*)";
    const GOLDEN: [(&str, &str, &str); 3] = [(SET_1_0, START_1_0, LEAN_1_0), (SET_1_2, "", LEAN_1_2), (SET_1_2_HOME, "", LEAN_1_2_HOME)];

    fn parse(s: &str) -> Json {
        json::parse(s.as_bytes()).unwrap()
    }
    /// `s` with its window at `v` instead (JSON as written).
    fn at(s: &str, v: &str) -> String {
        s.replace(r#""autoCompactWindow":100000"#, &format!(r#""autoCompactWindow":{v}"#))
    }
    /// `s` without its window line.
    fn without(s: &str) -> String {
        s.replace(r#""autoCompactWindow":100000,"#, "")
    }

    #[test]
    fn install_update_and_on_take_fewers_old_line_back_once() {
        for (set, _, lean) in GOLDEN {
            let mut s = parse(set);
            assert!(take_back_window(&mut s, Some(lean)), "{set}");
            // (the line alone: every other key as it was, in its place)
            assert_eq!(s.to_string(), without(set));
            // the claim leaves the record (RETIRED), with nothing else of it
            let (retired, kept) = retired_parts(lean);
            assert!(retired.split(',').any(|p| p == "lean:window") && !kept.contains("window"), "{retired} / {kept}");
            assert_eq!(kept.split(',').count() + retired.split(',').count(), lean.split(',').count());
            // a second run: nothing to take back, by the record as it is now or as it was, or none
            for record in [Some(kept.as_str()), Some(lean), Some(""), None] {
                assert!(!take_back_window(&mut s, record), "{record:?}");
                assert_eq!(s.to_string(), without(set));
            }
        }
        // (the record is enough: fewer's hooks taken out by hand, its line as it wrote it)
        let mut s = parse(r#"{"model":"opus","autoCompactWindow":100000}"#);
        assert!(take_back_window(&mut s, Some(LEAN_1_2)) && s.to_string() == r#"{"model":"opus"}"#);
        // (the record of a version that wrote no window: nothing retired)
        assert_eq!(retired_parts("lean:agent,lean:deny-own").0, "");
    }

    #[test]
    fn off_and_uninstall_take_it_back_with_the_rest() {
        for (set, start, lean) in GOLDEN {
            let mut s = parse(set);
            assert!(take_back_window(&mut s, Some(lean)));
            remove(&mut s);
            remove_start(&mut s, start);
            remove_lean(&mut s, lean);
            assert_eq!(s.to_string(), "{}", "{set}");
            // (off again: the record cleared, nothing of fewer left)
            assert!(!take_back_window(&mut s, Some("")));
            // the hooks and the record's other parts never take the window out by themselves
            let mut s = parse(set);
            remove(&mut s);
            remove_start(&mut s, start);
            remove_lean(&mut s, lean);
            assert_eq!(s.to_string(), r#"{"autoCompactWindow":100000}"#);
            // (and with every mark gone, the record cleared or none, it is not known as fewer's)
            assert!(!take_back_window(&mut s, Some("")) && !take_back_window(&mut s, None));
        }
    }

    #[test]
    fn a_window_the_developer_changed_since_is_kept() {
        // (a value fewer wrote before the record, or the same number written another way, is a
        // change too: the record says fewer wrote 100000)
        for v in ["400000", "1000000", "120000", "150000", "99999", "100000.0", "\"100000\""] {
            for (set, start, lean) in GOLDEN {
                let changed = at(set, v);
                let mut s = parse(&changed);
                assert!(!take_back_window(&mut s, Some(lean)), "{v}");
                assert_eq!(s.to_string(), changed);
                // (the claim leaves the record all the same: later the value is theirs)
                let (_, kept) = retired_parts(lean);
                assert!(!take_back_window(&mut s, Some(&kept)) && s.to_string() == changed, "{v}");
                // fewer off keeps it too
                remove(&mut s);
                remove_start(&mut s, start);
                remove_lean(&mut s, lean);
                assert_eq!(s.to_string(), format!(r#"{{"autoCompactWindow":{v}}}"#));
            }
        }
    }

    #[test]
    fn a_window_the_developer_set_before_fewer_is_kept() {
        // with fewer's marks: install kept it and left it out of the record
        for v in ["100000", "120000", "150000", "300000"] {
            for (set, start, lean) in GOLDEN {
                let theirs = at(set, v);
                let unclaimed = lean.replace(",lean:window", "");
                let mut s = parse(&theirs);
                assert!(!take_back_window(&mut s, Some(&unclaimed)), "{v}");
                assert_eq!(s.to_string(), theirs);
                remove(&mut s);
                remove_start(&mut s, start);
                remove_lean(&mut s, &unclaimed);
                assert_eq!(s.to_string(), format!(r#"{{"autoCompactWindow":{v}}}"#));
            }
        }
        // without them: nothing of fewer in the settings (a hook of the developer's own is no
        // mark), and no record or one without "lean:window"
        let unclaimed = LEAN_1_2.replace(",lean:window", "");
        for v in ["100000", "120000", "150000"] {
            for theirs in [
                format!(r#"{{"autoCompactWindow":{v}}}"#),
                format!(r#"{{"model":"opus","hooks":{{"SessionStart":[{{"hooks":[{{"type":"command","command":"/x/fewerer hook start"}}]}}]}},"autoCompactWindow":{v}}}"#),
            ] {
                let mut s = parse(&theirs);
                for record in [None, Some(""), Some(unclaimed.as_str())] {
                    assert!(!take_back_window(&mut s, record), "{theirs}, {record:?}");
                }
                assert_eq!(s.to_string(), theirs);
            }
        }
    }

    #[test]
    fn with_no_record_only_a_value_fewer_wrote_goes() {
        // the store removed after 1.0.0, 1.1.0 or 1.2.0: fewer's hooks there, no record
        for (set, _, _) in GOLDEN {
            let mut s = parse(set);
            assert!(take_back_window(&mut s, None), "{set}");
            assert_eq!(s.to_string(), without(set));
        }
        // an install from before 1.0.0 (its hooks, no record): 120000 or 150000 too, exactly
        let hooks_only = r#"{"hooks":{"PostToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"/b/fewer hook post-bash"}]}],"SessionStart":[{"hooks":[{"type":"command","command":"/b/fewer hook start"}]}],"PreCompact":[{"hooks":[{"type":"command","command":"/b/fewer hook precompact"}]}]},"autoCompactWindow":100000}"#;
        for (v, gone) in [("100000", true), ("120000", true), ("150000", true), ("120001", false), ("200000", false), ("100000.0", false), ("\"120000\"", false)] {
            let set = at(hooks_only, v);
            let mut s = parse(&set);
            assert_eq!(take_back_window(&mut s, None), gone, "{v}");
            assert_eq!(s.get(WINDOW_KEY).is_none(), gone, "{v}");
        }
        // fewer's other marks without its hooks: its agent, or FEWER_HOME in env
        for marked in [r#"{"agent":"fewer-lean","autoCompactWindow":100000}"#, r#"{"env":{"FEWER_HOME":"/h"},"autoCompactWindow":120000}"#] {
            let mut s = parse(marked);
            assert!(take_back_window(&mut s, None), "{marked}");
            assert!(s.get(WINDOW_KEY).is_none());
        }
        // settings that are not an object, or have no window: nothing
        for odd in ["[]", "{}", r#"{"hooks":[]}"#] {
            let mut s = parse(odd);
            assert!(!take_back_window(&mut s, Some(LEAN_1_2)) && !take_back_window(&mut s, None), "{odd}");
            assert_eq!(s.to_string(), odd);
        }
    }

    /// fewer on as 1.2.0 left it over the developer's own agent and both env values, their
    /// window there before fewer: fewer wrote none of its lean part, so it recorded nothing
    /// (savers.lean and savers.start empty; real installs have no FEWER_HOME).
    const SET_1_2_OWN: &str = r#"{"model":"opus","agent":"mine","env":{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off"},"autoCompactWindow":100000,"hooks":{"PostToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"/b/fewer hook post-bash"}]}],"SessionStart":[{"hooks":[{"type":"command","command":"/b/fewer hook start"}]}],"PreCompact":[{"hooks":[{"type":"command","command":"/b/fewer hook precompact"}]}],"UserPromptSubmit":[{"hooks":[{"type":"command","command":"/b/fewer hook ahead"}]}]}}"#;
    /// As 1.0.0 (1.1.0 alike) left it there: the session titles off, its one lean part, which
    /// this version retires, so an update leaves savers.lean empty.
    const LEAN_1_0_OWN: &str = "lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE";

    #[test]
    fn an_empty_record_is_a_record_the_window_was_theirs() {
        for v in ["100000", "120000", "150000"] {
            let theirs = at(SET_1_2_OWN, v);
            let mut s = parse(&theirs);
            // install, an update and fewer on (savers.lean empty, or emptied by an update from
            // 1.0.0's), off and uninstall: kept with fewer's hooks there and after
            assert_eq!(retired_parts(LEAN_1_0_OWN), (LEAN_1_0_OWN.to_string(), String::new()));
            for record in [Some(""), Some(LEAN_1_0_OWN)] {
                assert!(!take_back_window(&mut s, record), "{v}, {record:?}");
                assert_eq!(s.to_string(), theirs);
            }
            remove(&mut s);
            assert!(!take_back_window(&mut s, Some("")), "{v}");
            assert_eq!(s.to_string(), format!(r#"{{"model":"opus","agent":"mine","env":{{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off"}},"autoCompactWindow":{v}}}"#));
            // (no savers.lean in the store at all, fewer's hooks there: a value a past fewer
            // wrote, exactly, cannot be told from theirs, and goes)
            let mut s = parse(&theirs);
            assert!(take_back_window(&mut s, None), "{v}");
        }
    }

    /// `s` with fewer's read-ahead hook as this version writes it: given its time, and the
    /// SessionEnd hook (1.2.8) after it, naming the same fewer.
    fn timed(s: &str) -> String {
        ended(&s.replace(r#"hook ahead"}"#, r#"hook ahead","timeout":120}"#))
    }

    /// `s` with the hooks this version adds after its read-ahead hook (as add puts them): read-ahead's
    /// next parts at the end of its list, and the SessionEnd hook (1.2.8) after that list, naming the
    /// fewer the read-ahead hook names; `s` as it is when it has none.
    pub(crate) fn ended(s: &str) -> String {
        let Some(i) = s.find(" hook ahead\"") else { return s.to_string() };
        let Some(start) = s[..i].rfind("\"command\":\"").map(|k| k + "\"command\":\"".len()) else { return s.to_string() };
        let Some(end) = s[i..].find("}]}]").map(|k| i + k + 4) else { return s.to_string() };
        let me = &s[start..i];
        let s = format!(r#"{}{}],"SessionEnd":[{{"hooks":[{{"type":"command","command":"{me} hook end"}}]}}]{}{}{}"#, &s[..end - 1], more_parts(me), subagent_start(me), agent_job(me), &s[end..]);
        // (1.2.15's helper handoff: a second PostToolUse entry, after post-bash's)
        let Some(p) = s.find(r#""PostToolUse":["#) else { return s };
        let Some(close) = s[p..].find("}]}]").map(|k| p + k + 3) else { return s };
        format!(r#"{}{}{}"#, &s[..close], agent_size(me), &s[close..])
    }

    /// 1.2.15's SubagentStart hook as add writes it (after a comma, a key of its own), naming `me`.
    pub(crate) fn subagent_start(me: &str) -> String {
        format!(r#","SubagentStart":[{{"hooks":[{{"type":"command","command":"{me} hook subagent-start"}}]}}]"#)
    }

    /// 1.2.16's PreToolUse hook on the Agent tool as add writes it (after a comma, a key of its own,
    /// read-ahead's time), naming `me`.
    pub(crate) fn agent_job(me: &str) -> String {
        format!(r#","PreToolUse":[{{"matcher":"Agent","hooks":[{{"type":"command","command":"{me} hook agent-job","timeout":{}}}]}}]"#, crate::ahead::HOOK_SECS)
    }

    /// 1.2.15's PostToolUse entry for a helper's handoff (after a comma, its tools named), naming
    /// `me`.
    pub(crate) fn agent_size(me: &str) -> String {
        format!(
            r#",{{"matcher":"{AGENT_SIZE_TOOLS}","hooks":[{{"type":"command","command":"{me} hook agent-size"}}]}},{{"matcher":"Agent","hooks":[{{"type":"command","command":"{me} hook agent-done"}}]}}"#
        )
    }

    /// Read-ahead's next parts' entries as add writes them (each after a comma), naming `me`.
    pub(crate) fn more_parts(me: &str) -> String {
        (2..=crate::ahead::MORE + 1).map(|k| format!(r#",{{"hooks":[{{"type":"command","command":"{me} hook ahead-{k}"}}]}}"#)).collect()
    }

    /// Every "there already" line but the read-ahead hook's (the fourth), which is `fourth`; the
    /// SessionEnd hook's (the fifth), read-ahead's next parts', and 1.2.15's SubagentStart and
    /// agent-size hooks' added or there already.
    fn said_so(said: &[String], fourth: &str) -> bool {
        said.len() == HOOKS.len()
            && said[..3].iter().all(|l| l.contains(" hook there already: "))
            && said[3] == fourth
            && said[4].starts_with("SessionEnd hook ")
            && said[5..9].iter().all(|l| l.starts_with("UserPromptSubmit hook ") && l.contains(" hook ahead-"))
            && said[9].starts_with("SubagentStart hook ")
            && said[10].starts_with("PostToolUse hook ") && said[10].ends_with(" hook agent-size")
            && said[11].starts_with("PostToolUse hook ") && said[11].ends_with(" hook agent-done")
            && said[12].starts_with("PreToolUse hook ") && said[12].ends_with(" hook agent-job")
    }

    #[test]
    fn as_many_read_ahead_parts_as_it_gives() {
        let parts: Vec<&str> = HOOKS.iter().filter(|(e, _, w, _)| *e == "UserPromptSubmit" && w.starts_with("ahead-")).map(|(_, _, w, _)| *w).collect();
        assert_eq!(parts, (2..=crate::ahead::MORE + 1).map(|k| format!("ahead-{k}")).collect::<Vec<_>>());
        // (not mistaken for the first one's, nor it for them)
        assert!(ours("/b/fewer hook ahead-2", "ahead-2") && !ours("/b/fewer hook ahead-2", "ahead") && !ours("/b/fewer hook ahead", "ahead-2"));
    }

    #[test]
    fn the_read_ahead_hook_is_given_its_time_once() {
        // 1.2.0 to 1.2.3 (1.2.1 on: no window line), with FEWER_HOME, over the developer's own
        // agent: the read-ahead hook with no time, which Claude Code stopped at 30 seconds
        for (set, home) in [(SET_1_2.to_string(), None), (without(SET_1_2), None), (SET_1_2_HOME.to_string(), Some("/h")), (SET_1_2_OWN.to_string(), None)] {
            let mut s = parse(&set);
            assert!(hook_time_missing(&s), "{set}");
            let said = add(&mut s, home, "/b/fewer").unwrap();
            assert!(said_so(&said, &format!("UserPromptSubmit hook given 120 seconds: {}", command(home, "/b/fewer", "ahead"))), "{said:?}");
            // (the time alone, in fewer's hook: every other key as it was, in its place; the other
            // three hooks keep Claude Code's own)
            assert_eq!(s.to_string(), timed(&set));
            // (and 1.2.16's hook on a helper's job, added with read-ahead's time)
            assert_eq!(s.to_string().matches("timeout").count(), 2);
            assert!(!hook_time_missing(&s));
            // (fewer's own time: none of the person's to keep on off)
            assert_eq!(own_time(&s), None);
            // a second update, and fewer on: nothing more
            let again = add(&mut s, home, "/b/fewer").unwrap();
            assert!(said_so(&again, &format!("UserPromptSubmit hook there already: {}", command(home, "/b/fewer", "ahead"))), "{again:?}");
            assert_eq!(s.to_string(), timed(&set));
            // off and uninstall: fewer's hooks out whole, with the time or without it (the
            // SessionEnd hook an update added too)
            let mut old = parse(&set);
            let (gone, gone_old) = (remove(&mut s), remove(&mut old));
            assert_eq!(gone[..gone_old.len()], gone_old[..]);
            assert_eq!(gone[gone_old.len()..], ["SessionEnd hook removed", "UserPromptSubmit hook removed", "UserPromptSubmit hook removed", "UserPromptSubmit hook removed", "UserPromptSubmit hook removed", "SubagentStart hook removed", "PostToolUse hook removed", "PostToolUse hook removed", "PreToolUse hook removed"]);
            assert_eq!(s, old);
            assert!(!s.to_string().contains("hook"), "{s}");
        }
        // 1.0.0 and 1.1.0: no read-ahead hook, so it is added, with its time
        let mut s = parse(SET_1_0);
        assert!(!hook_time_missing(&s));
        assert!(add(&mut s, None, "/b/fewer").unwrap()[3] == "UserPromptSubmit hook added: /b/fewer hook ahead");
        assert_eq!(s.get("hooks").and_then(|h| h.get("UserPromptSubmit")).map(Json::to_string), Some(format!(r#"[{{"hooks":[{{"type":"command","command":"/b/fewer hook ahead","timeout":120}}]}}{}]"#, more_parts("/b/fewer"))));
        // (and 1.2.16's hook on a helper's job, added with read-ahead's time)
        assert_eq!(s.to_string().matches("timeout").count(), 2);
        // fewer moved too: pointed at this one and given its time, in one change
        let mut s = parse(SET_1_2);
        assert_eq!(add(&mut s, None, "/new/fewer").unwrap()[3], "UserPromptSubmit hook pointed at this fewer and given 120 seconds: /new/fewer hook ahead");
        assert_eq!(s.to_string(), timed(SET_1_2).replace("/b/fewer", "/new/fewer"));
    }

    #[test]
    fn a_time_the_person_set_is_kept() {
        // on fewer's own hook, longer or shorter (no fewer before this one wrote a time, so one
        // there is the person's: never lowered, raised or taken off by add); it goes with fewer's
        // hook on off and uninstall, which keep it (own_time) for on and install to give back
        for t in ["90", "600", "60", "60.0", "120.0", "20", "1", "\"45\"", "null", "120"] {
            let theirs = SET_1_2.replace(r#"hook ahead"}"#, &format!(r#"hook ahead","timeout":{t}}}"#));
            let mut s = parse(&theirs);
            assert!(!hook_time_missing(&s), "{t}");
            assert!(said_so(&add(&mut s, None, "/b/fewer").unwrap(), "UserPromptSubmit hook there already: /b/fewer hook ahead"), "{t}");
            assert_eq!(s.to_string(), ended(&theirs));
            // (120, the time this version gives, written as it writes it: nothing to keep)
            let own = own_time(&s);
            assert_eq!(own.as_deref(), (t != "120").then_some(t), "{t}");
            let mut old = parse(SET_1_2);
            remove(&mut s);
            remove(&mut old);
            assert_eq!(s, old, "{t}");
            // on again: fewer's hook added with their time
            assert_eq!(add_with_time(&mut s, None, "/b/fewer", own.as_deref()).unwrap()[3], "UserPromptSubmit hook added: /b/fewer hook ahead", "{t}");
            assert_eq!(s.get("hooks").and_then(|h| h.get("UserPromptSubmit")).map(Json::to_string), Some(format!(r#"[{{"hooks":[{{"type":"command","command":"/b/fewer hook ahead","timeout":{t}}}]}}{}]"#, more_parts("/b/fewer"))), "{t}");
            // (the person's time for read-ahead's hook only: the hook on a helper's job keeps its own)
            assert!(s.to_string().matches("timeout").count() == 2 && s.to_string().contains(&agent_job("/b/fewer")), "{t}");
        }
        // a time kept, and fewer's hook there with none (a version before this one turned it on
        // again): given that time; one there already is kept; a record that is not JSON gives
        // this version's
        let mut s = parse(SET_1_2);
        assert_eq!(add_with_time(&mut s, None, "/b/fewer", Some("20")).unwrap()[3], "UserPromptSubmit hook given 20 seconds: /b/fewer hook ahead");
        assert_eq!(s.to_string(), ended(&SET_1_2.replace(r#"hook ahead"}"#, r#"hook ahead","timeout":20}"#)));
        let theirs = SET_1_2.replace(r#"hook ahead"}"#, r#"hook ahead","timeout":90}"#);
        let mut s = parse(&theirs);
        add_with_time(&mut s, None, "/b/fewer", Some("20")).unwrap();
        assert_eq!(s.to_string(), ended(&theirs));
        let mut s = parse(SET_1_2);
        add_with_time(&mut s, None, "/b/fewer", Some("twenty")).unwrap();
        assert_eq!(s.to_string(), timed(SET_1_2));
        // (no hook of fewer's, or one with no time: nothing kept)
        assert_eq!((own_time(&parse(SET_1_2)), own_time(&parse(SET_1_0)), own_time(&parse("{}"))), (None, None, None));
        // their own read-ahead-time hooks beside fewer's, in an entry of their own or in fewer's,
        // and a program of theirs that is not fewer: as they are, with their time or none;
        // fewer's alone given its time, and taken out; their time is not fewer's to keep
        let mine = r#"{"type":"command","command":"my-check","timeout":10}"#;
        let not_fewer = r#"{"type":"command","command":"/x/fewerer hook ahead"}"#;
        let fewer_now = r#"{"type":"command","command":"/b/fewer hook ahead","timeout":120}"#;
        for (theirs, after, left) in [
            (format!(r#"[{{"hooks":[{mine}]}},{{"hooks":[{{"type":"command","command":"/b/fewer hook ahead"}}]}}]"#), format!(r#"[{{"hooks":[{mine}]}},{{"hooks":[{fewer_now}]}}]"#), format!(r#"[{{"hooks":[{mine}]}}]"#)),
            (r#"[{"hooks":[{"type":"command","command":"my-check"},{"type":"command","command":"/b/fewer hook ahead"}]}]"#.to_string(), format!(r#"[{{"hooks":[{{"type":"command","command":"my-check"}},{fewer_now}]}}]"#), r#"[{"hooks":[{"type":"command","command":"my-check"}]}]"#.to_string()),
            (format!(r#"[{{"hooks":[{not_fewer}]}}]"#), format!(r#"[{{"hooks":[{not_fewer}]}},{{"hooks":[{fewer_now}]}}]"#), format!(r#"[{{"hooks":[{not_fewer}]}}]"#)),
        ] {
            let mut s = parse(&format!(r#"{{"hooks":{{"UserPromptSubmit":{theirs}}}}}"#));
            add(&mut s, None, "/b/fewer").unwrap();
            // (read-ahead's next parts added at the end of the list)
            let after = format!("{}{}]", &after[..after.len() - 1], more_parts("/b/fewer"));
            assert_eq!(s.get("hooks").and_then(|h| h.get("UserPromptSubmit")).map(Json::to_string), Some(after), "{theirs}");
            // (read-ahead's hook and 1.2.16's hook on a helper's job timed, besides theirs)
            assert_eq!(s.to_string().matches("timeout").count(), 2 + theirs.matches("timeout").count(), "{s}");
            assert_eq!(own_time(&s), None, "{theirs}");
            remove(&mut s);
            assert_eq!(s.to_string(), format!(r#"{{"hooks":{{"UserPromptSubmit":{left}}}}}"#), "{theirs}");
        }
    }
}
