//! `fewer install [--dry-run] [--yes]` and `fewer uninstall [--dry-run]
//! [--yes]`: register fewer's MCP server with Claude Code, turn fewer on and save Claude
//! Code's chats, all under the developer's one yes; and take it all back out.
//!
//! install:
//! 1. Find Claude Code's `claude` command: $FEWER_CLAUDE_BIN (a path, or a name looked up on
//!    PATH), by default `claude` on PATH, else the one that comes with a code editor's Claude Code
//!    extension (which puts none on PATH), said once (locate_claude). In development (FEWER_DEV),
//!    claude is run only from FEWER_CLAUDE_BIN: without it, install says how to set it and exits
//!    2. Not found: print the command to run later; exit 1.
//! 2. `claude mcp get fewer`: when it exits 0 the server is registered already (in any
//!    scope), so say so, show what claude says about it, and stop.
//! 3. Show exactly what will change, and the command that changes it.
//! 4. Ask "Register it? [y/N]": only y or yes (in any case) goes ahead. stdin is not a
//!    terminal and there is no --yes: say why, exit 1. --dry-run prints only. A no changes
//!    nothing in Claude Code and names `fewer install` for later, as Fewer's plugin does
//!    (said_no). Where the installer put fewer (install.sh, get.sh and get.ps1 say it, with
//!    FEWER_FROM: by_installer) is kept in the store's config all the same, and while Fewer is
//!    not set up (not_set_up) the answer too: `fewer on` is then the yes and makes these changes
//!    first (By::On: these steps, its screen saying why), `fewer update` gets the new version and
//!    leaves Claude Code as it is, and `fewer uninstall` asks about the programs
//!    (uninstall_after_no). A plain `fewer install` gives no FEWER_FROM, and sudo (SUDO_UID) runs
//!    it as root, perhaps with the person's HOME, whose store root would then own: nothing is
//!    kept then, as before.
//! 5. Run `claude mcp add --scope user fewer [-e FEWER_HOME=<path>] -- <abs>/fewer
//!    mcp` and show its output. On failure, print the command so the developer can run it.
//! 6. Save Claude Code's chats under the same yes (said with the other changes before the
//!    question): `sessions = on` in the store's config, `sessions.claude = on` when a line there
//!    says otherwise, and every other agent's `sessions.<agent> = off` unless the config names it
//!    (install is for Claude Code). Not when they are saved already or Claude Code's folder is
//!    not known.
//! 7. Turn fewer on under the same yes (savers.rs), after showing
//!    what it changes in Claude Code's settings.json: the token savers (four hooks), a smaller
//!    start, and fewer's lean agents (agents/fewer-lean.md,
//!    fewer-lean-workflow.md, fewer-worker.md and, with `helper_window = N`, fewer-flow.md). Also when fewer is registered already; not again when it is on
//!    already. A copy of the file as it was is kept next to it; `fewer off` takes it
//!    back. The file is the one in Claude Code's folder (FEWER_CLAUDE_DIR, else its usual place;
//!    in development without FEWER_CLAUDE_DIR, nothing is changed). Claude Code compacts long
//!    chats as it does without fewer: the autoCompactWindow line 1.0.0 to 1.2.0 wrote is taken
//!    back out while it is still fewer's (savers::take_back_window), and WINDOW_BACK said then.
//! 8. Fewer's Claude Code plugin (plugin_step): once a first install went through, one more
//!    question in a terminal, asked once (the answer kept in the store until an uninstall: an
//!    update or `fewer on` asks nothing), not when Claude Code has the plugin already by its own
//!    records; a yes adds it with Claude Code's own plugin commands, and what fewer added is
//!    recorded, for uninstall to take back only that.
//! 9. One line of use: open a new chat and ask Claude to run the tests and say what fails (a
//!    chat keeps the setup it began with: an older chat reopened gets fewer's hooks, its shorter
//!    outputs and read-ahead, not its rules; Claude Code 2.1.332, checks/oldchat_check.py)
//! 10. Last, once fewer is set up (a first install, an update, the same again; not a dry run, a
//!     no or a failure): the Fewer map's line (map_line, analyze::install_line), the map made in
//!     a thread of its own and waited for MAP_WAIT at most: with 10 chats or more its page,
//!     written and named; else how many so far, or no count when it took longer. It opens no
//!     browser, asks nothing, and an install never fails over it.
//!
//! uninstall: steps 1 to 5 for `claude mcp remove --scope user fewer` ("Remove it? [y/N]"),
//! and the same yes takes the token savers out of Claude Code's settings.json (a copy kept), and
//! the plugin and marketplace fewer added (plugin_back); the store and its config stay as they
//! are. After a no to install's question, nothing of fewer in Claude Code's settings, the same
//! question covers the programs and the PATH line the installer put in (uninstall_after_no):
//! claude, when it is found, looks for an MCP server named fewer added by hand; when it is not
//! found, the command that removes one is said for later, and the exit status is 3, as without
//! claude after a yes. It finds claude as install does. Once fewer is out
//! of the settings, it says to start new chats (GONE_CHATS; `fewer off` too, OFF_CHATS): a chat
//! begun with fewer keeps fewer's rules when it is reopened. `fewer off` leaves the plugin: it
//! draws no line while fewer is off.
//!
//! Homebrew (`brew install hazemdawahi/fewer/fewer`, the formula in packaging/homebrew/): found
//! from where this program really is, inside Homebrew's Cellar in fewer/<version>/bin (homebrew;
//! the Cellar is the folder named Cellar, or the one HOMEBREW_CELLAR names, so that install.sh's
//! /opt/fewer/1.2.14/bin is no Cellar), on Mac and Linux. Claude Code is then given Homebrew's
//! link, <prefix>/bin/fewer (Brew::link), never the Cellar's path, which the next brew upgrade
//! removes; after a yes the store records install.from = homebrew and install.bin = <prefix>/bin
//! (a no keeps nothing: the person ran fewer install, as the formula's caveats say), unless it
//! records another install whose fewer is still there, such as the one-line install's, or another
//! fewer than Homebrew's is on PATH (brew_may_record: 1.0.0 to 1.2.14 uninstall the programs in
//! the record's install.bin, Homebrew's links too). The install an update runs after another
//! installer's no keeps that installer's record as it is. `fewer update` runs brew update (not
//! with HOMEBREW_NO_AUTO_UPDATE set: the person's switch, said), then brew upgrade fewer, then the
//! new version's own install (update_by_brew); uninstall leaves Homebrew's programs to it and ends
//! with the command that removes them (BREW_UNINSTALL). With Homebrew's fewer and another on PATH
//! (the one-line install's ~/.local/bin/fewer), install says which one Claude Code will use, or
//! only which one this is when fewer's MCP server runs another (others_said).
//!
//! Nothing else changes in Claude Code: no CLAUDE.md line. claude runs with its stdin on /dev/null, so it never reads an answer meant for us, and
//! its stdout and stderr go through one pipe, so its output is shown whole and in order after
//! it ends (and at most 2 s later: a process it leaves running never keeps install waiting).
//! It has no time limit of its own: the developer can stop it with Ctrl-C, and cutting it
//! short could stop it while it writes Claude Code's settings. The tests run a stub
//! (tests/data/claude-stub), never the real claude.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use crate::portable::OsStrExt;
// (Windows: only the tests set modes)
#[cfg_attr(windows, allow(unused_imports))]
use crate::portable::PermissionsExt;
use crate::portable::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::config;
use crate::savers;
use crate::sessions::{self, Places};
use crate::store;

/// The name of fewer's MCP server in Claude Code.
pub(crate) const NAME: &str = "fewer";

/// The line of use an install ends with.
pub const USE_LINE: &str = "\nNext: in Claude Code, open a new chat and ask it to run your tests and tell you what fails\n  fewer tokens   the tokens fewer saved\n  fewer off      turn fewer off (fewer on turns it back on)";

/// Said once, exactly when install, an update, `fewer on`, `fewer off` or uninstall took
/// fewer's own old autoCompactWindow line out of Claude Code's settings.json (1.0.0 to 1.2.0
/// wrote it: savers::take_back_window); never otherwise. A Claude Code that runs may keep the
/// window it started with, so it is started again once.
const WINDOW_BACK: &str = "Took out Fewer's old autoCompactWindow line, so long chats compact as normal again. Restart Claude Code once: in VSCode, run Developer: Reload Window (Cmd/Ctrl+Shift+P); in a terminal, exit claude and start it again (/clear is not enough).";

/// WINDOW_BACK, as fewer's other done lines are written.
fn say_window_back(t: &mut Talk) -> io::Result<()> {
    writeln!(t.out, "{}", wrapped("✓ ", "  ", WINDOW_BACK))
}

/// Said under `fewer off`'s done line (not by a dry run, nor when fewer was off already): Claude
/// Code keeps the setup a chat began with (2.1.332, checks/oldchat_check.py), so a chat begun with
/// fewer on still has fewer's rules when it is reopened.
const OFF_CHATS: &str = "Chats begun with Fewer keep Fewer's rules when reopened: start new chats to work without it.";

/// The same, said once uninstall has taken fewer out of Claude Code's settings: such a chat may
/// try fewer's commands, which uninstall removes.
const GONE_CHATS: &str = "Chats begun with Fewer keep Fewer's rules when reopened, so Claude may still try Fewer's commands there: start new chats.";

/// Said under `fewer on`'s done line (and an update's) when savers::CLAUDE_MD_SWITCH was just
/// turned on (the agents' files were this version's for it off): the agents' files are written
/// for it. It names the command that turns it off (savers::CLAUDE_MD_COMMAND).
const CLAUDE_MD_ON: &str = "Subagents, workflows and helpers start with your CLAUDE.md files, as Claude Code's own helpers do (to start them without, which makes each step smaller: fewer claude-md off).";
/// Said instead while the switch is off (by the person's line: on is the default since 1.3), at
/// each `fewer on` and update, as 1.2.x said the switch on, its other state then.
const CLAUDE_MD_OFF: &str = "Subagents, workflows and helpers start without your CLAUDE.md files (to turn it on: fewer claude-md on).";
/// Said once, at the update (or `fewer on`) that brings the default of 1.3 to agents' files an
/// earlier version wrote without the CLAUDE.md files, the config having no line for the switch
/// (say_claude_md): the one-time line of the founder's decision of 2026-12-09.
const CLAUDE_MD_NEW: &str = "New in 1.3: helpers and workflow agents now read your CLAUDE.md files, as in Claude Code itself; fewer claude-md off starts them without.";
/// The store's record that 1.3's default of savers::CLAUDE_MD_SWITCH (on) came to it: written
/// once fewer's agents' files are written (or found) for the switch on, CLAUDE_MD_NEW said or not
/// (say_claude_md, tools_step), so that a later `fewer on` after `fewer off` says nothing new.
/// (Its key holds no "claudemd": savers::claude_md_switch would take it for a line meant for the
/// switch.)
const CLAUDE_MD_SAID: &str = "savers.md_news";

/// Whether CLAUDE_MD_NEW is due (`md`: the switch as the store's config says it, on; `switched`:
/// the agents' files there as this version writes them for its other state, which says
/// CLAUDE_MD_ON instead): on by the default, no line for it in the config, over what an earlier
/// version left: its worker's file without the CLAUDE.md files (savers::worker_without_claude_md),
/// or fewer turned off (savers.off: 1.2.x's `fewer off` took that file away, and an update while
/// it is off says only that it is off) before this version's record (CLAUDE_MD_SAID).
fn claude_md_news(s: &Setup, dir: &Path, md: bool, switched: bool) -> bool {
    let Ok(h) = &s.home else { return false };
    let cfg = config::read(h);
    let off_before = config::get(&cfg, "savers.off").is_some_and(|v| !v.is_empty()) && config::get(&cfg, CLAUDE_MD_SAID).is_none();
    md && !switched && savers::claude_md_line(&config::text(h)).is_none() && (savers::worker_without_claude_md(dir) || off_before)
}

/// CLAUDE_MD_SAID written, when the switch is on (`md`) and it is not there yet.
fn claude_md_told(s: &Setup, md: bool) {
    if md && let Ok(h) = &s.home && config::get(&config::read(h), CLAUDE_MD_SAID).is_none() {
        let _ = config::set(h, CLAUDE_MD_SAID, "1.3");
    }
}
/// When `fewer claude-md on|off` applies, with fewer on (`on`: the switch on now): new
/// chats, and open chats within seconds. Claude Code 2.1.332 reads the agents' files again when it
/// sees them change: it looks every 2 s (every 30 s once nobody has used the chat for a minute) and
/// waits 1 s for a file to settle. In the end-to-end runs of 2026-12-02 an open chat's next
/// subagent had the new file 4 s after the change, the old one at 3 s; a workflow's agents had it
/// at once, and a helper reads the config as it starts. A chat idle for over a minute, changed
/// from a terminal and used again before Claude Code's next look, kept the old file for good (the
/// reply check of 2026-12-02, 9 s to 131 s after), hence "start a new chat there". A chat keeps
/// the rules it began with,
/// /clear included, so fewer's rule that puts the CLAUDE.md rules into each agent's job is there
/// whatever the switch says (savers::feature_rules).
fn claude_md_later(on: bool) -> &'static str {
    if on {
        "Subagents, workflows and helpers start with your CLAUDE.md files: in new chats, and in open chats within seconds (one left idle for a minute or more may keep the old setting: start a new chat there)."
    } else {
        "Subagents, workflows and helpers start without your CLAUDE.md files: in new chats, and in open chats within seconds (one left idle for a minute or more may keep the old setting: start a new chat there). Fewer's rules tell Claude to put the CLAUDE.md rules each one must keep into its job."
    }
}

/// `fewer tools`'s help and usage (cmd_tools).
const TOOLS_HELP: &str = "\
usage: fewer tools [all|lean]
  tools        which of Claude Code's tools fewer leaves out of Claude's start, and why
  tools all    leave none out: every tool in Claude's start again, from the next new chat
  tools lean   leave out again the ones your chats of the last 30 days never used (the default)
Claude Code's tool descriptions are most of a chat's start, and every step reads them again.
A smaller start: fewer leaves out of its lean agent the ones your chats never use, from
ScheduleWakeup (/loop), ReportFindings (/code-review's list of findings), ListAgents and
SendMessage (other Claude sessions), Monitor, the Cron tools and a few account tools, and, once
your chats of those days are 10 or more, Workflow, the worktree tools and NotebookEdit. TaskStop
always stays: Claude Code names it to stop a command it moved to the background.
It decides when fewer is turned on, from your chats of the last 30 days on this computer. It
writes only fewer's own agent's file (fewer off takes it out): your Claude Code settings stay as
you set them. It sets tools in the store's config (FEWER_HOME's, default ~/.fewer/config).";

/// `fewer claude-md`'s help and usage (cmd_claude_md, and cmd_subagents for its old form).
const CLAUDE_MD_HELP: &str = "\
usage: fewer claude-md [on|off]
  claude-md       whether subagents, workflows and helpers start with your CLAUDE.md files,
                  and how to change it
  claude-md on    they start with them, as Claude Code's own helpers do (the default; each
                  agent reads the files again at every step)
  claude-md off   they start without them, which makes each step smaller
On or off, fewer's rules tell Claude to put the CLAUDE.md rules each agent must keep into the job
it writes for it. In a chat: /fewer-claude-md, /fewer-claude-md-on and /fewer-claude-md-off. It
sets claude_md in the store's config (FEWER_HOME's, default ~/.fewer/config; a later claude_md
line and the old subagents_claude_md lines are taken out, every other line kept as it is), and
with fewer on writes fewer's agents' files for it: new chats have the change, open chats within
seconds (one left idle for a minute or more may keep the old setting: start a new chat there).
With fewer off, fewer helper and fewer workflow follow it at once, and a chat's subagents and
workflows once fewer is turned on. The line written by hand works too: fewer on writes the
agents' files for it. Its old form still works: fewer subagents claude-md [on|off] (in a chat,
/fewer-subagents-claude-md[-on|-off]), and a subagents_claude_md line counts while no claude_md
line is there.";

/// Under a done line, when the plan is `fewer on` or an update (install's own screen said it
/// before its question), one line at most about savers::CLAUDE_MD_SWITCH: CLAUDE_MD_NEW when
/// `fresh` (on by the default, over agents' files an earlier version wrote without the CLAUDE.md
/// files: once, as the files are then written for it); else CLAUDE_MD_OFF while `md` is off (the
/// person's choice, the default's other state, said each time as 1.2.x said the switch on), and
/// CLAUDE_MD_ON when it was just turned on (`switched`). Nothing while it is on as before: the
/// default, unsaid. Called once the agents' files are written or found so: CLAUDE_MD_SAID is
/// written then while it is on.
fn say_claude_md(t: &mut Talk, s: &Setup, md: bool, switched: bool, fresh: bool, plan: Plan) -> io::Result<()> {
    claude_md_told(s, md);
    let line = if fresh {
        CLAUDE_MD_NEW
    } else if !md {
        CLAUDE_MD_OFF
    } else if switched {
        CLAUDE_MD_ON
    } else {
        return Ok(());
    };
    if matches!(plan, Plan::Quiet | Plan::Show) {
        writeln!(t.out, "{}", wrapped("  ", "  ", line))?;
    }
    Ok(())
}

/// savers::claude_md_switch's notes, each a line of the store's config (`config_file`) meant for
/// the switch that does not say what it seems to: `lead` before each note, `rest` before its other
/// lines.
fn say_md_notes(t: &mut Talk, notes: &[String], config_file: &str, lead: &str, rest: &str) -> io::Result<()> {
    for n in notes {
        writeln!(t.out, "{}", wrapped(lead, rest, &format!("{config_file}: {n}.")))?;
    }
    Ok(())
}

const INSTALL_HELP: &str = "\
fewer install - put fewer into Claude Code: its settings, its MCP server, your chats saved

Usage: fewer install [claude] [--dry-run] [--yes]

After your yes, registers fewer's MCP server in Claude Code's user scope:
  claude mcp add --scope user fewer [-e FEWER_HOME=<store>] -- <this program> mcp
and turns fewer on: Claude Code's main agent becomes fewer's lean agent, the token savers
(hooks) and a smaller start go into settings.json, and three agents' files into agents/ (a copy
of settings.json is kept; fewer off takes it all back out). All of it is shown
first, under one question: \"Register fewer and turn it on (the changes above)?\", and so is
the last change the same yes makes: Claude Code's chats saved on this computer (with secrets
hidden), for the token card and the start card (to stop: fewer memory sessions off).
Nothing else in Claude Code changes. A no changes nothing there; fewer install asks again
later. After a no to the one-line install or install.sh (not run with sudo), where it put fewer
is noted in the store's config, and while Fewer is not set up (never on, or uninstalled) fewer
on makes these changes. Then it adds Fewer's Claude Code plugin with Claude Code's own commands
(one line above the prompt with what Fewer saved, fresh chats once a chat grows long (fewer
autoclear), and /fewer-install); --no-plugin skips it, an earlier no stands, and an update updates it when Claude Code
has it (fewer update --no-plugin leaves it), else says how to add it in a chat. Run again (fewer update does),
it brings fewer's files up to this version and leaves fewer on or off as you set it. Its last
line is your Fewer map (fewer analyze): its page once you have 10 chats, else how many so far.
Installed with Homebrew, Claude Code is given Homebrew's link (<prefix>/bin/fewer), which brew
upgrade keeps; with Homebrew's fewer and another on your PATH, it says which one Claude Code
will use.

  --dry-run   print what would change; change nothing
  --yes       answer the question yes (for scripts and agents)

Settings (environment): FEWER_HOME (the memory store, default ~/.fewer), FEWER_CLAUDE_BIN (the
claude command, default the claude on PATH, else the one that comes with the Claude Code
extension of VS Code, Cursor, Windsurf or VSCodium) and FEWER_CLAUDE_DIR (Claude Code's folder,
default ~/.claude or $CLAUDE_CONFIG_DIR).";

const UNINSTALL_HELP: &str = "\
fewer uninstall - take fewer out of Claude Code and remove it

Usage: fewer uninstall [claude] [--dry-run] [--yes]

After your yes, runs: claude mcp remove --scope user fewer, and takes fewer out of Claude
Code's settings.json (a copy of the file is kept), its agents' files and its slash commands,
and Fewer's plugin and its marketplace when install added them.
Then it removes the programs install.sh put in (fewer and fewer-pack) and the PATH line it
added, and asks whether to delete what fewer saved too (kept with --yes, or with no one to
ask). Homebrew's programs stay: its last line is the command that removes them (brew uninstall
fewer). After a no to the one-line install or install.sh (not run with sudo), while Fewer is not
set up, Fewer put nothing in Claude Code, and the same question covers the programs and the PATH
line. When claude is not found, fewer is still taken out and it says how to remove the MCP
server later. The exit status is 0 when all of it was taken out; 3 when Claude Code was not
found; 1 for a no, or no one to ask.

  --dry-run   print what would change; change nothing
  --yes       remove without asking (for scripts)

Settings (environment): FEWER_CLAUDE_BIN (the claude command, default the claude on PATH, else
the one that comes with the Claude Code extension of VS Code, Cursor, Windsurf or VSCodium) and
FEWER_CLAUDE_DIR (Claude Code's folder, holding settings.json, default ~/.claude).";

/// The options of install and uninstall.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opts {
    /// print what would change; change nothing
    pub dry_run: bool,
    /// the developer's yes given ahead (scripts): registered or removed without asking
    pub yes: bool,
    /// install without Fewer's plugin (added by default since 1.2.18)
    pub no_plugin: bool,
}

/// What install and uninstall need from the system, read once (the tests make their own).
pub struct Setup {
    /// the claude command, or why it was not found; None in development when
    /// FEWER_CLAUDE_BIN is not set (claude is then not looked for at all)
    pub claude: Option<Result<PathBuf, String>>,
    /// the code editor whose Claude Code extension that claude came with, when fewer found it
    /// there, none being on PATH (install says so, once)
    pub claude_from: Option<&'static str>,
    /// how printed commands name claude: FEWER_CLAUDE_BIN as given, else "claude"; an editor's
    /// claude by its path, which runs where `claude` does not
    pub claude_shown: OsString,
    /// fewer's own path: the MCP server's command
    pub me: Result<PathBuf, String>,
    /// the memory store's folder (its config holds `sessions`)
    pub home: Result<PathBuf, String>,
    /// FEWER_HOME as given, passed to the server when it is set
    pub home_var: Option<OsString>,
    /// the agents' folders, for the sessions question's words (never read here)
    pub places: Places,
    /// where the installer put fewer, as the store's records name it (given_places), with where
    /// it came from (by_installer); for a plain `fewer install` none, or a FEWER_BIN_DIR the
    /// person exported
    pub given: Vec<(&'static str, String)>,
    /// `fewer update` runs this install (FEWER_UPDATE=1, which it sets for the installer it runs)
    pub updating: bool,
    /// sudo runs this (SUDO_UID, which sudo sets): as root, perhaps with the person's HOME, as in
    /// `sudo sh install.sh /usr/local`; a no then keeps nothing in the store (said_no), which root
    /// would own
    pub under_sudo: bool,
    /// Homebrew's install this program is in (homebrew): `me` is then its link, `given` its
    /// record (brew_places)
    pub brew: Option<Brew>,
    /// every fewer program on PATH, in its order (fewers_on; Mac and Linux): install says which
    /// one Claude Code will use when one of them is another than this one, and this one or another
    /// is Homebrew's (others_said)
    pub on_path: Vec<PathBuf>,
}

impl Setup {
    pub fn from_env() -> Setup {
        let var = crate::defaults::setting("FEWER_CLAUDE_BIN");
        let found = var.as_deref().map(locate_claude);
        let editor = match &found {
            Some(Ok((p, Some(e)))) => Some((p.clone().into_os_string(), *e)),
            _ => None,
        };
        let brew = homebrew();
        Setup {
            claude: found.map(|f| f.map(|(p, _)| p)),
            claude_from: editor.as_ref().map(|(_, e)| *e),
            claude_shown: editor.map(|(p, _)| p).or(var).unwrap_or_else(|| "claude".into()),
            me: brew.as_ref().and_then(Brew::link).map(Ok).unwrap_or_else(own_path),
            home: store::home(),
            home_var: std::env::var_os("FEWER_HOME").filter(|v| !v.is_empty()),
            places: Places::from_env(),
            given: brew.as_ref().map(brew_places).unwrap_or_else(given_places),
            updating: std::env::var_os("FEWER_UPDATE").is_some_and(|v| v == "1"),
            under_sudo: std::env::var_os("SUDO_UID").is_some(),
            brew,
            on_path: if cfg!(unix) { fewers_on(std::env::var_os("PATH").as_deref()) } else { Vec::new() },
        }
    }
}

/// Why install and uninstall stop before anything runs when, in development, FEWER_CLAUDE_BIN is
/// not set: claude is then run only from it, so no development run starts the real claude, which
/// writes into the real home. Outside development, `claude` on PATH is the default, else the one
/// that comes with a code editor's Claude Code extension (locate_claude).
fn no_claude_bin(cmd: &str) -> String {
    format!(
        "fewer {cmd}: FEWER_CLAUDE_BIN is not set. In development (FEWER_DEV), fewer runs Claude Code's `claude` only from FEWER_CLAUDE_BIN, never from PATH by itself. Set it to the claude program and run this again, for example:\n  FEWER_CLAUDE_BIN=\"$(command -v claude)\" fewer {cmd}"
    )
}

/// The conversation: answers are read from `input`; everything is written to `out` (claude's
/// output too), except why nothing was done, which goes to `err`. `asks`: stdin is a
/// terminal, so there is someone to ask.
pub struct Talk<'a> {
    pub input: &'a mut dyn BufRead,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    pub asks: bool,
}

impl Talk<'_> {
    /// Ask a question with a yes-or-no answer: only y or yes (any case, spaces around) is a
    /// yes; any other answer, and the end of input, is a no.
    fn ask(&mut self, question: &str) -> io::Result<bool> {
        write!(self.out, "{question} [y/N] ")?;
        self.out.flush()?;
        let mut answer = Vec::new();
        if self.input.read_until(b'\n', &mut answer)? == 0 {
            // (the end of input: what comes next starts on a line of its own)
            writeln!(self.out)?;
        }
        Ok(is_yes(&String::from_utf8_lossy(&answer)))
    }

    /// A command line on a line of its own, indented, ready to copy.
    fn command(&mut self, to_err: bool, line: &[u8]) -> io::Result<()> {
        let w: &mut dyn Write = if to_err { &mut *self.err } else { &mut *self.out };
        w.write_all(b"  ")?;
        w.write_all(line)?;
        w.write_all(b"\n")
    }

    /// The same, indented further (under a numbered part of a screen).
    fn command_under(&mut self, line: &[u8]) -> io::Result<()> {
        self.out.write_all(b"       ")?;
        self.out.write_all(line)?;
        self.out.write_all(b"\n")
    }

    /// claude's output, as it wrote it (a last line without '\n' gets one).
    fn claude_said(&mut self, text: &[u8]) -> io::Result<()> {
        self.out.write_all(text)?;
        if !text.is_empty() && !text.ends_with(b"\n") {
            self.out.write_all(b"\n")?;
        }
        Ok(())
    }
}

/// How wide the screens people read are (a command to copy is never cut).
const WIDTH: usize = 96;

/// A path as the screens write it: the home folder as ~ (a command to copy keeps its whole path).
fn tilde(p: &Path) -> String {
    let s = p.display().to_string();
    match crate::defaults::home_var().map(|h| h.to_string_lossy().into_owned()) {
        Some(h) if !h.is_empty() && h != "/" && (s == h || s.starts_with(&format!("{h}{}", std::path::MAIN_SEPARATOR))) => format!("~{}", &s[h.len()..]),
        _ => s,
    }
}

/// Text wrapped at WIDTH columns: its first line after `first`, the others after `rest`.
fn wrapped(first: &str, rest: &str, text: &str) -> String {
    let mut out = String::new();
    let mut line = first.to_string();
    let mut empty = true;
    for w in text.split(' ').filter(|w| !w.is_empty()) {
        if !empty && line.chars().count() + 1 + w.chars().count() > WIDTH {
            out.push_str(line.trim_end());
            out.push('\n');
            line = rest.to_string();
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        line.push_str(w);
        empty = false;
    }
    out.push_str(line.trim_end());
    out
}

/// Whether an answer is a yes: y or yes, in any case, with spaces around.
pub fn is_yes(answer: &str) -> bool {
    let a = answer.trim();
    a.eq_ignore_ascii_case("y") || a.eq_ignore_ascii_case("yes")
}

pub fn cmd_install(args: Vec<OsString>) -> i32 {
    match parse("install", args, INSTALL_HELP) {
        Ok(o) => {
            let s = Setup::from_env();
            let code = with_terminal(|t| install(&s, o, t));
            if code == 0 && !o.dry_run {
                record_places(&s);
            }
            // (the Fewer map's line, after all else: an output that fails is no failed install)
            if let Some(line) = map_line(&s, o, code, MAP_WAIT) {
                let _ = writeln!(io::stdout(), "{line}");
            }
            code
        }
        Err(code) => code,
    }
}

/// How long install waits for the Fewer map before it names the command alone.
const MAP_WAIT: Duration = Duration::from_secs(3);

/// The line `fewer install` ends with once Fewer is set up (a first install, an update, the same
/// again; not a dry run, a no or an install that failed): the Fewer map's page, or the command
/// with how many chats so far (analyze::install_line, waited for `wait` at most). It opens
/// nothing and asks nothing. (Set up: savers.on, not the empty one an uninstall leaves.)
fn map_line(s: &Setup, o: Opts, code: i32, wait: Duration) -> Option<String> {
    let home = s.home.as_ref().ok()?;
    let set_up = config::get(&config::read(home), "savers.on").is_some_and(|v| !v.is_empty());
    (code == 0 && !o.dry_run && set_up).then(|| crate::analyze::install_line(home, &s.places, wait))
}

/// Where fewer came from and where it was put (Setup::given), into the store's config once fewer
/// is in Claude Code: `fewer update` builds or downloads again, `fewer uninstall` removes the
/// programs and that PATH line or entry. (The installer's no to install's question keeps them
/// too, and changes nothing in Claude Code: said_no.)
fn record_places(s: &Setup) {
    let Ok(home) = &s.home else { return };
    let cfg = config::read(home);
    if config::get(&cfg, "savers.on").is_none() {
        return;
    }
    // (Homebrew's install beside another install's fewer: the store's record is left as it is,
    // brew_may_record)
    if s.brew.is_some() && !brew_may_record(s, &cfg) {
        return;
    }
    for (key, v) in &s.given {
        let _ = config::set(home, key, v);
    }
}

/// Where fewer came from and where it was put, as the installer says it (FEWER_FROM: the folder
/// install.sh built it in, or "release" for the ready-made programs get.sh or get.ps1 downloaded;
/// FEWER_BIN_DIR; FEWER_PATH_FILE when the folder was added to PATH in a shell's startup file,
/// FEWER_PATH_USER when get.ps1 added it to the Windows user PATH): each one given as an absolute
/// path ("release" too for FEWER_FROM), with the store's key for it.
fn given_places() -> Vec<(&'static str, String)> {
    [("FEWER_FROM", "install.from"), ("FEWER_BIN_DIR", "install.bin"), ("FEWER_PATH_FILE", "install.path_file"), ("FEWER_PATH_USER", "install.path_user")]
        .into_iter()
        .filter_map(|(var, key)| std::env::var_os(var).and_then(|v| v.into_string().ok()).filter(|v| Path::new(v).is_absolute() || (key == "install.from" && v == "release")).map(|v| (key, v)))
        .collect()
}

/// Whether an installer runs this install: install.sh, get.sh and get.ps1 (and so `fewer update`,
/// which runs them) give FEWER_FROM, where fewer came from, with where they put it. A plain `fewer
/// install` does not, FEWER_BIN_DIR exported or not: its no keeps nothing (said_no). Nor does
/// Homebrew's install, which the person puts into Claude Code with fewer install themselves.
fn by_installer(s: &Setup) -> bool {
    s.brew.is_none() && s.given.iter().any(|(key, _)| *key == "install.from")
}

/// Where Homebrew's install is, as the store keeps it once fewer is in Claude Code
/// (record_places): install.from = homebrew, install.bin = <prefix>/bin.
fn brew_places(b: &Brew) -> Vec<(&'static str, String)> {
    let mut v = vec![("install.from", HOMEBREW.to_string())];
    if let Some(bin) = b.bin().to_str() {
        v.push(("install.bin", bin.to_string()));
    }
    v
}

/// Whether the store's record says Homebrew installed fewer (install.from = homebrew).
fn brew_recorded(cfg: &[(String, String)]) -> bool {
    config::get(cfg, "install.from") == Some(HOMEBREW)
}

/// The fewer of another install than Homebrew's that the store's record names (install.bin, by
/// any installer but Homebrew), while it is there and is not Homebrew's (homebrews): the one-line
/// install's ~/.local/bin/fewer, say.
fn recorded_other(cfg: &[(String, String)]) -> Option<PathBuf> {
    let bin = config::get(cfg, "install.bin").filter(|_| !brew_recorded(cfg))?;
    let p = Path::new(bin).join(format!("fewer{}", std::env::consts::EXE_SUFFIX));
    (is_program(&p) && !homebrews(&p)).then_some(p)
}

/// Whether Homebrew's install may write its record (brew_places) into the store (`cfg`, its
/// config): not while the store records another install whose fewer is still there
/// (recorded_other), whose own update and uninstall go by that record, nor while a fewer that is
/// not Homebrew's is on PATH (`s.on_path`), which may have recorded nothing (1.2.13 and older keep
/// nothing after a no). Every version from 1.0.0 to 1.2.14 uninstalls the fewer and fewer-pack of
/// the record's install.bin, Homebrew's links too (is_file follows them), so no copy of one of
/// them may find Homebrew's folder there. Homebrew's own update and uninstall find Homebrew from
/// where they run, with a record or without.
fn brew_may_record(s: &Setup, cfg: &[(String, String)]) -> bool {
    recorded_other(cfg).is_none() && s.on_path.iter().all(|p| homebrews(p))
}

/// The store's record of a no to install's question ("no"), kept with where the installer put
/// fewer (said_no); taken out once install's changes are made (forget_no). 1.0.0 to 1.2.13 never
/// write it.
const ANSWER: &str = "install.answer";

/// Whether Fewer is not set up in Claude Code, by the store's record: never turned on (no
/// savers.on), or taken out by an uninstall since (savers.on emptied).
fn not_set_up(cfg: &[(String, String)]) -> bool {
    config::get(cfg, "savers.on").is_none_or(str::is_empty)
}

/// Whether fewer install was answered no and Fewer was not set up since (not_set_up): `fewer on`
/// is then the yes and makes install's changes first (By::On), an update leaves Claude Code as it
/// is, and uninstall asks about the programs alone (uninstall_after_no). Never for the records
/// 1.0.0 to 1.2.13 left, which hold no ANSWER.
fn answered_no(cfg: &[(String, String)]) -> bool {
    config::get(cfg, ANSWER) == Some("no") && not_set_up(cfg)
}

/// Where the installer put fewer (Setup::given) into the store's config, and with `answer` the
/// answer no (ANSWER) too: the first error.
fn keep_places(s: &Setup, home: &Path, answer: bool) -> io::Result<()> {
    for (key, v) in &s.given {
        config::set(home, key, v)?;
    }
    if answer {
        config::set(home, ANSWER, "no")?;
    }
    Ok(())
}

/// The answer no forgotten once install's changes are made (by `fewer on`, or a later yes; also
/// on fewer's MCP server registered already, or kept hidden): its line taken out, when there is
/// one.
fn forget_no(home: &Path) {
    if config::get(&config::read(home), ANSWER).is_some() {
        let _ = config::remove_lines(home, ANSWER, &|_| true);
    }
}

pub fn cmd_uninstall(args: Vec<OsString>) -> i32 {
    match parse("uninstall", args, UNINSTALL_HELP) {
        Ok(o) => {
            let s = Setup::from_env();
            // (read first: taking fewer out clears its record)
            let cfg = s.home.as_ref().map(|h| config::read(h)).unwrap_or_default();
            let code = with_terminal(|t| uninstall(&s, o, t));
            if (code == 0 || code == 3) && !o.dry_run {
                return with_terminal(|t| remove_the_rest(&s, o, &cfg, t)).max(if code == 3 { 3 } else { 0 });
            }
            code
        }
        Err(code) => code,
    }
}

/// The line uninstall ends with for Homebrew's install (by where this program is, or by the
/// store's record): its programs stay, for Homebrew to remove.
const BREW_UNINSTALL: &str = "To remove Fewer's programs too, which Homebrew installed: brew uninstall fewer";

/// After fewer is out of Claude Code: what the installer put in and what fewer saved
/// (remove_installed), then, for Homebrew's install, BREW_UNINSTALL.
fn remove_the_rest(s: &Setup, o: Opts, cfg: &[(String, String)], t: &mut Talk) -> io::Result<i32> {
    let code = remove_installed(s, o, cfg, t)?;
    if s.brew.is_some() || brew_recorded(cfg) {
        writeln!(t.out, "{BREW_UNINSTALL}")?;
    }
    Ok(code)
}

/// The programs install.sh put in (only fewer and fewer-pack, only in the folder it recorded;
/// never Homebrew's, by its record or by where they really are), the PATH line it added (only
/// its own two lines), and, asked in a terminal (never with --yes), what fewer saved (`memory
/// clear`, then its settings; after a no to install's question, their lock too).
fn remove_installed(s: &Setup, o: Opts, cfg: &[(String, String)], t: &mut Talk) -> io::Result<i32> {
    if let Some(bin) = config::get(cfg, "install.bin").map(PathBuf::from).filter(|_| !brew_recorded(cfg)) {
        let mut gone = Vec::new();
        for name in ["fewer", "fewer-pack"] {
            let p = bin.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            if p.is_file() && !homebrews(&p) {
                match remove_program(&p) {
                    Ok(()) => gone.push(name),
                    Err(e) => writeln!(t.err, "fewer uninstall: {} could not be removed: {e}", p.display())?,
                }
            }
        }
        #[cfg(windows)]
        if let Some(entry) = config::get(cfg, "install.path_user") {
            match windows_path::remove(entry) {
                Ok(true) => writeln!(t.out, "✓ Took {} out of your PATH.", tilde(Path::new(entry)))?,
                Ok(false) => {}
                Err(e) => writeln!(t.err, "fewer uninstall: your PATH: {e}")?,
            }
        }
        if !gone.is_empty() {
            writeln!(t.out, "✓ Removed {} from {}.", gone.join(" and "), tilde(&bin))?;
        }
        if let Some(rc) = config::get(cfg, "install.path_file").map(PathBuf::from)
            && let Ok(text) = fs::read_to_string(&rc)
        {
            let line = format!("export PATH=\"{}:$PATH\"", bin.display());
            let mut out: Vec<&str> = Vec::new();
            let mut lines = text.lines().peekable();
            let mut took = false;
            while let Some(l) = lines.next() {
                if l.starts_with("# fewer: its programs on PATH") && lines.peek() == Some(&line.as_str()) {
                    lines.next();
                    // (the empty line install.sh put before them)
                    if out.last() == Some(&"") {
                        out.pop();
                    }
                    took = true;
                    continue;
                }
                out.push(l);
            }
            if took {
                let mut new = out.join("\n");
                if text.ends_with('\n') && !new.is_empty() {
                    new.push('\n');
                }
                match fs::write(&rc, new) {
                    Ok(()) => writeln!(t.out, "✓ Took fewer's PATH line out of {}.", tilde(&rc))?,
                    Err(e) => writeln!(t.err, "fewer uninstall: {}: {e}", rc.display())?,
                }
            }
        }
    }
    let Ok(home) = &s.home else { return Ok(0) };
    if !home.join("config").exists() && !home.join("projects").exists() {
        return Ok(0);
    }
    if !o.yes && t.asks && t.ask(&format!("Also delete what fewer saved in {}?", tilde(home)))? {
        let code = crate::memory::clear_all(home);
        if code == 0 {
            let _ = fs::remove_file(home.join("config"));
            // (after a no to install's question, the lock its record was written under, which
            // config::set leaves: with the config gone it guards nothing, and the folder goes, as
            // a no made none before. After a yes the lock stays, as it always has)
            if answered_no(cfg) {
                let _ = fs::remove_file(home.join("config.lock"));
            }
            let _ = fs::remove_dir(home);
            writeln!(t.out, "✓ Deleted what fewer saved.")?;
        }
        return Ok(code);
    }
    writeln!(t.out, "Kept what fewer saved, in {} (to delete it: rm -r {}).", tilde(home), tilde(home))?;
    Ok(0)
}

/// What remove_the_rest takes away of what the installer put in, by the store's record (`cfg`),
/// in words for uninstall's screen after a no (uninstall_after_no): the programs in the folder it
/// recorded that are there, its PATH line while the startup file has it (path_line_in), and on
/// Windows its entry in the user PATH. None when there is none of them, and for Homebrew's
/// install (remove_installed leaves its programs to Homebrew).
fn rest_said(cfg: &[(String, String)]) -> Option<String> {
    let bin = PathBuf::from(config::get(cfg, "install.bin")?);
    if brew_recorded(cfg) {
        return None;
    }
    let mut parts = Vec::new();
    let names: Vec<&str> = ["fewer", "fewer-pack"]
        .into_iter()
        .filter(|n| {
            let p = bin.join(format!("{n}{}", std::env::consts::EXE_SUFFIX));
            p.is_file() && !homebrews(&p)
        })
        .collect();
    if !names.is_empty() {
        parts.push(format!("{} from {}", names.join(" and "), tilde(&bin)));
    }
    if let Some(rc) = config::get(cfg, "install.path_file").map(Path::new)
        && fs::read_to_string(rc).is_ok_and(|text| path_line_in(&text, &bin))
    {
        parts.push(format!("fewer's PATH line from {}", tilde(rc)));
    }
    #[cfg(windows)]
    if let Some(entry) = config::get(cfg, "install.path_user") {
        parts.push(format!("{} from your PATH", tilde(Path::new(entry))));
    }
    (!parts.is_empty()).then(|| parts.join(", and "))
}

/// Whether a shell's startup file (`text`) has the PATH line install.sh and get.sh add for the
/// folder `bin`: their mark, then the line itself, as remove_the_rest takes them out.
fn path_line_in(text: &str, bin: &Path) -> bool {
    let line = format!("export PATH=\"{}:$PATH\"", bin.display());
    text.lines().zip(text.lines().skip(1)).any(|(mark, next)| mark.starts_with("# fewer: its programs on PATH") && next == line)
}

/// Remove an installed program. On Windows a program that runs (this one, or fewer's MCP
/// server inside Claude Code) cannot be removed, but it can be moved: into the temporary
/// folder, where Windows clears it later.
#[cfg(windows)]
fn remove_program(p: &Path) -> io::Result<()> {
    fs::remove_file(p).or_else(|e| {
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let away = std::env::temp_dir().join(format!("removed-{}-{name}", std::process::id()));
        fs::rename(p, &away).map_err(|_| e)
    })
}

#[cfg(unix)]
fn remove_program(p: &Path) -> io::Result<()> {
    fs::remove_file(p)
}

/// The Windows user PATH (the registry's HKCU\Environment, through PowerShell): get.ps1 adds
/// the programs' folder to it, `fewer uninstall` takes it out.
#[cfg(windows)]
mod windows_path {
    /// Take `entry` out of the user PATH: true when it was there. The other entries are kept
    /// as they are (unexpanded), and new terminals are told of the change.
    pub fn remove(entry: &str) -> Result<bool, String> {
        // (a quote inside a PowerShell '...' string is written twice)
        let e = entry.replace('\'', "''");
        let script = format!(
            "$k = 'HKCU:\\Environment'; $p = (Get-Item $k).GetValue('Path', '', 'DoNotExpandEnvironmentNames'); \
             $n = (@($p -split ';') | Where-Object {{ $_ -and ($_.TrimEnd('\\') -ine '{e}'.TrimEnd('\\')) }}) -join ';'; \
             if ($n -ne $p) {{ Set-ItemProperty -Path $k -Name Path -Value $n -Type ExpandString; \
             [Environment]::SetEnvironmentVariable('FEWER_PATH_NOTICE', '1', 'User'); [Environment]::SetEnvironmentVariable('FEWER_PATH_NOTICE', $null, 'User'); 'taken' }}"
        );
        // (Windows PowerShell with its own module path: PowerShell 7's, passed down from a
        // terminal of it, leaves it without its own cmdlets; see cmd_update)
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .env_remove("PSModulePath")
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| format!("PowerShell could not be run: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim() == "taken")
    }
}

/// Where the one-line install's script is: each release publishes it as install.sh (Mac and
/// Linux) and install.ps1 (Windows).
pub const GET_URL: &str = "https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh";
pub const GET_PS1_URL: &str = "https://github.com/hazemdawahi/fewer/releases/latest/download/install.ps1";

/// The one line that installs Fewer on this system.
pub fn get_line() -> String {
    if cfg!(windows) { format!("irm {GET_PS1_URL} | iex (in PowerShell)") } else { format!("curl -fsSL {GET_URL} | sh") }
}

/// `fewer update`: the new version, the way this one came (Homebrew's brew upgrade:
/// update_by_brew; the ready-made programs downloaded again by the release's install.sh; else
/// git pull where install.sh built it, built and installed again), Claude Code's side brought up
/// to it (`--yes`: the update was asked for; fewer stays on or off as it was).
pub fn cmd_update(args: Vec<OsString>) -> i32 {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("usage: fewer update [--no-plugin]\n\nGets the new version of Fewer the way this one came: the ready-made programs downloaded from\nthe latest release ({GET_URL}), a git pull and a build in the\nfolder install.sh built it from, or brew update, then brew upgrade fewer, when Homebrew\ninstalled it (brew upgrade fewer alone with HOMEBREW_NO_AUTO_UPDATE set). Then it brings Claude\nCode's side up to it (Fewer's plugin too, when Claude Code has it from Fewer's marketplace: claude plugin\nmarketplace update fewer, then claude plugin update fewer@fewer; --no-plugin leaves the plugin as it is), except after a no to the installer's question (not run with sudo) given\nwhile Fewer was not set up (never on, or uninstalled), and with Homebrew while Fewer is not set\nup: Claude Code is then left as it is until fewer install or fewer on puts Fewer in. Your\nsettings and what Fewer saved are kept. It goes online only for that download, git pull or brew\nupdate and upgrade.");
        return 0;
    }
    let no_plugin = args.iter().any(|a| a == "--no-plugin");
    if args.iter().any(|a| a != "--no-plugin") {
        eprintln!("usage: fewer update [--no-plugin]");
        return 2;
    }
    let home = match store::home() {
        Ok(h) => h,
        Err(e) => {
            eprintln!("fewer update: {e}");
            return 2;
        }
    };
    let cfg = config::read(&home);
    // (Homebrew's install, by where this program is, else by the store's record: brew upgrades
    // it, never the one-line install, which would put a second copy beside Homebrew's)
    let brew = homebrew();
    let recorded = (cfg!(unix) && brew_recorded(&cfg)).then(|| config::get(&cfg, "install.bin").map(PathBuf::from)).flatten();
    if let Some(bin) = brew.as_ref().map(Brew::bin).or(recorded) {
        return update_by_brew(brew.as_ref(), &bin, no_plugin);
    }
    // (the ready-made programs: downloaded again, to the folder they are in)
    if config::get(&cfg, "install.from") == Some("release") {
        println!("Getting the new version of Fewer...");
        #[cfg(unix)]
        let (mut sh, shell) = {
            let mut c = std::process::Command::new("sh");
            c.arg("-c").arg(format!("curl -fsSL {GET_URL} | sh -s -- --yes"));
            (c, "sh")
        };
        // (Windows: the release's install.ps1, its question answered; the program that runs
        // this is renamed away, not written over. Windows PowerShell with its own module path:
        // PowerShell 7's, passed down from a terminal of it, left it without Get-FileHash, and
        // the update failed (GitHub's Windows machine, 2026-11-27); with none it takes its own)
        #[cfg(windows)]
        let (mut sh, shell) = {
            let mut c = std::process::Command::new("powershell");
            c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &format!("irm {GET_PS1_URL} | iex; exit $LASTEXITCODE")]).env("FEWER_YES", "1").env_remove("PSModulePath");
            (c, "PowerShell")
        };
        if let Some(bin) = config::get(&cfg, "install.bin") {
            sh.env("FEWER_BIN_DIR", bin);
        }
        // (the install it runs knows it is an update: after a no to install's question, it leaves
        // Claude Code as it is)
        sh.env("FEWER_UPDATE", "1").env(UPDATE_NO_PLUGIN, if no_plugin { "1" } else { "" });
        return match sh.status() {
            Ok(st) => st.code().unwrap_or(1),
            Err(e) => {
                eprintln!("fewer update: {shell} could not be run: {e}");
                1
            }
        };
    }
    let Some(from) = config::get(&cfg, "install.from").map(PathBuf::from).filter(|f| f.join("install.sh").is_file()) else {
        eprintln!("fewer update: where Fewer came from is not known (its installer records it). Install it again: {}", get_line());
        return 1;
    };
    println!("Getting the new version (git pull in {})...", tilde(&from));
    match std::process::Command::new("git").arg("-C").arg(&from).args(["pull", "--ff-only"]).status() {
        Ok(st) if st.success() => {}
        Ok(_) => {
            eprintln!("fewer update: git pull did not work in {}; nothing was changed (changes of your own there? git status shows them)", from.display());
            return 1;
        }
        Err(e) => {
            eprintln!("fewer update: git could not be run: {e}");
            return 1;
        }
    }
    let mut sh = std::process::Command::new("sh");
    sh.arg(from.join("install.sh")).arg("--yes").env("FEWER_UPDATE", "1").env(UPDATE_NO_PLUGIN, if no_plugin { "1" } else { "" });
    if let Some(prefix) = config::get(&cfg, "install.bin").map(Path::new).and_then(Path::parent) {
        sh.arg(prefix);
    }
    match sh.status() {
        Ok(st) => st.code().unwrap_or(1),
        Err(e) => {
            eprintln!("fewer update: install.sh could not be run: {e}");
            1
        }
    }
}

/// The options, or the exit status of a usage error (2) or of --help (0).
fn parse(cmd: &str, args: Vec<OsString>, help: &str) -> Result<Opts, i32> {
    let usage = |msg: String| {
        eprintln!("fewer {cmd}: {msg}");
        eprintln!("usage: fewer {cmd} [claude] [--dry-run] [--yes]{}", if cmd == "install" { " [--no-plugin]" } else { "" });
        Err(2)
    };
    let mut o = Opts::default();
    let mut target = None;
    for a in &args {
        match a.to_str() {
            Some("--dry-run") => o.dry_run = true,
            Some("--yes") => o.yes = true,
            Some("--no-plugin") if cmd == "install" => o.no_plugin = true,
            Some("-h" | "--help") => {
                println!("{help}");
                return Err(0);
            }
            Some(t) if !t.starts_with('-') && target.is_none() => target = Some(t),
            _ => return usage(format!("unknown argument {}", a.to_string_lossy())),
        }
    }
    match target {
        Some("claude") => Ok(o),
        Some(t) => usage(format!("{t}: only claude (Claude Code) in this version")),
        // (Claude Code, the only agent for now)
        None => Ok(o),
    }
}

/// Talk with our own stdin, stdout and stderr; the exit status.
fn with_terminal(f: impl FnOnce(&mut Talk) -> io::Result<i32>) -> i32 {
    let stdin = io::stdin();
    let asks = stdin.is_terminal();
    let mut input = stdin.lock();
    let mut out = io::stdout();
    let mut err = io::stderr();
    let mut t = Talk { input: &mut input, out: &mut out, err: &mut err, asks };
    match f(&mut t) {
        Ok(code) => code,
        Err(e) => {
            // (our own output or input failed: a closed stdout, a terminal gone)
            eprintln!("fewer: {e}");
            1
        }
    }
}

/// fewer's own path, as the system gives it, made absolute. A link's path is kept, not
/// resolved, so a package manager's link keeps working after an upgrade (Linux gives the path
/// with the links resolved: Homebrew's link is found by homebrew, and Setup::me is that link).
fn own_path() -> Result<PathBuf, String> {
    std::env::current_exe().and_then(std::path::absolute).map_err(|e| format!("cannot find fewer's own path: {e}"))
}

/// Where Fewer came from, in the store's record (install.from), for Homebrew's install.
const HOMEBREW: &str = "homebrew";

/// Homebrew's install of fewer (`brew install hazemdawahi/fewer/fewer`): the programs really are
/// in <cellar>/fewer/<version>/bin, with links to them in <prefix>/bin and <prefix>/opt/fewer. A
/// brew upgrade puts the new version in a folder of its own, points the links at it and removes
/// the old one, so Claude Code is given a link (Brew::link), never the Cellar's path.
#[derive(Clone, Debug, PartialEq)]
pub struct Brew {
    /// /opt/homebrew (Apple silicon), /usr/local (Intel Macs), /home/linuxbrew/.linuxbrew (Linux)
    pub prefix: PathBuf,
    /// where Homebrew keeps the programs, <prefix>/Cellar as a rule, every link resolved
    pub cellar: PathBuf,
}

impl Brew {
    /// The folder of Homebrew's links to the programs, as the store records it (install.bin).
    pub fn bin(&self) -> PathBuf {
        self.prefix.join("bin")
    }

    /// fewer by a path no brew upgrade changes: <prefix>/bin/fewer, else
    /// <prefix>/opt/fewer/bin/fewer (Homebrew makes it for each program it installs, linked or
    /// not), whichever leads to a version of fewer in the Cellar now; None when neither does.
    pub fn link(&self) -> Option<PathBuf> {
        let versions = self.cellar.join("fewer");
        [self.bin().join("fewer"), self.prefix.join("opt").join("fewer").join("bin").join("fewer")]
            .into_iter()
            .find(|p| fs::canonicalize(p).is_ok_and(|r| r.starts_with(&versions)))
    }
}

/// The Cellar a program really at `real` (every link resolved) is in, by Homebrew's layout:
/// <cellar>/fewer/<version>/bin/<program>; None anywhere else.
fn cellar_of(real: &Path) -> Option<&Path> {
    let bin = real.parent()?;
    let version = bin.parent()?;
    let versions = version.parent()?;
    let cellar = versions.parent()?;
    (bin.file_name()? == "bin" && versions.file_name()? == "fewer" && version.file_name().is_some()).then_some(cellar)
}

/// Homebrew's install of the program really at `real` (fewer, or fewer-pack beside it), by
/// Homebrew's layout (cellar_of): its prefix HOMEBREW_PREFIX (`prefix_var`) when HOMEBREW_CELLAR
/// (`cellar_var`, resolved) names that Cellar, else the folder that holds the Cellar when it is
/// named Cellar, as Homebrew lays it out. None for any other folder of that shape, such as
/// install.sh's /opt/fewer/1.2.14/bin or ~/tools/fewer/current/bin.
fn keg_of(real: &Path, prefix_var: Option<&Path>, cellar_var: Option<&Path>) -> Option<Brew> {
    let cellar = cellar_of(real)?;
    let prefix = match (prefix_var, cellar_var) {
        (Some(p), Some(c)) if c == cellar && p.is_absolute() => p.to_path_buf(),
        _ if cellar.file_name()? == "Cellar" => cellar.parent()?.to_path_buf(),
        _ => return None,
    };
    Some(Brew { prefix, cellar: cellar.to_path_buf() })
}

/// Homebrew's install of the fewer really at `real` (keg_of); None for any other program.
fn brew_of(real: &Path, prefix_var: Option<&Path>, cellar_var: Option<&Path>) -> Option<Brew> {
    if real.file_name()? != "fewer" {
        return None;
    }
    keg_of(real, prefix_var, cellar_var)
}

/// HOMEBREW_PREFIX and HOMEBREW_CELLAR (resolved), as `brew shellenv` sets them; each None when it
/// is not set or empty.
fn brew_vars() -> (Option<PathBuf>, Option<PathBuf>) {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    (var("HOMEBREW_PREFIX"), var("HOMEBREW_CELLAR").and_then(|c| fs::canonicalize(c).ok()))
}

/// Homebrew's install this program is in, found from where it really is (brew_of, with
/// brew_vars); None for every other install, and on Windows, which has no Homebrew.
pub fn homebrew() -> Option<Brew> {
    if !cfg!(unix) {
        return None;
    }
    let real = std::env::current_exe().and_then(fs::canonicalize).ok()?;
    let (prefix, cellar) = brew_vars();
    brew_of(&real, prefix.as_deref(), cellar.as_deref())
}

/// This program by Homebrew's link (Brew::link) when Homebrew installed it, as printed commands
/// name it (savers::me), so that none names a Cellar folder the next brew upgrade removes.
pub(crate) fn brew_link() -> Option<PathBuf> {
    homebrew().and_then(|b| b.link())
}

/// Whether a program is Homebrew's: where it really is, a version of fewer in Homebrew's Cellar
/// (keg_of, with brew_vars), fewer-pack too. Uninstall never removes one: brew does. A folder
/// that only has the Cellar's shape is not Homebrew's: what install.sh put there goes as anywhere.
/// Never on Windows, which has no Homebrew.
fn homebrews(p: &Path) -> bool {
    let (prefix, cellar) = brew_vars();
    cfg!(unix) && fs::canonicalize(p).is_ok_and(|r| keg_of(&r, prefix.as_deref(), cellar.as_deref()).is_some())
}

/// Homebrew's brew for its install in `prefix`: its own <prefix>/bin/brew, else the first brew on
/// PATH (`path`, its absolute folders). In development (`dev`) only the prefix's, so that no check
/// or test ever runs the brew of the computer it runs on.
fn brew_program(prefix: &Path, path: Option<&OsStr>, dev: bool) -> Option<PathBuf> {
    let own = prefix.join("bin").join("brew");
    if is_program(&own) {
        return Some(own);
    }
    if dev {
        return None;
    }
    path.into_iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).map(|d| d.join("brew")).find(|p| is_program(p))
}

/// What `fewer update` says for Homebrew's install with HOMEBREW_NO_AUTO_UPDATE set, before its
/// brew upgrade fewer (update_by_brew).
const NO_AUTO_UPDATE: &str = "HOMEBREW_NO_AUTO_UPDATE is set, so fewer update does not run brew update: brew upgrade fewer sees the versions Homebrew knew at your last brew update.";

/// What `fewer update` says for Homebrew's install (in `prefix`) when it finds no brew.
fn no_brew(prefix: &Path) -> String {
    format!("fewer update: brew was not found, and Homebrew installed this Fewer (in {}). To update it: brew update && brew upgrade fewer, then fewer install (it brings Claude Code's side up to the new version).", tilde(prefix))
}

/// `fewer update` for Homebrew's install (`brew`, found from where this program is; else none,
/// and `bin` is the folder of links the store recorded): `brew update`, then `brew upgrade fewer`,
/// with Homebrew's brew (brew_program), never the one-line install, then the new version's own
/// `install --yes` through the link the upgrade kept, as the release's install.sh runs it after
/// its download (FEWER_UPDATE: while Fewer is not set up in Claude Code, Claude Code is left as it
/// is). brew update first: brew upgrade fetches the taps itself at most once a day
/// (HOMEBREW_AUTO_UPDATE_SECS, 86400 s by default, in Homebrew's auto-update.sh), so a release of
/// the last day would not be seen and the same version would be put in again. A brew update that
/// fails (another tap that cannot be fetched, say) is said, and the upgrade still runs with what
/// Homebrew has. With HOMEBREW_NO_AUTO_UPDATE set (not empty), the person's switch against
/// Homebrew updating itself unasked, no brew update is run: that is said (NO_AUTO_UPDATE), and
/// the upgrade runs with what Homebrew has. Without brew, what to run, exit 1; an upgrade that
/// fails, exit 1 and nothing more is run.
fn update_by_brew(brew: Option<&Brew>, bin: &Path, no_plugin: bool) -> i32 {
    let prefix = brew.map_or_else(|| bin.parent().unwrap_or(bin).to_path_buf(), |b| b.prefix.clone());
    let Some(brew_bin) = brew_program(&prefix, std::env::var_os("PATH").as_deref(), crate::defaults::dev()) else {
        eprintln!("{}", no_brew(&prefix));
        return 1;
    };
    if std::env::var_os("HOMEBREW_NO_AUTO_UPDATE").is_some_and(|v| !v.is_empty()) {
        println!("{NO_AUTO_UPDATE}");
        println!("Getting the new version of Fewer (brew upgrade fewer)...");
    } else {
        println!("Getting the new version of Fewer (brew update, then brew upgrade fewer)...");
        match Command::new(&brew_bin).arg("update").status() {
            Ok(st) if st.success() => {}
            Ok(st) => eprintln!("fewer update: brew update did not work ({}), so brew upgrade fewer may not see the newest version.", ended(st)),
            Err(e) => {
                eprintln!("fewer update: {} could not be run: {e}", brew_bin.display());
                return 1;
            }
        }
    }
    match Command::new(&brew_bin).args(["upgrade", "fewer"]).status() {
        Ok(st) if st.success() => {}
        Ok(st) => {
            eprintln!("fewer update: brew upgrade fewer did not work ({}); Claude Code was left as it is.", ended(st));
            return 1;
        }
        Err(e) => {
            eprintln!("fewer update: {} could not be run: {e}", brew_bin.display());
            return 1;
        }
    }
    println!();
    let me = brew.and_then(Brew::link).unwrap_or_else(|| bin.join("fewer"));
    match Command::new(&me).args(["install", "--yes"]).env("FEWER_UPDATE", "1").env(UPDATE_NO_PLUGIN, if no_plugin { "1" } else { "" }).status() {
        Ok(st) => st.code().unwrap_or(1),
        Err(e) => {
            eprintln!("fewer update: {} could not be run: {e}", me.display());
            1
        }
    }
}

/// Every fewer program on PATH (`path`, its absolute folders), in its order.
fn fewers_on(path: Option<&OsStr>) -> Vec<PathBuf> {
    let names = program_names(OsStr::new("fewer"));
    path.into_iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).flat_map(|d| names.iter().map(move |n| d.join(n)).collect::<Vec<_>>()).filter(|p| is_program(p)).collect()
}

/// What install says when another fewer is on PATH (`on_path`, fewers_on's) besides this one
/// (`me`; `brew`: Homebrew's), one of them Homebrew's (two fewers of other installs are left
/// unsaid, as before Homebrew): the others (each one Homebrew installed said to be), this one, as
/// the one Claude Code will use when it is given this one (`uses`: not while fewer's MCP server
/// runs another, which install says next and leaves as it is), and which one `fewer` in a
/// terminal runs when that is another (the first on PATH). With Homebrew's running, when one of
/// the others is the install the store records (`recorded`, recorded_other: the one-line
/// install's), how to keep Homebrew's alone: that copy's own uninstall, of any version, removes
/// it and its PATH line. None when every fewer there is this one, by where it really is.
fn others_said(me: &Path, on_path: &[PathBuf], brew: bool, recorded: Option<&Path>, uses: bool) -> Option<String> {
    let real = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let mine = real(me);
    let mut seen = vec![mine.clone()];
    let mut others = Vec::new();
    for p in on_path {
        let r = real(p);
        if !seen.contains(&r) {
            others.push((p, homebrews(&r)));
            seen.push(r);
        }
    }
    if !brew && !others.iter().any(|(_, theirs)| *theirs) {
        return None;
    }
    let named: Vec<String> = others.iter().map(|(p, theirs)| format!("{}{}", tilde(p), if *theirs { " (Homebrew's)" } else { "" })).collect();
    let list = match named.as_slice() {
        [] => return None,
        [one] => format!("Another fewer is on your PATH: {one}."),
        [rest @ .., last] => format!("Other fewer programs are on your PATH: {} and {last}.", rest.join(", ")),
    };
    let this = format!("{} {}{}.", if uses { "Claude Code will use this one:" } else { "This one is" }, tilde(me), if brew { " (Homebrew's)" } else { "" });
    let terminal = on_path.first().filter(|p| real(p) != mine).map(|p| format!(" `fewer` in a terminal runs {}, the first on PATH.", tilde(p))).unwrap_or_default();
    let keep = recorded
        .filter(|_| brew)
        .map(real)
        .and_then(|r| others.iter().find(|(p, _)| real(p) == r))
        .map(|(p, _)| format!(" To keep Homebrew's alone: {} uninstall (it takes Fewer out of Claude Code and removes that copy), then {} install.", tilde(p), tilde(me)))
        .unwrap_or_default();
    Some(format!("{list} {this}{terminal}{keep}"))
}

/// The claude command FEWER_CLAUDE_BIN names: a path as it is, or a name looked up on PATH.
/// Only absolute PATH folders are looked in, so a `claude` in the current folder is never run.
fn find_claude(var: &OsStr, path: Option<&OsStr>) -> Result<PathBuf, String> {
    if var.as_bytes().contains(&b'/') || cfg!(windows) && var.as_bytes().iter().any(|&c| c == b'\\' || c == b':') {
        let p = PathBuf::from(var);
        return if is_program(&p) { Ok(p) } else { Err(format!("FEWER_CLAUDE_BIN={} is not a program", p.display())) };
    }
    let found = path.into_iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute()).flat_map(|d| program_names(var).into_iter().map(move |n| d.join(n))).find(|p| is_program(p));
    found.ok_or_else(|| format!("FEWER_CLAUDE_BIN={} was not found on PATH", var.to_string_lossy()))
}

/// Why the usual `claude` (FEWER_CLAUDE_BIN not set) was not found: Claude Code is not installed,
/// or not on PATH and in no editor's extension.
const NO_CLAUDE: &str = "Claude Code's `claude` was not found on PATH or in a code editor's Claude Code extension: install Claude Code first, or set FEWER_CLAUDE_BIN to the claude program";

/// Claude Code's `claude` as fewer runs it, wherever it runs it (install, uninstall, helper,
/// workflow, look and web), from FEWER_CLAUDE_BIN's value (`var`, or the usual "claude"):
/// find_claude; the usual `claude` (FEWER_CLAUDE_BIN not set, not in development) not on PATH, the
/// one that comes with a code editor's Claude Code extension, which keeps it off PATH
/// (defaults::editor_claude), with the editor's name. So an install that found claude on PATH
/// finds the same one.
pub(crate) fn locate_claude(var: &OsStr) -> Result<(PathBuf, Option<&'static str>), String> {
    let home = crate::defaults::home_var().map(PathBuf::from).filter(|h| h.is_absolute());
    claude_in(var, std::env::var_os("PATH").as_deref(), usual_claude(var), home.as_deref())
}

/// Whether `var` is the usual claude, FEWER_CLAUDE_BIN not set and not in development: only then
/// is an editor's claude looked for (in development claude comes only from FEWER_CLAUDE_BIN).
fn usual_claude(var: &OsStr) -> bool {
    var == "claude" && !crate::defaults::dev() && std::env::var_os("FEWER_CLAUDE_BIN").is_none_or(|v| v.is_empty())
}

/// locate_claude, from these: PATH, whether `var` is the usual claude (usual_claude), and the
/// home folder the editors' folders are in.
fn claude_in(var: &OsStr, path: Option<&OsStr>, usual: bool, home: Option<&Path>) -> Result<(PathBuf, Option<&'static str>), String> {
    match find_claude(var, path) {
        Ok(p) => Ok((p, None)),
        Err(_) if usual => home.and_then(crate::defaults::editor_claude).map(|(p, e)| (p, Some(e))).ok_or_else(|| NO_CLAUDE.into()),
        Err(why) => Err(why),
    }
}

/// The file names a program named `name` (without a folder) may have: the name itself; on
/// Windows with .exe or .cmd added (Claude Code's own installer makes claude.exe, npm makes
/// claude.cmd) when the name has no extension of its own.
pub(crate) fn program_names(name: &OsStr) -> Vec<OsString> {
    if cfg!(windows) && Path::new(name).extension().is_none() {
        return [".exe", ".cmd"]
            .iter()
            .map(|x| {
                let mut n = name.to_os_string();
                n.push(x);
                n
            })
            .collect();
    }
    vec![name.to_os_string()]
}

/// A file with an execute bit: a program that can be run (on Windows: a file whose
/// extension runs, .exe, .cmd, .bat or .com).
pub(crate) fn is_program(p: &Path) -> bool {
    #[cfg(windows)]
    return p.is_file() && p.extension().and_then(OsStr::to_str).is_some_and(|x| ["exe", "cmd", "bat", "com"].iter().any(|r| x.eq_ignore_ascii_case(r)));
    #[cfg(unix)]
    fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn strings(v: &[&str]) -> Vec<OsString> {
    v.iter().map(OsString::from).collect()
}

/// `claude mcp add`'s arguments:
///   mcp add --scope user fewer [-e FEWER_HOME=<path>] -- <abs>/fewer mcp
/// `-e` comes after the server's name, as in claude's own example (`claude mcp add my-server
/// -e API_KEY=xxx -- npx my-mcp-server`): claude's `-e` takes every argument after it up to
/// the next one that starts with '-' (commander's `-e, --env <env...>`, read from Claude Code
/// 2.1.287's own code), so in the order `-e FEWER_HOME=<path> fewer --` it would take
/// `fewer` as a second variable and fail: "Invalid environment variable format: fewer".
pub fn add_args(home_var: Option<&OsStr>, me: &Path) -> Vec<OsString> {
    let mut v = strings(&["mcp", "add", "--scope", "user", NAME]);
    if let Some(h) = home_var {
        let mut e = OsString::from("FEWER_HOME=");
        e.push(h);
        v.push("-e".into());
        v.push(e);
    }
    v.push("--".into());
    v.push(me.into());
    v.push("mcp".into());
    v
}

/// `claude mcp get fewer`: it exits 0 when the server is registered, in any scope.
fn get_args() -> Vec<OsString> {
    strings(&["mcp", "get", NAME])
}

/// `claude mcp remove --scope user fewer`.
fn remove_args() -> Vec<OsString> {
    strings(&["mcp", "remove", "--scope", "user", NAME])
}

/// Fewer's Claude Code plugin (plugin/ in Fewer's repository, listed by its marketplace file,
/// .claude-plugin/marketplace.json): one line above the prompt with what Fewer saved, fresh
/// chats once a chat grows long (AUTOCLEAR), and /fewer-install. Its id, its marketplace's name,
/// and the source that adds the marketplace.
const PLUGIN: &str = "fewer@fewer";
const MARKETPLACE: &str = "fewer";
const MARKETPLACE_SOURCE: &str = "hazemdawahi/fewer";

/// Set to 1 by `fewer update --no-plugin` for the install the update runs: Fewer's plugin is
/// left as it is (plugin_step).
const UPDATE_NO_PLUGIN: &str = "FEWER_UPDATE_NO_PLUGIN";

/// The two chat commands that update the plugin by hand, as the update says them (plugin_step).
const PLUGIN_UPDATE_BY_HAND: &str = "/plugin marketplace update fewer, then /plugin update fewer@fewer";

/// The two chat commands that add the plugin by hand (README.md).
const PLUGIN_BY_HAND: &str = "/plugin marketplace add hazemdawahi/fewer, then /plugin install fewer@fewer";

/// The chat commands fewer names for its plugin: kept whole on one line when a text holding them
/// is wrapped (wrapped_whole), as a command to copy is never cut.
const CHAT_COMMANDS: [&str; 6] = ["/plugin marketplace add hazemdawahi/fewer", "/plugin install fewer@fewer", "/plugin uninstall fewer@fewer", "/plugin marketplace remove fewer", "/plugin marketplace update fewer", "/plugin update fewer@fewer"];

/// `text` wrapped at WIDTH columns, each of CHAT_COMMANDS in it whole on one line.
fn wrapped_whole(text: &str) -> String {
    let joined = CHAT_COMMANDS.iter().fold(text.to_string(), |t, c| t.replace(c, &c.replace(' ', "\u{1}")));
    wrapped("", "", &joined).replace('\u{1}', " ")
}

/// What Fewer's plugin does, as install says it (plugin_step).
const PLUGIN_WHAT: &str = "a savings line above the prompt, and fresh chats when one grows long";

/// Said before Claude Code's commands add it (plugin_step): install adds it by default (1.2.18,
/// the founder's choice), and --no-plugin skips it.
const PLUGIN_ADDING: &str = "Adding Fewer's plugin with Claude Code (a savings line above the prompt, and fresh chats when one grows long; --no-plugin skips it). This can take a minute…";

/// Fewer's records of its plugin, in the store's config with its other records: the answer to
/// PLUGIN_QUESTION (yes or no: asked once), and what fewer itself added with that yes
/// (marketplace, plugin), which uninstall takes back, and only that.
const PLUGIN_ANSWER: &str = "savers.plugin";
const PLUGIN_ADDED: &str = "savers.plugin_added";

// Claude Code's plugin commands as fewer runs them (2.1.332, its output piped). Each has an
// option, which a Claude Code without plugin commands refuses (2.0.11: "error: unknown option
// '--json'", exit 1): without one, 2.0.11 took `claude plugin marketplace add hazemdawahi/fewer`
// for the first message of a chat and started that chat.

/// `claude plugin list --json`: every install of every plugin, at every scope, on or off.
fn plugin_list_args() -> Vec<OsString> {
    strings(&["plugin", "list", "--json"])
}

/// `claude plugin marketplace list --json`: the marketplaces Claude Code knows.
fn marketplace_list_args() -> Vec<OsString> {
    strings(&["plugin", "marketplace", "list", "--json"])
}

/// `claude plugin marketplace add --scope user hazemdawahi/fewer`: a clone of Fewer's repository
/// from GitHub (the only step that needs the network), declared in the user's settings.
fn marketplace_add_args() -> Vec<OsString> {
    strings(&["plugin", "marketplace", "add", "--scope", "user", MARKETPLACE_SOURCE])
}

/// `claude plugin install --scope user fewer@fewer`.
fn plugin_install_args() -> Vec<OsString> {
    strings(&["plugin", "install", "--scope", "user", PLUGIN])
}

/// `claude plugin uninstall --scope user fewer@fewer`.
fn plugin_uninstall_args() -> Vec<OsString> {
    strings(&["plugin", "uninstall", "--scope", "user", PLUGIN])
}

/// `claude plugin marketplace remove --scope user fewer`: it uninstalls every plugin installed
/// from the marketplace too, at every scope (2.1.332), so it runs only when none is left.
fn marketplace_remove_args() -> Vec<OsString> {
    strings(&["plugin", "marketplace", "remove", "--scope", "user", MARKETPLACE])
}

/// `claude plugin marketplace update fewer`: Claude Code fetches the marketplace again (its
/// clone of Fewer's repository), so the plugin's newest version is known.
fn marketplace_update_args() -> Vec<OsString> {
    strings(&["plugin", "marketplace", "update", MARKETPLACE])
}

/// `claude plugin update --scope user fewer@fewer`: the plugin to the marketplace's newest version.
fn plugin_update_args() -> Vec<OsString> {
    strings(&["plugin", "update", "--scope", "user", PLUGIN])
}

/// Why, for a Claude Code too old for a plugin command (2.0.11 has none). Not "claude update": a
/// code editor's Claude Code extension puts no claude on PATH, and the editor updates it.
const TOO_OLD: &str = "This Claude Code is too old for it: update Claude Code first.";

/// The marks Claude Code puts before a failure: ✘, or × where it takes the terminal for one
/// without Unicode (2.1.332: TERM=linux; on Windows, a console outside Windows Terminal and VS
/// Code).
const FAILED_MARKS: [char; 2] = ['✘', '×'];

/// Why a plugin command failed, in one sentence: Claude Code's own words (what follows its first
/// failure mark, FAILED_MARKS, on that line; else its first line that starts with "error"; else
/// its last), to the end of their first sentence; or, for a Claude Code too old for the command
/// (an option or command it does not know), that. The mark is looked for anywhere: 2.1.332 writes
/// a progress text with no line end yet to stdout ("Adding marketplace…"), the failure to stderr,
/// then the line end, so through one pipe the failure comes on the progress text's line.
fn plugin_failed(text: &[u8]) -> String {
    let text = String::from_utf8_lossy(text);
    let lines = || text.lines().map(str::trim).filter(|l| !l.is_empty());
    let marked = text.find(FAILED_MARKS).and_then(|i| text[i..].trim_start_matches(FAILED_MARKS).lines().next()).map(str::trim).filter(|l| !l.is_empty());
    let line = marked.or_else(|| lines().find(|l| l.to_ascii_lowercase().starts_with("error"))).or_else(|| lines().next_back()).unwrap_or("");
    let why = line.find(". ").map_or(line, |i| &line[..i]).trim_end_matches('.');
    if why.contains("unknown option") || why.contains("unknown command") {
        TOO_OLD.into()
    } else if why.is_empty() {
        "Claude Code said nothing of why.".into()
    } else {
        format!("Claude Code said: {why}.")
    }
}

/// Run one of Claude Code's plugin commands: Err, why it failed (plugin_failed).
fn plugin_command(claude: &Path, args: &[OsString]) -> Result<Vec<u8>, String> {
    match run_claude(claude, args) {
        Ok((text, st)) if st.success() => Ok(text),
        Ok((text, _)) => Err(plugin_failed(&text)),
        Err(e) => Err(format!("{} could not be run: {e}.", claude.display())),
    }
}

/// The JSON list a `--json` plugin command wrote (Claude Code writes it whole, or one item to a
/// line, its `]` alone on the last): the first that runs from a line that starts with `[` to a
/// line that ends with `]`, so a warning before or after it is passed over.
fn json_list_in(text: &[u8]) -> Option<Vec<crate::json::Json>> {
    let starts_line = |i: usize| i == 0 || text[i - 1] == b'\n';
    let ends_line = |j: usize| j + 1 == text.len() || matches!(text[j + 1], b'\n' | b'\r');
    for i in (0..text.len()).filter(|&i| text[i] == b'[' && starts_line(i)) {
        for j in (i..text.len()).filter(|&j| text[j] == b']' && ends_line(j)) {
            if let Ok(crate::json::Json::Arr(a)) = crate::json::parse(&text[i..=j]) {
                return Some(a);
            }
        }
    }
    None
}

/// A `--json` plugin command's list: Err, why there is none.
fn plugin_list(claude: &Path, args: &[OsString]) -> Result<Vec<crate::json::Json>, String> {
    let text = plugin_command(claude, args)?;
    json_list_in(&text).ok_or_else(|| "Claude Code gave no list.".to_string())
}

/// The plugins installed, by Claude Code's own records (`claude plugin list --json`): each
/// install's id and scope.
fn plugins_installed(claude: &Path) -> Result<Vec<(String, String)>, String> {
    let field = |p: &crate::json::Json, k: &str| p.get(k).and_then(crate::json::Json::str).unwrap_or("").to_string();
    Ok(plugin_list(claude, &plugin_list_args())?.iter().map(|p| (field(p, "id"), field(p, "scope"))).collect())
}

/// Whether Claude Code knows Fewer's marketplace (`claude plugin marketplace list --json`).
fn marketplace_known(claude: &Path) -> Result<bool, String> {
    Ok(plugin_list(claude, &marketplace_list_args())?.iter().any(|m| m.get("name").and_then(crate::json::Json::str) == Some(MARKETPLACE)))
}

/// What fewer added of its plugin, by its record (PLUGIN_ADDED), in the order it is taken back:
/// the plugin, then its marketplace.
fn plugin_added(cfg: &[(String, String)]) -> Vec<&'static str> {
    let rec = config::get(cfg, PLUGIN_ADDED).unwrap_or("");
    ["plugin", "marketplace"].into_iter().filter(|p| rec.split(',').any(|x| x.trim() == *p)).collect()
}

/// The commands that take back what fewer added (`parts`, plugin_added).
fn plugin_back_args(parts: &[&str]) -> Vec<Vec<OsString>> {
    parts.iter().map(|p| if *p == "plugin" { plugin_uninstall_args() } else { marketplace_remove_args() }).collect()
}

/// The chat commands that take back what fewer added (`parts`), by hand.
fn plugin_back_by_hand(parts: &[&str]) -> String {
    parts.iter().map(|p| if *p == "plugin" { format!("/plugin uninstall {PLUGIN}") } else { format!("/plugin marketplace remove {MARKETPLACE}") }).collect::<Vec<_>>().join(", then ")
}

/// What fewer added (`parts`), in words.
fn plugin_parts_said(parts: &[&str]) -> &'static str {
    match (parts.contains(&"plugin"), parts.contains(&"marketplace")) {
        (true, true) => "Fewer's plugin and its marketplace",
        (true, false) => "Fewer's plugin",
        _ => "Fewer's plugin marketplace",
    }
}

/// Step 8, Fewer's Claude Code plugin, once a first install went through: asked in a terminal,
/// once (the answer kept in the store, PLUGIN_ANSWER: an update, `fewer on` or an install again
/// asks nothing; uninstall clears it, as an install after it is a first install), and not when
/// Claude Code has it already by its own records (`claude plugin list --json`: an install of
/// `fewer@`, from any marketplace as tokens.rs counts it, at any scope, on or off; the person
/// added it, or the plugin's /fewer-install runs this install, with --yes). --yes, or no one to
/// ask, adds nothing and says in one line how to add it in a chat. A Claude Code that cannot list
/// its plugins (2.0.11 has no plugin commands) could not add it either: not asked, no answer
/// recorded (a later first install asks), why said with the two chat commands. A dry run lists
/// the question, or that line. A yes is followed by a line that says it is being added (Claude
/// Code's own lines are not shown, and on a network that never answers its clone of the
/// marketplace from GitHub waits 120 s, 2.1.332), then Claude Code's own commands: the
/// marketplace only when Claude Code does not know it yet, then the plugin, at user scope, each
/// recorded as fewer's once added (PLUGIN_ADDED). A failure (no network, anything else) is said
/// with the two chat commands; install still succeeds.
fn plugin_step(o: Opts, t: &mut Talk, claude: &Path, home: &Path, updating: bool) -> io::Result<()> {
    // (fewer update --no-plugin: the plugin is left as it is, said nothing of)
    if updating && std::env::var_os(UPDATE_NO_PLUGIN).is_some_and(|v| v == "1") {
        return Ok(());
    }
    let answer = config::get(&config::read(home), PLUGIN_ANSWER).filter(|v| !v.is_empty()).map(str::to_string);
    // (an update brings Fewer's plugin up to this version when Claude Code has it, unless the
    // person said no to it: then their no stands)
    let mut looked = None;
    if updating && answer.as_deref() != Some("no") {
        let l = plugins_installed(claude);
        if let Ok(list) = &l {
            if list.iter().any(|(id, _)| id.starts_with("fewer@")) {
                return plugin_update(claude, list, t);
            }
        }
        looked = Some(l.map(|l| l.iter().any(|(id, _)| id.starts_with("fewer@"))));
    }
    // (an answer given before, a yes or a no, stands: asked once, as until 1.2.17)
    if answer.is_some() {
        return Ok(());
    }
    let had = looked.unwrap_or_else(|| plugins_installed(claude).map(|l| l.iter().any(|(id, _)| id.starts_with("fewer@"))));
    if had == Ok(true) {
        return Ok(());
    }
    if o.no_plugin {
        let _ = config::set(home, PLUGIN_ANSWER, "no");
        return writeln!(t.out, "{}", wrapped_whole(&format!("Fewer's plugin is not added (--no-plugin). To add it later, type in a Claude Code chat: {PLUGIN_BY_HAND}")));
    }
    // (an update adds nothing to a setup made before: it says how)
    if updating {
        return writeln!(t.out, "{}", wrapped_whole(&format!("Fewer's plugin ({PLUGIN_WHAT}) is not in Claude Code: to add it, type in a Claude Code chat: {PLUGIN_BY_HAND}")));
    }
    if let Err(why) = had {
        return writeln!(t.out, "{}", wrapped_whole(&format!("Fewer's plugin cannot be added now. {why} To add it, type in a Claude Code chat: {PLUGIN_BY_HAND}")));
    }
    if o.dry_run {
        return writeln!(t.out, "{}", wrapped("", "", &format!("After the setup, it adds Fewer's plugin with Claude Code ({PLUGIN_WHAT}); --no-plugin skips it.")));
    }
    let _ = config::set(home, PLUGIN_ANSWER, "yes");
    writeln!(t.out, "{}", wrapped("", "", PLUGIN_ADDING))?;
    t.out.flush()?;
    let added = (|| -> Result<(), String> {
        let mut parts = Vec::new();
        if !marketplace_known(claude)? {
            plugin_command(claude, &marketplace_add_args())?;
            parts.push("marketplace");
            let _ = config::set(home, PLUGIN_ADDED, &parts.join(","));
        }
        plugin_command(claude, &plugin_install_args())?;
        parts.push("plugin");
        let _ = config::set(home, PLUGIN_ADDED, &parts.join(","));
        Ok(())
    })();
    match added {
        Ok(()) => writeln!(t.out, "✓ Fewer's plugin is added: new chats show what Fewer saved above the prompt, and start fresh when one grows long."),
        Err(why) => writeln!(t.out, "{}", wrapped_whole(&format!("Fewer's plugin was not added. {why} To add it, type in a Claude Code chat: {PLUGIN_BY_HAND}"))),
    }
}

/// The update's step for Fewer's plugin when fewer is registered already (the usual update): the
/// plugin brought up (plugin_update) when Claude Code has it, unless the person said no to it
/// at install or `fewer update --no-plugin` was run; else nothing, and nothing is installed.
fn plugin_update_step(t: &mut Talk, claude: &Path, home: &Path) -> io::Result<()> {
    if std::env::var_os(UPDATE_NO_PLUGIN).is_some_and(|v| v == "1") || config::get(&config::read(home), PLUGIN_ANSWER) == Some("no") {
        return Ok(());
    }
    match plugins_installed(claude) {
        Ok(list) if list.iter().any(|(id, _)| id.starts_with("fewer@")) => plugin_update(claude, &list, t),
        _ => Ok(()),
    }
}

/// An update's part for Fewer's plugin (plugin_step), which Claude Code has (`installed`: its
/// list's id and scope): brought up with Claude Code's own commands, the marketplace's update
/// then the plugin's, when it is fewer@fewer at user scope from Fewer's repository on GitHub
/// (the marketplace's source github, its repo Fewer's: not one the person added by hand from a
/// folder). One line says what was done (from which version to which, from Claude Code's list
/// before and after), or, where it cannot be done (another scope or marketplace, a failure), the
/// two chat commands. Nothing else of Claude Code's is touched, and nothing is installed.
fn plugin_update(claude: &Path, installed: &[(String, String)], t: &mut Talk) -> io::Result<()> {
    let by_hand = |t: &mut Talk, why: &str| writeln!(t.out, "{}", wrapped_whole(&format!("Fewer's plugin was not updated. {why} To update it, type in a Claude Code chat: {PLUGIN_UPDATE_BY_HAND}")));
    if !installed.iter().any(|(id, scope)| id == PLUGIN && scope == "user") {
        return by_hand(t, "Claude Code has it from another marketplace or at another scope than your user's.");
    }
    let version = || -> Result<String, String> {
        let list = plugin_list(claude, &plugin_list_args())?;
        let mine = list.iter().find(|p| p.get("id").and_then(crate::json::Json::str) == Some(PLUGIN) && p.get("scope").and_then(crate::json::Json::str) == Some("user"));
        Ok(mine.and_then(|p| p.get("version")).and_then(crate::json::Json::str).unwrap_or("").to_string())
    };
    let ours = |m: &crate::json::Json| {
        let field = |k: &str| m.get(k).and_then(crate::json::Json::str);
        field("name") == Some(MARKETPLACE) && field("source") == Some("github") && field("repo").is_none_or(|r| r == MARKETPLACE_SOURCE)
    };
    let from = match plugin_list(claude, &marketplace_list_args()) {
        Ok(l) if l.iter().any(ours) => version(),
        Ok(_) => return by_hand(t, "It was not added from Fewer's marketplace (a folder of your own?)."),
        Err(why) => Err(why),
    };
    let done = from.and_then(|from| {
        writeln!(t.out, "Updating Fewer's plugin with Claude Code. This can take a minute…").and_then(|_| t.out.flush()).map_err(|e| e.to_string())?;
        plugin_command(claude, &marketplace_update_args())?;
        plugin_command(claude, &plugin_update_args())?;
        Ok((from, version()?))
    });
    match done {
        Ok((from, to)) if !from.is_empty() && !to.is_empty() && from != to => writeln!(t.out, "✓ Fewer's plugin is updated from {from} to {to}: new chats use it."),
        Ok((_, to)) if !to.is_empty() => writeln!(t.out, "✓ Fewer's plugin is at the newest version ({to})."),
        Ok(_) => writeln!(t.out, "✓ Fewer's plugin is updated: new chats use it."),
        Err(why) => by_hand(t, &why),
    }
}

/// Uninstall's part for Fewer's plugin: what fewer added (`parts`, by its record) taken back with
/// Claude Code's own commands. The plugin when Claude Code has it at user scope; then its
/// marketplace, when Claude Code knows it and no plugin installed from it is left (the person's:
/// removing the marketplace would uninstall it too, at every scope; then the marketplace stays,
/// said). What is done leaves the record; on a failure the rest stays in it, and the chat
/// commands are said. Never a plugin or marketplace the person added (not in the record).
fn plugin_back(claude: &Path, parts: &[&str], home: &Result<PathBuf, String>, t: &mut Talk) -> io::Result<()> {
    let mut left: Vec<&str> = parts.to_vec();
    let forget = |left: &[&str]| {
        if let Ok(h) = home {
            let _ = config::set(h, PLUGIN_ADDED, &left.join(","));
        }
    };
    let mut took = Vec::new();
    let mut kept = false;
    let r = (|| -> Result<(), String> {
        let installed = plugins_installed(claude)?;
        if left.contains(&"plugin") {
            if installed.iter().any(|(id, scope)| id == PLUGIN && scope == "user") {
                plugin_command(claude, &plugin_uninstall_args())?;
                took.push("plugin");
            }
            left.retain(|p| *p != "plugin");
            forget(&left);
        }
        if left.contains(&"marketplace") {
            let from_it = format!("@{MARKETPLACE}");
            let theirs = installed.iter().any(|(id, scope)| id.ends_with(&from_it) && !(took.contains(&"plugin") && id == PLUGIN && scope == "user"));
            if theirs {
                kept = true;
            } else if marketplace_known(claude)? {
                plugin_command(claude, &marketplace_remove_args())?;
                took.push("marketplace");
            }
            left.retain(|p| *p != "marketplace");
            forget(&left);
        }
        Ok(())
    })();
    if !took.is_empty() {
        let are = if took.len() > 1 { "are" } else { "is" };
        writeln!(t.out, "{} {are} out of Claude Code.", plugin_parts_said(&took))?;
    }
    if kept {
        writeln!(t.out, "Fewer's plugin marketplace stays in Claude Code: a plugin you installed comes from it.")?;
    }
    if let Err(why) = r {
        let were = if left.len() > 1 { "were" } else { "was" };
        writeln!(t.out, "{}", wrapped_whole(&format!("{} {were} not taken out. {why} To take it out, type in a Claude Code chat: {}", plugin_parts_said(&left), plugin_back_by_hand(&left))))?;
    }
    Ok(())
}

/// A command line as a shell reads it: each argument as it is when it holds only ASCII
/// letters, digits and `@%+=:,./_-`, else in single quotes ('\'' for a quote inside). Bytes
/// that are not UTF-8 stay as they are.
#[cfg(unix)]
pub fn shell_line(prog: &OsStr, args: &[OsString]) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, a) in std::iter::once(prog).chain(args.iter().map(OsString::as_os_str)).enumerate() {
        if i > 0 {
            out.push(b' ');
        }
        let a = a.as_bytes();
        if !a.is_empty() && a.iter().all(|&c| c.is_ascii_alphanumeric() || b"@%+=:,./_-".contains(&c)) {
            out.extend_from_slice(a);
        } else {
            out.push(b'\'');
            for &c in a {
                if c == b'\'' {
                    out.extend_from_slice(b"'\\''");
                } else {
                    out.push(c);
                }
            }
            out.push(b'\'');
        }
    }
    out
}

/// A command line as PowerShell reads it (Windows; fewer's Windows install runs in PowerShell):
/// each argument as it is when it holds only ASCII letters, digits and `@%+=:,./_-\`, else in
/// double quotes (Windows names never hold a `"`); a program in quotes (a path with a space, as
/// under C:\Users\Jane Doe) gets PowerShell's call operator `& ` first, or PowerShell reads the
/// line as a string and stops at the next word.
#[cfg(windows)]
pub fn shell_line(prog: &OsStr, args: &[OsString]) -> Vec<u8> {
    let words: Vec<String> = std::iter::once(prog)
        .chain(args.iter().map(OsString::as_os_str))
        .map(|a| {
            let a = a.to_string_lossy();
            if !a.is_empty() && a.bytes().all(|c| c.is_ascii_alphanumeric() || b"@%+=:,./_-\\".contains(&c)) { a.into_owned() } else { format!("\"{a}\"") }
        })
        .collect();
    let line = words.join(" ");
    (if line.starts_with('"') { format!("& {line}") } else { line }).into_bytes()
}

/// How long claude's output is still read once claude has ended: a process it started and
/// left running with the pipe open (its MCP health check starts our server) never keeps
/// install waiting longer.
const AFTER_END: Duration = Duration::from_secs(2);

/// Run claude with these arguments: what it wrote to stdout and stderr, in order (one pipe
/// for both), and how it ended. Its stdin is /dev/null.
fn run_claude(claude: &Path, args: &[OsString]) -> io::Result<(Vec<u8>, ExitStatus)> {
    let (mut r, w) = io::pipe()?;
    let w2 = w.try_clone()?;
    // (the Command, and with it our copies of the pipe's writing end, is gone after this
    // line, so the pipe ends when claude and what it started have closed theirs)
    let mut child = Command::new(claude).args(args).stdin(Stdio::null()).stdout(w).stderr(w2).spawn()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        loop {
            match r.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
    });
    let status = child.wait()?;
    let end = Instant::now() + AFTER_END;
    let mut out = Vec::new();
    // until the pipe ends (the reader is gone) or AFTER_END has passed
    while let Ok(chunk) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
        out.extend_from_slice(&chunk);
    }
    Ok((out, status))
}

/// How a command ended, in words.
fn ended(st: ExitStatus) -> String {
    match (st.code(), st.signal()) {
        (Some(c), _) => format!("exit status {c}"),
        (None, Some(s)) => format!("ended by signal {s}"),
        _ => "ended".into(),
    }
}

/// Whether claude knows a server named fewer (`claude mcp get fewer` exits 0), with what it
/// said; an error when claude could not be run.
fn registered(claude: &Path) -> io::Result<Option<Vec<u8>>> {
    let (text, st) = run_claude(claude, &get_args())?;
    Ok(st.success().then_some(text))
}

/// Whether what `claude mcp get fewer` said of the server named fewer (`said`, registered's)
/// names this program (`me`): else it runs another fewer.
fn runs_me(said: &[u8], me: &Path) -> bool {
    let mine = me.as_os_str().as_bytes();
    said.windows(mine.len().max(1)).any(|w| w == mine)
}

/// The line install shows about Claude Code's chats, with the other changes before its question.
fn chats_line(s: &Setup, home: &Path, file: &Path, saved_already: bool, saves: bool) -> String {
    let text = if saved_already {
        format!("Your Claude Code chats: saved already (sessions = on in {}).", tilde(file))
    } else if saves {
        let read = s.places.of("claude").as_ref().map(|d| tilde(&sessions::read_in("claude", d))).unwrap_or_default();
        format!(
            "Save your Claude Code chats ({read}) on this computer too, in {}, with secrets hidden: the token card and the start card come from them (sessions = on in {}; to stop: fewer memory sessions off).",
            tilde(home),
            tilde(file)
        )
    } else {
        "Your Claude Code chats: not saved, as Claude Code's folder is not known (FEWER_CLAUDE_DIR).".to_string()
    };
    wrapped("  3. ", "     ", &text)
}

/// Who makes install's changes (install_as): `fewer install` itself, or `fewer on` once install
/// was answered no (answered_no). `fewer on` is the yes then: its screen says why first, nothing
/// of the changes is asked, and its messages name it.
#[derive(Clone, Copy, PartialEq)]
enum By {
    Install,
    On,
}

impl By {
    /// The command, as the messages name it.
    fn cmd(self) -> &'static str {
        match self {
            By::Install => "install",
            By::On => "on",
        }
    }
}

/// Said by the install an update runs (FEWER_UPDATE) after a no to install's question, the new
/// version's programs in place: Claude Code is left as the no left it (claude is not run, so
/// nothing is said of what it holds: an MCP server added by hand may be there), and the command
/// named is the no's (said_no).
const UPDATE_AFTER_NO: &str = "Fewer's install was answered no, so the update leaves Claude Code as it is. To put Fewer into Claude Code: fewer install";

/// Said by the install a Homebrew update runs while Fewer is not set up in Claude Code (never put
/// in, answered no, or uninstalled; Homebrew's no notes nothing, so the store's record says it):
/// the new version is in place, and Claude Code is left as it is, as after an installer's no.
const UPDATE_NOT_SET_UP: &str = "Fewer is not in Claude Code, so the update leaves Claude Code as it is. To put Fewer into Claude Code: fewer install";

/// `install claude`, after its options: the exit status (0 registered, or nothing to do, or
/// the developer said no; 1 not done; 2 no store, or in development no FEWER_CLAUDE_BIN).
pub fn install(s: &Setup, o: Opts, t: &mut Talk) -> io::Result<i32> {
    install_as(s, o, t, By::Install)
}

/// install's steps, made by `by`: By::On is `fewer on` after a no to install's question, with
/// `o.yes` (it is the yes) and its own words where they name the command. Fewer's plugin: `fewer
/// on` asks its question in a terminal, as install does after its yes (asked once, recorded), and
/// with no one to ask says in one line how to add it, as install --yes does: it never waits.
fn install_as(s: &Setup, o: Opts, t: &mut Talk, by: By) -> io::Result<i32> {
    let cmd = by.cmd();
    let home = match &s.home {
        Ok(h) => h,
        Err(e) => {
            writeln!(t.err, "fewer {cmd}: {e}")?;
            return Ok(2);
        }
    };
    // (the install an update runs, after a no to install's question: its programs are in place;
    // where they are is kept (not by root under sudo: said_no), and Claude Code is left as it is,
    // so no claude is needed. Homebrew's update keeps the record as it is: Homebrew's no records
    // nothing, so the no and the record are another installer's, whose fewer goes by them)
    if by == By::Install && s.updating && o.yes && !o.dry_run && answered_no(&config::read(home)) {
        if !s.under_sudo && s.brew.is_none() {
            let _ = keep_places(s, home, false);
        }
        writeln!(t.out, "{}", wrapped("", "", UPDATE_AFTER_NO))?;
        return Ok(0);
    }
    // (the install a Homebrew update runs while Fewer is not set up: Claude Code left as it is)
    if by == By::Install && s.updating && o.yes && !o.dry_run && s.brew.is_some() && not_set_up(&config::read(home)) {
        writeln!(t.out, "{}", wrapped("", "", UPDATE_NOT_SET_UP))?;
        return Ok(0);
    }
    // (in development, claude only from FEWER_CLAUDE_BIN)
    let Some(found) = &s.claude else {
        writeln!(t.err, "{}", no_claude_bin(cmd))?;
        return Ok(2);
    };
    let me = match &s.me {
        Ok(m) => m,
        Err(e) => {
            writeln!(t.err, "fewer {cmd}: {e}")?;
            return Ok(1);
        }
    };
    let args = add_args(s.home_var.as_deref(), me);
    let line = shell_line(&s.claude_shown, &args);
    // 1. claude
    let claude = match found {
        Ok(c) => c,
        Err(why) => {
            writeln!(t.out, "{why}. When Claude Code is installed, run fewer {cmd} again (or, for fewer's MCP server alone: the command below).")?;
            t.command(false, &line)?;
            return Ok(1);
        }
    };
    // (none on PATH: the claude of an editor's Claude Code extension, which one said once)
    if let Some(editor) = s.claude_from {
        let said = format!("Claude Code's `claude` is not on PATH, so fewer uses the one that comes with the Claude Code extension in {editor}:");
        writeln!(t.out, "{}\n  {}\n", wrapped("", "", &said), tilde(claude))?;
    }
    // 2. registered already (asked first: the lines below on two fewers say that Claude Code
    // will use this one only while fewer's MCP server runs no other)
    let reg = registered(claude);
    // (Homebrew's fewer and another on PATH, as the one-line install's beside Homebrew's: which
    // one Claude Code will use, or, while fewer's MCP server runs another (said next), which one
    // this is; with Homebrew's running and the other one recorded, how to keep Homebrew's alone)
    let recorded = s.brew.as_ref().and_then(|_| recorded_other(&config::read(home)));
    let theirs = matches!(&reg, Ok(Some(said)) if !runs_me(said, me));
    if let Some(said) = others_said(me, &s.on_path, s.brew.is_some(), recorded.as_deref(), !theirs) {
        writeln!(t.out, "{}\n", wrapped("", "", &said))?;
    }
    match reg {
        Ok(Some(said)) => {
            writeln!(t.out, "Claude Code has an MCP server named fewer already (claude mcp get fewer):")?;
            t.claude_said(&said)?;
            // (another program registered, an install into another folder: said, so that Claude
            // Code does not run two versions, the release check's upgrade test)
            if !runs_me(&said, me) {
                writeln!(t.out, "It runs another fewer than this one ({}). To register this one: fewer uninstall, then fewer install.", me.display())?;
            } else {
                writeln!(t.out, "It is left as it is.")?;
            }
            let ok = again_tenx(s, o, t, me)?;
            if o.dry_run {
                writeln!(t.out, "Dry run: nothing was changed.")?;
            } else {
                slash_step(s, t, me)?;
                // (an earlier no is forgotten, as below once install's changes are made)
                if ok {
                    forget_no(home);
                    // (an update: Fewer's plugin, when Claude Code has it, brought up too)
                    if s.updating {
                        plugin_update_step(t, claude, home)?;
                    }
                }
            }
            return Ok(if ok { 0 } else { 1 });
        }
        // (fewer on: Claude Code hides fewer's own MCP server (an early version: every server) and
        // refuses to add it; an update leaves the registration as it is: Claude runs fewer's
        // commands instead, and `fewer off` shows it again. Seen on a real machine)
        Ok(None) if savers::settings_file(&s.places).ok().and_then(|f| savers::read(&f).ok()).is_some_and(|(_, now)| savers::hides_own_server(&now)) => {
            writeln!(t.out, "fewer's MCP server is left as it is: fewer keeps it off (Claude runs fewer's commands instead), and Claude Code neither shows nor adds it then (fewer off shows it again).")?;
            let ok = again_tenx(s, o, t, me)?;
            if o.dry_run {
                writeln!(t.out, "Dry run: nothing was changed.")?;
            } else {
                slash_step(s, t, me)?;
                if ok {
                    forget_no(home);
                    // (an update: Fewer's plugin, when Claude Code has it, brought up too)
                    if s.updating {
                        plugin_update_step(t, claude, home)?;
                    }
                }
            }
            return Ok(if ok { 0 } else { 1 });
        }
        Ok(None) => {}
        Err(e) => {
            writeln!(t.err, "fewer {cmd}: cannot run {}: {e}. To register fewer yourself, run:", claude.display())?;
            t.command(true, &line)?;
            return Ok(1);
        }
    }
    // 3. what will change, in three parts, before the one question that covers them (`fewer on`
    // after a no: why it makes them, then the same parts, which it makes without a question)
    let dry = if o.dry_run { " (a dry run: nothing is changed now)" } else { "" };
    if by == By::On {
        writeln!(t.out, "{}", wrapped("", "", &format!("Fewer is not in Claude Code yet, as its install was answered no: fewer on makes these changes in Claude Code{dry}:")))?;
    } else {
        writeln!(t.out, "fewer will make these changes in Claude Code{dry}:")?;
    }
    writeln!(t.out)?;
    writeln!(t.out, "  1. Register fewer's MCP server for all your projects (user scope):")?;
    t.command_under(&line)?;
    writeln!(t.out)?;
    // (and fewer's changes, before the question that covers them: they were said only after
    // the yes, the release check of 2026-11-25)
    tenx_step(s, Opts { dry_run: true, yes: o.yes, ..o }, t, me, Plan::Preview)?;
    let file = config::path(home);
    let cfg = config::read(home);
    // Claude Code's chats, saved by install itself, said here
    // with the other changes, before the one question that covers them: saved already when the
    // config turns Claude's on; none when Claude Code's folder is not known
    let saved_already = sessions::agents_on(&cfg, &mut Vec::new()).contains(&"claude");
    let saves = s.places.of("claude").is_ok() && !saved_already;
    writeln!(t.out)?;
    writeln!(t.out, "{}", chats_line(s, home, &file, saved_already, saves))?;
    writeln!(t.out)?;
    if let Ok(settings) = savers::settings_file(&s.places) {
        let commands = settings.parent().map(|d| d.join("commands")).unwrap_or_default();
        writeln!(t.out, "  4. Add fewer's slash commands to Claude Code ({}): /fewer-tokens,\n     /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory and /fewer-claude-md[-on|-off].\n     Only you run them: Claude is not told about them.", tilde(&commands))?;
        writeln!(t.out)?;
    }
    // (Fewer's plugin: `fewer on` asks in a terminal, as install does after its yes; with no one to
    // ask, the line install --yes says)
    let plugin_o = if by == By::On { Opts { yes: !t.asks, ..o } } else { o };
    // 4. the developer's yes
    if o.dry_run {
        // (and the question about Fewer's plugin, when it would be asked)
        plugin_step(plugin_o, t, claude, home, s.updating)?;
        if by == By::On {
            writeln!(t.out, "Dry run: nothing was changed. `fewer on` makes these changes; `fewer off` takes fewer back out.")?;
        } else {
            writeln!(t.out, "Dry run: nothing was changed. `fewer install` asks \"Register fewer and turn it on (the changes above)? [y/N]\" and makes them on a yes; `fewer off` takes fewer back out.")?;
        }
        return Ok(0);
    }
    if !o.yes {
        if !t.asks {
            writeln!(t.err, "fewer install: not registered: stdin is not a terminal, so no one can answer \"Register fewer and turn it on (the changes above)? [y/N]\". Run it in a terminal, add --yes, or run the command above yourself (fewer's MCP server alone).")?;
            return Ok(1);
        }
        if !t.ask("Register fewer and turn it on (the changes above)?")? {
            return said_no(s, home, t);
        }
    }
    // 5. register
    match run_claude(claude, &args) {
        Ok((said, st)) => {
            t.claude_said(&said)?;
            if !st.success() {
                writeln!(t.err, "fewer {cmd}: claude mcp add failed ({}). To register fewer yourself, run:", ended(st))?;
                t.command(true, &line)?;
                return Ok(1);
            }
            writeln!(t.out, "✓ fewer's MCP server is registered.")?;
        }
        Err(e) => {
            writeln!(t.err, "fewer {cmd}: cannot run {}: {e}. To register fewer yourself, run:", claude.display())?;
            t.command(true, &line)?;
            return Ok(1);
        }
    }
    // 6. Claude Code's chats, as said before the question: sessions on, Claude's own line on, and
    // every other agent off unless the config names it (install is for Claude Code)
    if saves {
        let mut r = config::set(home, "sessions", "on");
        if r.is_ok() && config::get(&cfg, "sessions.claude").is_some_and(|v| v != "on") {
            r = config::set(home, "sessions.claude", "on");
        }
        for (agent, _) in sessions::SETTINGS {
            let key = format!("sessions.{agent}");
            if r.is_ok() && agent != "claude" && config::get(&cfg, &key).is_none() {
                r = config::set(home, &key, "off");
            }
        }
        if let Err(e) = r {
            writeln!(t.err, "fewer {cmd}: registered, but `sessions = on` could not be written to {}: {e}", file.display())?;
            return Ok(1);
        }
        writeln!(t.out, "✓ Your Claude Code chats will be saved (sessions = on in {}).", tilde(&file))?;
    }
    // 7. fewer, its changes shown already
    if !tenx_step(s, o, t, me, Plan::Shown)? {
        return Ok(1);
    }
    slash_step(s, t, me)?;
    // (install's changes made: an earlier no is forgotten, and `fewer on` only turns fewer on again)
    forget_no(home);
    // 8. Fewer's plugin: one more question, once
    plugin_step(plugin_o, t, claude, home, s.updating)?;
    // 9. what to do next
    writeln!(t.out, "{USE_LINE}")?;
    Ok(0)
}

/// What install says to a no. Nothing changes in Claude Code. An installer's no (by_installer)
/// keeps where it put fewer in the store's config (keep_places), for `fewer update` and `fewer
/// uninstall`, and, while Fewer is not set up (not_set_up), the answer too, for `fewer on`, which
/// is the yes then, and the update; said exactly. It names `fewer install` for later, which shows
/// these changes again and makes them on a yes whatever the store holds, as Fewer's plugin names
/// it for a store with no savers.on (its /fewer-install, each version since 1.2.9). A plain
/// `fewer install` keeps nothing, and says so as before; so does a no under sudo (as root, perhaps
/// with the person's HOME: the store, and the lock config::set makes, would be root's, which the
/// person's own fewer then cannot write).
fn said_no(s: &Setup, home: &Path, t: &mut Talk) -> io::Result<i32> {
    if !by_installer(s) || s.under_sudo {
        writeln!(t.out, "Not registered. Nothing was changed.")?;
        return Ok(0);
    }
    let file = config::path(home);
    let answer = not_set_up(&config::read(home));
    match keep_places(s, home, answer) {
        Ok(()) => {
            let noted = if answer { "this answer and where it is installed" } else { "where it is installed" };
            let said = format!("Not registered: nothing was changed in Claude Code. Fewer noted {noted} in {} (for fewer update and fewer uninstall). To put Fewer into Claude Code later: fewer install", tilde(&file));
            writeln!(t.out, "{}", wrapped("", "", &said))?;
        }
        Err(e) => {
            writeln!(t.out, "Not registered: nothing was changed in Claude Code.")?;
            writeln!(t.err, "fewer install: where fewer is installed could not be noted in {}: {e}", file.display())?;
        }
    }
    Ok(0)
}

/// fewer's slash commands into Claude Code's folder (install, and again on an update: brought up
/// to this version); one there that is not fewer's is said and left alone.
fn slash_step(s: &Setup, t: &mut Talk, me: &Path) -> io::Result<()> {
    let Ok(settings) = savers::settings_file(&s.places) else { return Ok(()) };
    let dir = settings.parent().map(Path::to_path_buf).unwrap_or_default();
    let Some(me) = me.to_str() else { return Ok(()) };
    let Some(home) = s.home_var.as_deref().map(|h| h.to_str()).map_or(Some(None), |h| h.map(Some)) else { return Ok(()) };
    match savers::write_slash(&dir, home, me) {
        Ok(()) => writeln!(t.out, "✓ fewer's slash commands are in Claude Code: type /fewer in a chat (/fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory, /fewer-claude-md[-on|-off])."),
        Err(e) => writeln!(t.out, "fewer's slash commands were not added: {e}."),
    }
}

/// fewer on a second `install claude` (an update, or the same again): left as the user chose.
/// On: only what is not there yet, its agents' files brought up to this version. Turned off with
/// `fewer off`: left off. Never on: its changes shown and asked about (a terminal, or --yes).
/// Ok(false) when it could not be carried out.
fn again_tenx(s: &Setup, o: Opts, t: &mut Talk, me: &Path) -> io::Result<bool> {
    let cfg: Vec<(String, String)> = s.home.as_ref().map(|h| config::read(h)).unwrap_or_default();
    let got = |k: &str| config::get(&cfg, k).filter(|v| !v.is_empty()).map(str::to_string);
    // (by fewer's record, or by its hooks in the settings: on_already)
    let settings = savers::settings_file(&s.places).ok().and_then(|f| savers::read(&f).ok()).map(|(_, now)| now).unwrap_or(crate::json::Json::Obj(Vec::new()));
    if on_already(&cfg, &settings) {
        return tenx_step(s, o, t, me, Plan::Show);
    }
    if let Some(off) = got("savers.off") {
        // (a line an earlier version left there: none while it is off)
        if !o.dry_run && let Ok(h) = &s.home && h.join(crate::tokens::LINE).exists() {
            crate::tokens::line_off(h);
        }
        writeln!(t.out, "fewer is off, as it was turned off ({}). To turn it on: fewer on", crate::times::local_of_utc(&off))?;
        return Ok(true);
    }
    if o.dry_run {
        return tenx_step(s, o, t, me, Plan::Show);
    }
    tenx_step(s, Opts { dry_run: true, yes: o.yes, ..o }, t, me, Plan::Preview)?;
    if !o.yes {
        if !t.asks {
            writeln!(t.out, "fewer is not turned on: stdin is not a terminal, so no one can answer \"Turn fewer on (the changes above)? [y/N]\". To turn it on: fewer on")?;
            return Ok(true);
        }
        if !t.ask("Turn fewer on (the changes above)?")? {
            writeln!(t.out, "fewer is not turned on. To turn it on later: fewer on")?;
            return Ok(true);
        }
    }
    tenx_step(s, o, t, me, Plan::Shown)
}

/// Whether fewer is on already in `settings` (Claude Code's, as read), as an update and `fewer on`
/// find it, `cfg` being the store's config: by its record (savers.start, savers.lean); by its
/// read-ahead hook as 1.2.0 to 1.2.3 wrote it, with no time, which only fewer off and uninstall
/// take out; or by its own hooks there while the store says it went on and was not turned off
/// since (savers.on set, savers.off empty). Over the developer's own agent and both lean env
/// values 1.2.0 and later record nothing (both records empty), and from 1.2.4 on the hooks have
/// their time: only the hooks say fewer is on, so an update keeps the token card's start.
fn on_already(cfg: &[(String, String)], settings: &crate::json::Json) -> bool {
    let got = |k: &str| config::get(cfg, k).is_some_and(|v| !v.is_empty());
    got("savers.start") || got("savers.lean") || savers::hook_time_missing(settings) || (savers::hooked(settings) && got("savers.on") && !got("savers.off"))
}

/// Now as a UTC time the transcripts' times compare with: 2026-11-23T18:02:09.
fn now_utc() -> String {
    let (y, mo, d, h, mi, sec) = crate::times::civil(crate::times::now_ms().div_euclid(1000));
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{sec:02}")
}

/// Step 7, fewer (savers.rs): the token savers, a smaller start
/// and the lean agents, turned on by install under the yes that registers fewer (a copy of the
/// settings kept, one command to undo): shown, then
/// written in one write of Claude Code's settings.json, a copy of the file kept beside it; not
/// again when it is on already; --dry-run only shows. What fewer put there is recorded in the
/// store's config (savers.start, savers.lean), so `fewer off` (and uninstall) takes
/// back only that. Ok(false) when it could not be carried out.
fn tenx_step(s: &Setup, o: Opts, t: &mut Talk, me: &Path, plan_shown: Plan) -> io::Result<bool> {
    let (dir, file) = match savers::settings_file(&s.places) {
        Ok(f) => (f.parent().map(Path::to_path_buf).unwrap_or_default(), f),
        Err(why) => {
            writeln!(t.out, "fewer goes into Claude Code's settings, but {why}, so it is not turned on.")?;
            return Ok(true);
        }
    };
    let Some(me) = me.to_str() else {
        writeln!(t.out, "fewer is not turned on: this program's path is not UTF-8, so Claude Code's settings cannot name it.")?;
        return Ok(true);
    };
    let Some(home) = s.home_var.as_deref().map(|h| h.to_str()).map_or(Some(None), |h| h.map(Some)) else {
        writeln!(t.out, "fewer is not turned on: FEWER_HOME is not UTF-8, so Claude Code's settings cannot name it.")?;
        return Ok(true);
    };
    let (was, now) = match savers::read(&file) {
        Ok(x) => x,
        Err(e) => {
            writeln!(t.out, "fewer is not turned on: {}: {e}.", file.display())?;
            return Ok(true);
        }
    };
    // how the lean rules name fewer: by its name when PATH finds this one
    let word = agents_word(me);
    // (subagents_claude_md = on in the store's config: the agents' files give subagents and
    // workflow agents the CLAUDE.md files; read now, so that `fewer on` brings the files to it,
    // on already or not)
    let (md, mut md_notes) = s.home.as_ref().map(|h| savers::claude_md_switch(&config::text(h))).unwrap_or_default();
    // (helper_model = <model> in the store's config: fewer-worker's file names it, so helpers and
    // workflow agents run on it; none unless the line is there, never a default. Read now for the
    // same reason)
    let model = model_in_config(s);
    // (helper_window = N: fewer-flow's file, a Workflow script's agents', with Claude Code's own
    // compaction point N, and the rules naming it; fewer-worker's never. Off unless set: with no
    // line or off no fewer-flow. A value it does not take is said once with the config's other
    // notes, and the default holds)
    let window = window_in_config(s);
    let asks = asks_in_config(s);
    if let Some(Err(note)) = s.home.as_ref().ok().map(|h| savers::helper_window(&config::text(h))) {
        md_notes.push(note);
    }
    let config_file = s.home.as_ref().map(|h| tilde(&config::path(h))).unwrap_or_else(|_| "Fewer's config".into());
    // (the smaller start's tools: as the store's config says, or decided now from the person's
    // chats, written to the config unless nothing is to change yet)
    let (left, decided) = tools_for(s, &dir, o.dry_run || plan_shown == Plan::Preview);
    defer_for(s, &dir, o.dry_run || plan_shown == Plan::Preview, decided);
    // (the agents' files are this version's for the switch's other state: it changed since)
    let switched = savers::agents_there_asking(&dir, &word, !md, model.as_deref(), window, &left, asks);
    // (1.3: on by the default, over a worker's file an earlier version wrote without the CLAUDE.md
    // files, or after its `fewer off`, no line for the switch in the config: said once,
    // CLAUDE_MD_NEW, as the files are written for it now; in the update's list of changes when
    // there is one, and in a dry run, else under the done line: fresh_due)
    let fresh = claude_md_news(s, &dir, md, switched);
    let mut fresh_due = fresh;
    // (a config line meant for the switch that does not say what it seems to: said in the list of
    // changes when there is one, else under what was said; not again after install's question,
    // whose screen said it)
    let mut notes_due = plan_shown != Plan::Shown;
    // everything on a copy: the savers, the smaller start, the lean agents
    let mut after = now.clone();
    // (an update from an early version: what it turned off and this version keeps on (the add-ons), taken
    // back first at fewer's own values, and out of the record)
    // (None: the store holds no record at all; an empty one is a record of nothing)
    let lean_record = s.home.as_ref().ok().and_then(|h| config::get(&config::read(h), "savers.lean").map(str::to_string));
    let old_lean = lean_record.clone().unwrap_or_default();
    // (fewer's old autoCompactWindow line, 1.0.0 to 1.2.0: taken back while it is still fewer's,
    // before fewer's hooks are added; its claim leaves the record with the retired parts)
    let window_back = savers::take_back_window(&mut after, lean_record.as_deref());
    let (retired, kept_lean) = savers::retired_parts(&old_lean);
    // (the add-ons back: 1.1.0; the session titles back: 1.2.0)
    let add_ons_back = retired.split(',').any(|p| !matches!(p, "" | "lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE" | "lean:window"));
    let titles_back = retired.split(',').any(|p| p == "lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE");
    // (the read-ahead hook as 1.2.0 to 1.2.3 wrote it, with no time: savers::add_with_time gives
    // it, an update too)
    let hook_time = savers::hook_time_missing(&after);
    let updated = !savers::remove_lean(&mut after, &retired).is_empty() || !retired.is_empty() || window_back || hook_time;
    // (an update from a version before 1.2.0: workflows and the Artifact tool were turned off by
    // fewer; they are the developer's switches, so fewer's own values are taken back)
    let old_start = s.home.as_ref().ok().and_then(|h| config::get(&config::read(h), "savers.start").map(str::to_string)).unwrap_or_default();
    let (retired_start, kept_start) = savers::retired_start(&old_start);
    let features_back = !savers::remove_start(&mut after, &retired_start).is_empty() || !retired_start.is_empty();
    // (skills = all in the store's config, savers::SKILLS_SWITCH: no skill listed by name only,
    // and those fewer listed so taken back while still as it set them, their part of the record
    // leaving it as the retired parts' does)
    let whole = s.home.as_ref().ok().is_some_and(|h| savers::skills_whole(&config::read(h)));
    let (skills_record, kept_start) = if whole { savers::recorded_skills(&kept_start) } else { (String::new(), kept_start) };
    let _ = savers::remove_start(&mut after, &skills_record);
    let skills_back = !skills_record.is_empty();
    let retired_start = [retired_start, skills_record].into_iter().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(",");
    // (and Claude Code's own bundled skills where no chat has listed them yet: known by the
    // version of the claude found, read from where it lies, as savers::BUNDLED_SKILLS names them)
    let version = s.claude.as_ref().and_then(|c| c.as_ref().ok()).and_then(|p| crate::defaults::claude_version(p));
    let skills = if whole { Vec::new() } else { savers::start_skills_of(&dir, version.as_deref()) };
    // (a time the person set on fewer's read-ahead hook, which fewer off or uninstall kept: the
    // hook gets it back)
    let own_time = s.home.as_ref().ok().and_then(|h| config::get(&config::read(h), "savers.ahead_time").filter(|v| !v.is_empty()).map(str::to_string));
    let plan = savers::add_with_time(&mut after, home, me, own_time.as_deref()).and_then(|said| {
        let names = savers::start_plan(&after, &skills);
        let start = savers::add_start(&mut after, &names)?;
        let mut lean = savers::lean_plan(&after, home);
        lean.extend(savers::reads_plan(&after, &word));
        let lean = savers::add_lean(&mut after, &lean, home)?;
        Ok((said, names.len(), start, lean))
    });
    let (_, n_skills, start, lean) = match plan {
        Ok(p) => p,
        Err(e) => {
            writeln!(t.out, "fewer is not turned on: {}: {e}, so it is left as it is.", file.display())?;
            return Ok(true);
        }
    };
    // (settings.json unchanged: an earlier version's retired part the developer changed since,
    // such as a window set over fewer's old one, stays theirs, and fewer's claim to it leaves
    // the record all the same, as it does below)
    if after == now && !o.dry_run && plan_shown != Plan::Preview && let Ok(h) = &s.home {
        if !retired.is_empty() {
            let _ = config::set(h, "savers.lean", &kept_lean);
        }
        if !retired_start.is_empty() {
            let _ = config::set(h, "savers.start", &kept_start);
        }
    }
    // (the smaller start's tools said once, when decided, and only while fewer's lean agent is
    // Claude Code's main one: with the person's own agent they change nothing)
    let tools_due = decided && !left.is_empty() && after.get("agent").and_then(crate::json::Json::str) == Some(savers::LEAN_AGENT);
    if after == now && savers::agents_there_asking(&dir, &word, md, model.as_deref(), window, &left, asks) {
        if plan_shown == Plan::Quiet {
            writeln!(t.out, "Fewer is on already. To turn it off: fewer off")?;
        } else {
            writeln!(t.out, "fewer is on already in {}.", file.display())?;
        }
        if !o.dry_run {
            say_claude_md(t, s, md, false, false, plan_shown)?;
        }
        if notes_due {
            say_md_notes(t, &md_notes, &config_file, "  ", "  ")?;
        }
        return Ok(true);
    }
    // (on already, its agents' files from another version, for the switch's other state or for
    // another helper_model line: only they are written, no copy of a settings file that does not
    // change, the token card's start kept; release check)
    if after == now {
        if o.dry_run || plan_shown == Plan::Preview {
            if switched {
                let with = if md { "with" } else { "without" };
                writeln!(t.out, "{}", wrapped("", "", &format!("fewer is on; its agents' files would be written again for the {} line ({} unchanged): subagents and workflows would start {with} your CLAUDE.md files.", savers::CLAUDE_MD_SWITCH, file.display())))?;
            } else {
                writeln!(t.out, "fewer is on; its agents' files would be brought up to this version ({} unchanged).", file.display())?;
            }
            if fresh {
                writeln!(t.out, "{}", wrapped("  ", "  ", CLAUDE_MD_NEW))?;
            }
            if notes_due {
                say_md_notes(t, &md_notes, &config_file, "  ", "  ")?;
            }
            if tools_due {
                say_tools(t, &left, true)?;
            }
            return Ok(true);
        }
        if let Err(e) = savers::write_lean_agent_asking(&dir, &word, md, model.as_deref(), window, &left, asks) {
            writeln!(t.err, "fewer: its agents' files could not be written: {e}")?;
            return Ok(false);
        }
        if plan_shown == Plan::Quiet {
            writeln!(t.out, "✓ Fewer is on. To turn it off: fewer off")?;
        } else if switched {
            writeln!(t.out, "{}", wrapped("✓ ", "  ", &format!("fewer is on; its agents' files are written again for the {} line ({} unchanged).", savers::CLAUDE_MD_SWITCH, tilde(&file))))?;
        } else {
            writeln!(t.out, "{}", wrapped("✓ ", "  ", &format!("fewer is on; its agents' files are brought up to this version ({} unchanged): they apply to new chats.", tilde(&file))))?;
        }
        say_claude_md(t, s, md, switched, fresh, plan_shown)?;
        if notes_due {
            say_md_notes(t, &md_notes, &config_file, "  ", "  ")?;
        }
        if tools_due {
            say_tools(t, &left, false)?;
        }
        return Ok(true);
    }
    // (on already: by fewer's record, by its read-ahead hook as 1.2.0 to 1.2.3 wrote it, with no
    // time, or by its own hooks while the store says it is on (on_already): over the developer's
    // own agent and env values fewer records nothing. The token card's start is kept, and it is an
    // update)
    let was_on = hook_time || s.home.as_ref().map(|h| config::read(h)).is_ok_and(|c| on_already(&c, &now));
    // (fewer's hooks changed: this version's added, pointed at this fewer, or given their time)
    let hooks_changed = after.get("hooks") != now.get("hooks");
    // (fewer's reading commands allowed: savers::READS)
    let reads = lean.split(',').any(|p| p.starts_with("lean:allow:"));
    let reads_line = format!(
        "fewer's reading commands ({}) run without asking, as Claude Code's Read tool does: they keep your Read permission rules and stay inside the project themselves (a file outside it is left to the Read tool, which asks).",
        savers::READS.join(", ")
    );
    // (on already, from an earlier version: what this version changes, said as such; fewer's own
    // old autoCompactWindow line is not in this list: WINDOW_BACK says it once it is out)
    let updating = was_on && (updated || reads || features_back || skills_back || hooks_changed);
    if updating && !matches!(plan_shown, Plan::Shown | Plan::Quiet) {
        if add_ons_back || features_back || titles_back || reads || skills_back || n_skills > 0 {
            writeln!(t.out, "{}", wrapped("", "", &format!("fewer is on; this version changes it in {} (a copy of the file is kept first) and in its agents' files:", tilde(&file))))?;
        } else if o.dry_run || plan_shown == Plan::Preview {
            // (nothing this list names, fewer's old line alone: a dry run, and install's screen
            // before its question, still say that the file changes)
            writeln!(t.out, "{}", wrapped("", "", &format!("fewer is on; this version brings it up to date in {} (a copy of the file is kept first) and in its agents' files.", tilde(&file))))?;
        }
        if add_ons_back {
            writeln!(t.out, "{}", wrapped("  - ", "    ", "Your add-ons (MCP servers) and claude.ai's connectors work again, as they do without fewer; only fewer's own MCP server stays off (Claude runs fewer's commands instead)."))?;
            writeln!(t.out, "{}", wrapped("  - ", "    ", "Claude changes files with Claude Code's own Edit and Write tools, so rewind (Esc Esc) and your permission rules work as usual."))?;
        }
        if features_back || titles_back {
            writeln!(t.out, "{}", wrapped("  - ", "    ", "Claude Code's features are as you have them again: workflows, subagents, skills, plan mode, Claude's questions, the to-do list, Artifacts and the AI-written chat titles. fewer makes the agents it starts lean."))?;
        }
        if reads {
            writeln!(t.out, "{}", wrapped("  - ", "    ", &reads_line))?;
        }
        // (the skills this update lists by name only, and those taken back by skills = all)
        if n_skills > 0 {
            let n = if n_skills == 1 { "1 skill".to_string() } else { format!("{n_skills} skills") };
            writeln!(t.out, "{}", wrapped("  - ", "    ", &format!("{n} listed by name only (each still works; skills = all in fewer's config keeps them whole).")))?;
        }
        if skills_back {
            writeln!(t.out, "{}", wrapped("  - ", "    ", "The skills fewer listed by name only are whole again (skills = all in fewer's config); those you set yourself stay as you set them."))?;
        }
        if tools_due {
            writeln!(t.out, "{}", wrapped("  - ", "    ", &tools_part(&left, true)))?;
        }
        // (under a head line only: else the done line says it)
        if fresh && (add_ons_back || features_back || titles_back || reads || skills_back || n_skills > 0 || o.dry_run || plan_shown == Plan::Preview) {
            writeln!(t.out, "{}", wrapped("  - ", "    ", CLAUDE_MD_NEW))?;
            fresh_due = false;
        }
    } else if !matches!(plan_shown, Plan::Shown | Plan::Quiet) {
    // (numbered as the second part of install's screen; alone for `fewer on`)
    let numbered = plan_shown == Plan::Preview;
    let (head, rest, b1, b2) = if numbered { ("  2. ", "     ", "       - ", "         ") } else { ("", "", "  - ", "    ") };
    // (no settings.json yet: made, nothing to copy)
    let change = if was.is_some() { format!("it changes {} (a copy of the file is kept first)", tilde(&file)) } else { format!("it makes {} (there is none yet)", tilde(&file)) };
    let what = format!("86% fewer tokens in our tests, with the same answers: {change} and writes fewer's agents' files in {}:", tilde(&dir.join("agents")));
    writeln!(t.out, "{}", wrapped(head, rest, &if numbered { format!("Turn fewer on, {what}") } else { format!("fewer on turns it on, {what}") }))?;
    let bullet = |t: &mut Talk, text: &str| writeln!(t.out, "{}", wrapped(b1, b2, text));
    if lean.split(',').any(|r| r == "lean:agent") {
        // (how to give them the CLAUDE.md files, or that they have them: savers::CLAUDE_MD_SWITCH,
        // set by its command; the rule that carries the CLAUDE.md rules into each job either way)
        let started = if md {
            format!("they start without your add-ons, to keep each step small, but with your CLAUDE.md files, as Claude Code's own helpers do ({} off starts them without, which makes each step smaller), and fewer's rules tell Claude to put the CLAUDE.md rules they must keep into the job it writes for them", savers::CLAUDE_MD_COMMAND)
        } else {
            format!("they start without your CLAUDE.md files and add-ons, to keep each step small (the job Claude writes for them is all they get, and fewer's rules tell Claude to put the CLAUDE.md rules they must keep into it; to give them your CLAUDE.md files too: {} on)", savers::CLAUDE_MD_COMMAND)
        };
        bullet(t, &format!("Claude works through fewer's lean agent ({}): short rules that keep the safety rules, few steps, and Claude Code's tools and features as you have them (workflows, subagents, skills, plan mode, your add-ons). The agents it starts in workflows and subagents are lean: {started}. Every file change goes through Edit and Write, so rewind (Esc Esc) and your permission rules work as usual.", tilde(&savers::lean_agent_file(&dir))))?;
    } else {
        let theirs = after.get("agent").and_then(crate::json::Json::str).unwrap_or("?").to_string();
        bullet(t, &format!("Your own agent ({theirs}) stays Claude Code's main agent, so the lean start is not used (the savings need it): to use it, take \"agent\" out of {} and run fewer on.", tilde(&file)))?;
    }
    for n in &md_notes {
        bullet(t, &format!("{config_file}: {n}."))?;
    }
    notes_due = false;
    bullet(t, "Long output of commands that succeed comes back short (all of it saved); new and compacted chats start with fewer's card.")?;
    // (with the developer's own agent, fewer's own server stays on too: savers::lean_plan)
    let add_ons = if lean.split(',').any(|r| r == "lean:deny-own") {
        "; fewer's own MCP server off (Claude runs fewer's commands instead; your other add-ons stay as they are)"
    } else {
        ""
    };
    let skills_part = if n_skills > 0 { format!("{} skills listed by name only (each still works)", n_skills) } else { String::new() };
    let tools = if tools_due { tools_part(&left, false) } else { String::new() };
    let start_parts: Vec<String> = [skills_part, tools, add_ons.trim_start_matches("; ").to_string()].into_iter().filter(|p| !p.is_empty()).collect();
    let start_line = if start_parts.is_empty() { String::new() } else { format!("{}; ", start_parts.join("; ")) };
    bullet(t, &format!("A smaller start: {start_line}no note of the tokens left after each step, and the note on commit lines moved into the Bash tool's own text (the lines are still written). Your Claude Code switches stay as you set them."))?;
    if reads {
        bullet(t, &reads_line)?;
    }
    bullet(t, "Settings you set yourself stay as they are; fewer off takes all of this back out.")?;
    }
    if notes_due && (plan_shown == Plan::Preview || o.dry_run) {
        say_md_notes(t, &md_notes, &config_file, "  ", "  ")?;
    }
    if plan_shown == Plan::Preview {
        return Ok(true);
    }
    if o.dry_run {
        writeln!(t.out, "Dry run: nothing was changed. fewer on turns it on; fewer off turns it off.")?;
        return Ok(true);
    }
    // (what fewer makes itself, no settings.json or agents/ before: taken away again by fewer off,
    // not left as "{}" and an empty folder, the release check)
    let made_file = was.is_none();
    let made_agents = !dir.join("agents").exists();
    if let Err(e) = savers::write_lean_agent_asking(&dir, &word, md, model.as_deref(), window, &left, asks) {
        writeln!(t.err, "fewer: not turned on: {e}")?;
        return Ok(false);
    }
    match savers::write(&file, was.as_deref(), &after) {
        Ok(copy) => {
            if let Ok(h) = &s.home {
                // (the moment fewer went on, the token card's split: kept when it was on
                // already, an update's write must not move it, the release check's upgrade test)
                if !was_on {
                    let _ = config::set(h, "savers.on", &now_utc());
                    // (on again: the token card counts from now, with no end)
                    let _ = config::set(h, "savers.off", "");
                    // (and the line above the prompt is counted again at the next start)
                    crate::tokens::line_due(h);
                }
                if made_file {
                    let _ = config::set(h, "savers.made", "settings.json");
                }
                if made_agents {
                    let _ = config::set(h, "savers.made_agents", "agents");
                }
                // (the person's time given back: the record has done its part)
                if own_time.is_some() {
                    let _ = config::set(h, "savers.ahead_time", "");
                }
                for (key, rec) in [("savers.start", &start), ("savers.lean", &lean)] {
                    let mut old = config::get(&config::read(h), key).unwrap_or("").to_string();
                    // (an earlier version's retired parts, taken back above, leave the record)
                    if key == "savers.lean" && !retired.is_empty() {
                        old = kept_lean.clone();
                    }
                    if key == "savers.start" && !retired_start.is_empty() {
                        old = kept_start.clone();
                    }
                    let merged = match (old.is_empty(), rec.is_empty()) {
                        (_, true) => old,
                        (true, false) => rec.clone(),
                        (false, false) => format!("{old},{rec}"),
                    };
                    let _ = config::set(h, key, &merged);
                }
            }
            let copy = copy.map(|c| format!(" (a copy of the file before this change: {})", tilde(&c))).unwrap_or_default();
            if plan_shown == Plan::Quiet {
                writeln!(t.out, "✓ Fewer is on. To turn it off: fewer off")?;
            } else {
                let done = if updating { "fewer is brought up to this version" } else { "fewer is on" };
                writeln!(t.out, "{}", wrapped("✓ ", "  ", &format!("{done}{copy}: new Claude Code chats get all of it; older chats you reopen get its shorter outputs and read-ahead.")))?;
                // (`fewer on` alone: what next; install says it after)
                if plan_shown == Plan::Show {
                    writeln!(t.out, "  fewer tokens shows the tokens saved; fewer off turns it off.")?;
                }
            }
            say_claude_md(t, s, md, switched, fresh_due, plan_shown)?;
            if notes_due {
                say_md_notes(t, &md_notes, &config_file, "  ", "  ")?;
            }
            // (fewer's old window line is out now: written above)
            if window_back {
                say_window_back(t)?;
            }
            // (install's screen said it before its question)
            if tools_due && plan_shown != Plan::Shown {
                say_tools(t, &left, false)?;
            }
            Ok(true)
        }
        Err(e) => {
            let _ = savers::remove_lean_agent(&dir);
            writeln!(t.err, "fewer: not turned on: {}: {e}", file.display())?;
            Ok(false)
        }
    }
}

/// How tenx_step shows its plan: `Show` the list first (the `fewer on` command, a dry run), `Shown`
/// (the list was shown before the question that covers it: the result only), `Preview` (the
/// list alone, nothing changed: before that question).
#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Show,
    Shown,
    Preview,
    Quiet,
}

/// What fewer put in Claude Code's settings, taken out on a copy: (the file, its bytes as
/// read, the settings after, what was taken out, whether fewer's own old autoCompactWindow
/// line is among it: WINDOW_BACK once it is written); None when nothing of it is there.
type TakeBack = (PathBuf, Option<Vec<u8>>, crate::json::Json, Vec<String>, bool);

fn take_back_plan(s: &Setup) -> Option<TakeBack> {
    let record = s.home.as_ref().map(|h| config::get(&config::read(h), "savers.start").unwrap_or("").to_string()).unwrap_or_default();
    // (None: the store holds no record at all; an empty one is a record of nothing)
    let lean_record = s.home.as_ref().ok().and_then(|h| config::get(&config::read(h), "savers.lean").map(str::to_string));
    let lean = lean_record.clone().unwrap_or_default();
    let (file, (was, now)) = savers::settings_file(&s.places).and_then(|f| savers::read(&f).map(|r| (f, r))).ok()?;
    let mut after = now;
    // (fewer's old autoCompactWindow line, by the record as the store holds it, while fewer's
    // hooks are still there)
    let window_out = savers::take_back_window(&mut after, lean_record.as_deref());
    // (fewer's marks in the file, but no record of it in the store: the store removed, another
    // FEWER_HOME, a settings.json from another machine. What fewer writes is taken out at its own
    // values, so that the add-ons are not left off and Claude Code not pointed at a removed agent)
    let (record, lean) = if record.is_empty() && lean.is_empty() && savers::marked(&after) {
        let word = s.me.as_ref().ok().and_then(|m| m.to_str()).map(|m| savers::command_word(m, std::env::var_os("PATH").as_deref())).unwrap_or_else(|| "fewer".into());
        savers::full_records(&word)
    } else {
        (record, lean)
    };
    let mut said = savers::remove(&mut after);
    said.extend(savers::remove_start(&mut after, &record));
    said.extend(savers::remove_lean(&mut after, &lean));
    // (message threads turned off by `fewer threads off`: the line goes out with fewer, by the
    // store's record of it; one the person wrote themselves stays)
    if s.home.as_ref().is_ok_and(|h| threads_set(h))
        && threads_off_in(&after)
        && let Ok(without) = with_threads(&after, false)
    {
        after = without;
        said.push(format!("message threads back on ({THREADS_VAR}=0 out of env)"));
    }
    if window_out {
        said.push(format!("{} removed", savers::WINDOW_KEY));
    }
    (!said.is_empty()).then_some((file, was, after, said, window_out))
}

/// Whether nothing is left in Claude Code's settings: no key, or only the empty
/// `enabledPlugins` and `extraKnownMarketplaces` Claude Code leaves once it took a plugin and its
/// marketplace out (2.1.332), as uninstall has it take out Fewer's.
fn settings_empty(settings: &crate::json::Json) -> bool {
    settings.obj().is_some_and(|f| f.iter().all(|(k, v)| matches!(k.as_str(), "enabledPlugins" | "extraKnownMarketplaces") && v.obj().is_some_and(<[_]>::is_empty)))
}

/// Claude Code's settings once it took out what fewer added of its plugin (`parts`), as 2.1.332
/// does: the plugin's line in `enabledPlugins`, the marketplace's in `extraKnownMarketplaces`
/// (each key left, empty).
fn without_fewers_plugin(settings: &crate::json::Json, parts: &[&str]) -> crate::json::Json {
    let mut s = settings.clone();
    for (part, key, name) in [("plugin", "enabledPlugins", PLUGIN), ("marketplace", "extraKnownMarketplaces", MARKETPLACE)] {
        if parts.contains(&part)
            && let Some(mut v) = s.get(key).cloned()
        {
            v.remove(name);
            s.set(key, v);
        }
    }
    s
}

/// Take fewer back as planned: the record cleared, fewer's agents' files removed, the
/// settings written (a copy kept). The copy's path, or why it failed.
fn take_back(s: &Setup, (file, was, after, said, _): &TakeBack) -> Result<Option<PathBuf>, String> {
    let made = s.home.as_ref().map(|h| config::read(h)).unwrap_or_default();
    let made_file = config::get(&made, "savers.made") == Some("settings.json") || config::get(&made, THREADS_MADE) == Some("settings.json");
    let made_agents = config::get(&made, "savers.made_agents") == Some("agents");
    if let Ok(h) = &s.home {
        // (the line `fewer threads off` wrote goes out with the rest: take_back_plan; its records
        // only where there are any, so that a store without them is left as it is)
        if config::get(&made, THREADS_SET).is_some() || config::get(&made, THREADS_MADE).is_some() {
            let _ = config::set(h, THREADS_SET, "");
            let _ = config::set(h, THREADS_MADE, "");
        }
        // (the period fewer was on, kept for the token card: each period on counts, when it
        // was turned off and on again)
        let cfg = config::read(h);
        let now = now_utc();
        if let Some(on) = config::get(&cfg, "savers.on").filter(|v| !v.is_empty())
            && config::get(&cfg, "savers.off").unwrap_or("").is_empty()
        {
            let was = config::get(&cfg, "savers.periods").unwrap_or("");
            let _ = config::set(h, "savers.periods", &format!("{was}{}{on}..{now}", if was.is_empty() { "" } else { "," }));
        }
        let _ = config::set(h, "savers.off", &now);
        let _ = config::set(h, "savers.start", "");
        let _ = config::set(h, "savers.lean", "");
        let _ = config::set(h, "savers.made", "");
        let _ = config::set(h, "savers.made_agents", "");
        // (the smaller start's tools decided again from the chats when fewer is turned on again:
        // the person may have used one while it was off)
        let _ = config::set(h, savers::TOOLS_LEFT_OUT, "");
        if config::get(&config::read(h), savers::DEFER_LINE).is_some() {
            let _ = config::set(h, savers::DEFER_LINE, "");
        }
        // (no line above the prompt while fewer is off or out: Fewer's plugin draws none)
        crate::tokens::line_off(h);
        // (a time the person set on fewer's read-ahead hook goes out with the hook: kept, for fewer
        // on and install to give back)
        if let Some(t) = was.as_deref().and_then(|b| crate::json::parse(b).ok()).and_then(|j| savers::own_time(&j)) {
            let _ = config::set(h, "savers.ahead_time", &t);
        }
    }
    if let Ok(d) = &s.places.claude {
        savers::remove_lean_agent(d);
        if made_agents {
            // (only when empty: a file of the developer's keeps it)
            let _ = std::fs::remove_dir(d.join("agents"));
        }
    }
    // (nothing of fewer in settings.json, only the agents' files: the file is not written)
    if said.is_empty() {
        return Ok(None);
    }
    // (a settings.json fewer made, nothing left in it: removed, no copy of fewer's own settings)
    if made_file && settings_empty(after) {
        return std::fs::remove_file(file).map(|_| None).map_err(|e| e.to_string());
    }
    savers::write(file, was.as_deref(), after)
}

const TENX_HELP: &str = "\
fewer on | off [--dry-run] - fewer in Claude Code

  fewer on       turn it on (install does it by itself); when it is on, it says so.
                 After a no to the one-line install or install.sh (not run with sudo),
                 while Fewer is not set up (never on, or uninstalled), it is the yes: it
                 makes install's changes first (fewer's MCP server, your chats saved, the
                 slash commands), listed as install lists them
  fewer off      turn it off: what fewer put in Claude Code's settings.json comes out,
                 and its agents' files; a copy of the file is kept first (one of each
                 different file)
  --dry-run      show what would change; change nothing

Settings (environment): FEWER_CLAUDE_DIR (Claude Code's folder, holding settings.json, default
~/.claude) and FEWER_HOME (the memory store, which records what fewer put there, default
~/.fewer).

Subagents, workflows and helpers start with your CLAUDE.md files, as Claude Code's own helpers
do; fewer claude-md off starts them without, which makes each step smaller (the line claude_md =
off in the store's config, default ~/.fewer/config; written by hand, fewer on writes the agents'
files for it; fewer claude-md on, or no line, is the default). Either way, fewer's rules tell
Claude to put the CLAUDE.md rules each agent must keep into its job.";

/// `fewer on | off [--dry-run]`.
pub fn cmd_tenx(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    if words.iter().any(|w| w == "-h" || w == "--help") {
        println!("{TENX_HELP}");
        return 0;
    }
    let dry_run = words.iter().any(|w| w == "--dry-run");
    let rest: Vec<&str> = words.iter().map(String::as_str).filter(|w| *w != "--dry-run").collect();
    let s = Setup::from_env();
    match rest.as_slice() {
        [] => with_terminal(|t| tenx_status(&s, t)),
        // (fewer install was answered no: `fewer on` is the yes, and makes install's changes first,
        // shown as install shows them; then the Fewer map's line, as install ends)
        ["on"] if s.home.as_ref().is_ok_and(|h| answered_no(&config::read(h))) => {
            let o = Opts { dry_run, yes: true, ..Opts::default() };
            let code = with_terminal(|t| install_as(&s, o, t, By::On));
            if let Some(line) = map_line(&s, o, code, MAP_WAIT) {
                let _ = writeln!(io::stdout(), "{line}");
            }
            code
        }
        ["on"] => with_terminal(|t| {
            let me = match &s.me {
                Ok(m) => m.clone(),
                Err(e) => {
                    writeln!(t.err, "fewer on: {e}")?;
                    return Ok(1);
                }
            };
            // (one line when done: it was asked for by name; the list of changes with --dry-run)
            let plan = if dry_run { Plan::Show } else { Plan::Quiet };
            Ok(if tenx_step(&s, Opts { dry_run, yes: true, ..Opts::default() }, t, &me, plan)? { 0 } else { 1 })
        }),
        ["off"] => with_terminal(|t| tenx_off(&s, dry_run, t)),
        _ => {
            eprintln!("usage: fewer on | off [--dry-run]");
            2
        }
    }
}

/// Whether fewer is on: something of it in Claude Code's settings.json, or its lean agent's file.
fn is_on(s: &Setup) -> bool {
    take_back_plan(s).is_some() || s.places.claude.as_ref().is_ok_and(|d| savers::lean_agent_file(d).exists())
}

/// How fewer's agents' files name fewer in their rules (`me`: this program): by its name when
/// PATH finds this one, else its path. `fewer on` and `fewer claude-md` write them alike.
fn agents_word(me: &str) -> String {
    savers::command_word(me, std::env::var_os("PATH").as_deref())
}

/// Whether fewer is on, and where.
fn tenx_status(s: &Setup, t: &mut Talk) -> io::Result<i32> {
    let Ok(file) = savers::settings_file(&s.places) else {
        writeln!(t.out, "fewer: Claude Code's folder is not known (FEWER_CLAUDE_DIR), so it cannot be said.")?;
        return Ok(1);
    };
    let on = is_on(s);
    let since = s.home.as_ref().ok().and_then(|h| config::get(&config::read(h), "savers.on").map(str::to_string)).filter(|v| !v.is_empty());
    if on {
        let since = since.map(|v| format!(" since {}", crate::times::local_of_utc(&v))).unwrap_or_default();
        writeln!(t.out, "fewer is on in {}{since}. To turn it off: fewer off", file.display())?;
    } else {
        writeln!(t.out, "fewer is off. To turn it on: fewer on")?;
    }
    Ok(0)
}

/// `fewer off`: the one command that takes fewer back (no question: it was asked
/// for by name).
fn tenx_off(s: &Setup, dry_run: bool, t: &mut Talk) -> io::Result<i32> {
    let plan = take_back_plan(s);
    let agents = s.places.claude.as_ref().is_ok_and(|d| savers::lean_agent_file(d).exists() || savers::workflow_agent_file(d).exists() || savers::worker_agent_file(d).exists() || savers::flow_agent_file(d).exists());
    let Some(plan) = plan.or_else(|| {
        // only the agents' files are left: take them out alone
        agents.then(|| savers::settings_file(&s.places).ok().and_then(|f| savers::read(&f).ok().map(|(was, now)| (f, was, now, Vec::new(), false)))).flatten()
    }) else {
        // (a line an earlier version left there: none while it is off)
        if !dry_run && let Ok(h) = &s.home && h.join(crate::tokens::LINE).exists() {
            crate::tokens::line_off(h);
        }
        writeln!(t.out, "fewer is off already.")?;
        return Ok(0);
    };
    // (what it takes out: listed for --dry-run only; done, one line: it was asked for by name)
    if dry_run && plan.3.is_empty() {
        // (nothing of it in settings.json: the file is left as it is, or not made)
        writeln!(t.out, "{}", wrapped("", "", &format!("fewer off takes out fewer's agents' files (nothing of fewer is in {}):", tilde(&plan.0))))?;
        writeln!(t.out, "  fewer's agents' files.")?;
    } else if dry_run {
        writeln!(t.out, "{}", wrapped("", "", &format!("fewer off takes fewer out of {} (a copy of the file is kept first):", tilde(&plan.0))))?;
        writeln!(t.out, "{}", wrapped("  ", "  ", &format!("{}, and fewer's agents' files.", plan.3.join(", "))))?;
    }
    if dry_run {
        writeln!(t.out, "Dry run: nothing was changed.")?;
        return Ok(0);
    }
    match take_back(s, &plan) {
        // (a copy of the file is still kept first; the line only says what the user needs)
        Ok(_copy) => {
            // (the token card counts fewer's replies until now)
            if let Ok(h) = &s.home {
                let _ = config::set(h, "savers.off", &now_utc());
            }
            writeln!(t.out, "✓ Fewer is off. To turn it on: fewer on")?;
            writeln!(t.out, "{}", wrapped("  ", "  ", OFF_CHATS))?;
            if plan.4 {
                say_window_back(t)?;
            }
            Ok(0)
        }
        Err(e) => {
            writeln!(t.err, "fewer off: {}: {e}", plan.0.display())?;
            Ok(1)
        }
    }
}

/// `fewer claude-md [on|off]` (GitHub issue #1; 1.3): savers::CLAUDE_MD_SWITCH said, or set on
/// or off (claude_md). The words in any case, as the config reads the switch's value (`ON` is
/// on). A wrong word: the usage, exit 2.
pub fn cmd_claude_md(args: Vec<OsString>) -> i32 {
    claude_md_words(args, "fewer claude-md", &[])
}

/// `fewer subagents claude-md [on|off]`, the command's name from 1.2.13 to 1.2.x: the same as
/// `fewer claude-md [on|off]` (cmd_claude_md), its words after `claude-md`.
pub fn cmd_subagents(args: Vec<OsString>) -> i32 {
    claude_md_words(args, "fewer subagents", &["claude-md"])
}

/// The words after `cmd` (`lead`: those that name the switch in the old form), as cmd_claude_md
/// reads them; then claude_md_step.
fn claude_md_words(args: Vec<OsString>, cmd: &str, lead: &[&str]) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let lower: Vec<&str> = lower.iter().map(String::as_str).collect();
    // (the old form with no word: its usage, as 1.2.x answered it)
    if lower.is_empty() && !lead.is_empty() {
        eprintln!("{CLAUDE_MD_HELP}");
        return 2;
    }
    if matches!(lower.as_slice(), ["-h" | "--help"]) {
        println!("{CLAUDE_MD_HELP}");
        return 0;
    }
    let unknown = || {
        eprintln!("{cmd}: unknown arguments '{}'\n{CLAUDE_MD_HELP}", words.join(" "));
        2
    };
    let Some(rest) = lower.strip_prefix(lead) else { return unknown() };
    let set = match rest {
        ["-h" | "--help"] => {
            println!("{CLAUDE_MD_HELP}");
            return 0;
        }
        [] => None,
        ["on"] => Some(true),
        ["off"] => Some(false),
        _ => return unknown(),
    };
    let s = Setup::from_env();
    with_terminal(|t| claude_md_step(&s, set, t))
}

/// What `fewer claude-md [on|off]` does. On or off (`set`): CLAUDE_MD_SWITCH set through
/// config::set (its first line set, later ones taken out, every other line of the store's config
/// kept byte for byte) and OLD_CLAUDE_MD_SWITCH's lines taken out (config::remove_lines), so one
/// line says it; then, with fewer on, its agents' files written for it at once as `fewer
/// on` writes them (write_agents_for), and one line on when it applies (claude_md_later): open
/// chats included, as each helper reads the config as it starts and an open chat's next subagent
/// reads the agents' files again; with fewer off, the line alone: `fewer helper` and `fewer
/// workflow` follow it at once (ondemand.rs reads the config), a chat's subagents and workflows
/// when fewer is turned on. No word: which it is, and how to change it (the command, and its
/// slash command in a chat). Either way, the config's lines meant for it that do not say what
/// they seem to (savers::claude_md_switch's notes).
fn claude_md_step(s: &Setup, set: Option<bool>, t: &mut Talk) -> io::Result<i32> {
    let home = match &s.home {
        Ok(h) => h,
        Err(e) => {
            writeln!(t.err, "fewer claude-md: {e}")?;
            return Ok(1);
        }
    };
    let file = config::path(home);
    if let Some(on) = set
        && let Err(e) = config::set(home, savers::CLAUDE_MD_SWITCH, if on { "on" } else { "off" }).and_then(|_| config::remove_lines(home, savers::OLD_CLAUDE_MD_SWITCH, &|_| true))
    {
        writeln!(t.err, "fewer claude-md: cannot write {}: {e}", file.display())?;
        return Ok(1);
    }
    let text = config::text(home);
    let (md, notes) = savers::claude_md_switch(&text);
    let config_file = tilde(&file);
    let (with, other) = if md { ("with", "off") } else { ("without", "on") };
    let fewer_on = is_on(s);
    if set.is_some() {
        if fewer_on && let Err(e) = write_agents_for(s, md, &tools_in_config(s)) {
            let said = format!("fewer claude-md: {} is {} in {config_file}, but fewer's agents' files could not be written: {e}", savers::CLAUDE_MD_SWITCH, if md { "on" } else { "off" });
            writeln!(t.err, "{}", wrapped("", "", &said))?;
            return Ok(1);
        }
        let done = if fewer_on {
            claude_md_later(md).to_string()
        } else {
            format!("fewer helper and fewer workflow start {with} your CLAUDE.md files from now on; Fewer is off, so a chat's subagents and workflows start {with} them once it is turned on (fewer on).")
        };
        writeln!(t.out, "{}", wrapped("✓ ", "  ", &done))?;
        say_md_notes(t, &notes, &config_file, "  ", "  ")?;
        return Ok(0);
    }
    // (no word: which it is, whether by the default or by the person's line (the old name's,
    // when no claude_md line is there), and how to change it)
    let (name, at) = match savers::claude_md_line(&text) {
        None => (savers::CLAUDE_MD_SWITCH.to_string(), " (the default)".to_string()),
        Some(k) if k == savers::OLD_CLAUDE_MD_SWITCH => (format!("{k} (claude_md's old name)"), format!(" in {config_file}")),
        Some(k) => (k.to_string(), format!(" in {config_file}")),
    };
    let state = if md {
        format!("{name} is on{at}: subagents, workflows and helpers start with your CLAUDE.md files, as Claude Code's own helpers do.")
    } else {
        format!("{name} is off{at}: subagents, workflows and helpers start without your CLAUDE.md files, and fewer's rules tell Claude to put the CLAUDE.md rules each one must keep into its job.")
    };
    writeln!(t.out, "{}", wrapped("", "", &state))?;
    say_md_notes(t, &notes, &config_file, "", "  ")?;
    if !fewer_on {
        writeln!(t.out, "{}", wrapped("", "", "Fewer is off: fewer helper and fewer workflow follow it now, a chat's subagents and workflows once Fewer is turned on (fewer on)."))?;
    } else if agents_for(s, !md, &tools_in_config(s)) || (md && savers::settings_file(&s.places).is_ok_and(|f| savers::worker_without_claude_md(f.parent().unwrap_or(Path::new(""))))) {
        // (the line changed by hand since the agents' files were written, or on by the default
        // over a worker's file an earlier version wrote without the files: fewer on follows it)
        writeln!(t.out, "Fewer's agents' files were written with it {other}: fewer on writes them again.")?;
    }
    writeln!(t.out, "To turn it {other}: {} {other} (in a chat: /fewer-claude-md-{other})", savers::CLAUDE_MD_COMMAND)?;
    Ok(0)
}

/// Fewer's own /clear (1.2.17), on by default (the founder's yes, 2026-12-04): `autoclear = off`
/// in the store's config turns it off. Fewer's Claude Code plugin (plugin/hooks/fewer.mjs, its
/// AUTO_AT) reads it: once a chat re-reads AUTOCLEAR_AT tokens a reply, the person's next message
/// goes to a fresh chat, the handoff carrying over where they were.
const AUTOCLEAR: &str = "autoclear";
const AUTOCLEAR_AT: &str = "80K";

/// `fewer autoclear`'s help and usage (cmd_autoclear).
const AUTOCLEAR_HELP: &str = "\
usage: fewer autoclear [on|off]
  autoclear       whether Fewer starts a fresh chat for you once a chat grows long
  autoclear on    once a chat re-reads 80K tokens a reply, your next message goes to a fresh
                  chat, with where you were carried over (the default; Fewer's plugin does it)
  autoclear off   long chats stay as they are: /clear when you start your next task
Every reply of a chat reads the whole chat again, so a long chat costs the most. Left in the chat:
a short reply (under 4 words, such as \"yes\"), a slash command, a message with a picture or an
@file, and one sent while Claude works. While a command or a workflow the chat started in the
background still runs, the message goes to a fresh chat too, told of each task still running,
which reports there when it ends; while a helper or a monitor runs it stays (`busy = off` in the
config keeps it in the chat until all the work has ended). Fewer keeps
the chat before word for word: its history and search tools find anything in it. It needs Fewer's
plugin in Claude Code (/plugin marketplace add hazemdawahi/fewer, then /plugin install
fewer@fewer). It sets autoclear in the store's config (FEWER_HOME's, default ~/.fewer/config).";

/// `fewer autoclear [on|off]`.
pub fn cmd_autoclear(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().to_ascii_lowercase()).collect();
    let set = match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["-h" | "--help"] => {
            println!("{AUTOCLEAR_HELP}");
            return 0;
        }
        [] => None,
        ["on"] => Some(true),
        ["off"] => Some(false),
        _ => {
            eprintln!("fewer autoclear: unknown arguments '{}'\n{AUTOCLEAR_HELP}", words.join(" "));
            return 2;
        }
    };
    let s = Setup::from_env();
    with_terminal(|t| autoclear_step(&s, set, t))
}

/// Whether Fewer's own /clear is on: unless the store's config turns it off (its first autoclear
/// line, a # note after the word left out, as the plugin reads it).
fn autoclear_on(text: &str) -> bool {
    !config::get(&crate::store::read_settings(text), AUTOCLEAR).is_some_and(|v| v.split('#').next().unwrap_or_default().trim().eq_ignore_ascii_case("off"))
}

/// What `fewer autoclear [on|off]` does: AUTOCLEAR set through config::set (its first line set,
/// later ones taken out, every other line kept), then one line on what it does; with it on, what
/// it still needs (Fewer's plugin in Claude Code, Fewer on). No word: which it is, and how to
/// change it.
fn autoclear_step(s: &Setup, set: Option<bool>, t: &mut Talk) -> io::Result<i32> {
    let home = match &s.home {
        Ok(h) => h,
        Err(e) => {
            writeln!(t.err, "fewer autoclear: {e}")?;
            return Ok(1);
        }
    };
    let file = config::path(home);
    if let Some(on) = set
        && let Err(e) = config::set(home, AUTOCLEAR, if on { "on" } else { "off" })
    {
        writeln!(t.err, "fewer autoclear: cannot write {}: {e}", file.display())?;
        return Ok(1);
    }
    let text = config::text(home);
    let on = autoclear_on(&text);
    let what_on = format!("once a chat re-reads {AUTOCLEAR_AT} tokens a reply, your next message goes to a fresh chat, with where you were carried over");
    let what_off = "/clear when you start your next task, and Fewer carries over where you were";
    let line = match (set, on) {
        (Some(_), true) => format!("Fewer clears long chats itself: {what_on}."),
        (Some(_), false) => format!("Fewer leaves long chats as they are: {what_off}."),
        (None, true) => {
            let at = if config::get(&crate::store::read_settings(&text), AUTOCLEAR).is_some() { format!(" in {}", tilde(&file)) } else { " (the default)".to_string() };
            format!("{AUTOCLEAR} is on{at}: {what_on}.")
        }
        (None, false) => format!("{AUTOCLEAR} is off in {}: long chats stay as they are; {what_off}.", tilde(&file)),
    };
    let (mark, rest) = if set.is_some() { ("✓ ", "  ") } else { ("", "") };
    writeln!(t.out, "{}", wrapped(mark, rest, &line))?;
    if on {
        let claude_dir = savers::settings_file(&s.places).ok().and_then(|f| f.parent().map(Path::to_path_buf));
        if !crate::tokens::plugin_installed(claude_dir.as_deref()) {
            writeln!(t.out, "{}", wrapped("", "", &format!("Fewer's plugin does it, and it is not in Claude Code yet: in a chat, {PLUGIN_BY_HAND}.")))?;
        }
        if !is_on(s) {
            writeln!(t.out, "Fewer is off: it starts once Fewer is on (fewer on).")?;
        }
    }
    if set.is_none() {
        let other = if on { "off" } else { "on" };
        writeln!(t.out, "To turn it {other}: fewer autoclear {other}")?;
    }
    Ok(0)
}

/// Claude Code's message threads (1.3; opt-in, the founder's decision of 2026-12-07): the line in
/// its settings' `env` that turns them off, and the store's records that `fewer threads off`
/// wrote that line (THREADS_SET: when) and made the settings file for it (THREADS_MADE). fewer
/// never writes the line by itself, and takes it out again (fewer threads on, fewer off,
/// uninstall) only where the record says fewer wrote it, or the person asks by name.
const THREADS_VAR: &str = "CLAUDE_CODE_TETHER_LIVE";
const THREADS_SET: &str = "threads.set";
const THREADS_MADE: &str = "threads.made";

/// `fewer threads`'s help and usage (cmd_threads).
const THREADS_HELP: &str = "\
usage: fewer threads [on|off]
  threads         whether Claude Code's message threads are on, as its settings say
  threads off     turn them off: CLAUDE_CODE_TETHER_LIVE=0 goes into the env part of Claude
                  Code's settings.json (a copy of the file is kept), for chats started after
  threads on      take that line out again (Claude Code's default)
With message threads on, Claude Code sends only a chat's newest message after its first request,
and Anthropic's API then refuses to leave old tool outputs out of a long chat. With them off every
request carries the whole chat, so Fewer's elephant memory can ask the API to leave a long
helper's old outputs out of what Claude reads: fewer tokens, about the same dollars in our tests.
Fewer never sets this by itself. fewer off and fewer uninstall take the line out only when
fewer threads off put it there; a line you wrote yourself stays. Settings (environment):
FEWER_CLAUDE_DIR (Claude Code's folder, holding settings.json, default ~/.claude).";

/// `fewer threads [on|off]`.
pub fn cmd_threads(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().to_ascii_lowercase()).collect();
    let set = match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["-h" | "--help"] => {
            println!("{THREADS_HELP}");
            return 0;
        }
        [] => None,
        ["on"] => Some(true),
        ["off"] => Some(false),
        _ => {
            eprintln!("fewer threads: unknown arguments '{}'\n{THREADS_HELP}", words.join(" "));
            return 2;
        }
    };
    let s = Setup::from_env();
    with_terminal(|t| threads_step(&s, set, t))
}

/// Whether `settings` turn Claude Code's message threads off: THREADS_VAR is "0" in their `env`.
fn threads_off_in(settings: &crate::json::Json) -> bool {
    settings.get("env").and_then(|e| e.get(THREADS_VAR)).and_then(crate::json::Json::str) == Some("0")
}

/// Whether the store records that `fewer threads off` wrote the line.
fn threads_set(home: &Path) -> bool {
    config::get(&config::read(home), THREADS_SET).is_some_and(|v| !v.is_empty())
}

/// `settings` with message threads turned off (`off`: THREADS_VAR = "0" in `env`, which is made
/// when there is none) or the line taken out (an `env` left empty goes with it). Why not, when
/// the settings or their `env` are not an object: the file is then left as it is.
fn with_threads(settings: &crate::json::Json, off: bool) -> Result<crate::json::Json, String> {
    use crate::json::Json;
    let mut after = settings.clone();
    let Json::Obj(top) = &mut after else { return Err("it is not a JSON object, so it is left as it is".into()) };
    match top.iter().position(|(k, _)| k == "env") {
        None if off => top.push(("env".into(), Json::Obj(vec![(THREADS_VAR.into(), Json::Str("0".into()))]))),
        None => {}
        Some(i) => {
            let Json::Obj(env) = &mut top[i].1 else { return Err("its env is not an object, so it is left as it is".into()) };
            env.retain(|(k, _)| k != THREADS_VAR);
            if off {
                env.push((THREADS_VAR.into(), Json::Str("0".into())));
            }
            let empty = env.is_empty();
            if empty {
                top.remove(i);
            }
        }
    }
    Ok(after)
}

/// What `fewer threads [on|off]` does. off: the line written into Claude Code's settings (a copy
/// of the file kept, as with every change of fewer's to it) and the store's record that fewer
/// wrote it; on: the line taken out, whoever wrote it (the person asks by name), and the record
/// cleared; no word: which it is and who set it. What is so already is left: nothing written,
/// and a line fewer did not write is not recorded as fewer's.
fn threads_step(s: &Setup, set: Option<bool>, t: &mut Talk) -> io::Result<i32> {
    let read = savers::settings_file(&s.places).and_then(|f| savers::read(&f).map(|r| (f.clone(), r)).map_err(|e| format!("{}: {e}", f.display())));
    let (file, (was, now)) = match read {
        Ok(r) => r,
        Err(e) => {
            writeln!(t.err, "fewer threads: {e}")?;
            return Ok(1);
        }
    };
    let off = threads_off_in(&now);
    let mine = s.home.as_ref().is_ok_and(|h| threads_set(h));
    let line = format!("{THREADS_VAR}=0");
    let Some(on) = set else {
        let text = if off {
            let who = if mine { "fewer threads off put it there" } else { "you wrote it yourself" };
            format!("Message threads are off: {line} in {} ({who}). Every request carries the whole chat, so Fewer's elephant memory can leave a long helper's old outputs out of what Claude reads.", tilde(&file))
        } else {
            "Message threads are on (Claude Code's default): after a chat's first request Claude Code sends only the newest message.".to_string()
        };
        writeln!(t.out, "{}", wrapped("", "", &text))?;
        let other = if off { "on" } else { "off" };
        writeln!(t.out, "To turn them {other}: fewer threads {other}")?;
        return Ok(0);
    };
    if on != off {
        // (so already; a record of a line the person has since taken out themselves is dropped)
        if !off && mine && let Ok(h) = &s.home {
            let _ = config::set(h, THREADS_SET, "");
            let _ = config::set(h, THREADS_MADE, "");
        }
        let text = if off { format!("Message threads are off already: {line} is in {}.", tilde(&file)) } else { "Message threads are on already (Claude Code's default).".to_string() };
        writeln!(t.out, "{}", wrapped("", "", &text))?;
        return Ok(0);
    }
    // (a settings file fewer made for this line alone, empty again: removed, not left as "{}")
    let made = s.home.as_ref().is_ok_and(|h| config::get(&config::read(h), THREADS_MADE).is_some_and(|v| !v.is_empty()));
    let wrote = with_threads(&now, !on).and_then(|after| {
        if on && made && settings_empty(&after) { std::fs::remove_file(&file).map(|_| None).map_err(|e| e.to_string()) } else { savers::write(&file, was.as_deref(), &after) }
    });
    let copy = match wrote {
        Ok(c) => c,
        Err(e) => {
            writeln!(t.err, "fewer threads: {}: {e}", file.display())?;
            return Ok(1);
        }
    };
    if let Ok(h) = &s.home {
        let _ = config::set(h, THREADS_SET, &if on { String::new() } else { now_utc() });
        let _ = config::set(h, THREADS_MADE, if !on && was.is_none() { "settings.json" } else { "" });
    }
    let kept = copy.map(|c| format!(" (a copy of the file before this change: {})", tilde(&c))).unwrap_or_default();
    let text = if on {
        format!("Message threads are on again (Claude Code's default): {line} is out of {}{kept}.", tilde(&file))
    } else {
        format!("Message threads are off: {line} is in the env part of {}{kept}. Every request now carries the whole chat, so Fewer's elephant memory can leave a long helper's old outputs out of what Claude reads.", tilde(&file))
    };
    writeln!(t.out, "{}", wrapped("✓ ", "  ", &text))?;
    writeln!(t.out, "  It counts for chats you start from now on.")?;
    if !on {
        writeln!(t.out, "To turn them back on: fewer threads on")?;
    }
    Ok(0)
}

/// Fewer's agents' files written for CLAUDE_MD_SWITCH (`md`), the worker's model as the store's
/// config names it (model_in_config) and the tools left out (`left`) as `fewer on` writes them
/// (tenx_step): in Claude Code's folder, naming fewer as agents_word does; left as they are when
/// they are so already.
fn write_agents_for(s: &Setup, md: bool, left: &[String]) -> Result<(), String> {
    let dir = savers::settings_file(&s.places)?.parent().map(Path::to_path_buf).unwrap_or_default();
    let me = s.me.clone()?;
    let word = agents_word(me.to_str().ok_or("this program's path is not UTF-8, so the agents' files cannot name it")?);
    let (model, window, asks) = (model_in_config(s), window_in_config(s), asks_in_config(s));
    if savers::agents_there_asking(&dir, &word, md, model.as_deref(), window, left, asks) {
        return Ok(());
    }
    savers::write_lean_agent_asking(&dir, &word, md, model.as_deref(), window, left, asks)
}

/// Whether fewer's agents' files are there as this version writes them for CLAUDE_MD_SWITCH `md`,
/// the worker's model as the store's config names it (model_in_config) and the tools left out
/// (`left`).
fn agents_for(s: &Setup, md: bool, left: &[String]) -> bool {
    agents_asking(s, md, left, asks_in_config(s))
}

/// agents_for with the output switches as `asks` says (savers::Asks), not as the config does.
fn agents_asking(s: &Setup, md: bool, left: &[String], asks: savers::Asks) -> bool {
    let (Ok(settings), Ok(me)) = (savers::settings_file(&s.places), &s.me) else { return false };
    let (model, window) = (model_in_config(s), window_in_config(s));
    me.to_str().is_some_and(|me| savers::agents_there_asking(settings.parent().unwrap_or(Path::new("")), &agents_word(me), md, model.as_deref(), window, left, asks))
}

/// agents_for as `fewer tools` asks it: the files as they are with the output switches as they
/// were when they were written, whichever way that was, so that it tells of its own decision
/// alone (a switch's line changed since counts from the next `fewer on`, as the README says).
fn agents_for_tools(s: &Setup, md: bool, left: &[String]) -> bool {
    [false, true].into_iter().flat_map(|one_message| [false, true].map(|one_copy| savers::Asks { one_message, one_copy })).any(|asks| agents_asking(s, md, left, asks))
}

/// What the store's config says of the output switches (savers::ONE_MESSAGE_SWITCH and
/// savers::ONE_COPY_SWITCH, savers::Asks): the sentences the main chat's rules get. None on when the config
/// says nothing, or when the store is not known.
fn asks_in_config(s: &Setup) -> savers::Asks {
    s.home.as_ref().ok().map(|h| savers::Asks::of(&config::text(h))).unwrap_or_default()
}

/// The model the store's config names for fewer's helpers and workflow agents
/// (savers::HELPER_MODEL_SWITCH, as savers::worker_model takes it): fewer-worker's `model:` line.
/// None when the config names none, which is the default, or when the store is not known.
fn model_in_config(s: &Setup) -> Option<String> {
    s.home.as_ref().ok().and_then(|h| savers::worker_model(&config::text(h)))
}

/// What the store's config says of a Workflow script's agents' compaction point
/// (savers::HELPER_WINDOW_SWITCH, as savers::helper_window takes it): fewer-flow's file and its
/// `autoCompactWindow:` line. Fewer's default (none) when the config says nothing,
/// when its value is refused (tenx_step says so), or when the store is not known.
fn window_in_config(s: &Setup) -> savers::Window {
    s.home.as_ref().ok().and_then(|h| savers::helper_window(&config::text(h)).ok()).unwrap_or_default()
}

/// The tools the store's config leaves out (savers::tools_left_out), none when it is not decided
/// yet: what the agents' files have when fewer on has not decided since 1.2.16.
fn tools_in_config(s: &Setup) -> Vec<String> {
    s.home.as_ref().ok().and_then(|h| savers::tools_left_out(&config::text(h))).unwrap_or_default()
}

/// The tools fewer's lean agent leaves out (savers::RARE_TOOLS, the smaller start): as the
/// store's config says, or, when it says none yet, those the person's chats of the last
/// TOOLS_DAYS days in Claude Code's folder (`dir`) never called, written to the config (`none`
/// when there are none) unless `dry`. And whether they were decided now (then they are said).
fn tools_for(s: &Setup, dir: &Path, dry: bool) -> (Vec<String>, bool) {
    let Ok(h) = &s.home else { return (Vec::new(), false) };
    if let Some(left) = savers::tools_left_out(&config::text(h)) {
        return (left, false);
    }
    let days = std::time::Duration::from_secs(savers::TOOLS_DAYS * 86_400);
    let since = std::time::SystemTime::now().checked_sub(days).unwrap_or(std::time::UNIX_EPOCH);
    let (chats, used) = savers::tools_used(dir, since);
    let left = savers::tools_to_leave_out(chats, &used);
    if !dry {
        let _ = config::set(h, savers::TOOLS_LEFT_OUT, &if left.is_empty() { "none".to_string() } else { left.join(", ") });
    }
    (left, true)
}

/// The tools Fewer's plugin may send by name only (savers::DEFER_TOOLS, with `defer_tools = on`):
/// where the store's config has no savers::DEFER_LINE yet, those the person's chats of the last
/// TOOLS_DAYS days in Claude Code's folder (`dir`) never called, written to it unless `dry`; only
/// when the smaller start's tools were decided now too (`decided`: a first install, fewer on after
/// fewer off) or the switch is on, so a config is changed by nothing else. Said nowhere: the
/// plugin reads it only while the switch is on.
fn defer_for(s: &Setup, dir: &Path, dry: bool, decided: bool) {
    let Ok(h) = &s.home else { return };
    let settings = config::read(h);
    let switch_on = config::get(&settings, "defer_tools").is_some_and(|v| v.split('#').next().unwrap_or_default().trim().eq_ignore_ascii_case("on"));
    if dry || !(decided || switch_on) || config::get(&settings, savers::DEFER_LINE).is_some_and(|v| !v.trim().is_empty()) {
        return;
    }
    let days = std::time::Duration::from_secs(savers::TOOLS_DAYS * 86_400);
    let since = std::time::SystemTime::now().checked_sub(days).unwrap_or(std::time::UNIX_EPOCH);
    let (_, used) = savers::calls_since(dir, since, &savers::DEFER_TOOLS);
    let _ = config::set(h, savers::DEFER_LINE, &savers::tools_to_defer(&used));
}

/// Names as a person reads them: "A", "A and B", "A, B and C".
fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The tools left out (`left`), said in a list of what fewer changes (`alone`: as a line of its
/// own, else as a part of install's "A smaller start" line).
fn tools_part(left: &[String], alone: bool) -> String {
    let them = if left.len() == 1 { "it" } else { "them" };
    let what = format!("{} left out, as your chats of the last {} days never used {them} (fewer tools lists {them}; {TOOLS_ALL} brings {them} back)", tools_count(left), savers::TOOLS_DAYS);
    if alone { format!("A smaller start: {what}.") } else { what }
}

/// The tools left out as a count: "1 of Claude Code's tools", "12 of Claude Code's tools".
fn tools_count(left: &[String]) -> String {
    format!("{} of Claude Code's tools", left.len())
}

/// The command that brings every tool back.
const TOOLS_ALL: &str = "fewer tools all";

/// The line that says which tools fewer leaves out of Claude's start (`left`), and how to bring
/// them back (`would`: nothing is changed yet).
fn say_tools(t: &mut Talk, left: &[String], would: bool) -> io::Result<()> {
    let (verb, from) = if would { ("would leave", "") } else { ("leaves", " from the next new chat") };
    let them = if left.len() == 1 { "it" } else { "them" };
    let line = format!(
        "A smaller start: fewer {verb} {} out of Claude's start{from}, as your chats of the last {} days never used {them} (about {} tokens less each step; more where Claude Code loads every tool in full). To see {them}: fewer tools; to bring {them} back: {TOOLS_ALL}",
        tools_count(left),
        savers::TOOLS_DAYS,
        crate::tokens::human(savers::tools_tokens(left))
    );
    writeln!(t.out, "{}", wrapped("  ", "  ", &line))
}

/// `fewer tools [all|lean]` (the smaller start's tools, 1.2.16): which of Claude Code's tools
/// fewer's lean agent leaves out and why, or the switch set: `all` keeps every tool, `lean` leaves
/// out again those the person's chats never used, decided again now. Words in any case; a wrong
/// one: the usage, exit 2.
pub fn cmd_tools(args: Vec<OsString>) -> i32 {
    let words: Vec<String> = args.iter().map(|a| a.to_string_lossy().to_ascii_lowercase()).collect();
    let all = match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["-h" | "--help"] => {
            println!("{TOOLS_HELP}");
            return 0;
        }
        [] => None,
        ["all"] => Some(true),
        ["lean"] => Some(false),
        _ => {
            eprintln!("fewer tools: unknown arguments '{}'\n{TOOLS_HELP}", words.join(" "));
            return 2;
        }
    };
    let s = Setup::from_env();
    with_terminal(|t| tools_step(&s, all, t))
}

/// What `fewer tools [all|lean]` does. `all` or `lean`: savers::TOOLS_SWITCH set through
/// config::set and the list decided again (TOOLS_LEFT_OUT), then, with fewer on, its agents'
/// files written for it at once; with fewer off, it applies once fewer is turned on. No word:
/// which tools are left out (or would be, not decided yet), and how to change it.
fn tools_step(s: &Setup, all: Option<bool>, t: &mut Talk) -> io::Result<i32> {
    let (home, dir) = match (&s.home, savers::settings_file(&s.places)) {
        (Ok(h), Ok(f)) => (h, f.parent().map(Path::to_path_buf).unwrap_or_default()),
        (Err(e), _) => {
            writeln!(t.err, "fewer tools: {e}")?;
            return Ok(1);
        }
        (_, Err(e)) => {
            writeln!(t.err, "fewer tools: {e}")?;
            return Ok(1);
        }
    };
    if let Some(all) = all
        && let Err(e) = config::set(home, savers::TOOLS_SWITCH, if all { "all" } else { "lean" }).and_then(|_| config::set(home, savers::TOOLS_LEFT_OUT, ""))
    {
        writeln!(t.err, "fewer tools: cannot write {}: {e}", config::path(home).display())?;
        return Ok(1);
    }
    let (left, _) = tools_for(s, &dir, all.is_none());
    let fewer_on = is_on(s);
    // (the agents' files written again by this version: over an earlier version's worker file
    // with the switch on by the default, CLAUDE_MD_NEW is said here, once (CLAUDE_MD_SAID), as
    // `fewer on` would)
    let md = savers::claude_md_on(&config::text(home));
    let news = all.is_some() && fewer_on && claude_md_news(s, &dir, md, agents_for(s, !md, &left));
    if all.is_some() && fewer_on && let Err(e) = write_agents_for(s, md, &left) {
        writeln!(t.err, "{}", wrapped("", "", &format!("fewer tools: the switch is set in {}, but fewer's agents' files could not be written: {e}", tilde(&config::path(home)))))?;
        return Ok(1);
    }
    let when = if fewer_on { "from the next new chat" } else { "once fewer is on (fewer on)" };
    let line = match (all, left.is_empty()) {
        (Some(true), _) => format!("✓ fewer leaves none of Claude Code's tools out of Claude's start {when}. To leave out again the ones your chats never use: fewer tools lean"),
        (_, true) => {
            let waiting: Vec<String> = savers::RARE_TOOLS.iter().filter(|t| t.history).map(|t| t.name.to_string()).collect();
            let workflow = if waiting.is_empty() { String::new() } else { format!(" ({} are kept until your chats of those days are {})", and_list(&waiting), savers::TOOLS_HISTORY) };
            let switch_all = savers::tools_left_out(&config::text(home)).is_some() && config::get(&config::read(home), savers::TOOLS_SWITCH).is_some_and(|v| v.split('#').next().unwrap_or_default().trim().eq_ignore_ascii_case("all"));
            if switch_all {
                format!("fewer leaves none of Claude Code's tools out of Claude's start (tools = all in {}). To leave out the ones your chats never use: fewer tools lean", tilde(&config::path(home)))
            } else {
                let mark = if all.is_some() { "✓ " } else { "" };
                format!("{mark}fewer leaves none of Claude Code's tools out of Claude's start: your chats of the last {} days used each one it would leave out{workflow}.", savers::TOOLS_DAYS)
            }
        }
        (_, false) => {
            let them = if left.len() == 1 { "it" } else { "them" };
            let (mark, verb) = if all.is_some() { ("✓ ", format!("leaves {} out of Claude's start {when}", and_list(&left))) } else { ("", format!("leaves {} out of Claude's start", and_list(&left))) };
            format!("{mark}fewer {verb}: your chats of the last {} days never used {them} (about {} tokens less each step). To bring {them} back: {TOOLS_ALL}", savers::TOOLS_DAYS, crate::tokens::human(savers::tools_tokens(&left)))
        }
    };
    writeln!(t.out, "{}", wrapped("", "", &line))?;
    if news {
        writeln!(t.out, "{}", wrapped("  ", "  ", CLAUDE_MD_NEW))?;
    }
    if all.is_some() && fewer_on {
        claude_md_told(s, md);
    }
    if all.is_none() && !fewer_on {
        writeln!(t.out, "Fewer is off: this applies once it is on (fewer on).")?;
    } else if all.is_none() && !agents_for_tools(s, savers::claude_md_on(&config::text(home)), &left) {
        writeln!(t.out, "Fewer's agents' files were written before this was decided: fewer on writes them again.")?;
    }
    Ok(0)
}

/// `uninstall claude`, after its options: the exit status (0 removed, or nothing to remove,
/// or the developer said no; 1 not done; 2 in development no FEWER_CLAUDE_BIN).
pub fn uninstall(s: &Setup, o: Opts, t: &mut Talk) -> io::Result<i32> {
    // (in development: claude only from FEWER_CLAUDE_BIN)
    let Some(found) = &s.claude else {
        writeln!(t.err, "{}", no_claude_bin("uninstall"))?;
        return Ok(2);
    };
    let args = remove_args();
    let line = shell_line(&s.claude_shown, &args);
    let cfg = s.home.as_ref().map(|h| config::read(h)).unwrap_or_default();
    // (what fewer added of its plugin, by its record: none for an install before it was offered)
    let parts = plugin_added(&cfg);
    // (fewer install was answered no and Fewer was not set up since, so fewer registered no MCP
    // server: with nothing of it in Claude Code's settings and no plugin it added, nothing of
    // fewer is in Claude Code but an MCP server named fewer added by hand, which claude finds)
    let after_no = answered_no(&cfg) && parts.is_empty() && take_back_plan(s).is_none();
    // (claude not found: fewer is still taken out of settings.json, which needs no claude, and
    // the exit status says the MCP server was not: a program removed after a run that left Claude
    // Code wired to it broke every hook, the release check of 2026-11-25)
    let mut not_found = None;
    let claude = match found {
        Ok(c) => Some(c),
        // (after a no: said with what the installer put in, uninstall_after_no)
        Err(why) if after_no => {
            not_found = Some(why.split(": install Claude Code first").next().unwrap_or(why));
            None
        }
        Err(why) => {
            // (not "install Claude Code first", as install says it)
            let why = why.split(": install Claude Code first").next().unwrap_or(why);
            writeln!(t.out, "{why}, so fewer's MCP server cannot be taken out of Claude Code now. When Claude Code is there, run:")?;
            t.command(false, &line)?;
            // (and what fewer added of its plugin, its record kept)
            for a in plugin_back_args(&parts) {
                t.command(false, &shell_line(&s.claude_shown, &a))?;
            }
            None
        }
    };
    let there = match claude {
        None => false,
        Some(c) => match registered(c) {
            Ok(Some(said)) => {
                writeln!(t.out, "Claude Code has an MCP server named fewer (claude mcp get fewer):")?;
                t.claude_said(&said)?;
                true
            }
            Ok(None) => false,
            Err(e) => {
                writeln!(t.err, "fewer uninstall: cannot run {}: {e}. To remove fewer's MCP server yourself, run:", c.display())?;
                t.command(true, &line)?;
                return Ok(1);
            }
        },
    };
    // (fewer on: Claude Code shows no MCP server, fewer's own too, so it is looked for again
    // once fewer is out. Seen on a real machine)
    let hidden = !there && claude.is_some() && savers::settings_file(&s.places).ok().and_then(|f| savers::read(&f).ok()).is_some_and(|(_, now)| savers::hides_own_server(&now));
    // fewer in Claude Code's settings.json and its agents' files, when any of it is there
    let savers = take_back_plan(s);
    // (Fewer's plugin, which fewer added: taken back with claude)
    let parts = if claude.is_some() { parts } else { Vec::new() };
    if !there && savers.is_none() && parts.is_empty() {
        // (after a no: the programs and the PATH line, asked about as Claude Code's part is)
        if after_no {
            return uninstall_after_no(o, &cfg, not_found, &line, t);
        }
        // (Claude Code not found, and no fewer settings in its settings: nothing of fewer runs; 3 says
        // the MCP server may still be registered, so that install.sh can remove the programs)
        if claude.is_none() {
            return Ok(3);
        }
        writeln!(t.out, "Claude Code has no MCP server named fewer and no fewer settings: nothing to remove.")?;
        return Ok(0);
    }
    if there {
        writeln!(t.out, "Claude Code, user scope: remove the MCP server fewer")?;
        writeln!(t.out, "The command:")?;
        t.command(false, &line)?;
    } else if hidden {
        writeln!(t.out, "Claude Code, user scope: remove the MCP server fewer once fewer is out (Claude Code shows no MCP server while it is on)")?;
        writeln!(t.out, "The command:")?;
        t.command(false, &line)?;
    }
    if let Some((file, _, _, said, _)) = &savers {
        // (a settings.json fewer made, nothing else in it: removed, no copy)
        let made = s.home.as_ref().is_ok_and(|h| config::get(&config::read(h), "savers.made") == Some("settings.json"));
        // (nothing else once Claude Code took out what fewer added of its plugin, too)
        let gone = made && savers::settings_file(&s.places).ok().and_then(|f| take_back_plan(s).filter(|p| p.0 == f)).is_some_and(|p| settings_empty(&without_fewers_plugin(&p.2, &parts)));
        let copy = if gone { "the file goes, as fewer made it and nothing else is in it" } else { "a copy of the file is kept next to it" };
        writeln!(t.out, "Claude Code's settings ({}): take out fewer ({}) and its agents' files; {copy}.", file.display(), said.join(", "))?;
    }
    if !parts.is_empty() {
        writeln!(t.out, "Claude Code's plugins: take out {}, which fewer added. The command{}:", plugin_parts_said(&parts), if parts.len() > 1 { "s" } else { "" })?;
        for a in plugin_back_args(&parts) {
            t.command(false, &shell_line(&s.claude_shown, &a))?;
        }
    }
    if o.dry_run {
        writeln!(t.out, "Dry run: nothing was changed.")?;
        return Ok(0);
    }
    // (a no, or no one to ask: exit 1, so that a script never removes the programs while Claude
    // Code still runs them)
    if !o.yes {
        if !t.asks {
            writeln!(t.err, "fewer uninstall: not removed: stdin is not a terminal, so no one can answer \"Remove it? [y/N]\". Run it in a terminal, or add --yes.")?;
            return Ok(1);
        }
        if !t.ask("Remove it?")? {
            writeln!(t.out, "Not removed. Nothing was changed.")?;
            return Ok(1);
        }
    }
    if let (true, Some(c)) = (there, claude) {
        match run_claude(c, &args) {
            Ok((said, st)) => {
                t.claude_said(&said)?;
                if !st.success() {
                    writeln!(t.err, "fewer uninstall: claude mcp remove failed ({}). To remove fewer's MCP server yourself, run:", ended(st))?;
                    t.command(true, &line)?;
                    return Ok(1);
                }
            }
            Err(e) => {
                writeln!(t.err, "fewer uninstall: cannot run {}: {e}. To remove fewer's MCP server yourself, run:", c.display())?;
                t.command(true, &line)?;
                return Ok(1);
            }
        }
    }
    // (Fewer's plugin, only what fewer added, before fewer's own settings: Claude Code takes its
    // lines for it out of the settings, and fewer's part is then planned on the file as Claude
    // Code left it, so a file fewer made goes whole)
    let mut savers = savers;
    if let (false, Some(c)) = (parts.is_empty(), claude) {
        plugin_back(c, &parts, &s.home, t)?;
        savers = take_back_plan(s);
    }
    // (fewer taken out of Claude Code's settings: a chat begun with it keeps its rules, said last)
    let mut took = false;
    if let Some(plan) = &savers {
        took = true;
        match take_back(s, plan) {
            Ok(Some(copy)) => writeln!(t.out, "fewer is out of {} (a copy of the file before this change: {}).", plan.0.display(), copy.display())?,
            Ok(None) => writeln!(t.out, "fewer is out of {}.", plan.0.display())?,
            Err(e) => {
                writeln!(t.err, "fewer uninstall: fewer could not be taken out of {}: {e}", plan.0.display())?;
                return Ok(1);
            }
        }
        if plan.4 {
            say_window_back(t)?;
        }
    }
    // (the MCP server fewer hid: looked for again now that fewer is out)
    if let (true, Some(c)) = (hidden, claude) {
        match registered(c) {
            Ok(Some(_)) => match run_claude(c, &args) {
                Ok((said, st)) => {
                    t.claude_said(&said)?;
                    if !st.success() {
                        writeln!(t.err, "fewer uninstall: claude mcp remove failed ({}). To remove fewer's MCP server yourself, run:", ended(st))?;
                        t.command(true, &line)?;
                        return Ok(1);
                    }
                }
                Err(e) => {
                    writeln!(t.err, "fewer uninstall: cannot run {}: {e}. To remove fewer's MCP server yourself, run:", c.display())?;
                    t.command(true, &line)?;
                    return Ok(1);
                }
            },
            Ok(None) => writeln!(t.out, "Claude Code has no MCP server named fewer: nothing more to remove.")?,
            Err(e) => {
                writeln!(t.err, "fewer uninstall: cannot run {}: {e}. To remove fewer's MCP server yourself, run:", c.display())?;
                t.command(true, &line)?;
                return Ok(1);
            }
        }
    }
    if let Ok(settings) = savers::settings_file(&s.places)
        && let Some(d) = settings.parent()
        && savers::remove_slash(d)
    {
        writeln!(t.out, "fewer's slash commands are out of {}.", tilde(&d.join("commands")))?;
    }
    // (an install after an uninstall is a first install: fewer turned on again, not "off, as
    // it was turned off", and the plugin's question asked again; its periods stay for the token
    // card)
    if let Ok(h) = &s.home {
        let _ = config::set(h, "savers.on", "");
        let _ = config::set(h, "savers.off", "");
        if config::get(&config::read(h), PLUGIN_ANSWER).is_some() {
            let _ = config::set(h, PLUGIN_ANSWER, "");
        }
    }
    if claude.is_none() {
        // (the command to run later was given above, once)
        if took {
            writeln!(t.out, "{}", wrapped("", "", GONE_CHATS))?;
        }
        return Ok(3);
    }
    writeln!(t.out, "Removed from Claude Code.")?;
    if took {
        writeln!(t.out, "{}", wrapped("", "", GONE_CHATS))?;
    }
    Ok(0)
}

/// Uninstall after a no to install's question (answered_no), nothing of fewer in Claude Code's
/// settings and no plugin it added: that said, and with claude found, no MCP server named fewer
/// either. Claude not found (`not_found`: why), one added by hand cannot be looked for: the
/// command that removes it (`line`) is said for later, as uninstall says it after a yes, and the
/// exit status is 3. Then what remove_the_rest takes away (rest_said), asked about as Claude
/// Code's part is after a yes: "Remove it? [y/N]", --yes, nothing removed with no one to ask
/// (exit 1), a dry run listing it. The exit status, as uninstall's (0 or 3: remove_the_rest goes
/// on). With none of it left, nothing is asked here: remove_the_rest has only the store to ask
/// about.
fn uninstall_after_no(o: Opts, cfg: &[(String, String)], not_found: Option<&str>, line: &[u8], t: &mut Talk) -> io::Result<i32> {
    let go = match not_found {
        None => {
            writeln!(t.out, "{}", wrapped("", "", "Fewer's install was answered no, so it put nothing in Claude Code, and Claude Code has no MCP server named fewer: nothing to take out of it."))?;
            0
        }
        Some(why) => {
            writeln!(t.out, "{}", wrapped("", "", &format!("Fewer's install was answered no, so it put nothing in Claude Code. {why}: if you added fewer's MCP server yourself, run this when Claude Code is there:")))?;
            t.command(false, line)?;
            3
        }
    };
    let Some(rest) = rest_said(cfg) else { return Ok(go) };
    writeln!(t.out, "{}", wrapped("", "", &format!("What Fewer's installer put in: remove {rest}.")))?;
    if o.dry_run {
        writeln!(t.out, "Dry run: nothing was changed.")?;
        return Ok(go);
    }
    if !o.yes {
        if !t.asks {
            writeln!(t.err, "fewer uninstall: not removed: stdin is not a terminal, so no one can answer \"Remove it? [y/N]\". Run it in a terminal, or add --yes.")?;
            return Ok(1);
        }
        if !t.ask("Remove it?")? {
            writeln!(t.out, "Not removed. Nothing was changed.")?;
            return Ok(1);
        }
    }
    Ok(go)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// The text with its wrapped lines joined: each line end, and the spaces around it, one space.
    fn flat(s: &str) -> String {
        s.split('\n').map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
    }

    /// The stand-in for claude (tests/data/claude-stub): no test runs the real claude.
    const STUB: &str = include_str!("../tests/data/claude-stub");

    /// The program that would be registered (never run by the stub).
    const ME: &str = "/opt/fewer/bin/fewer";

    /// A fresh folder for a test, inside this crate's target folder.
    fn tmpdir(name: &str) -> PathBuf {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join("test-tmp").join(format!("{}-install-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// A test's folder with the stub (named claude, in stub/) and a store folder (home/): the
    /// folder, and the setup that uses them.
    fn setup(name: &str) -> (PathBuf, Setup) {
        let d = tmpdir(name);
        fs::create_dir_all(d.join("stub")).unwrap();
        let stub = d.join("stub").join("claude");
        fs::write(&stub, STUB).unwrap();
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
        #[cfg(windows)]
        let stub = windows_stub(&stub);
        let home = d.join("home");
        let s = Setup {
            claude: Some(Ok(stub)),
            claude_from: None,
            claude_shown: "claude".into(),
            me: Ok(PathBuf::from(ME)),
            home: Ok(home.clone()),
            home_var: Some(home.into_os_string()),
            places: places(&[("FEWER_CLAUDE_DIR", d.join("claude").to_str().unwrap())]),
            given: Vec::new(),
            updating: false,
            under_sudo: false,
            brew: None,
            on_path: Vec::new(),
        };
        (d, s)
    }

    /// Windows: the stub (a POSIX sh script) run by Git for Windows' sh, through a claude.cmd
    /// beside it (its own name written with `/`, so it finds its folder as on Mac and Linux).
    #[cfg(windows)]
    fn windows_stub(script: &Path) -> PathBuf {
        let sh = [r"C:\Program Files\Git\bin\sh.exe", r"C:\Program Files\Git\usr\bin\sh.exe"].iter().map(PathBuf::from).find(|p| p.is_file()).expect("Git for Windows' sh.exe, to run the claude stub");
        let cmd = script.with_extension("cmd");
        fs::write(&cmd, format!("@\"{}\" \"{}\" %*\r\n@exit /b %ERRORLEVEL%\r\n", sh.display(), script.display().to_string().replace('\\', "/"))).unwrap();
        cmd
    }

    /// The store's path as a hook's command in settings.json holds it: as it is (Windows: with
    /// / in double quotes, which JSON writes \").
    fn hook_home(p: &Path) -> String {
        if cfg!(windows) { format!("\\\"{}\\\"", p.display().to_string().replace('\\', "/")) } else { p.display().to_string() }
    }

    /// A path below `base` as the screens show it (`tilde`), `rel`'s parts joined the system's
    /// way.
    fn shown(base: &Path, rel: &str) -> String {
        tilde(&rel.split('/').fold(base.to_path_buf(), |p, c| p.join(c)))
    }

    /// The agents' places from these settings (the folders are never read by install).
    fn places(settings: &[(&str, &str)]) -> Places {
        Places::with(&|k| settings.iter().find(|(a, _)| *a == k).map(|(_, v)| OsString::from(v)))
    }

    /// The stub's calls, each as its arguments.
    fn calls(d: &Path) -> Vec<Vec<String>> {
        let b = fs::read(d.join("stub").join("calls")).unwrap_or_default();
        b.split(|&c| c == 0x1e).filter(|c| !c.is_empty()).map(|c| c.split(|&x| x == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect()).collect()
    }

    fn get_call() -> Vec<String> {
        vec!["mcp".into(), "get".into(), "fewer".into()]
    }

    fn add_call(home: &Path) -> Vec<String> {
        let h = format!("FEWER_HOME={}", home.display());
        ["mcp", "add", "--scope", "user", "fewer", "-e", &h, "--", ME, "mcp"].iter().map(|a| a.to_string()).collect()
    }

    /// A call of Claude Code's plugin commands, as fewer makes them.
    fn call(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| a.to_string()).collect()
    }

    const PLIST: [&str; 3] = ["plugin", "list", "--json"];
    const MLIST: [&str; 4] = ["plugin", "marketplace", "list", "--json"];
    const MADD: [&str; 6] = ["plugin", "marketplace", "add", "--scope", "user", "hazemdawahi/fewer"];
    const PINSTALL: [&str; 5] = ["plugin", "install", "--scope", "user", "fewer@fewer"];
    const PUNINSTALL: [&str; 5] = ["plugin", "uninstall", "--scope", "user", "fewer@fewer"];
    const MREMOVE: [&str; 6] = ["plugin", "marketplace", "remove", "--scope", "user", "fewer"];

    /// What install says of the plugin as it adds it (by default since 1.2.18), and once added.
    fn plugin_added() -> String {
        format!("{}\n✓ Fewer's plugin is added: new chats show what Fewer saved above the prompt, and start fresh when one grows long.\n", wrapped("", "", PLUGIN_ADDING))
    }

    /// What a dry run says of it.
    fn plugin_dry() -> String {
        format!("{}\n", wrapped("", "", &format!("After the setup, it adds Fewer's plugin with Claude Code ({PLUGIN_WHAT}); --no-plugin skips it.")))
    }

    /// What install says with --no-plugin.
    fn plugin_no() -> String {
        format!("{}\n", wrapped_whole(&format!("Fewer's plugin is not added (--no-plugin). To add it later, type in a Claude Code chat: {PLUGIN_BY_HAND}")))
    }

    /// The line an update says (it adds nothing to a setup made before).
    fn plugin_hint() -> String {
        format!("{}\n", wrapped_whole(&format!("Fewer's plugin ({PLUGIN_WHAT}) is not in Claude Code: to add it, type in a Claude Code chat: {PLUGIN_BY_HAND}")))
    }

    /// Claude Code's own commands an install adds the plugin with, the marketplace first.
    fn plugin_calls() -> [Vec<String>; 4] {
        [call(&PLIST), call(&MLIST), call(&MADD), call(&PINSTALL)]
    }

    /// Whether the stub (Claude Code) has a plugin or marketplace: its state file there (plugin-ID-SCOPE,
    /// marketplace-NAME).
    fn stub_has(d: &Path, state: &str) -> bool {
        d.join("stub").join(state).exists()
    }

    type Flow = fn(&Setup, Opts, &mut Talk) -> io::Result<i32>;

    /// Run install or uninstall with these answers: (exit status, stdout, stderr).
    fn talk(flow: Flow, s: &Setup, o: Opts, asks: bool, answers: &str) -> (i32, String, String) {
        let mut input = Cursor::new(answers.as_bytes().to_vec());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = flow(s, o, &mut Talk { input: &mut input, out: &mut out, err: &mut err, asks }).unwrap();
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn config_text(d: &Path) -> Option<String> {
        fs::read_to_string(d.join("home").join("config")).ok()
    }

    /// The config without fewer's records (savers.*), None when nothing else is left.
    fn config_rest(d: &Path) -> Option<String> {
        let t: String = config_text(d)?.lines().filter(|l| !l.starts_with("savers.")).map(|l| format!("{l}\n")).collect();
        (!t.is_empty()).then_some(t)
    }

    /// The smaller start's tools fewer on leaves out in a made-up Claude Code folder with no
    /// chats (Workflow kept: under TOOLS_HISTORY chats): the line said when it turns on, and the
    /// line in a list of what an update would change.
    fn tools_said() -> String {
        format!("{}\n", wrapped("  ", "  ", "A smaller start: fewer leaves 11 of Claude Code's tools out of Claude's start from the next new chat, as your chats of the last 30 days never used them (about 2,520 tokens less each step; more where Claude Code loads every tool in full). To see them: fewer tools; to bring them back: fewer tools all"))
    }
    fn tools_bullet() -> String {
        format!("{}\n", wrapped("  - ", "    ", "A smaller start: 11 of Claude Code's tools left out, as your chats of the last 30 days never used them (fewer tools lists them; fewer tools all brings them back)."))
    }

    #[test]
    fn the_tools_command_reads_its_words() {
        // a wrong word: the usage, exit 2, nothing read or written (it stops before the setup)
        let w = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
        for bad in [&["maybe"][..], &["all", "lean"], &["al l"], &["--dry-run"], &["all", "--yes"]] {
            assert_eq!(cmd_tools(w(bad)), 2, "{bad:?}");
        }
        for help in [&["--help"][..], &["-h"], &["-H"]] {
            assert_eq!(cmd_tools(w(help)), 0, "{help:?}");
        }
        assert!(TOOLS_HELP.starts_with("usage: fewer tools [all|lean]\n"));
        // the tools named as a person reads them
        let names = |v: &[&str]| and_list(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!([names(&[]), names(&["A"]), names(&["A", "B"]), names(&["A", "B", "C"])], ["", "A", "A and B", "A, B and C"]);
        assert_eq!(tools_part(&["ListAgents".to_string()], true), "A smaller start: 1 of Claude Code's tools left out, as your chats of the last 30 days never used it (fewer tools lists it; fewer tools all brings it back).");
    }

    #[test]
    fn answers() {
        for a in ["y", "Y", "yes", "YES", "Yes", " yes \n", "y\r\n"] {
            assert!(is_yes(a), "{a:?}");
        }
        for a in ["", "\n", "n", "no", "yess", "ye", "y y", "ok", "oui", "1", "true"] {
            assert!(!is_yes(a), "{a:?}");
        }
    }

    #[test]
    fn the_exact_commands() {
        let args = |v: Vec<OsString>| v.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(args(add_args(Some(OsStr::new("/w/my store")), Path::new(ME))), ["mcp", "add", "--scope", "user", "fewer", "-e", "FEWER_HOME=/w/my store", "--", ME, "mcp"]);
        assert_eq!(args(add_args(None, Path::new(ME))), ["mcp", "add", "--scope", "user", "fewer", "--", ME, "mcp"]);
        assert_eq!(args(get_args()), ["mcp", "get", "fewer"]);
        assert_eq!(args(remove_args()), ["mcp", "remove", "--scope", "user", "fewer"]);
        // Fewer's plugin: each with an option, which a Claude Code without plugin commands refuses
        // (2.0.11 took words without one for a chat's first message)
        for (got, want) in [(plugin_list_args(), &PLIST[..]), (marketplace_list_args(), &MLIST[..]), (marketplace_add_args(), &MADD[..]), (plugin_install_args(), &PINSTALL[..]), (plugin_uninstall_args(), &PUNINSTALL[..]), (marketplace_remove_args(), &MREMOVE[..])] {
            let got = args(got);
            assert!(got == want && got.iter().any(|a| a.starts_with("--")), "{got:?}");
        }
        // as the shell reads them
        #[cfg(unix)]
        {
            let line = shell_line(OsStr::new("claude"), &add_args(Some(OsStr::new("/w/it's here")), Path::new("/a b/fewer")));
            assert_eq!(line, b"claude mcp add --scope user fewer -e 'FEWER_HOME=/w/it'\\''s here' -- '/a b/fewer' mcp");
            assert_eq!(shell_line(OsStr::new("/x/claude"), &[OsString::from(""), OsString::from("a$b"), OsString::from("~x")]), b"/x/claude '' 'a$b' '~x'");
            let raw = OsStr::from_bytes(b"/tmp/\xff");
            assert_eq!(shell_line(raw, &[]), b"'/tmp/\xff'");
        }
        // (Windows: as PowerShell and cmd read it)
        #[cfg(windows)]
        {
            let line = shell_line(OsStr::new("claude"), &add_args(Some(OsStr::new(r"C:\Users\me\my store")), Path::new(r"C:\Users\me\.local\bin\fewer.exe")));
            assert_eq!(line, br#"claude mcp add --scope user fewer -e "FEWER_HOME=C:\Users\me\my store" -- C:\Users\me\.local\bin\fewer.exe mcp"#);
            assert_eq!(shell_line(OsStr::new("claude"), &[OsString::from(""), OsString::from("a$b")]), br#"claude "" "a$b""#);
            // (a program in quotes, as the extension's claude under a user name with a space:
            // PowerShell's call operator first)
            assert_eq!(shell_line(OsStr::new(r"C:\Users\Jane Doe\.vscode\claude.exe"), &[OsString::from("mcp")]), br#"& "C:\Users\Jane Doe\.vscode\claude.exe" mcp"#);
        }
    }

    // (Mac and Linux: the claude here is a sh script)
    #[cfg(unix)]
    #[test]
    fn a_process_left_running_does_not_keep_us_waiting() {
        // a claude that leaves a process running with its output pipe open: what claude said
        // and how it ended come back once claude has ended (plus AFTER_END), not 20 s later
        let d = tmpdir("left-running");
        let (script, pidfile) = (d.join("claude"), d.join("pid"));
        fs::write(&script, format!("#!/bin/sh\n/bin/sleep 20 &\necho $! > '{}'\necho said\necho also >&2\nexit 3\n", pidfile.display())).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let t0 = Instant::now();
        let r = run_claude(&script, &[]);
        let waited = t0.elapsed();
        // (the sleep is stopped first, so nothing is left running whatever the result)
        let pid = fs::read_to_string(&pidfile).unwrap();
        Command::new("/bin/kill").arg(pid.trim()).status().unwrap();
        let (out, st) = r.unwrap();
        assert_eq!((out.as_slice(), st.code()), (&b"said\nalso\n"[..], Some(3)));
        assert!(waited < Duration::from_secs(15), "{waited:?}");
        fs::remove_dir_all(&d).unwrap();
    }

    // (Mac and Linux: a program is a file with an execute bit; Windows: below)
    #[cfg(unix)]
    #[test]
    fn finds_claude() {
        let d = tmpdir("find");
        let (a, b) = (d.join("a"), d.join("b"));
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        // a `claude` that cannot be run is passed over; the first one that can is taken
        fs::write(a.join("claude"), "#!/bin/sh\n").unwrap();
        fs::set_permissions(a.join("claude"), fs::Permissions::from_mode(0o644)).unwrap();
        fs::write(b.join("claude"), "#!/bin/sh\n").unwrap();
        fs::set_permissions(b.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
        let path = std::env::join_paths([a.as_path(), Path::new("relative/dir"), b.as_path()]).unwrap();
        let path = Some(path.as_os_str());
        let name = OsStr::new("claude");
        assert_eq!(find_claude(name, path), Ok(b.join("claude")));
        // a relative folder on PATH is never looked in (this one holds a claude that can be
        // run, seen from the tests' working folder, the crate's root)
        let rel = d.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap().join("b");
        assert!(rel.is_relative() && is_program(&rel.join("claude")));
        let rel = std::env::join_paths([rel.as_path(), a.as_path()]).unwrap();
        assert!(find_claude(name, Some(rel.as_os_str())).unwrap_err().contains("FEWER_CLAUDE_BIN=claude was not found on PATH"));
        assert!(find_claude(name, None).is_err());
        // a path is taken as it is, a name is looked up on PATH
        assert_eq!(find_claude(b.join("claude").as_os_str(), None), Ok(b.join("claude")));
        assert!(find_claude(a.join("claude").as_os_str(), path).unwrap_err().contains("is not a program"));
        assert!(find_claude(d.join("none").as_os_str(), path).unwrap_err().contains("is not a program"));
        assert!(find_claude(OsStr::new("claude-x"), path).unwrap_err().contains("FEWER_CLAUDE_BIN=claude-x was not found on PATH"));
        // a folder is not a program
        assert!(find_claude(b.as_os_str(), None).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn finds_claude_on_windows() {
        let d = tmpdir("find-win");
        let (a, b, c) = (d.join("a"), d.join("b"), d.join("c"));
        for x in [&a, &b, &c] {
            fs::create_dir_all(x).unwrap();
        }
        // a `claude` without an extension that runs is passed over; claude.cmd (npm) and
        // claude.exe (Claude Code's own installer) are found, .exe first in a folder
        fs::write(a.join("claude"), "#!/bin/sh\n").unwrap();
        fs::write(b.join("claude.cmd"), "@echo off\r\n").unwrap();
        fs::write(c.join("claude.cmd"), "@echo off\r\n").unwrap();
        fs::write(c.join("claude.exe"), "MZ").unwrap();
        let name = OsStr::new("claude");
        let path = std::env::join_paths([a.as_path(), b.as_path(), c.as_path()]).unwrap();
        assert_eq!(find_claude(name, Some(path.as_os_str())), Ok(b.join("claude.cmd")));
        let path = std::env::join_paths([a.as_path(), c.as_path()]).unwrap();
        assert_eq!(find_claude(name, Some(path.as_os_str())), Ok(c.join("claude.exe")));
        // a path is taken as it is: a program by its extension
        assert_eq!(find_claude(c.join("claude.exe").as_os_str(), None), Ok(c.join("claude.exe")));
        assert!(find_claude(a.join("claude").as_os_str(), None).unwrap_err().contains("is not a program"));
        assert!(find_claude(b.as_os_str(), None).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn claude_from_an_editors_extension() {
        // a made-up home whose VS Code holds Claude Code's extension, and a folder for PATH, each
        // with a claude that runs (claude.exe on Windows)
        let d = tmpdir("editor");
        let (home, bin) = (d.join("home"), d.join("bin"));
        let ext = home.join(".vscode").join("extensions").join("anthropic.claude-code-2.1.333").join("resources").join("native-binary");
        let name = if cfg!(windows) { "claude.exe" } else { "claude" };
        for p in [ext.join(name), bin.join(name)] {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, "#!/bin/sh\n").unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let claude = OsStr::new("claude");
        let (path, empty) = (std::env::join_paths([bin.as_path()]).unwrap(), std::env::join_paths([d.join("empty")]).unwrap());
        let (path, empty) = (Some(path.as_os_str()), Some(empty.as_os_str()));
        // a claude on PATH: that one, as before (an install that found it there finds it still)
        assert_eq!(claude_in(claude, path, true, Some(home.as_path())), Ok((bin.join(name), None)));
        // none on PATH: the one that comes with VS Code's Claude Code extension, and whose it is
        assert_eq!(claude_in(claude, empty, true, Some(home.as_path())), Ok((ext.join(name), Some("VS Code"))));
        assert_eq!(claude_in(claude, None, true, Some(home.as_path())), Ok((ext.join(name), Some("VS Code"))));
        // none there either, or no home folder known: why, in words
        assert_eq!(claude_in(claude, empty, true, Some(d.join("nobody").as_path())), Err(NO_CLAUDE.to_string()));
        assert_eq!(claude_in(claude, empty, true, None), Err(NO_CLAUDE.to_string()));
        // FEWER_CLAUDE_BIN set (a name, or a path), or in development: never an editor's
        assert_eq!(claude_in(claude, empty, false, Some(home.as_path())), Err("FEWER_CLAUDE_BIN=claude was not found on PATH".to_string()));
        assert!(claude_in(d.join("none").as_os_str(), empty, false, Some(home.as_path())).unwrap_err().contains("is not a program"));
        // (every unit test runs as development: there the usual claude is never an editor's)
        assert!(!usual_claude(claude));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_says_which_claude_it_uses() {
        // claude found in VS Code's Claude Code extension, none on PATH: said once, first, and the
        // commands shown run it by its path
        let (d, s) = setup("editor-said");
        let stub = s.claude.clone().unwrap().unwrap();
        let s = Setup { claude_from: Some("VS Code"), claude_shown: stub.clone().into_os_string(), ..s };
        let said = format!("Claude Code's `claude` is not on PATH, so fewer uses the one that comes with the Claude Code extension in VS Code: {}", tilde(&stub));
        let add = String::from_utf8(shell_line(stub.as_os_str(), &add_args(s.home_var.as_deref(), Path::new(ME)))).unwrap();
        // a dry run, the install, then again (registered already)
        for (o, answers) in [(Opts { dry_run: true, yes: false, ..Opts::default() }, ""), (Opts::default(), "y\n"), (Opts::default(), "")] {
            let (code, out, err) = talk(install, &s, o, true, answers);
            assert_eq!((code, err.as_str()), (0, ""), "{out}");
            assert!(flat(&out).starts_with(&said) && out.matches("is not on PATH").count() == 1, "{out}");
            assert!(out.contains(&format!("\n       {add}\n")) || out.contains("Claude Code has an MCP server named fewer already"), "{out}");
        }
        // (the plugin: listed by the dry run, added after the install's own question)
        assert_eq!(calls(&d), [get_call(), call(&PLIST), get_call(), add_call(&d.join("home")), call(&PLIST), call(&MLIST), call(&MADD), call(&PINSTALL), get_call()]);
        // uninstall names it by its path too
        let remove = String::from_utf8(shell_line(stub.as_os_str(), &remove_args())).unwrap();
        let (code, out, _) = talk(uninstall, &s, Opts { dry_run: false, yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.contains(&format!("The command:\n  {remove}\n")), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_yes_and_yes() {
        let (d, s) = setup("yes-yes");
        let (code, out, err) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!((code, err.as_str()), (0, ""));
        let home = d.join("home");
        assert_eq!(calls(&d), [get_call(), add_call(&home), call(&PLIST), call(&MLIST), call(&MADD), call(&PINSTALL)]);
        // what changes is shown before the question, then claude's own output
        let h = home.display();
        assert!(out.starts_with(&format!("fewer will make these changes in Claude Code:\n\n  1. Register fewer's MCP server for all your projects (user scope):\n       claude mcp add --scope user fewer -e FEWER_HOME={h} -- {ME} mcp\n\n  2. Turn fewer on, 86% fewer tokens in our tests")), "{out}");
        // (fewer's changes shown before the one question that covers them, release check)
        assert!(flat(&out).contains("Settings you set yourself stay as they are; fewer off takes all of this back out. 3. Save your Claude Code chats ("), "{out}");
        // (the chats, saved by the same yes, said before the question too)
        assert!(flat(&out).contains(&format!("3. Save your Claude Code chats ({}) on this computer too, in {}, with secrets hidden: the token card and the start card come from them (sessions = on in {}; to stop: fewer memory sessions off). 4. Add fewer's slash commands to Claude Code ({}): /fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory and /fewer-claude-md[-on|-off]. Only you run them: Claude is not told about them. Register fewer and turn it on (the changes above)? [y/N] Added stdio MCP server fewer with command: ", shown(&d, "claude/projects"), tilde(&home), shown(&home, "config"), shown(&d, "claude/commands"))), "{out}");
        // (and none of the plugin's: it is added once the setup went through)
        assert_eq!(out.matches("[y/N]").count(), 1, "{out}");
        assert_eq!(out.matches("fewer on, 86% fewer tokens in our tests").count(), 1, "{out}");
        assert!(out.contains(&format!("✓ Your Claude Code chats will be saved (sessions = on in {}).\n", shown(&home, "config"))), "{out}");
        assert!(out.ends_with(&format!("{}{USE_LINE}\n", plugin_added())), "{out}");
        // the stub read the arguments as claude does
        let server = fs::read_to_string(d.join("stub").join("server-fewer")).unwrap();
        assert_eq!(server, format!("scope=user\ncommand={ME}\narg=mcp\nenv=FEWER_HOME={h}\n"));
        // (only Claude Code's chats: install is for Claude Code; the other agents are set off)
        assert_eq!(config_rest(&d).as_deref(), Some("sessions = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"));
        // fewer came on by itself, recorded
        assert!(config_text(&d).unwrap().contains("savers.lean = lean:agent,"));
        assert!(flat(&out).contains("✓ fewer is on: new Claude Code chats get all of it; older chats you reopen get its shorter outputs and read-ahead."), "{out}");
        // (a second install: fewer on already, left so; savers.on kept, the token card's start)
        let on = config::get(&config::read(&home), "savers.on").map(str::to_string);
        let (code, out, _) = talk(install, &s, Opts::default(), true, "");
        assert_eq!(code, 0);
        assert!(out.contains("It is left as it is.\n") && out.contains("fewer is on already in "), "{out}");
        assert_eq!(config::get(&config::read(&home), "savers.on").map(str::to_string), on);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_yes_then_no_and_no() {
        let (d, s) = setup("yes-no");
        let (code, out, _) = talk(install, &s, Opts::default(), true, "yes\nno\n");
        assert_eq!(code, 0);
        assert_eq!(calls(&d).len(), 6);
        assert!(d.join("stub").join("server-fewer").exists());
        // no question of the chats: they are saved under the same yes; none of the plugin's: it is
        // added (the second answer is not read)
        assert_eq!(out.matches("[y/N]").count(), 1, "{out}");
        assert!(out.contains(&plugin_added()), "{out}");
        assert_eq!(config_rest(&d).as_deref(), Some("sessions = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"));
        fs::remove_dir_all(&d).unwrap();

        // no: nothing changes
        let (d, s) = setup("no");
        for answer in ["n\n", "\n", "yess\n", ""] {
            let (code, out, err) = talk(install, &s, Opts::default(), true, answer);
            assert_eq!((code, err.as_str()), (0, ""), "{answer:?}");
            assert!(out.ends_with("Register fewer and turn it on (the changes above)? [y/N] Not registered. Nothing was changed.\n") || out.ends_with("Register fewer and turn it on (the changes above)? [y/N] \nNot registered. Nothing was changed.\n"), "{answer:?}: {out}");
            assert_eq!(out.matches("[y/N]").count(), 1);
        }
        assert!(calls(&d).iter().all(|c| *c == get_call()));
        assert!(!d.join("stub").join("server-fewer").exists());
        assert_eq!(config_text(&d), None);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_without_asking() {
        // --dry-run: only shown; claude is only asked whether fewer is registered
        let (d, s) = setup("dry");
        let (code, out, _) = talk(install, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, true, "y\ny\n");
        assert_eq!(code, 0);
        let file = d.join("home").join("config");
        assert!(flat(&out).contains(&format!("2. Turn fewer on, 86% fewer tokens in our tests, with the same answers: it makes {} (there is none yet)", shown(&d, "claude/settings.json"))), "{out}");
        assert!(flat(&out).contains(&format!("3. Save your Claude Code chats ({}) on this computer too, in {}, with secrets hidden: the token card and the start card come from them (sessions = on in {}; to stop: fewer memory sessions off).", shown(&d, "claude/projects"), tilde(&d.join("home")), tilde(&file))), "{out}");
        assert!(out.ends_with("Dry run: nothing was changed. `fewer install` asks \"Register fewer and turn it on (the changes above)? [y/N]\" and makes them on a yes; `fewer off` takes fewer back out.\n"), "{out}");
        assert!(!out.contains("Register it?") && !out.contains("[y/N] "));
        // (the plugin, which the setup is followed by, listed)
        assert!(flat(&out).contains(&flat(&format!("{}Dry run: nothing was changed.", plugin_dry()))), "{out}");
        // (fewer sets no window: the plan says nothing of one)
        assert!(flat(&out).contains("new and compacted chats start with fewer's card. ") && !out.contains("autoCompactWindow") && !out.contains("compacted at"), "{out}");
        assert!(!d.join("claude").exists());
        let (code, out, _) = talk(install, &s, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "");
        assert_eq!(code, 0);
        // (with --yes: the same)
        assert!(out.contains(&plugin_dry()), "{out}");
        assert_eq!(calls(&d), [get_call(), call(&PLIST), get_call(), call(&PLIST)]);
        assert!(config_text(&d).is_none() && !stub_has(&d, "marketplace-fewer"));
        assert!(!d.join("stub").join("server-fewer").exists());
        assert!(!d.join("home").exists());

        // stdin not a terminal, no --yes: exit 1, nothing changed
        let (code, out, err) = talk(install, &s, Opts::default(), false, "y\ny\n");
        assert_eq!(code, 1);
        assert!(err.contains("not registered: stdin is not a terminal"), "{err}");
        assert!(out.contains("\n       claude mcp add --scope user fewer -e "), "{out}");
        assert_eq!(calls(&d).len(), 5);
        assert!(!d.join("stub").join("server-fewer").exists());
        assert!(!d.join("claude").exists());

        // --yes: registered without the question; the sessions question is not answered for the
        // developer; fewer comes on under the same yes
        let (code, out, err) = talk(install, &s, Opts { dry_run: false, yes: true, ..Opts::default() }, false, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(!out.contains("[y/N]"));
        // (--yes is the yes to the one question: the chats are saved too)
        assert!(out.contains("✓ Your Claude Code chats will be saved (sessions = on in "), "{out}");
        assert!(flat(&out).contains("✓ fewer is on: new Claude Code chats get all of it; older chats you reopen get its shorter outputs and read-ahead"), "{out}");
        // (Fewer's plugin added, said before the use line)
        assert!(out.ends_with(&format!("{}{USE_LINE}\n", plugin_added())), "{out}");
        assert_eq!(calls(&d)[5..], [get_call(), add_call(&d.join("home")), call(&PLIST), call(&MLIST), call(&MADD), call(&PINSTALL)]);
        assert_eq!(config_rest(&d).as_deref(), Some("sessions = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"));
        let settings = fs::read_to_string(d.join("claude").join("settings.json")).unwrap();
        assert!(settings.contains(&format!("\"command\": \"FEWER_HOME={} {ME} hook post-bash\"", hook_home(&d.join("home")))), "{settings}");
        // (the read-ahead hook given its time, Claude Code's own 30 seconds being too short for
        // it; the other three keep Claude Code's own)
        let hooks = json_of(&settings).get("hooks").cloned().unwrap();
        for (event, time) in [("PostToolUse", None), ("SessionStart", None), ("PreCompact", None), ("UserPromptSubmit", Some(120))] {
            let first = hooks.get(event).and_then(|l| l.arr()?.first()?.get("hooks")?.arr()?.first().cloned());
            assert_eq!(first.map(|h| h.get("timeout").and_then(crate::json::Json::int)), Some(time), "{event}: {settings}");
        }
        // (no autoCompactWindow: Claude Code compacts long chats as it does without fewer, and
        // nothing about it is said)
        assert!(!settings.contains("autoCompactWindow") && !out.contains("autoCompactWindow") && !restart_said(&out), "{settings}\n{out}");
        // (Claude Code's own switches stay the developer's: workflows, the Artifact tool and the
        // session titles are not touched)
        assert!(!settings.contains("CLAUDE_CODE_DISABLE_WORKFLOWS") && !settings.contains("enableArtifact") && !settings.contains("CLAUDE_CODE_DISABLE_TERMINAL_TITLE"), "{settings}");
        assert!(settings.contains("\"agent\": \"fewer-lean\"") && !settings.contains("MCP_DESCRIPTION_LENGTH") && !settings.contains("ENABLE_CLAUDEAI_MCP_SERVERS") && settings.contains("\"deniedMcpServers\": [\n    {\n      \"serverName\": \"fewer\"\n    }\n  ]"), "{settings}");
        // CLAUDE.md files stay on: the developer's own rules keep applying
        assert!(!settings.contains("CLAUDE_CODE_DISABLE_CLAUDE_MDS"), "{settings}");
        let agent = fs::read_to_string(d.join("claude").join("agents").join("fewer-lean.md")).unwrap();
        assert!(agent.contains(&format!("`{ME} changes [REV]`")) && agent.contains(&format!("`{ME} test [the runner's own test names]`")) && agent.contains("ending in ` 2>&1 || true`") && agent.contains("its tools, as usual (ToolSearch loads them)") && !agent.contains("mcp list"), "{agent}");
        let wf = fs::read_to_string(d.join("claude").join("agents").join("fewer-lean-workflow.md")).unwrap();
        assert!(wf.contains("tools: Bash, Read, Edit, Write, Workflow, Skill\n") && wf.contains("agentType: 'fewer-worker'") && !wf.contains("fewer-flow"), "{wf}");
        // (1.3: no fewer-flow unless helper_window gives a number)
        assert!(!d.join("claude").join("agents").join("fewer-flow.md").exists());
        let wk = fs::read_to_string(d.join("claude").join("agents").join("fewer-worker.md")).unwrap();
        assert!(wk.contains("tools: Bash, Read, Edit, Write\n") && wk.contains(&format!("`{ME} changes [REV]`")) && !wk.contains("mcp list"), "{wk}");
        let cfg = config_text(&d).unwrap_or_default();
        assert!(cfg.contains("savers.start = \n") && cfg.contains("savers.lean = lean:agent,"), "{cfg}");

        // registered already: said and shown, claude not run again; fewer on already
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!(code, 0);
        assert!(out.starts_with("Claude Code has an MCP server named fewer already (claude mcp get fewer):\nfewer:\n  Scope: user config\n"), "{out}");
        assert!(out.contains(&format!("  Command: {ME}\n")));
        assert!(out.contains("It is left as it is.\n"), "{out}");
        assert!(!out.contains("[y/N]") && out.contains("fewer is on already in"), "{out}");
        // (the plugin's three commands: the marketplace's list, its add, the plugin's install)
        assert_eq!(calls(&d).len(), 12);
        // uninstall takes it all back: the settings as they were, the agents' files gone
        let (code, out, _) = talk(uninstall, &s, Opts::default(), true, "y\n");
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("agent removed") && !out.contains("CLAUDE_CODE_DISABLE_WORKFLOWS"), "{out}");
        // (a settings.json and an agents/ that fewer made: taken away, not left as "{}" and an
        // empty folder, the release check)
        assert!(!d.join("claude").join("settings.json").exists() && !d.join("claude").join("agents").exists());
        let cfg = config_text(&d).unwrap_or_default();
        assert!(cfg.contains("savers.start = \n") && cfg.contains("savers.lean = \n"), "{cfg}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn with_no_chat_yet_claude_codes_own_skills_by_name_only_too() {
        // Claude Code as its installer lays it out (claude/versions/VERSION, the claude found a
        // link to it), no chat yet, a skill in its folder and the developer's own override
        let (d, s) = setup("bundled");
        let versions = d.join("share").join("claude").join("versions");
        fs::create_dir_all(&versions).unwrap();
        let link = d.join("stub").join("claude");
        let lay_out = |version: &str| {
            let real = versions.join(version);
            let was = fs::read_link(&link).unwrap_or_else(|_| link.clone());
            fs::rename(&was, &real).unwrap();
            let _ = fs::remove_file(&link);
            std::os::unix::fs::symlink(&real, &link).unwrap();
        };
        let file = d.join("claude").join("settings.json");
        fs::create_dir_all(d.join("claude").join("skills").join("verify")).unwrap();
        fs::write(d.join("claude").join("skills").join("verify").join("SKILL.md"), "---\nname: verify\ndescription: Checks.\n---\n").unwrap();
        fs::write(&file, "{\"skillOverrides\":{\"dataviz\":\"on\"}}\n").unwrap();
        let overrides = || crate::json::parse(&fs::read(&file).unwrap()).unwrap().get("skillOverrides").map(|o| o.to_string());
        let record = || config::get(&config::read(&d.join("home")), "savers.start").map(str::to_string);
        let yes = Opts { dry_run: false, yes: true, ..Opts::default() };
        // a version fewer does not know: the folder's skill alone, as the fewer before this change
        // lists it (its record)
        lay_out("2.1.999");
        let (code, out, err) = talk(install, &s, yes, false, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert_eq!((overrides(), record()), (Some(r#"{"dataviz":"on","verify":"name-only"}"#.to_string()), Some("skill:verify".to_string())));
        // 2.1.332 (an update over that install): its 14 bundled skills too, but the one the
        // developer set; added to the record
        lay_out("2.1.332");
        // (an update from an earlier version, whose hooks this one brings up to date: the skills
        // it lists by name only are named in the update's list, a dry run's too, nothing written)
        let before = fs::read(&file).unwrap();
        let mut older = crate::json::parse(&before).unwrap();
        if let crate::json::Json::Obj(o) = &mut older {
            o.retain(|(k, _)| k != "hooks");
        }
        fs::write(&file, older.to_string()).unwrap();
        let older = fs::read(&file).unwrap();
        let (code, out, err) = talk(install, &s, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "");
        assert_eq!((code, err.as_str(), fs::read(&file).unwrap() == older), (0, "", true), "{out}");
        assert!(flat(&out).contains("fewer is on; this version changes it in ") && flat(&out).contains("13 skills listed by name only (each still works; skills = all in fewer's config keeps them whole)."), "{out}");
        fs::write(&file, &before).unwrap();
        let (code, out, err) = talk(install, &s, yes, false, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(flat(&out).contains("13 skills listed by name only (each still works)"), "{out}");
        let bundled: Vec<&str> = savers::bundled_skills(Some("2.1.332")).iter().copied().filter(|n| *n != "dataviz").collect();
        let named: Vec<String> = bundled.iter().map(|n| format!("\"{n}\":\"name-only\"")).collect();
        assert_eq!(overrides(), Some(format!("{{\"dataviz\":\"on\",\"verify\":\"name-only\",{}}}", named.join(","))));
        let rec: Vec<String> = bundled.iter().map(|n| format!("skill:{n}")).collect();
        assert_eq!(record(), Some(format!("skill:verify,{}", rec.join(","))));
        // on already: nothing more
        let (code, out, _) = talk(install, &s, yes, false, "y\ny\n");
        assert!(code == 0 && overrides().is_some_and(|o| o.matches("name-only").count() == 14) && record().is_some_and(|r| r.matches("skill:").count() == 14), "{out}");
        // fewer off takes back exactly what fewer put there, the developer's own stays
        let (code, _, _) = talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
        assert_eq!((code, overrides(), record()), (0, Some(r#"{"dataviz":"on"}"#.to_string()), Some(String::new())));
        // skills = all in the store's config (on again first): the next install, update or fewer
        // on takes back what fewer listed by name only, said so, the developer's own stays; and
        // lists none again
        let (code, out, _) = talk(ON, &s, yes, false, "");
        assert!(code == 0 && record().is_some_and(|r| r.matches("skill:").count() == 14), "{out}");
        config::set(&d.join("home"), "skills", "all").unwrap();
        let (code, out, err) = talk(install, &s, yes, false, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(flat(&out).contains("The skills fewer listed by name only are whole again (skills = all in fewer's config); those you set yourself stay as you set them."), "{out}");
        assert_eq!((overrides(), record()), (Some(r#"{"dataviz":"on"}"#.to_string()), Some(String::new())));
        let (code, out, _) = talk(install, &s, yes, false, "y\ny\n");
        assert!(code == 0 && !out.contains("whole again") && overrides() == Some(r#"{"dataviz":"on"}"#.to_string()) && record() == Some(String::new()), "{out}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn an_update_gives_back_the_switches_fewer_turned_off() {
        // a 1.1 install: workflows, the Artifact tool and the session titles turned off by fewer,
        // recorded as fewer's
        let (d, s) = setup("switches-back");
        let (code, _, err) = talk(install, &s, Opts { dry_run: false, yes: true, ..Opts::default() }, false, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""));
        let file = d.join("claude").join("settings.json");
        let text = fs::read_to_string(&file).unwrap();
        let old = text.replacen("{\n", "{\n  \"enableArtifact\": false,\n", 1).replacen("\"env\": {\n", "\"env\": {\n    \"CLAUDE_CODE_DISABLE_WORKFLOWS\": \"1\",\n    \"CLAUDE_CODE_DISABLE_TERMINAL_TITLE\": \"1\",\n", 1);
        assert!(crate::json::parse(old.as_bytes()).is_ok() && old.contains("CLAUDE_CODE_DISABLE_WORKFLOWS") && old.contains("enableArtifact"), "{old}");
        fs::write(&file, &old).unwrap();
        let home = d.join("home");
        config::set(&home, "savers.start", "workflows,artifact").unwrap();
        let lean = config::get(&config::read(&home), "savers.lean").unwrap().to_string();
        config::set(&home, "savers.lean", &format!("{lean},lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE")).unwrap();
        // the update (fewer update runs install --yes): fewer's own values taken back, said so
        let (code, out, err) = talk(install, &s, Opts { dry_run: false, yes: true, ..Opts::default() }, false, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(flat(&out).contains("Claude Code's features are as you have them again: workflows, subagents, skills, plan mode"), "{out}");
        let now = fs::read_to_string(&file).unwrap();
        assert!(!now.contains("CLAUDE_CODE_DISABLE_WORKFLOWS") && !now.contains("enableArtifact") && !now.contains("CLAUDE_CODE_DISABLE_TERMINAL_TITLE") && now.contains("\"agent\": \"fewer-lean\""), "{now}");
        let cfg = config_text(&d).unwrap_or_default();
        assert!(cfg.contains("savers.start = \n") && !cfg.contains("TERMINAL_TITLE") && cfg.contains("savers.lean = lean:agent,"), "{cfg}");
        // a developer who turned workflows off themselves keeps them off
        let theirs = now.replacen("\"env\": {\n", "\"env\": {\n    \"CLAUDE_CODE_DISABLE_WORKFLOWS\": \"1\",\n", 1);
        fs::write(&file, &theirs).unwrap();
        let (code, _, _) = talk(install, &s, Opts { dry_run: false, yes: true, ..Opts::default() }, false, "y\ny\n");
        assert_eq!(code, 0);
        assert!(fs::read_to_string(&file).unwrap().contains("\"CLAUDE_CODE_DISABLE_WORKFLOWS\": \"1\""));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_when_claude_is_missing_or_fails() {
        let (d1, mut s) = setup("missing");
        s.claude = Some(Err("FEWER_CLAUDE_BIN=claude was not found on PATH".into()));
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
        // (nothing installed: exit 1, release check)
        assert_eq!(code, 1);
        let h = d1.join("home").display().to_string();
        assert_eq!(out, format!("FEWER_CLAUDE_BIN=claude was not found on PATH. When Claude Code is installed, run fewer install again (or, for fewer's MCP server alone: the command below).\n  claude mcp add --scope user fewer -e FEWER_HOME={h} -- {ME} mcp\n"));
        assert!(calls(&d1).is_empty());

        // in development, FEWER_CLAUDE_BIN not set: exit 2 and how to set it, also for a dry run;
        // claude is not looked for, nothing is written
        s.claude = None;
        for o in [Opts::default(), Opts { dry_run: true, yes: false, ..Opts::default() }, Opts { dry_run: false, yes: true, ..Opts::default() }] {
            let (code, out, err) = talk(install, &s, o, true, "y\ny\n");
            assert_eq!((code, out.as_str()), (2, ""), "{o:?}");
            assert!(err.starts_with("fewer install: FEWER_CLAUDE_BIN is not set. In development (FEWER_DEV), fewer runs Claude Code's `claude` only from FEWER_CLAUDE_BIN"), "{err}");
            assert!(err.ends_with("\n  FEWER_CLAUDE_BIN=\"$(command -v claude)\" fewer install\n"), "{err}");
        }
        assert!(calls(&d1).is_empty() && !d1.join("home").exists());

        // claude mcp add fails: its output, then the command to run by hand; no sessions
        // question
        let (d2, s) = setup("fails");
        fs::write(d2.join("stub").join("fail-add"), "").unwrap();
        let (code, out, err) = talk(install, &s, Opts::default(), true, "y\ny\n");
        assert_eq!(code, 1);
        #[cfg(unix)]
        assert!(out.ends_with(&format!("Register fewer and turn it on (the changes above)? [y/N] Error: cannot write {}/.claude.json (claude-stub was told to fail)\n", d2.join("stub").display())), "{out}");
        // (Windows: the stub runs in Git's sh, which writes its folder its own way, /d/a/...)
        #[cfg(windows)]
        assert!(out.contains("Register fewer and turn it on (the changes above)? [y/N] Error: cannot write ") && out.ends_with("/stub/.claude.json (claude-stub was told to fail)\n"), "{out}");
        let h = d2.join("home").display().to_string();
        assert_eq!(err, format!("fewer install: claude mcp add failed (exit status 1). To register fewer yourself, run:\n  claude mcp add --scope user fewer -e FEWER_HOME={h} -- {ME} mcp\n"));
        assert_eq!(config_text(&d2), None);

        // claude cannot be run at all
        let (d3, s) = setup("cannot-run");
        fs::write(d3.join("stub").join("claude"), "#!/no/such/shell\n").unwrap();
        // (Windows: Git's sh runs any script, and a missing .cmd is still started, by cmd: a
        // program that is not there)
        #[cfg(windows)]
        let s = Setup { claude: Some(Ok(d3.join("stub").join("no-such-claude.exe"))), ..s };
        let (code, _, err) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!(code, 1);
        assert!(err.contains("cannot run") && err.contains("To register fewer yourself, run:\n  claude mcp add"), "{err}");

        // no store: exit 2 before claude is run
        let (d4, mut s) = setup("no-home");
        s.home = Err("FEWER_HOME is not set: set it to the memory store's folder (an absolute path)".into());
        let (code, _, err) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!(code, 2);
        assert!(err.contains("FEWER_HOME is not set"));
        assert!(calls(&d4).is_empty());
        for d in [d1, d2, d3, d4] {
            fs::remove_dir_all(&d).unwrap();
        }
    }

    #[test]
    fn install_saves_claude_codes_chats() {
        // the config before, after the one yes: sessions on, Claude's own line on when it said
        // otherwise, every other agent off unless the config names it
        let cases = [
            ("# my settings\ndna = off\npause = /w/secret\n", "# my settings\ndna = off\npause = /w/secret\nsessions = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"),
            ("sessions = off\n", "sessions = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"),
            ("sessions = on\nsessions.claude = off\n", "sessions = on\nsessions.claude = on\nsessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"),
            ("sessions.codex = on\n", "sessions.codex = on\nsessions = on\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"),
        ];
        for (i, (before, after)) in cases.iter().enumerate() {
            let (d, s) = setup(&format!("chats-{i}"));
            fs::create_dir_all(d.join("home")).unwrap();
            fs::write(d.join("home").join("config"), before).unwrap();
            let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
            assert_eq!(code, 0, "{before:?}");
            // (install's question alone: none of the chats, none of the plugin)
            assert_eq!(out.matches("[y/N]").count(), 1, "{out}");
            assert_eq!(config_rest(&d).as_deref(), Some(*after), "{before:?}");
            fs::remove_dir_all(&d).unwrap();
        }
        // saved already: said, the config unchanged
        let (d, s) = setup("chats-on");
        fs::create_dir_all(d.join("home")).unwrap();
        fs::write(d.join("home").join("config"), "sessions = on\nsessions.claude = on\n").unwrap();
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!(code, 0);
        assert!(flat(&out).contains("3. Your Claude Code chats: saved already (sessions = on in"), "{out}");
        assert_eq!(config_rest(&d).as_deref(), Some("sessions = on\nsessions.claude = on\n"));
        fs::remove_dir_all(&d).unwrap();
        // no: nothing saved
        let (d, s) = setup("chats-no");
        let (code, _, _) = talk(install, &s, Opts::default(), true, "n\n");
        assert_eq!(code, 0);
        assert_eq!(config_text(&d), None);
        fs::remove_dir_all(&d).unwrap();
        // Claude Code's folder not known: said, nothing saved
        let (d, mut s) = setup("chats-none");
        s.places = places(&[]);
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!(code, 0);
        assert!(flat(&out).contains("Your Claude Code chats: not saved, as Claude Code's folder is not known (FEWER_CLAUDE_DIR)."), "{out}");
        assert_eq!(config_rest(&d), None);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn off_and_uninstall_without_the_stores_record() {
        // (the store removed after install: what fewer wrote is still taken out, by its values;
        // the developer's own settings stay)
        for way in ["off", "uninstall"] {
            let (d, s) = setup(&format!("no-record-{way}"));
            fs::create_dir_all(d.join("claude")).unwrap();
            let file = d.join("claude").join("settings.json");
            let theirs = "{\n  \"model\": \"opus\"\n}\n";
            fs::write(&file, theirs).unwrap();
            assert_eq!(talk(install, &s, Opts::default(), true, "y\n").0, 0);
            assert!(fs::read_to_string(&file).unwrap().contains("fewer-lean"));
            fs::remove_dir_all(d.join("home")).unwrap();
            let (code, out, _) = if way == "off" { talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "") } else { talk(uninstall, &s, Opts::default(), true, "y\n") };
            assert_eq!(code, 0, "{out}");
            assert_eq!(fs::read_to_string(&file).unwrap(), theirs, "{way}: {out}");
            fs::remove_dir_all(&d).unwrap();
        }
    }

    #[test]
    fn install_after_uninstall_is_a_first_install() {
        let (d, s) = setup("after-uninstall");
        fs::create_dir_all(d.join("claude")).unwrap();
        let file = d.join("claude").join("settings.json");
        let home = d.join("home");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\n").0, 0);
        // off, then on again: the first period kept for the token card
        talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
        talk(|s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Show).map(|ok| if ok { 0 } else { 1 }), &s, Opts::default(), false, "");
        let cfg = config::read(&home);
        assert_eq!((crate::tokens::periods_of(&cfg).len(), config::get(&cfg, "savers.off")), (2, Some("")), "{cfg:?}");
        // uninstall where claude is not found (its MCP server left registered), then install
        // again: fewer on, as at a first install; both periods kept
        let no_claude = Setup { claude: Some(Err("Claude Code (claude) is not on PATH".into())), claude_from: None, claude_shown: "claude".into(), me: Ok(PathBuf::from(ME)), home: Ok(home.clone()), home_var: Some(home.clone().into_os_string()), places: places(&[("FEWER_CLAUDE_DIR", d.join("claude").to_str().unwrap())]), given: Vec::new(), updating: false, under_sudo: false, brew: None, on_path: Vec::new() };
        let (code, out, _) = talk(uninstall, &no_claude, Opts::default(), true, "y\n");
        assert_eq!(code, 3, "{out}");
        let cfg = config::read(&home);
        assert_eq!((config::get(&cfg, "savers.on"), config::get(&cfg, "savers.off"), crate::tokens::periods_of(&cfg).len()), (Some(""), Some(""), 2), "{cfg:?}");
        let (code, out, _) = talk(install, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && !out.contains("as it was turned off") && flat(&out).contains("fewer is on"), "{out}");
        assert!(fs::read_to_string(&file).unwrap().contains("hook post-bash"));
        fs::remove_dir_all(&d).unwrap();
    }

    /// A setup as the installer runs install (install.sh, get.sh and get.ps1): where it put fewer
    /// given, as Setup::given holds it (the ready-made programs, their folder and the PATH line's
    /// file in the test's folder).
    fn from_installer(d: &Path, s: Setup) -> Setup {
        let given = vec![("install.from", "release".to_string()), ("install.bin", d.join("bin").to_str().unwrap().to_string()), ("install.path_file", d.join("zshrc").to_str().unwrap().to_string())];
        Setup { given, ..s }
    }

    /// Another setup for a test's folder that setup made: the same stub, store and Claude Code
    /// folder (nothing written).
    fn setup_again(d: &Path) -> Setup {
        let stub = d.join("stub").join("claude");
        #[cfg(windows)]
        let stub = stub.with_extension("cmd");
        let home = d.join("home");
        Setup { claude: Some(Ok(stub)), claude_from: None, claude_shown: "claude".into(), me: Ok(PathBuf::from(ME)), home: Ok(home.clone()), home_var: Some(home.into_os_string()), places: places(&[("FEWER_CLAUDE_DIR", d.join("claude").to_str().unwrap())]), given: Vec::new(), updating: false, under_sudo: false, brew: None, on_path: Vec::new() }
    }

    /// The store's config after a no from the installer (from_installer), as said_no writes it.
    fn no_record(d: &Path) -> String {
        format!("install.from = release\ninstall.bin = {}\ninstall.path_file = {}\ninstall.answer = no\n", d.join("bin").display(), d.join("zshrc").display())
    }

    /// What install says to a no from the installer, after its question (`noted`: what the store's
    /// config keeps, the answer too while Fewer is not set up).
    fn no_said_of(d: &Path, noted: &str) -> String {
        let said = format!("Not registered: nothing was changed in Claude Code. Fewer noted {noted} in {} (for fewer update and fewer uninstall). To put Fewer into Claude Code later: fewer install", shown(d, "home/config"));
        format!("Register fewer and turn it on (the changes above)? [y/N] {}\n", wrapped("", "", &said))
    }

    /// The same, the answer kept with where fewer is.
    fn no_said(d: &Path) -> String {
        no_said_of(d, "this answer and where it is installed")
    }

    /// `fewer on` after a no to install's question, as cmd_tenx runs it then: its yes.
    const ON_AFTER_NO: Flow = |s, o, t| install_as(s, Opts { yes: true, ..o }, t, By::On);

    /// What install and `fewer on` leave in a test's folder, file by file: the stub's records (fewer's
    /// MCP server, as Claude Code's ~/.claude.json holds it, and its plugins; not its calls), every
    /// file in Claude Code's folder (settings.json and the copies kept of it, the agents' and the
    /// slash commands' files) and the store's config. Two runs differ only in times: the config's
    /// (savers.on, savers.off, savers.periods) and the copies' names are masked, and the config's
    /// lines are sorted (each key is read wherever its line is).
    fn left(d: &Path) -> Vec<(String, String)> {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out) } else { out.push(p) }
            }
        }
        let mut files = Vec::new();
        walk(&d.join("stub"), &mut files);
        walk(&d.join("claude"), &mut files);
        files.push(d.join("home").join("config"));
        let mut v: Vec<(String, String)> = files
            .into_iter()
            .filter(|p| p.is_file() && !matches!(p.file_name().and_then(OsStr::to_str), Some("calls" | "claude" | "claude.cmd")))
            .map(|p| {
                let rel = p.strip_prefix(d).unwrap().to_string_lossy().replace('\\', "/");
                let text = fs::read_to_string(&p).unwrap();
                if rel == "home/config" {
                    let mut lines: Vec<String> = text
                        .lines()
                        .map(|l| match l.split_once(" = ") {
                            Some((k @ ("savers.on" | "savers.off" | "savers.periods"), v)) if !v.is_empty() => format!("{k} = TIME"),
                            _ => l.to_string(),
                        })
                        .collect();
                    lines.sort();
                    (rel, lines.join("\n"))
                } else {
                    (rel.find("before-fewer-").map_or(rel.clone(), |i| format!("{}TIME", &rel[..i + 13])), text)
                }
            })
            .collect();
        v.sort();
        v
    }

    #[test]
    fn a_no_from_the_installer_keeps_where_fewer_is() {
        // (a plain `fewer install` names no places: its no writes nothing and says so, as before;
        // also with FEWER_BIN_DIR exported, which get.sh and get.ps1 read, as no installer gives
        // FEWER_FROM then)
        let (d, s) = setup("no-kept");
        let (code, out, _) = talk(install, &s, Opts::default(), true, "n\n");
        assert!(code == 0 && out.ends_with("[y/N] Not registered. Nothing was changed.\n") && config_text(&d).is_none() && !d.join("home").exists(), "{out}");
        let exported = Setup { given: vec![("install.bin", d.join("bin").to_str().unwrap().to_string())], ..setup_again(&d) };
        let (code, out, _) = talk(install, &exported, Opts::default(), true, "n\n");
        assert!(code == 0 && out.ends_with("[y/N] Not registered. Nothing was changed.\n") && config_text(&d).is_none() && !d.join("home").exists(), "{out}");
        // (and the installer run by sudo, as `sudo sh install.sh /usr/local` runs it: as root,
        // perhaps with the person's HOME, whose store root would own)
        let by_sudo = Setup { under_sudo: true, ..from_installer(&d, setup_again(&d)) };
        let (code, out, _) = talk(install, &by_sudo, Opts::default(), true, "n\n");
        assert!(code == 0 && out.ends_with("[y/N] Not registered. Nothing was changed.\n") && config_text(&d).is_none() && !d.join("home").exists(), "{out}");
        // from the installer: nothing changes in Claude Code; where fewer is, and the answer, are
        // kept in the store's config, and said exactly (again: the same)
        let s = from_installer(&d, s);
        for _ in 0..2 {
            let (code, out, err) = talk(install, &s, Opts::default(), true, "n\n");
            assert_eq!((code, err.as_str()), (0, ""), "{out}");
            assert!(out.ends_with(&no_said(&d)) && out.matches("[y/N]").count() == 1, "{out}");
            assert_eq!(config_text(&d).as_deref(), Some(no_record(&d).as_str()));
            assert!(answered_no(&config::read(&d.join("home"))));
        }
        // (claude was only asked whether fewer is registered; Claude Code's folder never made)
        assert!(calls(&d).iter().all(|c| *c == get_call()) && !d.join("stub").join("server-fewer").exists() && !d.join("claude").exists());
        // (the store's folder cannot be written: nothing kept, said; still a no that changed
        // nothing. Mac and Linux, not as root, who writes there all the same)
        if cfg!(unix) {
            let (d, s) = setup("no-kept-readonly");
            let s = from_installer(&d, s);
            fs::create_dir_all(d.join("home")).unwrap();
            fs::set_permissions(d.join("home"), fs::Permissions::from_mode(0o500)).unwrap();
            if fs::write(d.join("home").join("probe"), "").is_err() {
                let (code, out, err) = talk(install, &s, Opts::default(), true, "n\n");
                assert!(code == 0 && out.ends_with("[y/N] Not registered: nothing was changed in Claude Code.\n") && err.starts_with("fewer install: where fewer is installed could not be noted in "), "{out}{err}");
                assert!(config_text(&d).is_none());
            }
            fs::set_permissions(d.join("home"), fs::Permissions::from_mode(0o700)).unwrap();
            fs::remove_dir_all(&d).unwrap();
        }
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn fewer_on_after_a_no_is_the_yes() {
        // `fewer on` after a no is the yes: install's changes listed as install lists them, then
        // made as its yes makes them, then fewer on; the files left are a yes's, and off, on again
        // and uninstall leave what they leave after a yes. In a terminal it asks the plugin's
        // question, as install does after its yes; with no one to ask it says how to add it, as
        // install --yes does. (Each run twice in one folder: the yes first, then the no)
        for asks in [false, true] {
            let name = format!("on-after-no-{asks}");
            let yes = Opts { yes: true, ..Opts::default() };
            let (d, s) = setup(&name);
            let s = from_installer(&d, s);
            // (in a terminal the plugin's question gets the end of input, a no)
            let (code, out_yes, err) = if asks { talk(install, &s, Opts::default(), true, "y\n") } else { talk(install, &s, yes, false, "") };
            assert_eq!((code, err.as_str()), (0, ""), "{out_yes}");
            record_places(&s);
            let after_yes = left(&d);
            assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
            let off_yes = left(&d);
            assert_eq!(talk(ON, &s, yes, false, "").0, 0);
            let on_yes = left(&d);
            let (code, gone_yes, _) = talk(uninstall, &s, yes, false, "");
            assert_eq!(code, 0, "{gone_yes}");
            let out_yes_left = left(&d);

            let (d, s) = setup(&name);
            let s = from_installer(&d, s);
            let (code, out, _) = talk(install, &s, Opts::default(), true, "n\n");
            assert!(code == 0 && out.ends_with(&no_said(&d)) && answered_no(&config::read(&d.join("home"))), "{out}");
            let (code, out, err) = talk(ON_AFTER_NO, &s, Opts::default(), asks, "");
            assert_eq!((code, err.as_str()), (0, ""), "{out}");
            // (why first, then install's screen and what its yes says, the same words; no question
            // of the changes; the plugin's in a terminal)
            let why = wrapped("", "", "Fewer is not in Claude Code yet, as its install was answered no: fewer on makes these changes in Claude Code:");
            let rest = out.strip_prefix(&format!("{why}\n")).unwrap_or_else(|| panic!("{out}"));
            let rest_yes = out_yes.strip_prefix("fewer will make these changes in Claude Code:\n").unwrap();
            assert_eq!(rest, rest_yes.replacen("Register fewer and turn it on (the changes above)? [y/N] ", "", 1));
            // (no question: the plugin is added either way)
            assert_eq!(out.matches("[y/N]").count(), 0, "{out}");
            assert!(out.ends_with(&format!("{}{USE_LINE}\n", plugin_added())), "{out}");
            assert_eq!(calls(&d), [get_call(), get_call(), add_call(&d.join("home")), call(&PLIST), call(&MLIST), call(&MADD), call(&PINSTALL)]);
            // the files a yes leaves; the no forgotten, so `fewer on` only turns fewer on now
            assert_eq!(left(&d), after_yes);
            assert!(!answered_no(&config::read(&d.join("home"))) && !config_text(&d).unwrap().contains("install.answer"));
            assert_eq!(talk(ON, &s, yes, false, ""), (0, "Fewer is on already. To turn it off: fewer off\n".to_string(), String::new()));
            // off, on again and uninstall: as after the yes
            assert_eq!(talk(OFF, &s, Opts::default(), false, ""), (0, off_said(), String::new()));
            assert_eq!(left(&d), off_yes);
            assert_eq!(talk(ON, &s, yes, false, ""), (0, format!("✓ Fewer is on. To turn it off: fewer off\n{}", tools_said()), String::new()));
            assert_eq!(left(&d), on_yes);
            assert_eq!(talk(uninstall, &s, yes, false, ""), (0, gone_yes, String::new()));
            assert_eq!(left(&d), out_yes_left);
            fs::remove_dir_all(&d).unwrap();
        }
    }

    #[test]
    fn fewer_on_after_a_no_without_a_change() {
        let (d, s) = setup("on-after-no-dry");
        let s = from_installer(&d, s);
        assert_eq!(talk(install, &s, Opts::default(), true, "n\n").0, 0);
        let dry = Opts { dry_run: true, ..Opts::default() };
        // a dry run lists what fewer on makes, and the plugin's question in a terminal; nothing changes
        for asks in [false, true] {
            let (code, out, _) = talk(ON_AFTER_NO, &s, dry, asks, "y\n");
            let why = wrapped("", "", "Fewer is not in Claude Code yet, as its install was answered no: fewer on makes these changes in Claude Code (a dry run: nothing is changed now):");
            let plugin = plugin_dry();
            assert!(code == 0 && out.starts_with(&format!("{why}\n\n  1. Register fewer's MCP server for all your projects (user scope):\n")) && !out.contains("[y/N] "), "{out}");
            assert!(out.ends_with(&format!("{plugin}Dry run: nothing was changed. `fewer on` makes these changes; `fewer off` takes fewer back out.\n")), "{out}");
        }
        assert_eq!(calls(&d), [get_call(), get_call(), call(&PLIST), get_call(), call(&PLIST)]);
        assert!(config_text(&d) == Some(no_record(&d)) && !d.join("claude").exists() && !d.join("stub").join("server-fewer").exists());
        // claude not found: said with the command, as install says it, nothing changed, the no kept
        let missing = Setup { claude: Some(Err("FEWER_CLAUDE_BIN=claude was not found on PATH".into())), ..s };
        let (code, out, _) = talk(ON_AFTER_NO, &missing, Opts::default(), false, "");
        assert_eq!(code, 1);
        assert_eq!(out, format!("FEWER_CLAUDE_BIN=claude was not found on PATH. When Claude Code is installed, run fewer on again (or, for fewer's MCP server alone: the command below).\n  claude mcp add --scope user fewer -e FEWER_HOME={} -- {ME} mcp\n", d.join("home").display()));
        // in development without FEWER_CLAUDE_BIN: how to set it, for fewer on
        let none = Setup { claude: None, ..missing };
        let (code, out, err) = talk(ON_AFTER_NO, &none, Opts::default(), false, "");
        assert_eq!((code, out.as_str(), err), (2, "", format!("{}\n", no_claude_bin("on"))));
        assert!(config_text(&d) == Some(no_record(&d)) && !d.join("claude").exists());
        assert_eq!(calls(&d).len(), 5);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_update_after_a_no_leaves_claude_code_as_it_is() {
        // (fewer update runs the new version's install --yes, FEWER_UPDATE set): after a no, the
        // programs' new places are kept and Claude Code is left as it is, claude not run; an
        // install --yes of the person's own makes the changes, as before
        let (d, s) = setup("update-after-no");
        let s = from_installer(&d, s);
        assert_eq!(talk(install, &s, Opts::default(), true, "n\n").0, 0);
        let yes = Opts { yes: true, ..Opts::default() };
        let moved = vec![("install.from", "release".to_string()), ("install.bin", d.join("bin2").to_str().unwrap().to_string())];
        let update = Setup { updating: true, given: moved, ..setup_again(&d) };
        // (one run by sudo: the same words, nothing written, which root would own)
        let by_sudo = Setup { under_sudo: true, updating: true, given: update.given.clone(), ..setup_again(&d) };
        assert_eq!(talk(install, &by_sudo, yes, false, ""), (0, format!("{}\n", wrapped("", "", UPDATE_AFTER_NO)), String::new()));
        assert_eq!(config_text(&d), Some(no_record(&d)));
        let (code, out, err) = talk(install, &update, yes, false, "");
        assert_eq!((code, out, err), (0, format!("{}\n", wrapped("", "", UPDATE_AFTER_NO)), String::new()));
        assert_eq!(config_text(&d), Some(no_record(&d).replace(&d.join("bin").display().to_string(), &d.join("bin2").display().to_string())));
        assert!(calls(&d).iter().all(|c| *c == get_call()) && !d.join("claude").exists() && !d.join("stub").join("server-fewer").exists());
        // (a dry run of it, or an update in a terminal without --yes, as no update runs it: as before)
        let (code, out, _) = talk(install, &update, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.starts_with("fewer will make these changes in Claude Code (a dry run: nothing is changed now):\n"), "{out}");
        // then fewer on; an update after it is an update of fewer that is on
        let (code, _, _) = talk(ON_AFTER_NO, &s, Opts::default(), false, "");
        assert_eq!(code, 0);
        let (code, out, err) = talk(install, &update, yes, false, "");
        assert!(code == 0 && err.is_empty() && out.starts_with("Claude Code has an MCP server named fewer already (claude mcp get fewer):\n") && out.contains("fewer is on already in ") && !out.contains(UPDATE_AFTER_NO), "{out}");
        // (an update of an install answered yes: as before, FEWER_UPDATE or not)
        let (_, plain, _) = talk(install, &setup_again(&d), yes, false, "");
        // (an update also says what it did with Fewer's plugin, when Claude Code has it)
        let said = talk(install, &update, yes, false, "").1;
        let rest: Vec<&str> = said.lines().filter(|l| !l.contains("Fewer's plugin")).collect();
        assert_eq!(rest.join("\n") + "\n", plain, "{said}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_old_records_are_never_a_no() {
        // (1.0.0 to 1.2.13 never write install.answer: `fewer on` and an update take none of their
        // records for a no, on, off, or after an uninstall)
        let (d, s) = setup("old-records");
        let home = d.join("home");
        for (v, set, start, lean, ..) in golden(&home) {
            put_golden(&d, &set, start, &lean);
            assert!(!answered_no(&config::read(&home)), "{v}");
            fs::remove_dir_all(&home).unwrap();
            fs::remove_dir_all(d.join("claude")).unwrap();
        }
        let s = from_installer(&d, s);
        let yes = Opts { yes: true, ..Opts::default() };
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        record_places(&s);
        let no = |what: &str| assert!(!answered_no(&config::read(&home)), "{what}: {:?}", config_text(&d));
        no("on");
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        no("off");
        assert_eq!(talk(uninstall, &s, yes, false, "").0, 0);
        assert_eq!(config::get(&config::read(&home), "savers.on"), Some(""));
        no("uninstalled");
        // a no after the uninstall: fewer on is the yes again
        let (code, out, _) = talk(install, &s, Opts::default(), true, "n\n");
        assert!(code == 0 && out.ends_with(&no_said(&d)) && answered_no(&config::read(&home)), "{out}");
        assert_eq!(talk(ON_AFTER_NO, &s, Opts::default(), false, "").0, 0);
        assert!(!answered_no(&config::read(&home)) && d.join("stub").join("server-fewer").exists() && d.join("claude").join("commands").join("fewer-on.md").exists());
        // the answer by itself, the store saying fewer went on since: not a no
        config::set(&home, ANSWER, "no").unwrap();
        no("on since");
        // (forget_no: the answer's line alone goes, every other line as it was)
        let before = config_text(&d).unwrap().replace("install.answer = no\n", "");
        forget_no(&home);
        assert_eq!(config_text(&d).unwrap(), before);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_no_after_fewer_was_on_keeps_no_answer() {
        // (Fewer was set up before the installer's no: on alone, then off. `fewer on` there turns
        // fewer on again and nothing more, so the no keeps where fewer is but not the answer; as
        // every no it names fewer install, whose yes makes install's changes)
        let (d, s) = setup("no-after-on");
        let s = from_installer(&d, s);
        assert_eq!(talk(ON, &s, Opts { yes: true, ..Opts::default() }, false, "").0, 0);
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        let (code, out, err) = talk(install, &s, Opts::default(), true, "n\n");
        assert!(code == 0 && err.is_empty() && out.ends_with(&no_said_of(&d, "where it is installed")), "{out}{err}");
        let cfg = config::read(&d.join("home"));
        assert!(!answered_no(&cfg) && config::get(&cfg, ANSWER).is_none() && config::get(&cfg, "install.bin").is_some(), "{cfg:?}");
        // (the plugin added, as by default)
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
        assert!(code == 0 && out.ends_with(&format!("{}{USE_LINE}\n", plugin_added())), "{out}");
        assert!(d.join("stub").join("server-fewer").exists() && d.join("claude").join("commands").join("fewer-on.md").exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn fewer_on_after_a_no_forgets_it_over_a_server_there_already() {
        // (after the no, fewer's MCP server registered by hand, with the command the screen gave:
        // `fewer on` goes through install's step for a server there already, turns fewer on, and
        // forgets the no, so that after an uninstall `fewer on` turns fewer on alone, as after a
        // yes; a dry run forgets nothing)
        let (d, s) = setup("no-then-registered");
        let s = from_installer(&d, s);
        let home = d.join("home");
        assert_eq!(talk(install, &s, Opts::default(), true, "n\n").0, 0);
        let stub = s.claude.clone().unwrap().unwrap();
        assert!(run_claude(&stub, &add_args(s.home_var.as_deref(), Path::new(ME))).unwrap().1.success());
        let (code, out, _) = talk(ON_AFTER_NO, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, false, "");
        assert!(code == 0 && out.ends_with("Dry run: nothing was changed.\n") && answered_no(&config::read(&home)), "{out}");
        let (code, out, err) = talk(ON_AFTER_NO, &s, Opts::default(), false, "");
        assert!(code == 0 && err.is_empty() && out.starts_with("Claude Code has an MCP server named fewer already (claude mcp get fewer):\n") && out.contains("\nIt is left as it is.\n"), "{out}{err}");
        assert!(!answered_no(&config::read(&home)) && !config_text(&d).unwrap().contains("install.answer"));
        assert_eq!(talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "").0, 0);
        assert!(!answered_no(&config::read(&home)));
        fs::remove_dir_all(&d).unwrap();
        // the same where Claude Code's settings hide fewer's own MCP server (written by hand here),
        // so Claude Code shows none
        let (d, s) = setup("no-then-hidden");
        let s = from_installer(&d, s);
        assert_eq!(talk(install, &s, Opts::default(), true, "n\n").0, 0);
        fs::create_dir_all(d.join("claude")).unwrap();
        fs::write(d.join("claude").join("settings.json"), "{\"deniedMcpServers\": [{\"serverName\": \"fewer\"}]}\n").unwrap();
        let (code, out, err) = talk(ON_AFTER_NO, &s, Opts::default(), false, "");
        assert!(code == 0 && err.is_empty() && out.starts_with("fewer's MCP server is left as it is: fewer keeps it off"), "{out}{err}");
        assert!(!answered_no(&config::read(&d.join("home"))) && !config_text(&d).unwrap().contains("install.answer"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn uninstall_after_a_no_asks_about_the_programs() {
        // (after the installer's no nothing of fewer is in Claude Code: uninstall says so, then
        // shows what the installer put in and asks about it as it asks about Claude Code's part
        // after a yes. Claude not found, an MCP server named fewer added by hand cannot be looked
        // for: the command that removes one is said, and the exit status is 3, as without claude
        // after a yes. On its yes, remove_the_rest takes the programs and the PATH line out, and
        // the store with its lock when the person says to)
        let (d, s) = setup("uninstall-after-no");
        let s = from_installer(&d, s);
        let bin = d.join("bin");
        let program = |name: &str| bin.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        fs::create_dir_all(&bin).unwrap();
        for name in ["fewer", "fewer-pack"] {
            fs::write(program(name), "#!/bin/sh\n").unwrap();
        }
        let mine = "alias ll='ls -l'\n";
        fs::write(d.join("zshrc"), format!("{mine}\n# fewer: its programs on PATH (fewer uninstall takes this out)\nexport PATH=\"{}:$PATH\"\n", bin.display())).unwrap();
        assert_eq!(talk(install, &s, Opts::default(), true, "n\n").0, 0);
        let put = format!("{}\n", wrapped("", "", &format!("What Fewer's installer put in: remove fewer and fewer-pack from {}, and fewer's PATH line from {}.", shown(&d, "bin"), shown(&d, "zshrc"))));
        let said = format!("{}\n{put}", wrapped("", "", "Fewer's install was answered no, so it put nothing in Claude Code, and Claude Code has no MCP server named fewer: nothing to take out of it."));
        // no one to ask and no --yes: nothing removed, exit 1, as after a yes
        let no_one = "fewer uninstall: not removed: stdin is not a terminal, so no one can answer \"Remove it? [y/N]\". Run it in a terminal, or add --yes.\n";
        let (code, out, err) = talk(uninstall, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str(), err.as_str()), (1, said.as_str(), no_one));
        assert_eq!(talk(uninstall, &s, Opts::default(), true, "n\n"), (1, format!("{said}Remove it? [y/N] Not removed. Nothing was changed.\n"), String::new()));
        assert_eq!(talk(uninstall, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, true, "y\n"), (0, format!("{said}Dry run: nothing was changed.\n"), String::new()));
        // claude not found: the command that removes an MCP server named fewer added by hand, for
        // later (fewer registered none), and exit 3 once the rest goes on, as without claude after
        // a yes (a dry run too); no one to ask, or a no: exit 1, nothing removed
        let missing = Setup { claude: Some(Err("FEWER_CLAUDE_BIN=claude was not found on PATH".into())), ..from_installer(&d, setup_again(&d)) };
        let said = format!("{}\n  claude mcp remove --scope user fewer\n{put}", wrapped("", "", "Fewer's install was answered no, so it put nothing in Claude Code. FEWER_CLAUDE_BIN=claude was not found on PATH: if you added fewer's MCP server yourself, run this when Claude Code is there:"));
        assert_eq!(talk(uninstall, &missing, Opts::default(), false, ""), (1, said.clone(), no_one.to_string()));
        assert_eq!(talk(uninstall, &missing, Opts::default(), true, "n\n"), (1, format!("{said}Remove it? [y/N] Not removed. Nothing was changed.\n"), String::new()));
        assert_eq!(talk(uninstall, &missing, Opts { dry_run: true, yes: false, ..Opts::default() }, true, "y\n"), (3, format!("{said}Dry run: nothing was changed.\n"), String::new()));
        assert_eq!(talk(uninstall, &missing, Opts { yes: true, ..Opts::default() }, false, ""), (3, said.clone(), String::new()));
        assert!(calls(&d).iter().all(|c| *c == get_call()) && program("fewer").exists() && answered_no(&config::read(&d.join("home"))));
        // the yes, then the rest: the programs, the PATH line, and the store deleted, its lock too
        assert_eq!(talk(uninstall, &missing, Opts::default(), true, "y\n"), (3, format!("{said}Remove it? [y/N] "), String::new()));
        let cfg = config::read(&d.join("home"));
        let mut input = Cursor::new(b"y\n".to_vec());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = remove_the_rest(&missing, Opts::default(), &cfg, &mut Talk { input: &mut input, out: &mut out, err: &mut err, asks: true }).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(code == 0 && err.is_empty() && out.ends_with("? [y/N] ✓ Deleted what fewer saved.\n"), "{out}");
        assert!(fs::read_dir(&bin).unwrap().count() == 0 && fs::read_to_string(d.join("zshrc")).unwrap() == mine && !d.join("home").exists(), "{out}");
        // (nothing of the installer's left: nothing asked, as remove_the_rest has only the store)
        assert!(rest_said(&cfg).is_none());
        fs::remove_dir_all(&d).unwrap();
        // fewer's MCP server added by hand after the no (the command the screen gave): claude
        // finds it, and uninstall takes it out as it does after a yes
        let (d, s) = setup("uninstall-after-no-by-hand");
        let s = from_installer(&d, s);
        assert_eq!(talk(install, &s, Opts::default(), true, "n\n").0, 0);
        let stub = s.claude.clone().unwrap().unwrap();
        assert!(run_claude(&stub, &add_args(s.home_var.as_deref(), Path::new(ME))).unwrap().1.success());
        let (code, out, err) = talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && err.is_empty() && out.starts_with("Claude Code has an MCP server named fewer (claude mcp get fewer):\n") && out.ends_with("\nRemoved from Claude Code.\n"), "{out}");
        assert!(!stub_has(&d, "server-fewer"), "{out}");
        fs::remove_dir_all(&d).unwrap();
        // after a yes (its record holds no answer), deleting what fewer saved leaves the lock, and
        // so the store's folder, as it always has
        let (d, s) = setup("uninstall-after-yes-lock");
        let home = d.join("home");
        config::set(&home, "savers.on", "").unwrap();
        let cfg = config::read(&home);
        let mut input = Cursor::new(b"y\n".to_vec());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = remove_the_rest(&s, Opts::default(), &cfg, &mut Talk { input: &mut input, out: &mut out, err: &mut err, asks: true }).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(code == 0 && err.is_empty() && out.ends_with("? [y/N] ✓ Deleted what fewer saved.\n"), "{out}");
        let names: Vec<String> = fs::read_dir(&home).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["config.lock"], "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_window_the_developer_set_stays_through_off_and_uninstall() {
        // (a window the developer set before fewer, at a value an earlier fewer wrote too
        // (100000, 120000, 150000) or another: kept by install, an update, fewer on, off,
        // uninstall, and uninstall after off; never mentioned, so no restart line either)
        for v in ["100000", "120000", "150000", "400000"] {
            let (d, s) = setup(&format!("own-window-{v}"));
            fs::create_dir_all(d.join("claude")).unwrap();
            let file = d.join("claude").join("settings.json");
            let theirs = format!("{{\n  \"autoCompactWindow\": {v}\n}}\n");
            fs::write(&file, &theirs).unwrap();
            let on_quiet = |s: &Setup| talk(|s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Quiet).map(|ok| if ok { 0 } else { 1 }), s, Opts::default(), false, "");
            let on_show = |s: &Setup| talk(|s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Show).map(|ok| if ok { 0 } else { 1 }), s, Opts::default(), false, "");
            let quiet = |out: &str| !out.contains("autoCompactWindow") && !restart_said(out);
            let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
            assert!(code == 0 && quiet(&out), "{out}");
            assert!(fs::read_to_string(&file).unwrap().contains(&format!("\"autoCompactWindow\": {v},")), "{v}");
            // (an update, and fewer on: on already)
            let (code, out, _) = talk(install, &s, Opts { yes: true, ..Opts::default() }, false, "");
            assert!(code == 0 && quiet(&out) && out.contains("fewer is on already in"), "{out}");
            let (code, out, _) = on_quiet(&s);
            assert!(code == 0 && quiet(&out), "{out}");
            let (code, out, _) = talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
            assert!(code == 0 && quiet(&out), "{out}");
            assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
            let (code, out, _) = on_show(&s);
            assert!(code == 0 && quiet(&out), "{out}");
            let (code, out, _) = talk(uninstall, &s, Opts::default(), true, "y\n");
            assert!(code == 0 && quiet(&out), "{out}");
            assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
            let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
            assert!(code == 0 && quiet(&out), "{out}");
            talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
            let (code, out, _) = talk(uninstall, &s, Opts::default(), true, "y\n");
            assert!(code == 0 && quiet(&out), "{out}");
            assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
            fs::remove_dir_all(&d).unwrap();
        }
    }

    /// The settings and the records 1.0.0 (1.1.0 alike) and 1.2.0 left with fewer on, installed
    /// over the developer's {"model":"opus"} with this test's store and ME (the reads' rules
    /// naming fewer as command_word does): (the version, settings.json, savers.start,
    /// savers.lean, settings.json once this version has taken fewer's old window line back and
    /// given the read-ahead hook its time, savers.lean then).
    fn golden(home: &Path) -> Vec<(&'static str, String, &'static str, String, String, String)> {
        let q = |x: &str| crate::json::Json::from(x).to_string();
        let h = home.to_str().unwrap();
        let hook = |event: &str, matcher: &str, which: &str| format!(r#"{}:[{{{matcher}"hooks":[{{"type":"command","command":{}}}]}}]"#, q(event), q(&savers::command(Some(h), ME, which)));
        let three = [hook("PostToolUse", r#""matcher":"Bash","#, "post-bash"), hook("SessionStart", "", "start"), hook("PreCompact", "", "precompact")].join(",");
        // (1.2.0 to 1.2.3 gave the read-ahead hook no time; this version gives it HOOK_SECS)
        let four_then = format!("{three},{}", hook("UserPromptSubmit", "", "ahead"));
        let four = timed(&four_then);
        let rules = savers::read_rules(&savers::command_word(ME, std::env::var_os("PATH").as_deref()));
        let allow = rules.iter().map(|r| q(r)).collect::<Vec<_>>().join(",");
        let allowed: String = rules.iter().map(|r| format!(",lean:allow:{r}")).collect();
        let rest = format!(r#""deniedMcpServers":[{{"serverName":"fewer"}}],"permissions":{{"allow":[{allow}]}}"#);
        let env = format!(r#""CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off","FEWER_HOME":{}"#, q(h));
        let lean = format!("lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:env:FEWER_HOME,lean:deny-own{allowed}");
        vec![
            (
                "1.0.0 and 1.1.0",
                format!(r#"{{"model":"opus","hooks":{{{three}}},"autoCompactWindow":100000,"env":{{"CLAUDE_CODE_DISABLE_WORKFLOWS":"1","CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_DISABLE_TERMINAL_TITLE":"1","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off","FEWER_HOME":{}}},"enableArtifact":false,"agent":"fewer-lean",{rest}}}"#, q(h)),
                "workflows,artifact",
                format!("lean:agent,lean:env:CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT,lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE,lean:env:CLAUDE_CODE_TOTAL_TOKENS_REMINDER,lean:env:FEWER_HOME,lean:deny-own{allowed},lean:window"),
                // (with 1.2.0's own changes too: the switches given back, the read-ahead hook, with
                // this version's time)
                format!(r#"{{"model":"opus","hooks":{{{four}}},"env":{{{env}}},"agent":"fewer-lean",{rest}}}"#),
                lean.clone(),
            ),
            (
                "1.2.0",
                format!(r#"{{"model":"opus","hooks":{{{four_then}}},"autoCompactWindow":100000,"agent":"fewer-lean","env":{{{env}}},{rest}}}"#),
                "",
                format!("{lean},lean:window"),
                format!(r#"{{"model":"opus","hooks":{{{four}}},"agent":"fewer-lean","env":{{{env}}},{rest}}}"#),
                lean,
            ),
        ]
    }

    /// `s` (settings as JSON text) as this version writes fewer's hooks: the read-ahead hook given
    /// this version's time, which 1.2.0 to 1.2.3 did not give it, read-ahead's next parts and the
    /// SessionEnd hook (1.2.8) after it, naming the same fewer (savers' ended).
    fn timed(s: &str) -> String {
        savers::window_tests::ended(&s.replace(r#"hook ahead"}"#, &format!(r#"hook ahead","timeout":{}}}"#, crate::ahead::HOOK_SECS)))
    }

    /// A golden state put in a test's folder: settings.json (as fewer writes it) and the store's
    /// record, fewer on since a week before. The settings' path.
    fn put_golden(d: &Path, settings: &str, start: &str, lean: &str) -> PathBuf {
        let (dir, home) = (d.join("claude"), d.join("home"));
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir_all(&home).unwrap();
        let file = dir.join("settings.json");
        fs::write(&file, savers::pretty(&json_of(settings))).unwrap();
        for (k, v) in [("savers.on", "2026-11-20T10:00:00"), ("savers.off", ""), ("savers.start", start), ("savers.lean", lean)] {
            config::set(&home, k, v).unwrap();
        }
        file
    }

    fn json_of(text: &str) -> crate::json::Json {
        crate::json::parse(text.as_bytes()).unwrap()
    }

    fn json_in(file: &Path) -> crate::json::Json {
        crate::json::parse(&fs::read(file).unwrap()).unwrap()
    }

    /// The line said when fewer's old window line came out (its wrapped lines joined).
    fn window_back() -> String {
        flat(&wrapped("✓ ", "  ", WINDOW_BACK))
    }

    /// Whether `out` says to restart Claude Code (its wrapped lines joined).
    fn restart_said(out: &str) -> bool {
        flat(out).contains("Restart Claude Code")
    }

    /// What `fewer off` says once it took fewer out: its done line, and that a chat begun with
    /// fewer keeps fewer's rules (OFF_CHATS).
    fn off_said() -> String {
        format!("✓ Fewer is off. To turn it on: fewer on\n{}\n", wrapped("  ", "  ", OFF_CHATS))
    }

    /// How uninstall ends once it took fewer out of Claude Code: its done line, then GONE_CHATS.
    fn gone_said() -> String {
        format!("Removed from Claude Code.\n{}\n", wrapped("", "", GONE_CHATS))
    }

    const OFF: Flow = |s, _, t| tenx_off(s, false, t);
    const OFF_DRY: Flow = |s, _, t| tenx_off(s, true, t);
    const ON: Flow = |s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Quiet).map(|ok| if ok { 0 } else { 1 });
    /// `fewer on --dry-run`, and fewer's part of install's screen before its question.
    const ON_DRY: Flow = |s, _, t| tenx_step(s, Opts { dry_run: true, yes: false, ..Opts::default() }, t, Path::new(ME), Plan::Show).map(|ok| if ok { 0 } else { 1 });
    const PREVIEW: Flow = |s, _, t| tenx_step(s, Opts { dry_run: true, yes: true, ..Opts::default() }, t, Path::new(ME), Plan::Preview).map(|ok| if ok { 0 } else { 1 });

    #[test]
    fn an_update_takes_fewers_old_window_line_back_once() {
        // (1.0.0 to 1.2.0 wrote autoCompactWindow 100000, so Claude Code compacted near 67,000
        // tokens: the update (fewer update runs this version's install --yes) and fewer on take
        // the line out, say so once, and keep every other setting)
        for way in ["update", "on"] {
            for n in 0..2 {
                let (d, s) = setup(&format!("old-window-{way}-{n}"));
                let home = d.join("home");
                let (v, set, start, lean, set_after, lean_after) = golden(&home).swap_remove(n);
                let file = put_golden(&d, &set, start, &lean);
                // a dry run first: the change said, never the window (1.2.0: nothing else is
                // listed), nothing changed, no restart line
                if way == "update" {
                    let general = format!("{}\n", wrapped("", "", &format!("fewer is on; this version brings it up to date in {} (a copy of the file is kept first) and in its agents' files.", tilde(&file))));
                    for (flow, then) in [(ON_DRY, "Dry run: nothing was changed. fewer on turns it on; fewer off turns it off.\n"), (PREVIEW, "")] {
                        let (code, out, _) = talk(flow, &s, Opts::default(), false, "");
                        assert!(code == 0 && !out.contains("autoCompactWindow") && !restart_said(&out), "{v}: {out}");
                        if n == 0 {
                            assert!(flat(&out).starts_with("fewer is on; this version changes it in ") && !out.contains("brings it up to date"), "{v}: {out}");
                        } else {
                            assert_eq!(out, format!("{general}{}{then}", tools_bullet()), "{v}");
                        }
                        assert_eq!(json_in(&file), json_of(&set), "{v}");
                        assert_eq!(config::get(&config::read(&home), "savers.lean"), Some(lean.as_str()), "{v}");
                    }
                }
                let yes = Opts { yes: true, ..Opts::default() };
                let (code, out, err) = if way == "update" { talk(install, &s, yes, false, "") } else { talk(ON, &s, yes, false, "") };
                assert_eq!((code, err.as_str()), (0, ""), "{v}, {way}: {out}");
                assert_eq!(json_in(&file), json_of(&set_after), "{v}, {way}: {out}");
                // (the restart line once, and the only word of the window)
                assert_eq!(flat(&out).matches(&window_back()).count(), 1, "{v}, {way}: {out}");
                assert_eq!(out.matches("autoCompactWindow").count(), 1, "{v}, {way}: {out}");
                if way == "on" {
                    // (an update from before 1.2.16: the smaller start's tools decided, and said)
                    assert_eq!(out, format!("✓ Fewer is on. To turn it off: fewer off\n{}\n{}", wrapped("✓ ", "  ", WINDOW_BACK), tools_said()), "{v}");
                } else {
                    assert!(flat(&out).contains(&format!("fewer tokens shows the tokens saved; fewer off turns it off. {}", window_back())) && flat(&out).contains("✓ fewer is brought up to this version (a copy of the file before this change: "), "{v}: {out}");
                    // (1.2.0's own change said as before; nothing more listed for 1.2.0)
                    assert_eq!(out.contains("Claude Code's features are as you have them again"), n == 0, "{v}: {out}");
                    assert_eq!(out.contains("this version changes it in"), n == 0, "{v}: {out}");
                }
                // fewer's claim to it out of the record, the rest kept
                let cfg = config::read(&home);
                assert_eq!((config::get(&cfg, "savers.start"), config::get(&cfg, "savers.lean")), (Some(""), Some(lean_after.as_str())), "{v}, {way}");
                // a second update, and fewer on: nothing to take out, nothing said of it
                let text = fs::read_to_string(&file).unwrap();
                let (code, out, _) = talk(install, &s, yes, false, "");
                assert!(code == 0 && out.contains("fewer is on already in") && !out.contains("autoCompactWindow") && !restart_said(&out), "{v}, {way}: {out}");
                let (code, out, _) = talk(ON, &s, yes, false, "");
                assert_eq!((code, out.as_str()), (0, "Fewer is on already. To turn it off: fewer off\n"), "{v}, {way}");
                assert_eq!(fs::read_to_string(&file).unwrap(), text);
                // off: the developer's settings as they were, the line gone already
                let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
                assert_eq!((code, out), (0, off_said()), "{v}, {way}");
                assert_eq!(json_in(&file), json_of(r#"{"model":"opus"}"#), "{v}, {way}");
                fs::remove_dir_all(&d).unwrap();
            }
        }
    }

    #[test]
    fn off_and_uninstall_take_fewers_old_window_line_out() {
        // (fewer left on by 1.0.0 to 1.2.0, its line still there: off and uninstall take it out
        // with the rest and say so once; by its record, or by its value beside fewer's hooks when
        // the store is gone)
        for way in ["off", "uninstall"] {
            for n in 0..2 {
                for record in [true, false] {
                    let (d, s) = setup(&format!("old-window-{way}-{n}-{record}"));
                    let home = d.join("home");
                    let (v, set, start, lean, ..) = golden(&home).swap_remove(n);
                    let file = put_golden(&d, &set, start, &lean);
                    if !record {
                        fs::remove_dir_all(&home).unwrap();
                    }
                    let what = format!("{v}, {way}, record {record}");
                    // a dry run: listed, nothing changed, no restart line
                    let (code, out, _) = if way == "off" { talk(OFF_DRY, &s, Opts::default(), false, "") } else { talk(uninstall, &s, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "") };
                    assert!(code == 0 && out.contains("autoCompactWindow removed") && !restart_said(&out), "{what}: {out}");
                    assert_eq!(json_in(&file), json_of(&set), "{what}");
                    let (code, out, err) = if way == "off" { talk(OFF, &s, Opts::default(), false, "") } else { talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "") };
                    assert_eq!((code, err.as_str()), (0, ""), "{what}: {out}");
                    assert_eq!(json_in(&file), json_of(r#"{"model":"opus"}"#), "{what}: {out}");
                    assert_eq!(flat(&out).matches(&window_back()).count(), 1, "{what}: {out}");
                    if way == "off" {
                        assert_eq!(out, format!("{}{}\n", off_said(), wrapped("✓ ", "  ", WINDOW_BACK)), "{what}");
                    } else {
                        // (said once fewer is out of the file, not in the list before)
                        let (listed, out_of, said) = (out.find("autoCompactWindow removed"), out.find("fewer is out of "), out.find("✓ Took out Fewer's"));
                        assert!(listed.is_some() && listed < out_of && out_of < said && out.ends_with(&gone_said()), "{what}: {out}");
                    }
                    // again: nothing of fewer left, so nothing said of the window
                    let (code, out, _) = if way == "off" { talk(OFF, &s, Opts::default(), false, "") } else { talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "") };
                    assert!(code == 0 && !out.contains("autoCompactWindow") && !restart_said(&out), "{what}: {out}");
                    fs::remove_dir_all(&d).unwrap();
                }
            }
        }
    }

    #[test]
    fn a_window_the_developer_changed_or_set_is_kept_and_not_mentioned() {
        // (over fewer's old line, changed since (400000); or set before fewer, which 1.0.0 to
        // 1.2.0 kept and did not record, at fewer's own old value (100000)): kept by the update,
        // fewer on, off and uninstall, never mentioned; fewer's claim leaves the record
        for n in 0..2 {
            for (w, claimed) in [("400000", true), ("100000", false)] {
                let (d, s) = setup(&format!("their-window-{n}-{w}"));
                let home = d.join("home");
                let (v, set, start, lean, set_after, lean_after) = golden(&home).swap_remove(n);
                let set = set.replace(r#""autoCompactWindow":100000"#, &format!(r#""autoCompactWindow":{w}"#));
                let lean = if claimed { lean } else { lean.replace(",lean:window", "") };
                let file = put_golden(&d, &set, start, &lean);
                let what = format!("{v}, {w}");
                let quiet = |out: &str| !out.contains("autoCompactWindow") && !restart_said(out);
                let yes = Opts { yes: true, ..Opts::default() };
                let (code, out, err) = talk(install, &s, yes, false, "");
                assert!(code == 0 && err.is_empty() && quiet(&out), "{what}: {out}");
                // (their window where it was, everything else as for fewer's own line)
                let mut now = json_in(&file);
                assert_eq!(now.get(savers::WINDOW_KEY).map(|x| x.to_string()).as_deref(), Some(w), "{what}");
                if let crate::json::Json::Obj(top) = &mut now {
                    top.retain(|(k, _)| k != savers::WINDOW_KEY);
                }
                assert_eq!(now, json_of(&set_after), "{what}");
                assert_eq!(config::get(&config::read(&home), "savers.lean"), Some(lean_after.as_str()), "{what}");
                let (code, out, _) = talk(ON, &s, yes, false, "");
                assert!(code == 0 && quiet(&out), "{what}: {out}");
                let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
                assert!(code == 0 && quiet(&out), "{what}: {out}");
                assert_eq!(json_in(&file), json_of(&format!(r#"{{"model":"opus","autoCompactWindow":{w}}}"#)), "{what}");
                let (code, out, _) = talk(uninstall, &s, yes, false, "");
                assert!(code == 0 && quiet(&out), "{what}: {out}");
                assert_eq!(json_in(&file), json_of(&format!(r#"{{"model":"opus","autoCompactWindow":{w}}}"#)), "{what}");
                fs::remove_dir_all(&d).unwrap();
            }
        }
    }

    #[test]
    fn with_their_own_agent_their_window_stays() {
        // (the developer's own agent and both lean env values set before fewer, and their window,
        // at a value an earlier fewer wrote too: 1.0.0 to 1.2.0 wrote nothing of the lean part, so
        // 1.2.0 left savers.lean empty, and an update from 1.0.0 empties it (its one part is
        // retired). An empty record is a record: the window is kept by the update, fewer on, a
        // second update, off and uninstall, never mentioned. 1.2.1 to 1.2.3 left 1.2.0's settings
        // and records here (the window theirs, not claimed). Fewer is on all the same: the token
        // card's start is kept. No FEWER_HOME, as real installs)
        let q = |x: &str| crate::json::Json::from(x).to_string();
        let hook = |event: &str, matcher: &str, which: &str| format!(r#"{}:[{{{matcher}"hooks":[{{"type":"command","command":{}}}]}}]"#, q(event), q(&savers::command(None, ME, which)));
        let three = [hook("PostToolUse", r#""matcher":"Bash","#, "post-bash"), hook("SessionStart", "", "start"), hook("PreCompact", "", "precompact")].join(",");
        let four = format!("{three},{}", hook("UserPromptSubmit", "", "ahead"));
        let env = r#""CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off""#;
        for (v, start, lean) in [("1.0.0 and 1.1.0", "workflows,artifact", "lean:env:CLAUDE_CODE_DISABLE_TERMINAL_TITLE"), ("1.2.0 to 1.2.3", "", "")] {
            for w in ["100000", "120000", "150000"] {
                let set = if start.is_empty() {
                    format!(r#"{{"model":"opus","agent":"mine","env":{{{env}}},"autoCompactWindow":{w},"hooks":{{{four}}}}}"#)
                } else {
                    format!(r#"{{"model":"opus","agent":"mine","env":{{{env},"CLAUDE_CODE_DISABLE_WORKFLOWS":"1","CLAUDE_CODE_DISABLE_TERMINAL_TITLE":"1"}},"autoCompactWindow":{w},"hooks":{{{three}}},"enableArtifact":false}}"#)
                };
                let (d, s) = setup(&format!("own-agent-{}-{w}", start.len()));
                let s = Setup { home_var: None, ..s };
                let home = d.join("home");
                let file = put_golden(&d, &set, start, lean);
                fs::write(d.join("stub").join("server-fewer"), format!("scope=user\ncommand={ME}\narg=mcp\n")).unwrap();
                let what = format!("{v}, {w}");
                let theirs = json_of(&format!(r#"{{"model":"opus","agent":"mine","env":{{{env}}},"autoCompactWindow":{w}}}"#));
                let quiet = |out: &str| !out.contains("autoCompactWindow") && !restart_said(out);
                let window = |file: &Path| json_in(file).get(savers::WINDOW_KEY).map(|x| x.to_string());
                let yes = Opts { yes: true, ..Opts::default() };
                let (code, out, err) = talk(install, &s, yes, false, "");
                assert!(code == 0 && err.is_empty() && quiet(&out), "{what}: {out}{err}");
                assert_eq!(window(&file).as_deref(), Some(w), "{what}: {out}");
                // (the record left empty, a record still; fewer on since it was, said as an update)
                let cfg = config::read(&home);
                assert_eq!((config::get(&cfg, "savers.start"), config::get(&cfg, "savers.lean")), (Some(""), Some("")), "{what}");
                assert_eq!(config::get(&cfg, "savers.on"), Some("2026-11-20T10:00:00"), "{what}");
                assert!(flat(&out).contains("✓ fewer is brought up to this version (a copy of the file before this change: ") && !out.contains("86%"), "{what}: {out}");
                for flow in [ON, install as Flow] {
                    let (code, out, _) = talk(flow, &s, yes, false, "");
                    assert!(code == 0 && quiet(&out), "{what}: {out}");
                    assert_eq!(window(&file).as_deref(), Some(w), "{what}: {out}");
                    assert_eq!(config::get(&config::read(&home), "savers.on"), Some("2026-11-20T10:00:00"), "{what}");
                }
                let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
                assert_eq!((code, out), (0, off_said()), "{what}");
                assert_eq!(json_in(&file), theirs, "{what}");
                let (code, out, _) = talk(uninstall, &s, yes, false, "");
                assert!(code == 0 && quiet(&out), "{what}: {out}");
                assert_eq!(json_in(&file), theirs, "{what}");
                fs::remove_dir_all(&d).unwrap();
            }
        }
    }

    #[test]
    fn with_their_own_agent_the_time_is_an_update() {
        // (1.2.0 to 1.2.3 over the developer's own agent and both lean env values set before
        // fewer: nothing recorded (savers.start and savers.lean empty), the read-ahead hook with no
        // time. The update, fewer on and an install in a terminal give it its time as an update of
        // fewer that is on: the token card's start kept, no first-time plan, no question)
        let q = |x: &str| crate::json::Json::from(x).to_string();
        let hook = |event: &str, matcher: &str, which: &str| format!(r#"{}:[{{{matcher}"hooks":[{{"type":"command","command":{}}}]}}]"#, q(event), q(&savers::command(None, ME, which)));
        let four = [hook("PostToolUse", r#""matcher":"Bash","#, "post-bash"), hook("SessionStart", "", "start"), hook("PreCompact", "", "precompact"), hook("UserPromptSubmit", "", "ahead")].join(",");
        let set = format!(r#"{{"model":"opus","agent":"mine","env":{{"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off"}},"hooks":{{{four}}}}}"#);
        let yes = Opts { yes: true, ..Opts::default() };
        for way in ["update", "on", "terminal"] {
            let (d, s) = setup(&format!("own-agent-time-{way}"));
            let s = Setup { home_var: None, ..s };
            let home = d.join("home");
            let file = put_golden(&d, &set, "", "");
            fs::write(d.join("stub").join("server-fewer"), format!("scope=user\ncommand={ME}\narg=mcp\n")).unwrap();
            let (code, out, err) = match way {
                "update" => talk(install, &s, yes, false, ""),
                "on" => talk(ON, &s, yes, false, ""),
                _ => talk(install, &s, Opts::default(), true, ""),
            };
            assert_eq!((code, err.as_str()), (0, ""), "{way}: {out}");
            assert_eq!(json_in(&file), json_of(&timed(&set)), "{way}: {out}");
            let cfg = config::read(&home);
            assert_eq!((config::get(&cfg, "savers.on"), config::get(&cfg, "savers.off"), config::get(&cfg, "savers.start"), config::get(&cfg, "savers.lean")), (Some("2026-11-20T10:00:00"), Some(""), Some(""), Some("")), "{way}");
            if way == "on" {
                assert_eq!(out, "✓ Fewer is on. To turn it off: fewer off\n");
            } else {
                let said = flat(&out);
                assert!(said.contains("✓ fewer is brought up to this version (a copy of the file before this change: ") && !said.contains("86%") && !said.contains("Turn fewer on") && !said.contains("[y/N]"), "{way}: {out}");
            }
            // a second update: on already
            let (code, out, _) = talk(install, &s, yes, false, "");
            assert!(code == 0 && out.contains("fewer is on already in"), "{way}: {out}");
            fs::remove_dir_all(&d).unwrap();
        }
    }

    #[test]
    fn with_their_own_agent_fewers_hooks_say_it_is_on() {
        // (1.2.4 to 1.2.12 over the developer's own agent and both lean env values set before fewer:
        // nothing recorded (savers.start and savers.lean empty) and fewer's hooks with their time, so
        // neither the record nor an untimed hook says fewer is on: its own hooks there do, the store
        // saying it went on. An update that writes the settings (1.2.12's naming a fewer that moved
        // since, its hooks pointed at this one; 1.2.4's, this version adding the SessionEnd hook and
        // read-ahead's next parts), and fewer on, keep the token card's start (savers.on) and say it
        // as an update, in a terminal too with no question. No FEWER_HOME, as real installs)
        let q = |x: &str| crate::json::Json::from(x).to_string();
        let entry = |at: &str, which: &str, matcher: &str, time: &str| format!(r#"{{{matcher}"hooks":[{{"type":"command","command":{}{time}}}]}}"#, q(&savers::command(None, at, which)));
        let bash = r#""matcher":"Bash","#;
        // (as 1.2.12 wrote them, and 1.2.4: the read-ahead hook with its 120 seconds)
        let v1_2_12 = |at: &str| {
            format!(
                r#""PostToolUse":[{}],"SessionStart":[{}],"PreCompact":[{}],"UserPromptSubmit":[{},{},{}],"SessionEnd":[{}]"#,
                entry(at, "post-bash", bash, ""),
                entry(at, "start", "", ""),
                entry(at, "precompact", "", ""),
                entry(at, "ahead", "", r#","timeout":120"#),
                entry(at, "ahead-2", "", ""),
                entry(at, "ahead-3", "", ""),
                entry(at, "end", "", "")
            )
        };
        let v1_2_4 = |at: &str| format!(r#""PostToolUse":[{}],"SessionStart":[{}],"PreCompact":[{}],"UserPromptSubmit":[{}]"#, entry(at, "post-bash", bash, ""), entry(at, "start", "", ""), entry(at, "precompact", "", ""), entry(at, "ahead", "", r#","timeout":120"#));
        let env = r#""CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT":"0","CLAUDE_CODE_TOTAL_TOKENS_REMINDER":"off""#;
        let own = |hooks: &str| format!(r#"{{"model":"opus","agent":"mine","env":{{{env}}},"hooks":{{{hooks}}}}}"#);
        let theirs = json_of(&format!(r#"{{"model":"opus","agent":"mine","env":{{{env}}}}}"#));
        // (this version's: its hooks as timed writes them, naming this fewer)
        let now_set = timed(&own(&format!(r#""PostToolUse":[{}],"SessionStart":[{}],"PreCompact":[{}],"UserPromptSubmit":[{}]"#, entry(ME, "post-bash", bash, ""), entry(ME, "start", "", ""), entry(ME, "precompact", "", ""), entry(ME, "ahead", "", ""))));
        let yes = Opts { yes: true, ..Opts::default() };
        for (n, (v, set)) in [("1.2.12, fewer moved since", own(&v1_2_12("/usr/local/bin/fewer"))), ("1.2.4", own(&v1_2_4(ME)))].into_iter().enumerate() {
            for way in ["update", "terminal", "on"] {
                let (d, s) = setup(&format!("own-agent-hooked-{n}-{way}"));
                let s = Setup { home_var: None, ..s };
                let home = d.join("home");
                let file = put_golden(&d, &set, "", "");
                fs::write(d.join("stub").join("server-fewer"), format!("scope=user\ncommand={ME}\narg=mcp\n")).unwrap();
                let (code, out, err) = match way {
                    "update" => talk(install, &s, yes, false, ""),
                    "on" => talk(ON, &s, yes, false, ""),
                    _ => talk(install, &s, Opts::default(), true, ""),
                };
                assert_eq!((code, err.as_str()), (0, ""), "{v}, {way}: {out}");
                assert_eq!(json_in(&file), json_of(&now_set), "{v}, {way}: {out}");
                let cfg = config::read(&home);
                assert_eq!((config::get(&cfg, "savers.on"), config::get(&cfg, "savers.off"), config::get(&cfg, "savers.start"), config::get(&cfg, "savers.lean")), (Some("2026-11-20T10:00:00"), Some(""), Some(""), Some("")), "{v}, {way}");
                if way == "on" {
                    assert_eq!(out, "✓ Fewer is on. To turn it off: fewer off\n", "{v}");
                } else {
                    let said = flat(&out);
                    assert!(said.contains("✓ fewer is brought up to this version (a copy of the file before this change: ") && !said.contains("86%") && !said.contains("Turn fewer on") && !said.contains("[y/N]"), "{v}, {way}: {out}");
                }
                // a second update: on already; off: their settings as they were
                let (code, out, _) = talk(install, &s, yes, false, "");
                assert!(code == 0 && out.contains("fewer is on already in"), "{v}, {way}: {out}");
                let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
                assert_eq!((code, out), (0, off_said()), "{v}, {way}");
                assert_eq!(json_in(&file), theirs, "{v}, {way}");
                fs::remove_dir_all(&d).unwrap();
            }
        }
        // the old cases, as they were: the store saying fewer was turned off (its hooks put back by
        // hand) stays off; no store at all, a first install: fewer on from now
        let (d, s) = setup("own-agent-hooked-off");
        let s = Setup { home_var: None, ..s };
        let file = put_golden(&d, &own(&v1_2_4(ME)), "", "");
        config::set(&d.join("home"), "savers.off", "2026-11-25T10:00:00").unwrap();
        fs::write(d.join("stub").join("server-fewer"), format!("scope=user\ncommand={ME}\narg=mcp\n")).unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && out.contains("fewer is off, as it was turned off (") && json_in(&file) == json_of(&own(&v1_2_4(ME))), "{out}");
        fs::remove_dir_all(d.join("home")).unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        let on = config::get(&config::read(&d.join("home")), "savers.on").map(str::to_string);
        assert!(code == 0 && on.is_some_and(|t| t.len() == 19 && t != "2026-11-20T10:00:00") && json_in(&file) == json_of(&now_set), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_update_gives_read_ahead_its_time() {
        // (1.2.0 to 1.2.3 wrote the read-ahead hook with no "timeout", so Claude Code stopped it
        // at 30 seconds and dropped what it had found: the update (fewer update runs this
        // version's install --yes) and fewer on give it HOOK_SECS, said as an update, and change
        // nothing else; off and uninstall take it out whole. 1.2.1 to 1.2.3 left 1.2.0's settings
        // and record without the window line and its claim)
        let yes = Opts { yes: true, ..Opts::default() };
        for way in ["update", "on", "off", "uninstall"] {
            let (d, s) = setup(&format!("hook-time-{way}"));
            let home = d.join("home");
            let (_, set, start, _, set_after, lean) = golden(&home).swap_remove(1);
            let set = set.replace(r#""autoCompactWindow":100000,"#, "");
            assert_eq!(timed(&set), set_after);
            let file = put_golden(&d, &set, start, &lean);
            if way == "update" {
                // a dry run first: said as an update, nothing changed
                let general = format!("{}\n", wrapped("", "", &format!("fewer is on; this version brings it up to date in {} (a copy of the file is kept first) and in its agents' files.", tilde(&file))));
                for (flow, then) in [(ON_DRY, "Dry run: nothing was changed. fewer on turns it on; fewer off turns it off.\n"), (PREVIEW, "")] {
                    let (code, out, _) = talk(flow, &s, Opts::default(), false, "");
                    assert_eq!((code, out), (0, format!("{general}{}{then}", tools_bullet())));
                    assert_eq!(json_in(&file), json_of(&set));
                }
            }
            let (code, out, err) = match way {
                "update" => talk(install, &s, yes, false, ""),
                "on" => talk(ON, &s, yes, false, ""),
                "off" => talk(OFF, &s, Opts::default(), false, ""),
                _ => talk(uninstall, &s, yes, false, ""),
            };
            assert_eq!((code, err.as_str()), (0, ""), "{way}: {out}");
            assert!(!out.contains("autoCompactWindow") && !restart_said(&out), "{way}: {out}");
            if way == "off" || way == "uninstall" {
                assert_eq!(json_in(&file), json_of(r#"{"model":"opus"}"#), "{way}: {out}");
                if way == "off" {
                    assert_eq!(out, off_said());
                } else {
                    assert!(out.contains("UserPromptSubmit hook removed") && out.ends_with(&gone_said()), "{out}");
                }
                fs::remove_dir_all(&d).unwrap();
                continue;
            }
            assert_eq!(json_in(&file), json_of(&set_after), "{way}: {out}");
            if way == "on" {
                // (an update from before 1.2.16: the smaller start's tools decided, and said)
                assert_eq!(out, format!("✓ Fewer is on. To turn it off: fewer off\n{}", tools_said()));
            } else {
                let said = flat(&out);
                assert!(said.contains("✓ fewer is brought up to this version (a copy of the file before this change: ") && !said.contains("turns it on, 86%") && !said.contains("this version changes it in"), "{out}");
            }
            // the record as it was, and the token card's start
            let cfg = config::read(&home);
            assert_eq!((config::get(&cfg, "savers.on"), config::get(&cfg, "savers.start"), config::get(&cfg, "savers.lean")), (Some("2026-11-20T10:00:00"), Some(""), Some(lean.as_str())), "{way}");
            // a second update, and fewer on: on already
            let text = fs::read_to_string(&file).unwrap();
            let (code, out, _) = talk(install, &s, yes, false, "");
            assert!(code == 0 && out.contains("fewer is on already in"), "{way}: {out}");
            let (code, out, _) = talk(ON, &s, yes, false, "");
            assert_eq!((code, out.as_str()), (0, "Fewer is on already. To turn it off: fewer off\n"), "{way}");
            assert_eq!(fs::read_to_string(&file).unwrap(), text);
            // off: fewer's hooks out whole, the time with them
            let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
            assert_eq!((code, out), (0, off_said()), "{way}");
            assert_eq!(json_in(&file), json_of(r#"{"model":"opus"}"#), "{way}");
            fs::remove_dir_all(&d).unwrap();
        }
        // a time the person set on fewer's hook, shorter or longer, and a read-ahead hook of their
        // own with its time: kept by the update and fewer on (settings.json not written), never
        // said; off takes fewer's hook out with the time set on it, and leaves theirs
        let mine = r#"{"hooks":[{"type":"command","command":"my-check","timeout":10}]}"#;
        for t in ["20", "90"] {
            let (d, s) = setup(&format!("hook-time-theirs-{t}"));
            let home = d.join("home");
            let (_, set, start, _, _, lean) = golden(&home).swap_remove(1);
            let set = set.replace(r#""autoCompactWindow":100000,"#, "").replace(r#"hook ahead"}"#, &format!(r#"hook ahead","timeout":{t}}}"#)).replace(r#""UserPromptSubmit":["#, &format!(r#""UserPromptSubmit":[{mine},"#));
            // (this version's SessionEnd hook there too, as an update from 1.2.8 on finds it)
            let set = timed(&set);
            let file = put_golden(&d, &set, start, &lean);
            let text = fs::read_to_string(&file).unwrap();
            let (code, out, _) = talk(install, &s, yes, false, "");
            assert!(code == 0 && flat(&out).contains(&format!("its agents' files are brought up to this version ({} unchanged)", tilde(&file))), "{t}: {out}");
            let (code, out, _) = talk(ON, &s, yes, false, "");
            assert_eq!((code, out.as_str()), (0, "Fewer is on already. To turn it off: fewer off\n"), "{t}");
            assert_eq!(fs::read_to_string(&file).unwrap(), text, "{t}");
            let (code, _, _) = talk(OFF, &s, Opts::default(), false, "");
            assert_eq!(code, 0);
            assert_eq!(json_in(&file), json_of(&format!(r#"{{"model":"opus","hooks":{{"UserPromptSubmit":[{mine}]}}}}"#)), "{t}");
            // fewer on again, and an install after uninstall: fewer's hook back with the time they
            // set (kept in fewer's record while the hook was out), theirs as it was
            // (and read-ahead's next parts after it, with Claude Code's own time)
            let more: String = (2..=crate::ahead::MORE + 1)
                .map(|k| format!(r#",{{"hooks":[{{"type":"command","command":{}}}]}}"#, crate::json::Json::from(savers::command(home.to_str(), ME, &format!("ahead-{k}")).as_str())))
                .collect();
            let back = format!(r#"[{mine},{{"hooks":[{{"type":"command","command":{},"timeout":{t}}}]}}{more}]"#, crate::json::Json::from(savers::command(home.to_str(), ME, "ahead").as_str()));
            let ahead = |file: &Path| json_in(file).get("hooks").and_then(|h| h.get("UserPromptSubmit")).map(|l| l.to_string());
            let kept = || config::get(&config::read(&home), "savers.ahead_time").map(str::to_string);
            assert_eq!(kept().as_deref(), Some(t));
            // (fewer off let go of the tools it left out: decided again, and said)
            let (code, out, _) = talk(ON, &s, yes, false, "");
            assert_eq!((code, out), (0, format!("✓ Fewer is on. To turn it off: fewer off\n{}", tools_said())), "{t}");
            assert_eq!(ahead(&file), Some(back.clone()), "{t}");
            assert_eq!(kept().as_deref(), Some(""), "{t}");
            let (code, out, _) = talk(uninstall, &s, yes, false, "");
            assert!(code == 0 && out.ends_with(&gone_said()), "{t}: {out}");
            assert_eq!(kept().as_deref(), Some(t));
            let (code, out, _) = talk(install, &s, yes, false, "");
            assert_eq!(code, 0, "{t}: {out}");
            assert_eq!(ahead(&file), Some(back), "{t}: {out}");
            fs::remove_dir_all(&d).unwrap();
        }
    }

    #[test]
    fn ten_x_mode_by_itself_and_its_undo() {
        // on by itself: written, the developer's own settings kept, a copy of the file as it was
        let (d, s) = setup("savers");
        fs::create_dir_all(d.join("claude")).unwrap();
        let file = d.join("claude").join("settings.json");
        let theirs = "{\n  \"model\": \"opus\",\n  \"autoCompactWindow\": 400000\n}\n";
        fs::write(&file, theirs).unwrap();
        let (code, out, err) = talk(install, &s, Opts::default(), true, "y\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        // (and no question of the plugin: it is added)
        assert_eq!(out.matches("[y/N]").count(), 1, "{out}");
        // (the developer's window is theirs: kept, and not mentioned)
        assert!(!out.contains("autoCompactWindow") && !restart_said(&out), "{out}");
        let h = d.join("home").display().to_string();
        assert!(flat(&out).contains("✓ fewer is on (a copy of the file before this change: ") && flat(&out).ends_with(&flat(&format!("new Claude Code chats get all of it; older chats you reopen get its shorter outputs and read-ahead.\n✓ fewer's slash commands are in Claude Code: type /fewer in a chat (/fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory, /fewer-claude-md[-on|-off]).\n{}{USE_LINE}", plugin_added()))), "{out}");
        let now = fs::read_to_string(&file).unwrap();
        let h_cmd = hook_home(Path::new(&h));
        assert!(now.starts_with("{\n  \"model\": \"opus\",\n  \"autoCompactWindow\": 400000,\n  \"hooks\": {\n") && now.contains(&format!("FEWER_HOME={h_cmd} /opt/fewer/bin/fewer hook precompact")), "{now}");
        let copies = |d: &Path| -> Vec<PathBuf> { fs::read_dir(d.join("claude")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("settings.json.before-fewer-")).collect() };
        assert_eq!(copies(&d).len(), 1);
        assert_eq!(fs::read_to_string(&copies(&d)[0]).unwrap(), theirs);
        let original = copies(&d).remove(0);
        // the status, then the one command that takes it back (no question), then on again
        let (code, out, _) = talk(|s, _, t| tenx_status(s, t), &s, Opts::default(), false, "");
        assert!(code == 0 && out.starts_with(&format!("fewer is on in {} since ", file.display())) && out.ends_with(". To turn it off: fewer off\n") && !out.contains("UTC"), "{out}");
        // (the line Fewer's plugin shows above the prompt: none while fewer is off or out, and
        // counted again at the next start once it is on again)
        let line_file = d.join("home").join(crate::tokens::LINE);
        let line = || crate::json::parse(&fs::read(&line_file).unwrap()).unwrap().get("text").and_then(crate::json::Json::str).map(str::to_string);
        crate::tokens::write_line(&d.join("home"), "Fewer: on since Nov 29").unwrap();
        // (the list of what it takes out: for --dry-run; done, one line)
        let (code, out, _) = talk(|s, _, t| tenx_off(s, true, t), &s, Opts::default(), false, "");
        assert!(code == 0 && out.ends_with("Dry run: nothing was changed.\n") && !flat(&out).contains(OFF_CHATS) && fs::read_to_string(&file).unwrap() == now, "{out}");
        assert_eq!(line().as_deref(), Some("Fewer: on since Nov 29"));
        assert_eq!(copies(&d), std::slice::from_ref(&original));
        assert!(flat(&out).starts_with(&format!("fewer off takes fewer out of {} (a copy of the file is kept first): PostToolUse hook removed, SessionStart hook removed, PreCompact hook removed, ", tilde(&file))) && flat(&out).contains("agent removed"), "{out}");
        let (code, out, err) = talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
        assert_eq!((code, err.as_str(), out), (0, "", off_said()));
        assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
        assert_eq!(line().as_deref(), Some(""));
        assert!(["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md"].iter().all(|f| !d.join("claude").join("agents").join(f).exists()));
        assert_eq!(copies(&d).len(), 2);
        let fewers = copies(&d).into_iter().find(|p| *p != original).unwrap();
        assert_eq!(fs::read_to_string(&fewers).unwrap(), now);
        let (_, out, _) = talk(|s, _, t| tenx_status(s, t), &s, Opts::default(), false, "");
        assert_eq!(out, "fewer is off. To turn it on: fewer on\n");
        // (off already, with a line an earlier version left there: none)
        crate::tokens::write_line(&d.join("home"), "Fewer: on since Nov 29").unwrap();
        let (_, out, _) = talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
        assert_eq!(out, "fewer is off already.\n");
        assert_eq!(line().as_deref(), Some(""));
        // `fewer on` itself: one line, and one when it is on already
        let (code, out, _) = talk(|s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Quiet).map(|ok| if ok { 0 } else { 1 }), &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("✓ Fewer is on. To turn it off: fewer off\n{}", tools_said())));
        // (the line due at the next start: its file's time set back)
        assert_eq!(fs::metadata(&line_file).unwrap().modified().unwrap(), std::time::UNIX_EPOCH);
        assert_eq!(fs::read_to_string(&file).unwrap(), now);
        // (the file as the copy from before fewer holds it: that copy is the one, none made again)
        assert_eq!(copies(&d).len(), 2);
        let (_, out, _) = talk(|s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Quiet).map(|ok| if ok { 0 } else { 1 }), &s, Opts::default(), false, "");
        assert_eq!(out, "Fewer is on already. To turn it off: fewer off\n");
        // only the agents' files left (the settings changed by hand): fewer off takes them too
        fs::write(&file, theirs).unwrap();
        let (_, out, _) = talk(|s, _, t| tenx_off(s, true, t), &s, Opts::default(), false, "");
        assert!(out.contains("\n  fewer's agents' files.\n"), "{out}");
        let (_, out, _) = talk(|s, _, t| tenx_off(s, false, t), &s, Opts::default(), false, "");
        assert!(out == off_said() && !d.join("claude").join("agents").join("fewer-lean.md").exists(), "{out}");
        // uninstall: the MCP server and fewer go under one yes; the developer's window stays
        // (each names the copy that holds the file as it was: theirs from before fewer, fewer's)
        let (_, out, _) = talk(|s, o, t| tenx_step(s, o, t, Path::new(ME), Plan::Show).map(|ok| if ok { 0 } else { 1 }), &s, Opts::default(), false, "");
        assert!(flat(&out).contains(&format!("✓ fewer is on (a copy of the file before this change: {}): ", tilde(&original))), "{out}");
        crate::tokens::write_line(&d.join("home"), "Fewer: on since Nov 29").unwrap();
        let (code, out, err) = talk(uninstall, &s, Opts::default(), true, "y\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert_eq!(line().as_deref(), Some(""));
        assert!(out.contains("take out fewer (PostToolUse hook removed, SessionStart hook removed, PreCompact hook removed, ") && out.contains("agent removed"), "{out}");
        assert!(out.contains(&format!(" (a copy of the file before this change: {}).\n", fewers.display())), "{out}");
        assert_eq!(fs::read_to_string(&file).unwrap(), theirs);
        assert!(!d.join("stub").join("server-fewer").exists());
        // install, off, on, theirs again by hand, on, uninstall: a copy of each different file the
        // settings passed through (theirs, fewer's), none twice
        let mut kept = copies(&d);
        kept.sort();
        let mut both = vec![original, fewers];
        both.sort();
        assert_eq!(kept, both);
        fs::remove_dir_all(&d).unwrap();

        // settings.json that fewer cannot read: not turned on, left as it is
        let (d2, s2) = setup("savers-bad");
        fs::create_dir_all(d2.join("claude")).unwrap();
        fs::write(d2.join("claude").join("settings.json"), "{ // mine\n}").unwrap();
        let (code, out, _) = talk(install, &s2, Opts::default(), true, "y\n");
        assert_eq!(code, 0);
        assert_eq!(out.matches("[y/N]").count(), 1, "{out}");
        assert!(out.contains("fewer is not turned on: ") && out.contains("left as it is"), "{out}");
        assert_eq!(fs::read_to_string(d2.join("claude").join("settings.json")).unwrap(), "{ // mine\n}");
        // an agent file of someone else's: not turned on, nothing written
        let (d3, s3) = setup("savers-theirs");
        fs::create_dir_all(d3.join("claude").join("agents")).unwrap();
        fs::write(d3.join("claude").join("agents").join("fewer-lean-workflow.md"), "mine\n").unwrap();
        let (code, _, err) = talk(install, &s3, Opts::default(), true, "y\nn\n");
        assert_eq!(code, 1);
        assert!(err.contains("is someone else's agent; it is left as it is"), "{err}");
        assert!(!d3.join("claude").join("settings.json").exists() && !d3.join("claude").join("agents").join("fewer-lean.md").exists());
        fs::remove_dir_all(&d2).unwrap();
        fs::remove_dir_all(&d3).unwrap();
    }

    #[test]
    fn off_and_uninstall_say_to_start_new_chats() {
        // (a chat begun with fewer keeps fewer's rules when it is reopened, Claude Code keeping the
        // setup a chat began with (2.1.332, checks/oldchat_check.py): said once fewer is out, by
        // off and by uninstall, also where claude is not found; never by a dry run, nor when fewer
        // was off already or was never in the settings)
        let (d, s) = setup("new-chats");
        let yes = Opts { yes: true, ..Opts::default() };
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        let (code, out, _) = talk(OFF_DRY, &s, Opts::default(), false, "");
        assert!(code == 0 && !flat(&out).contains(OFF_CHATS), "{out}");
        let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, off_said()));
        let (_, out, _) = talk(OFF, &s, Opts::default(), false, "");
        assert_eq!(out, "fewer is off already.\n");
        // on again, then uninstall: its dry run says nothing of it; the uninstall says it once, last
        assert_eq!(talk(ON, &s, yes, false, "").0, 0);
        let (code, out, _) = talk(uninstall, &s, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && !flat(&out).contains(GONE_CHATS), "{out}");
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && out.ends_with(&gone_said()) && flat(&out).matches(GONE_CHATS).count() == 1, "{out}");
        // claude not found: fewer is still taken out of the settings (exit 3), and it is said
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        let no_claude = Setup { claude: Some(Err("Claude Code (claude) is not on PATH".into())), ..s };
        let (code, out, _) = talk(uninstall, &no_claude, yes, false, "");
        assert!(code == 3 && out.ends_with(&format!("{}\n", wrapped("", "", GONE_CHATS))), "{out}");
        fs::remove_dir_all(&d).unwrap();
        // fewer's MCP server alone (Claude Code's folder not known, so fewer never went on): nothing
        // of it to say
        let (d, mut s) = setup("new-chats-server-only");
        s.places = places(&[]);
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && out.ends_with("Removed from Claude Code.\n") && !flat(&out).contains(GONE_CHATS), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_claude_md_switch_follows_fewer_on() {
        // (GitHub issue #1) the agents' files follow `subagents_claude_md = on` in the store's
        // config, at install and at every `fewer on`, on already or not; off and uninstall take
        // them out whichever text they have; a line meant for it that does not say what it seems
        // to is said each time (the switch never left off unsaid). The main session's rules carry
        // the CLAUDE.md rules into each agent's job whatever the switch says: its file never
        // changes with it
        let (d, s) = setup("claude-md");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let agents = d.join("claude").join("agents");
        let worker = || fs::read_to_string(agents.join("fewer-worker.md")).unwrap();
        let lean = || fs::read_to_string(agents.join("fewer-lean.md")).unwrap();
        let words = "then every agent lean, its job with the CLAUDE.md rules it must keep: the Agent tool's";
        let config_file = tilde(&config::path(&home));
        let settings_json = d.join("claude").join("settings.json");
        let (md_on, md_off) = (wrapped("  ", "  ", CLAUDE_MD_ON), wrapped("  ", "  ", CLAUDE_MD_OFF));
        let done = "✓ Fewer is on. To turn it off: fewer off\n";
        let already = "Fewer is on already. To turn it off: fewer off\n";
        let (done_on, done_off) = (format!("{done}{md_on}\n"), format!("{done}{md_off}\n"));
        // on (no line, the default since 1.3): install's screen says they start with the files as
        // Claude Code's own helpers do, how to start them without, and that Claude is told to
        // carry the rules; the worker has no omitClaudeMd; nothing said under the done line
        let (code, out, err) = talk(install, &s, yes, false, "");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(flat(&out).contains("The agents it starts in workflows and subagents are lean: they start without your add-ons, to keep each step small, but with your CLAUDE.md files, as Claude Code's own helpers do (fewer claude-md off starts them without, which makes each step smaller), and fewer's rules tell Claude to put the CLAUDE.md rules they must keep into the job it writes for them. Every file change"), "{out}");
        assert!(![&md_on, &md_off].iter().any(|l| flat(&out).contains(&flat(l))) && !out.contains("New in 1.3") && !out.contains(&format!("{config_file}: ")), "{out}");
        assert!(!worker().contains("omitClaudeMd") && lean().contains(words), "{}", worker());
        let settings = fs::read_to_string(&settings_json).unwrap();
        let main = lean();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        // off by the old name's line (1.2.x's, the person's own choice: kept off), Fewer on
        // already: `fewer on` writes the agents' files for it and says so, and says it at each
        // `fewer on` (the default's other state, as 1.2.x said the switch on); Claude Code's
        // settings stay as they are
        config::set(&home, "subagents_claude_md", "off").unwrap();
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, done_off.clone()));
        assert!(worker().contains("\nomitClaudeMd: true\n---\n") && lean() == main, "{}", worker());
        assert_eq!(fs::read_to_string(&settings_json).unwrap(), settings);
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("{already}{md_off}\n")));
        // the new name's line beside it: it counts, and one note says so
        config::set(&home, "claude_md", "on").unwrap();
        let both = format!("{config_file}: both claude_md and subagents_claude_md (its old name) are set; only claude_md counts (on), and fewer claude-md on takes the old line out.");
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("{done_on}{}\n", wrapped("  ", "  ", &both))));
        assert!(!worker().contains("omitClaudeMd") && lean() == main, "{}", worker());
        config::remove_lines(&home, "subagents_claude_md", &|_| true).unwrap();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        // a value neither on nor off is off, and said: a dry run says the files would be written
        // again for the line, with the note, and changes nothing; `fewer on` writes them, says the
        // switch is off now, with the note, and both again at the next `fewer on`
        config::set(&home, "claude_md", "yes").unwrap();
        let note = format!("{config_file}: `claude_md = yes` is neither on nor off, so it is off (to turn it on: fewer claude-md on).");
        let (code, out, _) = talk(ON_DRY, &s, Opts::default(), false, "");
        assert_eq!((code, flat(&out)), (0, format!("fewer is on; its agents' files would be written again for the claude_md line ({} unchanged): subagents and workflows would start without your CLAUDE.md files. {note}", settings_json.display())));
        assert!(!worker().contains("omitClaudeMd"), "{}", worker());
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("{done_off}{}\n", wrapped("  ", "  ", &note))));
        assert!(worker().contains("\nomitClaudeMd: true\n---\n") && lean().contains(words), "{}", worker());
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("{already}{md_off}\n{}\n", wrapped("  ", "  ", &note))));
        // the old line GitHub issue #1 suggests, its comment and all, no claude_md line: on, said
        // once as it was just turned on, and nothing more
        config::remove_lines(&home, "claude_md", &|_| true).unwrap();
        config::set(&home, "subagents_claude_md", "on    # off by default").unwrap();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done_on);
        assert!(!worker().contains("omitClaudeMd") && lean() == main, "{}", worker());
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        // an update (install again with Fewer on) says nothing of it while it is on; with the
        // switch turned off since, it writes the files again for it, and says so
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && out.contains(&format!("fewer is on already in {}.\n", settings_json.display())) && !out.contains("CLAUDE.md"), "{out}");
        config::remove_lines(&home, "subagents_claude_md", &|_| true).unwrap();
        config::set(&home, "claude_md", "off").unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && flat(&out).contains(&format!("✓ fewer is on; its agents' files are written again for the claude_md line ({} unchanged). {}", tilde(&settings_json), flat(&md_off))), "{out}");
        assert!(worker().contains("\nomitClaudeMd: true\n---\n") && lean().contains(words), "{}", worker());
        // the line taken out (the default again): said once as just turned on; then fewer off:
        // the files go whichever text they have
        config::remove_lines(&home, "claude_md", &|_| true).unwrap();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done_on);
        let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, off_said()));
        assert!(["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md"].iter().all(|f| !agents.join(f).exists()));
        // Fewer off, the switch off: `fewer on --dry-run` says they start without the files and
        // how to give them; `fewer on` writes them so at once, and says it
        config::set(&home, "claude_md", "OFF").unwrap();
        let (code, out, _) = talk(ON_DRY, &s, Opts::default(), false, "");
        assert!(code == 0 && flat(&out).contains("The agents it starts in workflows and subagents are lean: they start without your CLAUDE.md files and add-ons, to keep each step small (the job Claude writes for them is all they get, and fewer's rules tell Claude to put the CLAUDE.md rules they must keep into it; to give them your CLAUDE.md files too: fewer claude-md on). Every file change") && !flat(&out).contains(&flat(&md_off)), "{out}");
        // (fewer off let go of the tools it left out: decided again, and said)
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, format!("{done_off}{}", tools_said()));
        assert!(worker().contains("\nomitClaudeMd: true\n---\n") && lean() == main, "{}", worker());
        // uninstall: the files go too
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert_eq!(code, 0, "{out}");
        assert!(["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md"].iter().all(|f| !agents.join(f).exists()), "{out}");
        // a key like the switch that is not it: install's screen says so in its list of changes,
        // once (not again after its question); `fewer on` says it under its line
        config::remove_lines(&home, "claude_md", &|_| true).unwrap();
        config::set(&home, "CLAUDE_MD", "off").unwrap();
        // (1.3, the review of 2026-12-09: with no line that counts, such a line leaves the switch
        // off, as 1.2.x had it: a typo never gives the agents the files unsaid)
        let note = format!("{config_file}: `CLAUDE_MD = off` is not read: the switch is written claude_md, so it is off (to turn it on: fewer claude-md on).");
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && flat(&out).matches(&note).count() == 1 && flat(&out).contains(&format!("- {note}")) && !out.contains("New in 1.3"), "{out}");
        assert!(worker().contains("\nomitClaudeMd: true\n"), "{}", worker());
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("{already}{md_off}\n{}\n", wrapped("  ", "  ", &note))));
        // a line about it with no `=` (which the config's readers skip): said at `fewer on` too
        config::remove_lines(&home, "CLAUDE_MD", &|_| true).unwrap();
        let kept = fs::read_to_string(config::path(&home)).unwrap();
        fs::write(config::path(&home), format!("{}\nclaude_md: off\n", kept.trim_end())).unwrap();
        let note = format!("{config_file}: `claude_md: off` is not read: the switch is written claude_md = on or off, so it is off (to turn it on: fewer claude-md on).");
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, format!("{already}{md_off}\n{}\n", wrapped("  ", "  ", &note))));
        fs::remove_dir_all(&d).unwrap();
    }

    /// A worker's file as 1.2.x wrote it by default (its head byte for byte; its rules cut short).
    const WORKER_1_2: &str = "---\nname: fewer-worker\ndescription: fewer: one job\ntools: Bash, Read, Edit, Write\nomitClaudeMd: true\n---\n<!-- fewer's lean mode: written by fewer install; uninstall removes it -->\nYou are a helper of Claude Code (1.2) doing one job in the user's repository.\n";

    #[test]
    fn the_claude_md_default_is_said_once_after_fewer_off_by_tools_and_in_a_dry_run() {
        // (the review of 2026-12-09) a 1.2.x person who had fewer off at the update (its `fewer
        // off` took the worker's file away, and the update says only that it is off) hears of the
        // new default at `fewer on`, once; `fewer tools all` over a 1.2.x worker's file says it as
        // it writes the files again; a dry run over one says it too and writes nothing. A person
        // of 1.3 itself, off and on again, hears nothing of it
        let (d, s) = setup("claude-md-told");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let worker_file = d.join("claude").join("agents").join("fewer-worker.md");
        let worker = || fs::read_to_string(&worker_file).unwrap_or_default();
        let new = flat(CLAUDE_MD_NEW);
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && !out.contains("New in 1.3") && config::get(&config::read(&home), CLAUDE_MD_SAID) == Some("1.3"), "{out}");
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert!(code == 0 && !out.contains("New in 1.3"), "{out}");
        // 1.2.x's state at the update while off: no record, no worker's file
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        config::remove_lines(&home, CLAUDE_MD_SAID, &|_| true).unwrap();
        assert!(!worker_file.exists());
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && out.contains("fewer is off, as it was turned off") && !out.contains("CLAUDE.md"), "{out}");
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert!(code == 0 && out.starts_with("✓ Fewer is on.") && flat(&out).matches(&new).count() == 1 && out.matches("CLAUDE.md").count() == 1, "{out}");
        assert!(!worker().contains("omitClaudeMd"), "{}", worker());
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert!(code == 0 && !out.contains("New in 1.3"), "{out}");
        // a dry run over a 1.2.x worker's file (on already): said, nothing written
        fs::write(&worker_file, WORKER_1_2).unwrap();
        config::remove_lines(&home, CLAUDE_MD_SAID, &|_| true).unwrap();
        let (code, out, _) = talk(ON_DRY, &s, Opts::default(), false, "");
        assert!(code == 0 && out.contains("would be brought up to this version") && flat(&out).matches(&new).count() == 1, "{out}");
        assert_eq!(worker(), WORKER_1_2);
        // `fewer tools all` over it (the program updated without install running): said, once
        const TOOLS_ALL_FLOW: Flow = |s, _, t| tools_step(s, Some(true), t);
        let (code, out, _) = talk(TOOLS_ALL_FLOW, &s, Opts::default(), false, "");
        assert!(code == 0 && flat(&out).matches(&new).count() == 1, "{out}");
        assert!(!worker().contains("omitClaudeMd") && !worker().contains("(1.2)"), "{}", worker());
        let (code, out, _) = talk(TOOLS_ALL_FLOW, &s, Opts::default(), false, "");
        assert!(code == 0 && !out.contains("New in 1.3"), "{out}");
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert!(code == 0 && !out.contains("New in 1.3"), "{out}");
        // with the switch's line off, nothing new, the files kept without
        fs::write(&worker_file, WORKER_1_2).unwrap();
        config::remove_lines(&home, CLAUDE_MD_SAID, &|_| true).unwrap();
        config::set(&home, "claude_md", "off").unwrap();
        let (code, out, _) = talk(TOOLS_ALL_FLOW, &s, Opts::default(), false, "");
        assert!(code == 0 && !out.contains("New in 1.3") && worker().contains("\nomitClaudeMd: true\n"), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_update_from_1_2_brings_the_claude_md_default_said_once() {
        // (1.3) agents' files an earlier version wrote without the CLAUDE.md files (its default)
        // and no line for the switch in the config: the update (install again, Fewer on) or `fewer
        // on` writes them for the new default and says so in one line, once; with the person's
        // own line (the old name's, off or on), nothing new is said and their choice is kept
        let (d, s) = setup("claude-md-update");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let worker_file = d.join("claude").join("agents").join("fewer-worker.md");
        let worker = || fs::read_to_string(&worker_file).unwrap();
        let new = format!("{}\n", wrapped("  ", "  ", CLAUDE_MD_NEW));
        // (a worker's file as 1.2.x wrote it: without the files, its rules not this version's; a
        // fixed text, not made by this version's code)
        let old = || fs::write(&worker_file, WORKER_1_2).unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && !out.contains("New in 1.3"), "{out}");
        old();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && flat(&out).contains(&format!("they apply to new chats. {}", flat(CLAUDE_MD_NEW))) && out.contains(&new) && out.matches("CLAUDE.md").count() == 1, "{out}");
        assert!(!worker().contains("omitClaudeMd") && !worker().contains("(1.2)"), "{}", worker());
        // once: the next update and `fewer on` say nothing of it
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && !out.contains("New in 1.3"), "{out}");
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, "Fewer is on already. To turn it off: fewer off\n");
        // `fewer on` over such a file says it as well
        old();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, format!("✓ Fewer is on. To turn it off: fewer off\n{new}"));
        // the old line off: kept off, said as off, nothing new
        old();
        config::set(&home, "subagents_claude_md", "off").unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && !out.contains("New in 1.3") && flat(&out).contains(&flat(CLAUDE_MD_OFF)), "{out}");
        assert!(worker().contains("\nomitClaudeMd: true\n") && !worker().contains("(1.2)"), "{}", worker());
        // the old line on: on, as it was, nothing said
        old();
        config::set(&home, "subagents_claude_md", "on").unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && !out.contains("New in 1.3") && !out.contains("CLAUDE.md"), "{out}");
        assert!(!worker().contains("omitClaudeMd"), "{}", worker());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_helper_model_line_follows_fewer_on() {
        // `helper_model = <model>` in the store's config (savers::HELPER_MODEL_SWITCH: off unless
        // set, never a default): fewer-worker's file names the model, at install and at every
        // `fewer on`, on already or not, and `fewer claude-md` keeps it; with the line
        // taken out the file is byte for byte what it was. The main chat's agent, the workflow
        // session's and Claude Code's settings never change with it
        const MD_ON: Flow = |s, _, t| claude_md_step(s, Some(true), t);
        const MD_OFF: Flow = |s, _, t| claude_md_step(s, Some(false), t);
        let (d, s) = setup("helper-model");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let agents = d.join("claude").join("agents");
        let settings_json = d.join("claude").join("settings.json");
        let worker = || fs::read_to_string(agents.join("fewer-worker.md")).unwrap();
        let others = || (fs::read_to_string(agents.join("fewer-lean.md")).unwrap(), fs::read_to_string(agents.join("fewer-lean-workflow.md")).unwrap(), fs::read_to_string(&settings_json).unwrap());
        let done = "✓ Fewer is on. To turn it off: fewer off\n";
        let already = "Fewer is on already. To turn it off: fewer off\n";
        // no line: no agent's file names a model
        let (code, out, err) = talk(install, &s, yes, false, "");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let (plain, rest) = (worker(), others());
        assert!(plain.contains("\ntools: Bash, Read, Edit, Write\n---\n") && [&plain, &rest.0, &rest.1].iter().all(|t| !t.contains("\nmodel: ")), "{plain}");
        // the line set, Fewer on already: a dry run says the files would be written and changes
        // nothing; `fewer on` writes the worker's file for it, and nothing else
        config::set(&home, savers::HELPER_MODEL_SWITCH, "haiku").unwrap();
        let (code, out, _) = talk(ON_DRY, &s, Opts::default(), false, "");
        assert_eq!((code, flat(&out)), (0, format!("fewer is on; its agents' files would be brought up to this version ({} unchanged).", settings_json.display())));
        assert_eq!(worker(), plain);
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str()), (0, done));
        let with = worker();
        assert!(with.contains("\ntools: Bash, Read, Edit, Write\nmodel: haiku\n---\n"), "{with}");
        assert_eq!(with.replacen("model: haiku\n", "", 1), plain);
        assert_eq!(others(), rest);
        // on again: nothing left to do
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str()), (0, already));
        // `fewer claude-md off` writes the file for its own switch and keeps the line; on again
        // gives the same file back (1.2.x: on, then off, its default then)
        let (code, _, err) = talk(MD_OFF, &s, Opts::default(), false, "");
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(worker().contains("\ntools: Bash, Read, Edit, Write\nomitClaudeMd: true\nmodel: haiku\n---\n"), "{}", worker());
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, format!("{already}{}\n", wrapped("  ", "  ", CLAUDE_MD_OFF)));
        let (code, _, err) = talk(MD_ON, &s, Opts::default(), false, "");
        assert_eq!((code, err.as_str(), worker()), (0, "", with.clone()));
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        // the line taken out: `fewer on` gives the first file back byte for byte
        assert_eq!(config::remove_lines(&home, savers::HELPER_MODEL_SWITCH, &|_| true).unwrap(), 1);
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str(), worker()), (0, done, plain.clone()));
        // a word a switch is turned off with names no model: nothing to write
        config::set(&home, savers::HELPER_MODEL_SWITCH, "off").unwrap();
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str(), worker()), (0, already, plain.clone()));
        // the line again, a comment after it: the same file as before, the others and Claude
        // Code's settings as they were all along
        config::set(&home, savers::HELPER_MODEL_SWITCH, "haiku    # the cheaper one").unwrap();
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str(), worker()), (0, done, with.clone()));
        assert_eq!(others(), rest);
        // fewer off: the files go whichever text they have; `fewer on` writes the worker's with
        // the line at once
        let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, off_said()));
        assert!(["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md"].iter().all(|f| !agents.join(f).exists()));
        assert_eq!(talk(ON, &s, Opts::default(), false, "").0, 0);
        assert_eq!(worker(), with);
        // the line there before the install (as the bench's setup writes it): install writes the
        // file with it
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !agents.join("fewer-worker.md").exists(), "{out}");
        config::set(&home, savers::HELPER_MODEL_SWITCH, "haiku").unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert_eq!(code, 0, "{out}");
        assert_eq!(worker(), with);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_output_switches_follow_fewer_on_in_the_main_chats_file_alone() {
        // `one_message = on` (and one_copy) in the store's config: off unless set. The main
        // chat's agent gets its sentence at install and at the next `fewer on`; the
        // line taken out, `off` or another word: the file byte for byte as before. A helper's, the
        // workflow session's agent and Claude Code's settings never change with it
        let (d, s) = setup("output-switches");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let agents = d.join("claude").join("agents");
        let main = || fs::read_to_string(agents.join("fewer-lean.md")).unwrap();
        let others = || (fs::read_to_string(agents.join("fewer-worker.md")).unwrap(), fs::read_to_string(agents.join("fewer-lean-workflow.md")).unwrap(), fs::read_to_string(d.join("claude").join("settings.json")).unwrap());
        let done = "✓ Fewer is on. To turn it off: fewer off\n";
        let already = "Fewer is on already. To turn it off: fewer off\n";
        let sentence = " Changes to several files likewise, unless the job asks otherwise:";
        let (code, out, err) = talk(install, &s, yes, false, "");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let (plain, rest) = (main(), others());
        assert!(!plain.contains(sentence));
        // off, or a word that is not on: nothing to write
        for word in ["off", "yes", "1"] {
            config::set(&home, savers::ONE_MESSAGE_SWITCH, word).unwrap();
            assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already, "{word}");
            assert_eq!((main(), others()), (plain.clone(), rest.clone()), "{word}");
        }
        // the two switches built and taken out again are no switches: their lines write nothing
        for k in ["least_code", "work_in_programs"] {
            config::set(&home, k, "on").unwrap();
            assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already, "{k}");
            assert_eq!((main(), others()), (plain.clone(), rest.clone()), "{k}");
            assert_eq!(config::remove_lines(&home, k, &|_| true).unwrap(), 1);
        }
        // on: `fewer on` writes the main chat's file with the sentence, and nothing else
        config::set(&home, savers::ONE_MESSAGE_SWITCH, "on").unwrap();
        // (before it, `fewer tools` with no word tells of the tools alone: the files are as its
        // decision wants them, whatever the switches' lines say; the review of rel13-o)
        const TOOLS_SAID: Flow = |s, _, t| tools_step(s, None, t);
        let (code, out, _) = talk(TOOLS_SAID, &s, Opts::default(), false, "");
        assert!(code == 0 && !out.contains("written before this was decided"), "{out}");
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done);
        let with = main();
        assert_eq!(with.matches(sentence).count(), 1, "{with}");
        assert_eq!(others(), rest);
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        // both on, then the lines taken out: the first file back byte for byte
        config::set(&home, savers::ONE_COPY_SWITCH, "on   # being measured").unwrap();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done);
        let both = main();
        assert!(both.len() > with.len() && both.contains(sentence) && both.contains(" never a copy of it under a new name, unless the job asks for one or the old one is still running."), "{both}");
        assert_eq!(others(), rest);
        for k in [savers::ONE_MESSAGE_SWITCH, savers::ONE_COPY_SWITCH] {
            assert_eq!(config::remove_lines(&home, k, &|_| true).unwrap(), 1);
        }
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done);
        assert_eq!((main(), others()), (plain.clone(), rest.clone()));
        // the line there before the install (as a paid probe's setup writes it): install writes
        // the main chat's file with it
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !agents.join("fewer-lean.md").exists(), "{out}");
        config::set(&home, savers::ONE_MESSAGE_SWITCH, "on").unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert_eq!(code, 0, "{out}");
        assert_eq!(main(), with);
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_helper_window_line_follows_fewer_on() {
        // `helper_window = N` in the store's config (savers::HELPER_WINDOW_SWITCH: off unless set,
        // never a default): fewer-flow's file, with `autoCompactWindow: N` the last of its front
        // matter (after helper_model's line when both are set), at install and at every `fewer
        // on`, and the main chat's and the workflow session's rules naming it for a Workflow
        // script's agents; fewer-worker's file never changes with it (the Agent tool's helpers);
        // a value it does not take writes nothing and is said once, plainly; with the line taken
        // out the files are byte for byte what they were, fewer-flow's taken out. Claude Code's
        // settings never change with it
        let (d, s) = setup("helper-window");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let agents = d.join("claude").join("agents");
        let settings_json = d.join("claude").join("settings.json");
        let worker = || fs::read_to_string(agents.join("fewer-worker.md")).unwrap();
        let others = || (fs::read_to_string(agents.join("fewer-lean.md")).unwrap(), fs::read_to_string(agents.join("fewer-lean-workflow.md")).unwrap(), fs::read_to_string(&settings_json).unwrap());
        let done = "✓ Fewer is on. To turn it off: fewer off\n";
        let already = "Fewer is on already. To turn it off: fewer off\n";
        let flow = || fs::read_to_string(agents.join("fewer-flow.md")).ok();
        let refused = "`helper_window = 50000` is not a whole number of tokens of 100000 or more, so a Workflow script's agents get no compaction point (autoCompactWindow) of their own.";
        // no line: no compaction point in any file, no fewer-flow, the rules naming fewer-worker
        let (code, out, err) = talk(install, &s, yes, false, "");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let (plain, rest) = (worker(), others());
        assert!([&plain, &rest.0, &rest.1, &rest.2].iter().all(|t| !t.contains("autoCompactWindow")) && flow().is_none() && !rest.0.contains("fewer-flow") && !rest.1.contains("fewer-flow"), "{plain}");
        let named = (rest.0.replace("agentType: 'fewer-worker'", "agentType: 'fewer-flow'"), rest.1.replace("agentType: 'fewer-worker'", "agentType: 'fewer-flow'"), rest.2.clone());
        assert!(named.0 != rest.0 && named.1 != rest.1);
        // the line set, Fewer on already: `fewer on` writes fewer-flow's file for it and the rules
        // naming it; the worker's file as it was
        config::set(&home, savers::HELPER_WINDOW_SWITCH, "100000").unwrap();
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert_eq!((code, out.as_str()), (0, done));
        let with = flow().unwrap();
        assert!(with.starts_with("---\nname: fewer-flow\n") && with.contains("\ntools: Bash, Read, Edit, Write\nautoCompactWindow: 100000\n---\n"), "{with}");
        assert_eq!((worker(), others()), (plain.clone(), named.clone()));
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        // helper_model beside it: both lines in fewer-flow's, the model's first (and the model's
        // line alone in the worker's); taken out again, the same files
        config::set(&home, savers::HELPER_MODEL_SWITCH, "haiku").unwrap();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done);
        assert!(flow().unwrap().contains("\ntools: Bash, Read, Edit, Write\nmodel: haiku\nautoCompactWindow: 100000\n---\n") && worker().contains("\ntools: Bash, Read, Edit, Write\nmodel: haiku\n---\n"), "{}", worker());
        assert_eq!(config::remove_lines(&home, savers::HELPER_MODEL_SWITCH, &|_| true).unwrap(), 1);
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done);
        assert_eq!((worker(), flow()), (plain.clone(), Some(with.clone())));
        // a value it does not take: the files as without the switch (fewer-flow's taken out), and
        // one plain note
        config::set(&home, savers::HELPER_WINDOW_SWITCH, "50000").unwrap();
        let (code, out, _) = talk(ON, &s, Opts::default(), false, "");
        assert!(code == 0 && out.starts_with(done) && flat(&out).matches(refused).count() == 1, "{out}");
        assert_eq!((worker(), others(), flow()), (plain.clone(), rest.clone(), None));
        // the line taken out: nothing to write, no note
        assert_eq!(config::remove_lines(&home, savers::HELPER_WINDOW_SWITCH, &|_| true).unwrap(), 1);
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, already);
        assert_eq!((worker(), flow()), (plain.clone(), None));
        // an install's files from before the line: the next `fewer on` with the line brings them
        // to it
        config::set(&home, savers::HELPER_WINDOW_SWITCH, "100000    # the agents' own point").unwrap();
        assert_eq!(talk(ON, &s, Opts::default(), false, "").1, done);
        assert_eq!((worker(), others(), flow()), (plain.clone(), named.clone(), Some(with.clone())));
        // fewer off: the files go whichever text they have; `fewer on` writes them with the line
        // at once
        let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, off_said()));
        assert!(!agents.join("fewer-worker.md").exists() && flow().is_none());
        assert_eq!(talk(ON, &s, Opts::default(), false, "").0, 0);
        assert_eq!((worker(), others(), flow()), (plain.clone(), named.clone(), Some(with.clone())));
        // the line there before the install (as the bench's setup writes it): install writes the
        // files with it; a refused one is said once in install's own list, and writes none
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !agents.join("fewer-worker.md").exists() && flow().is_none(), "{out}");
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert_eq!(code, 0, "{out}");
        assert_eq!((worker(), flow()), (plain.clone(), Some(with.clone())));
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !agents.join("fewer-worker.md").exists() && flow().is_none(), "{out}");
        config::set(&home, savers::HELPER_WINDOW_SWITCH, "50000").unwrap();
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && flat(&out).matches(refused).count() == 1, "{out}");
        assert_eq!((worker(), flow()), (plain, None));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_claude_md_command_turns_the_switch() {
        // (GitHub issue #1; 1.3: its new name, on by default) `fewer claude-md on | off`, and
        // alone which it is, by the default or by the person's line: the line set through
        // config::set and the old name's lines taken out, every other line of the config kept byte
        // for byte; with Fewer on, the agents' files written for it at once, as `fewer on` writes
        // them (no second command); with Fewer off, the line alone, said to apply to fewer helper
        // and fewer workflow at once and to a chat's agents when Fewer is turned on. Its old form,
        // `fewer subagents claude-md`, runs the same step (cmd_subagents; install_cli.rs runs both)
        const MD: Flow = |s, _, t| claude_md_step(s, None, t);
        const MD_ON: Flow = |s, _, t| claude_md_step(s, Some(true), t);
        const MD_OFF: Flow = |s, _, t| claude_md_step(s, Some(false), t);
        let (d, s) = setup("claude-md-command");
        let home = d.join("home");
        let claude = d.join("claude");
        let agents = claude.join("agents");
        let config_file = tilde(&config::path(&home));
        let read = || fs::read_to_string(config::path(&home)).unwrap();
        let write = |t: &str| fs::write(config::path(&home), t).unwrap();
        let run = |f: Flow| talk(f, &s, Opts::default(), false, "");
        let word = agents_word(ME);
        // (the smaller start's tools as fewer on decided them: the agents' files have them)
        let left = || savers::tools_left_out(&read()).unwrap_or_default();
        let one = |text: &str| format!("{}\n", wrapped("✓ ", "  ", text));
        // (when it applies: new chats, open chats within seconds unless idle; the rule that
        // carries the CLAUDE.md rules into each job is there either way)
        let on_now = one("Subagents, workflows and helpers start with your CLAUDE.md files: in new chats, and in open chats within seconds (one left idle for a minute or more may keep the old setting: start a new chat there).");
        let off_now = one("Subagents, workflows and helpers start without your CLAUDE.md files: in new chats, and in open chats within seconds (one left idle for a minute or more may keep the old setting: start a new chat there). Fewer's rules tell Claude to put the CLAUDE.md rules each one must keep into its job.");
        let off_said = "subagents, workflows and helpers start without your CLAUDE.md files, and fewer's rules tell Claude to put the CLAUDE.md rules each one must keep into its job.";
        let on_said = "subagents, workflows and helpers start with your CLAUDE.md files, as Claude Code's own helpers do.";
        let fewer_off = format!("{}\n", wrapped("", "", "Fewer is off: fewer helper and fewer workflow follow it now, a chat's subagents and workflows once Fewer is turned on (fewer on)."));
        let set_off = |with: &str| one(&format!("fewer helper and fewer workflow start {with} your CLAUDE.md files from now on; Fewer is off, so a chat's subagents and workflows start {with} them once it is turned on (fewer on)."));
        let turn = |w: &str| format!("To turn it {w}: fewer claude-md {w} (in a chat: /fewer-claude-md-{w})\n");
        // the person's own config: a comment, other settings, CR LF line ends, a blank line, a line
        // of the switch commented out, no line end at its end
        fs::create_dir_all(&home).unwrap();
        let mine = "# my settings\r\ndna = off\r\n\r\n# claude_md = off    # later, maybe\nsessions = off";
        write(mine);
        // Fewer off, no line: on, the default, said to apply once Fewer is on; nothing written
        let (code, out, err) = run(MD);
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out, format!("{}\n{fewer_off}{}", wrapped("", "", &format!("claude_md is on (the default): {on_said}")), turn("off")));
        assert_eq!(read(), mine);
        // off, Fewer off: the line alone, added at the end (every other line as it was), one line
        let (code, out, err) = run(MD_OFF);
        assert_eq!((code, out, err), (0, set_off("without"), String::new()));
        assert_eq!(read(), format!("{mine}\nclaude_md = off\n"));
        assert!(!agents.exists() && !claude.join("settings.json").exists());
        let (_, out, _) = run(MD);
        assert_eq!(out, format!("{}\n{fewer_off}{}", wrapped("", "", &format!("claude_md is off in {config_file}: {off_said}")), turn("on")));
        // on, Fewer off: the line in its place
        let (code, out, _) = run(MD_ON);
        assert_eq!((code, out), (0, set_off("with")));
        assert_eq!(read(), format!("{mine}\nclaude_md = on\n"));
        assert!(run(MD).1.starts_with(&wrapped("", "", &format!("claude_md is on in {config_file}: {on_said}"))));
        // the old name's line alone (1.2.x's, the person's own): it counts, said by its name
        write(&format!("{mine}\nsubagents_claude_md = off\n"));
        assert!(run(MD).1.starts_with(&wrapped("", "", &format!("subagents_claude_md (claude_md's old name) is off in {config_file}: {off_said}"))));
        // Fewer turned on (install), the switch off: the agents' files without the CLAUDE.md files
        let (code, out, _) = talk(install, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert_eq!(code, 0, "{out}");
        assert!(savers::agents_there(&claude, &word, false, None, None, &left()));
        // on, Fewer on: the new line set and the old one taken out (one line says it), the agents'
        // files written for it at once as `fewer on` writes them, one line on when it applies;
        // `fewer on` finds nothing left to do, and says nothing of the default
        let before = read();
        let (code, out, err) = run(MD_ON);
        assert_eq!((code, out, err), (0, on_now.clone(), String::new()));
        assert_eq!(read(), format!("{}claude_md = on\n", before.replace("subagents_claude_md = off\n", "")));
        assert!(savers::agents_there(&claude, &word, true, None, None, &left()));
        assert_eq!(run(ON).1, "Fewer is on already. To turn it off: fewer off\n");
        assert_eq!(run(MD).1, format!("{}\n{}", wrapped("", "", &format!("claude_md is on in {config_file}: {on_said}")), turn("off")));
        // the same again: the same line, nothing else changes
        assert_eq!(run(MD_ON).1, on_now);
        // off, Fewer on: written back at once, and said at each `fewer on`
        let before = read();
        assert_eq!(run(MD_OFF), (0, off_now.clone(), String::new()));
        assert_eq!(read(), before.replace("claude_md = on\n", "claude_md = off\n"));
        assert!(savers::agents_there(&claude, &word, false, None, None, &left()));
        assert_eq!(run(ON).1, format!("Fewer is on already. To turn it off: fewer off\n{}\n", wrapped("  ", "  ", CLAUDE_MD_OFF)));
        // the line by hand still works: the state says the agents' files were written before it,
        // and `fewer on` writes them for it
        write(&read().replace("claude_md = off\n", "claude_md = on # mine\n"));
        let (_, out, _) = run(MD);
        assert!(out.ends_with(&format!("Fewer's agents' files were written with it off: fewer on writes them again.\n{}", turn("off"))), "{out}");
        assert!(run(ON).1.ends_with(&format!("{}\n", wrapped("  ", "  ", CLAUDE_MD_ON))) && savers::agents_there(&claude, &word, true, None, None, &left()));
        assert!(!run(MD).1.contains("Fewer's agents' files"));
        // the issue's own line (its comment, a CR LF end), the key again further down and the old
        // name's line: the first set in its place with its own line end, the others taken out,
        // every other line byte for byte
        let rest = read().replace("claude_md = on # mine\n", "");
        write(&format!("claude_md = on    # off by default\r\n{rest}# below\r\nclaude_md = yes\r\nsubagents_claude_md = on\r\n"));
        assert_eq!(run(MD_OFF), (0, off_now.clone(), String::new()));
        assert_eq!(read(), format!("claude_md = off\r\n{rest}# below\r\n"));
        assert!(savers::agents_there(&claude, &word, false, None, None, &left()));
        // a key like it that is not it: the switch set all the same; the line like it said not read
        write(&format!("{}CLAUDE_MD = on\n", read()));
        let (code, out, _) = run(MD_ON);
        assert_eq!((code, out), (0, format!("{on_now}{}\n", wrapped("  ", "  ", &format!("{config_file}: `CLAUDE_MD = on` is not read: the switch is written claude_md (to turn it off: fewer claude-md off).")))));
        assert!(savers::agents_there(&claude, &word, true, None, None, &left()));
        // someone else's agent file in the way: the line is set, the error said, exit 1
        fs::write(agents.join("fewer-worker.md"), "---\nname: fewer-worker\n---\nmine\n").unwrap();
        let (code, out, err) = run(MD_OFF);
        assert!(code == 1 && out.is_empty() && flat(&err).starts_with(&format!("fewer claude-md: claude_md is off in {config_file}, but fewer's agents' files could not be written: ")) && err.contains("someone else's agent"), "{err}");
        assert!(read().starts_with("claude_md = off\r\n") && fs::read_to_string(agents.join("fewer-worker.md")).unwrap().ends_with("mine\n"));
        fs::remove_file(agents.join("fewer-worker.md")).unwrap();
        // Fewer off again: the agents' files go; the command sets the line alone
        assert_eq!(run(OFF).0, 0);
        let (code, out, _) = run(MD_ON);
        assert!(code == 0 && out.starts_with(&set_off("with")), "{out}");
        assert!(["fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md"].iter().all(|f| !agents.join(f).exists()));
        // `fewer on` then writes them for it
        assert_eq!(run(ON).0, 0);
        assert!(savers::agents_there(&claude, &word, true, None, None, &left()));
        // a wrong word: the usage, exit 2, nothing read or written (it stops before the setup)
        let w = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>();
        for bad in [&[][..], &["claude-md", "maybe"], &["claude-md", "o n"], &["claude-md", "on", "off"], &["claude-md", "--dry-run"], &["claude_md", "on"], &["on"], &["claude-md", "on", "--yes"]] {
            assert_eq!(cmd_subagents(w(bad)), 2, "{bad:?}");
        }
        // (the new form: the same words without `claude-md`; with no word it reads the store, so
        // not here: install_cli.rs runs it)
        for bad in [&["maybe"][..], &["o n"], &["on", "off"], &["--dry-run"], &["claude-md", "on"], &["claude_md"], &["on", "--yes"]] {
            assert_eq!(cmd_claude_md(w(bad)), 2, "{bad:?}");
        }
        for help in [&["--help"][..], &["-h"], &["claude-md", "--help"]] {
            assert_eq!(cmd_subagents(w(help)), 0, "{help:?}");
        }
        for help in [&["--help"][..], &["-H"]] {
            assert_eq!(cmd_claude_md(w(help)), 0, "{help:?}");
        }
        // (the help names the new form, and says the old one still works)
        assert!(CLAUDE_MD_HELP.starts_with("usage: fewer claude-md [on|off]\n") && flat(CLAUDE_MD_HELP).contains("Its old form still works: fewer subagents claude-md [on|off] (in a chat, /fewer-subagents-claude-md[-on|-off])"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_slash_commands_with_install_off_and_uninstall() {
        // fewer's slash commands, the switch's three with them: install writes them (the store
        // named, as install was given it), fewer off keeps them (/fewer-on and the switch's
        // commands are there while Fewer is off), uninstall takes them out
        let (d, s) = setup("slash-flow");
        let commands = d.join("claude").join("commands");
        let names = || fs::read_dir(&commands).map(|r| r.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>()).unwrap_or_default();
        // (1.3: the switch's three by its new name, and its three of 1.2.x, which stay)
        let all = ["fewer-analyze.md", "fewer-claude-md-off.md", "fewer-claude-md-on.md", "fewer-claude-md.md", "fewer-memory.md", "fewer-off.md", "fewer-on.md", "fewer-subagents-claude-md-off.md", "fewer-subagents-claude-md-on.md", "fewer-subagents-claude-md.md", "fewer-tokens.md"];
        let yes = Opts { yes: true, ..Opts::default() };
        let (code, out, _) = talk(install, &s, yes, false, "");
        assert!(code == 0 && out.contains("(/fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory, /fewer-claude-md[-on|-off]).\n"), "{out}");
        assert_eq!(names(), all);
        let h = d.join("home").display().to_string();
        for (file, text) in savers::slash_files(&d.join("claude"), Some(&h), ME) {
            assert_eq!(fs::read_to_string(&file).unwrap(), text, "{}", file.display());
        }
        // (each runs fixed words, allowed exactly: nothing typed after its name reaches its ! line)
        for (file, words) in [("fewer-claude-md.md", "claude-md"), ("fewer-claude-md-on.md", "claude-md on"), ("fewer-claude-md-off.md", "claude-md off"), ("fewer-subagents-claude-md.md", "subagents claude-md"), ("fewer-subagents-claude-md-on.md", "subagents claude-md on"), ("fewer-subagents-claude-md-off.md", "subagents claude-md off")] {
            let md = fs::read_to_string(commands.join(file)).unwrap();
            assert!(md.contains("\nallowed-tools: Bash(FEWER_HOME=") && md.contains(&format!(" {words})\n")) && md.contains(&format!(" {words}`\n")) && !md.contains('$') && !md.contains(":*"), "{md}");
        }
        let (code, out, _) = talk(OFF, &s, Opts::default(), false, "");
        assert_eq!((code, out), (0, off_said()));
        assert_eq!(names(), all);
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && out.contains(&format!("fewer's slash commands are out of {}.\n", tilde(&commands))), "{out}");
        assert!(!commands.exists(), "{:?}", names());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn uninstall_flows() {
        let (d, s) = setup("uninstall");
        let remove = || -> Vec<String> { ["mcp", "remove", "--scope", "user", "fewer"].iter().map(|a| a.to_string()).collect() };
        // not registered: nothing to remove, nothing asked
        let (code, out, _) = talk(uninstall, &s, Opts::default(), true, "y\n");
        assert_eq!((code, out.as_str()), (0, "Claude Code has no MCP server named fewer and no fewer settings: nothing to remove.\n"));
        // registered (without the plugin: its own tests take it back): no, dry run, not a
        // terminal, then yes
        talk(install, &s, Opts { dry_run: false, yes: true, no_plugin: true }, false, "");
        let n = calls(&d).len();
        let (code, out, _) = talk(uninstall, &s, Opts::default(), true, "n\n");
        // (a no is no removal: exit 1, so that a script keeps the programs)
        assert_eq!(code, 1);
        assert!(out.contains("The command:\n  claude mcp remove --scope user fewer\nClaude Code's settings (") && out.ends_with("; the file goes, as fewer made it and nothing else is in it.\nRemove it? [y/N] Not removed. Nothing was changed.\n"), "{out}");
        let (code, _, _) = talk(uninstall, &s, Opts { dry_run: true, yes: true, ..Opts::default() }, true, "y\n");
        assert_eq!(code, 0);
        let (code, _, err) = talk(uninstall, &s, Opts::default(), false, "y\n");
        assert_eq!(code, 1);
        assert!(err.contains("not removed: stdin is not a terminal"), "{err}");
        assert!(d.join("stub").join("server-fewer").exists());
        assert_eq!(calls(&d)[n..], [get_call(), get_call(), get_call()]);
        let (code, out, err) = talk(uninstall, &s, Opts::default(), true, "y\n");
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.contains("Remove it? [y/N] Removed MCP server fewer from user config\n"), "{out}");
        assert!(out.ends_with(&gone_said()), "{out}");
        assert_eq!(calls(&d)[n + 3..], [get_call(), remove()]);
        assert!(!d.join("stub").join("server-fewer").exists());
        // and installed again
        let (code, _, _) = talk(install, &s, Opts::default(), true, "y\nn\n");
        assert_eq!(code, 0);
        assert!(d.join("stub").join("server-fewer").exists());
        // claude mcp remove fails: the command to run by hand
        fs::write(d.join("stub").join("fail-remove"), "").unwrap();
        let (code, _, err) = talk(uninstall, &s, Opts { dry_run: false, yes: true, ..Opts::default() }, false, "");
        assert_eq!(code, 1);
        assert!(err.ends_with("claude mcp remove failed (exit status 1). To remove fewer's MCP server yourself, run:\n  claude mcp remove --scope user fewer\n"), "{err}");
        // claude missing: the command to run later
        let (d2, mut s2) = setup("uninstall-missing");
        s2.claude = Some(Err("FEWER_CLAUDE_BIN=claude was not found on PATH".into()));
        let (code, out, _) = talk(uninstall, &s2, Opts::default(), true, "y\n");
        // (Claude Code not found and no fewer settings in its settings: exit 3, nothing of fewer runs)
        assert_eq!(code, 3);
        assert!(out.ends_with("so fewer's MCP server cannot be taken out of Claude Code now. When Claude Code is there, run:\n  claude mcp remove --scope user fewer\n"), "{out}");
        // in development, FEWER_CLAUDE_BIN not set: exit 2 and how to set it
        s2.claude = None;
        let (code, out, err) = talk(uninstall, &s2, Opts { dry_run: false, yes: true, ..Opts::default() }, true, "y\n");
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains("FEWER_CLAUDE_BIN is not set") && err.ends_with("fewer uninstall\n"), "{err}");
        assert!(calls(&d2).is_empty());
        fs::remove_dir_all(&d).unwrap();
        fs::remove_dir_all(&d2).unwrap();
    }

    /// Put a plugin or marketplace into the stub's (Claude Code's) records, as the person adding
    /// it would: plugin-ID-SCOPE, marketplace-NAME (the stub's state files).
    fn stub_put(d: &Path, state: &str, text: &str) {
        fs::write(d.join("stub").join(state), text).unwrap();
    }

    /// The store's records of the plugin: (the answer, what fewer added).
    fn plugin_record(d: &Path) -> (Option<String>, Option<String>) {
        let cfg = config::read(&d.join("home"));
        (config::get(&cfg, PLUGIN_ANSWER).map(str::to_string), config::get(&cfg, PLUGIN_ADDED).map(str::to_string))
    }

    const MCP_REMOVE: [&str; 5] = ["mcp", "remove", "--scope", "user", "fewer"];

    /// Whether `out` says anything of Fewer's plugin (the tests' folders, in the paths shown, are
    /// named for it).
    fn says_plugin(out: &str) -> bool {
        ["Fewer's plugin", "/plugin ", "claude plugin", PLUGIN_WHAT].iter().any(|w| out.contains(w))
    }

    #[test]
    fn the_plugin_is_offered_once_and_added_on_a_yes() {
        let (d, s) = setup("plugin-yes");
        let home = d.join("home");
        let yes = Opts { yes: true, ..Opts::default() };
        let (code, out, err) = talk(install, &s, Opts::default(), true, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        // asked once, after the setup and before the use line; a line says it is being added
        // (fetching from GitHub can take long); Claude Code's own commands: the marketplace first
        // (Claude Code did not know it), then the plugin, at user scope; one line says what
        // happened (Claude Code's own lines are not shown)
        assert_eq!(out.matches("[y/N]").count(), 1, "{out}");
        assert!(out.ends_with(&format!("\n{}{USE_LINE}\n", plugin_added())), "{out}");
        assert!(!out.contains("Adding marketplace") && !out.contains("Installing plugin"), "{out}");
        assert_eq!(calls(&d), [get_call(), add_call(&home), call(&PLIST), call(&MLIST), call(&MADD), call(&PINSTALL)]);
        assert!(stub_has(&d, "marketplace-fewer") && stub_has(&d, "plugin-fewer@fewer-user"));
        // the answer, and what fewer added, recorded
        assert_eq!(plugin_record(&d), (Some("yes".into()), Some("marketplace,plugin".into())));
        // an update and an install again (registered already), fewer off and on: nothing asked,
        // said or run of it; fewer off leaves the plugin (it draws no line while fewer is off)
        let n = calls(&d).len();
        for (o, asks) in [(yes, false), (Opts::default(), true)] {
            let (code, out, _) = talk(install, &s, o, asks, "y\ny\n");
            assert!(code == 0 && !says_plugin(&out) && !out.contains("[y/N]"), "{out}");
        }
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        assert_eq!(talk(ON, &s, yes, false, "").0, 0);
        assert_eq!(calls(&d)[n..], [get_call(), get_call()]);
        assert!(stub_has(&d, "plugin-fewer@fewer-user") && stub_has(&d, "marketplace-fewer"));
        assert_eq!(plugin_record(&d), (Some("yes".into()), Some("marketplace,plugin".into())));
        // uninstall: a dry run lists it and runs nothing of it; then listed, and taken back with
        // Claude Code's own commands; the records cleared, so an install after it asks again
        let (code, out, _) = talk(uninstall, &s, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.ends_with("Claude Code's plugins: take out Fewer's plugin and its marketplace, which fewer added. The commands:\n  claude plugin uninstall --scope user fewer@fewer\n  claude plugin marketplace remove --scope user fewer\nDry run: nothing was changed.\n"), "{out}");
        assert_eq!(calls(&d)[n + 2..], [get_call()]);
        assert!(stub_has(&d, "plugin-fewer@fewer-user") && plugin_record(&d).1.as_deref() == Some("marketplace,plugin"));
        let n = n + 1;
        let (code, out, err) = talk(uninstall, &s, Opts::default(), true, "y\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(out.contains("Claude Code's plugins: take out Fewer's plugin and its marketplace, which fewer added. The commands:\n  claude plugin uninstall --scope user fewer@fewer\n  claude plugin marketplace remove --scope user fewer\nRemove it? [y/N] "), "{out}");
        assert!(out.contains("\nFewer's plugin and its marketplace are out of Claude Code.\n") && out.ends_with(&gone_said()), "{out}");
        // (the plugin first: Claude Code changes the settings, fewer's part then planned on them)
        assert!(out.find("Fewer's plugin and its marketplace are out") < out.find("fewer is out of "), "{out}");
        assert_eq!(calls(&d)[n + 2..], [get_call(), call(&MCP_REMOVE), call(&PLIST), call(&PUNINSTALL), call(&MLIST), call(&MREMOVE)]);
        assert!(!stub_has(&d, "marketplace-fewer") && !stub_has(&d, "plugin-fewer@fewer-user"));
        assert_eq!(plugin_record(&d), (Some(String::new()), Some(String::new())));
        // (an install after it with --no-plugin: not added, the no recorded; one after that
        // stands by the no, and says nothing of it)
        let (code, out, _) = talk(install, &s, Opts { no_plugin: true, ..Opts::default() }, true, "y\n");
        assert!(code == 0 && out.ends_with(&format!("{}{USE_LINE}\n", plugin_no())), "{out}");
        assert_eq!(plugin_record(&d).0.as_deref(), Some("no"));
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\n");
        assert!(code == 0 && !says_plugin(&out), "{out}");
        assert!(!stub_has(&d, "plugin-fewer@fewer-user"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_ends_with_the_fewer_map() {
        // (cmd_install's last line, once Fewer is set up: never a browser, a question or a
        // failure)
        let (d, s) = setup("map-line");
        let yes = Opts { yes: true, ..Opts::default() };
        let wait = Duration::from_secs(3);
        assert_eq!(map_line(&s, yes, 0, wait), None, "not set up");
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        assert_eq!(map_line(&s, yes, 0, wait).as_deref(), Some("Your Fewer map: fewer analyze (after 10 chats; 0 so far)"));
        assert_eq!(map_line(&s, Opts { dry_run: true, ..Opts::default() }, 0, wait), None, "a dry run");
        assert_eq!(map_line(&s, yes, 1, wait), None, "an install that failed");
        // ten chats of the last hour: the map's page, written, and its path
        let home = d.join("home");
        config::set(&home, "sessions", "on").unwrap();
        let (y, mo, day, h, mi, sec) = crate::times::civil(crate::times::now_ms().div_euclid(1000) - 3600);
        let ts = format!("{y:04}-{mo:02}-{day:02}T{h:02}:{mi:02}:{sec:02}.000Z");
        let folder = d.join("claude").join("projects").join("-w-proj");
        fs::create_dir_all(&folder).unwrap();
        for k in 0..9 {
            let reply = format!(r#"{{"type":"assistant","timestamp":"{ts}","message":{{"id":"m{k}","usage":{{"input_tokens":1,"output_tokens":1}}}}}}"#);
            fs::write(folder.join(format!("{k:08}-0000-4000-8000-000000000000.jsonl")), format!("{reply}\n")).unwrap();
        }
        assert_eq!(map_line(&s, yes, 0, wait).as_deref(), Some("Your Fewer map: fewer analyze (after 10 chats; 9 so far)"));
        assert!(!home.join("map").exists(), "no page before 10 chats");
        fs::copy(folder.join("00000000-0000-4000-8000-000000000000.jsonl"), folder.join("00000009-0000-4000-8000-000000000000.jsonl")).unwrap();
        let page = home.join("map").join("index.html");
        assert_eq!(map_line(&s, yes, 0, wait), Some(format!("Your Fewer map: {} (fewer analyze shows it again)", page.display())));
        let text = fs::read_to_string(&page).unwrap();
        assert!(text.contains("<script type=\"application/json\" id=\"fewer-map-data\">{\"v\":1,") && text.contains("\"chats\":10,"), "{}", &text[..200]);
        // after an uninstall (savers.on left empty): not set up, so no line and no page
        fs::remove_file(&page).unwrap();
        assert_eq!(talk(uninstall, &s, yes, false, "").0, 0);
        assert_eq!(config::get(&config::read(&home), "savers.on"), Some(""));
        assert_eq!(map_line(&s, yes, 0, wait), None, "after an uninstall");
        assert!(!page.exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_plugin_is_not_offered_when_claude_code_has_it() {
        // (the person added it: at user scope, turned off, in another project, or from a
        // marketplace of their own; or the plugin's /fewer-install runs this install, with
        // --yes): Claude Code's own records say so, and nothing of it is asked, said, run (but that
        // look) or recorded; uninstall leaves it
        let theirs = [("plugin-fewer@fewer-user", "enabled=true\n"), ("plugin-fewer@fewer-user", "enabled=false\n"), ("plugin-fewer@fewer-project", "enabled=true\nproject=/w/other\n"), ("plugin-fewer@mine-user", "enabled=true\n")];
        for (i, (file, state)) in theirs.iter().enumerate() {
            for (o, asks) in [(Opts::default(), true), (Opts { yes: true, ..Opts::default() }, false)] {
                let (d, s) = setup(&format!("plugin-theirs-{i}-{}", o.yes));
                stub_put(&d, "marketplace-fewer", "scope=user\nrepo=hazemdawahi/fewer\n");
                stub_put(&d, file, state);
                let (code, out, _) = talk(install, &s, o, asks, "y\ny\n");
                assert!(code == 0 && out.matches("[y/N]").count() == usize::from(asks) && !says_plugin(&out) && out.ends_with(&format!("in a chat (/fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory, /fewer-claude-md[-on|-off]).\n{USE_LINE}\n")), "{file}: {out}");
                assert_eq!(plugin_record(&d), (None, None), "{file}");
                let (code, out, _) = talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "");
                assert!(code == 0 && !says_plugin(&out), "{file}: {out}");
                assert!(stub_has(&d, file) && stub_has(&d, "marketplace-fewer"), "{file}");
                assert!(calls(&d).iter().filter(|c| c[0] == "plugin").all(|c| *c == call(&PLIST)), "{file}: {:?}", calls(&d));
                fs::remove_dir_all(&d).unwrap();
            }
        }
    }

    #[test]
    fn a_plugin_that_cannot_be_added_is_said_and_install_succeeds() {
        // no network: Claude Code cannot fetch the marketplace; said in its words, with the two
        // chat commands, before the use line; exit 0, nothing recorded as fewer's
        let (d, s) = setup("plugin-no-network");
        stub_put(&d, "fail-marketplace", "");
        let (code, out, err) = talk(install, &s, Opts::default(), true, "y\ny\n");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said = wrapped_whole(&format!("Fewer's plugin was not added. Claude Code said: Failed to add marketplace: Fetching the marketplace from GitHub failed on both attempts. To add it, type in a Claude Code chat: {PLUGIN_BY_HAND}"));
        assert!(out.ends_with(&format!("\n{}\n{said}\n{USE_LINE}\n", wrapped("", "", PLUGIN_ADDING))), "{out}");
        assert_eq!(plugin_record(&d), (Some("yes".into()), None));
        assert!(!stub_has(&d, "marketplace-fewer"));
        fs::remove_dir_all(&d).unwrap();

        // the marketplace added, the plugin not: the marketplace recorded as fewer's, and
        // uninstall takes it back
        let (d, s) = setup("plugin-install-fails");
        stub_put(&d, "fail-install", "");
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\ny\n");
        assert!(code == 0 && flat(&out).contains(&format!("Fewer's plugin was not added. Claude Code said: Failed to install plugin \"fewer@fewer\": Plugin \"fewer\" not found in marketplace \"fewer\". To add it, type in a Claude Code chat: {PLUGIN_BY_HAND}")), "{out}");
        assert_eq!(plugin_record(&d), (Some("yes".into()), Some("marketplace".into())));
        let (code, out, _) = talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.contains("Claude Code's plugins: take out Fewer's plugin marketplace, which fewer added. The command:\n  claude plugin marketplace remove --scope user fewer\n") && out.contains("\nFewer's plugin marketplace is out of Claude Code.\n"), "{out}");
        assert!(!stub_has(&d, "marketplace-fewer"));
        fs::remove_dir_all(&d).unwrap();

        // a Claude Code without plugin commands (as 2.0.11): it cannot list its plugins, so the
        // plugin cannot be added: no answer recorded (a later install adds it), why said with the
        // chat commands, also by a dry run; never a chat started; with --yes the same
        for (o, asks) in [(Opts::default(), true), (Opts { yes: true, ..Opts::default() }, false)] {
            let (d, s) = setup(&format!("plugin-old-claude-{}", o.yes));
            stub_put(&d, "no-plugin-commands", "");
            let cannot = format!("{}\n", wrapped_whole(&format!("Fewer's plugin cannot be added now. {TOO_OLD} To add it, type in a Claude Code chat: {PLUGIN_BY_HAND}")));
            if asks {
                let (code, out, _) = talk(install, &s, Opts { dry_run: true, ..o }, asks, "");
                assert!(code == 0 && out.contains(&format!("{cannot}Dry run: nothing was changed.")), "{out}");
            }
            let n = calls(&d).len();
            let (code, out, _) = talk(install, &s, o, asks, "y\ny\n");
            assert!(code == 0 && out.ends_with(&format!("{cannot}{USE_LINE}\n")) && out.matches("[y/N]").count() == usize::from(asks), "{out}");
            assert_eq!(calls(&d)[n..], [get_call(), add_call(&d.join("home")), call(&PLIST)]);
            assert!(!stub_has(&d, "chat-started") && plugin_record(&d) == (None, None));
            fs::remove_dir_all(&d).unwrap();
        }

        // --yes (the one-line install), in a terminal or not: no question, the plugin added
        for asks in [true, false] {
            let (d, s) = setup(&format!("plugin-yes-{asks}"));
            let (code, out, _) = talk(install, &s, Opts { yes: true, ..Opts::default() }, asks, "y\ny\n");
            assert!(code == 0 && !out.contains("[y/N]") && out.ends_with(&format!("{}{USE_LINE}\n", plugin_added())), "{out}");
            assert_eq!(plugin_record(&d), (Some("yes".into()), Some("marketplace,plugin".into())));
            assert!(stub_has(&d, "plugin-fewer@fewer-user") && calls(&d).ends_with(&plugin_calls()), "{:?}", calls(&d));
            fs::remove_dir_all(&d).unwrap();
        }

        // an update (FEWER_UPDATE) adds nothing to a setup made before: it says how
        let (d, s) = setup("plugin-update");
        let s = Setup { updating: true, ..s };
        let (code, out, _) = talk(install, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.ends_with(&format!("{}{USE_LINE}\n", plugin_hint())), "{out}");
        assert!(plugin_record(&d) == (None, None) && !stub_has(&d, "plugin-fewer@fewer-user"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn after_a_no_the_plugin_is_not_asked_again() {
        let (d, s) = setup("plugin-no");
        let yes = Opts { yes: true, ..Opts::default() };
        let (code, out, _) = talk(install, &s, Opts { no_plugin: true, ..Opts::default() }, true, "y\n");
        assert!(code == 0 && out.ends_with(&format!("{}{USE_LINE}\n", plugin_no())), "{out}");
        assert_eq!(plugin_record(&d), (Some("no".into()), None));
        assert!(!stub_has(&d, "marketplace-fewer"));
        let n = calls(&d).len();
        // an update (install --yes), an install again in a terminal, fewer off and on: never
        // asked again, nothing run of it
        for (o, asks) in [(yes, false), (Opts::default(), true)] {
            let (code, out, _) = talk(install, &s, o, asks, "y\ny\n");
            assert!(code == 0 && !says_plugin(&out) && !out.contains("[y/N]"), "{out}");
        }
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        assert_eq!(talk(ON, &s, yes, false, "").0, 0);
        // nor an install that registers fewer again (its MCP server removed by hand, fewer off):
        // asked once per computer
        assert_eq!(talk(OFF, &s, Opts::default(), false, "").0, 0);
        fs::remove_file(d.join("stub").join("server-fewer")).unwrap();
        let (code, out, _) = talk(install, &s, Opts::default(), true, "y\ny\n");
        assert!(code == 0 && out.matches("[y/N]").count() == 1 && !says_plugin(&out) && out.ends_with(&format!("/fewer-memory, /fewer-claude-md[-on|-off]).\n{USE_LINE}\n")), "{out}");
        assert!(calls(&d)[n..].iter().all(|c| c[0] == "mcp"), "{:?}", calls(&d));
        assert_eq!(plugin_record(&d), (Some("no".into()), None));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn uninstall_takes_back_only_what_fewer_added_of_the_plugin() {
        let yes = Opts { yes: true, ..Opts::default() };
        // the person's marketplace, fewer's plugin: the plugin goes, their marketplace stays
        let (d, s) = setup("plugin-their-marketplace");
        stub_put(&d, "marketplace-fewer", "scope=user\nrepo=hazemdawahi/fewer\n");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        assert_eq!(plugin_record(&d), (Some("yes".into()), Some("plugin".into())));
        assert!(!calls(&d).contains(&call(&MADD)));
        let n = calls(&d).len();
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && out.contains("Claude Code's plugins: take out Fewer's plugin, which fewer added. The command:\n  claude plugin uninstall --scope user fewer@fewer\n") && out.contains("\nFewer's plugin is out of Claude Code.\n"), "{out}");
        assert_eq!(calls(&d)[n..], [get_call(), call(&MCP_REMOVE), call(&PLIST), call(&PUNINSTALL)]);
        assert!(stub_has(&d, "marketplace-fewer") && !stub_has(&d, "plugin-fewer@fewer-user"));
        fs::remove_dir_all(&d).unwrap();

        // fewer's plugin and marketplace, and the person's own install of the plugin in a project
        // since: fewer's goes; the marketplace stays for theirs (removing it would uninstall theirs)
        let (d, s) = setup("plugin-theirs-since");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        stub_put(&d, "plugin-fewer@fewer-project", "enabled=true\nproject=/w/mine\n");
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && out.contains("\nFewer's plugin is out of Claude Code.\nFewer's plugin marketplace stays in Claude Code: a plugin you installed comes from it.\n"), "{out}");
        assert!(stub_has(&d, "marketplace-fewer") && stub_has(&d, "plugin-fewer@fewer-project") && !stub_has(&d, "plugin-fewer@fewer-user"));
        assert!(!calls(&d).contains(&call(&MREMOVE)));
        assert_eq!(plugin_record(&d).1.as_deref(), Some(""));
        fs::remove_dir_all(&d).unwrap();

        // fewer's plugin uninstalled by the person since, and installed again in a project of
        // theirs: none of fewer's at user scope to take out (nothing run, nothing said of it); the
        // marketplace stays for theirs
        let (d, s) = setup("plugin-moved-to-project");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        fs::remove_file(d.join("stub").join("plugin-fewer@fewer-user")).unwrap();
        stub_put(&d, "plugin-fewer@fewer-project", "enabled=true\nproject=/w/mine\n");
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !out.contains("not taken out") && !out.contains("Fewer's plugin is out") && out.contains("\nFewer's plugin marketplace stays in Claude Code: a plugin you installed comes from it.\n"), "{out}");
        assert!(!calls(&d).contains(&call(&PUNINSTALL)) && !calls(&d).contains(&call(&MREMOVE)), "{:?}", calls(&d));
        assert!(stub_has(&d, "marketplace-fewer") && stub_has(&d, "plugin-fewer@fewer-project"));
        assert_eq!(plugin_record(&d).1.as_deref(), Some(""));
        fs::remove_dir_all(&d).unwrap();

        // fewer's, removed by the person since: nothing to take out, nothing said of it
        let (d, s) = setup("plugin-gone-since");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        for f in ["plugin-fewer@fewer-user", "marketplace-fewer"] {
            fs::remove_file(d.join("stub").join(f)).unwrap();
        }
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !out.contains("out of Claude Code.\nFewer's") && !out.contains("not taken out") && out.ends_with(&gone_said()), "{out}");
        assert!(!calls(&d).contains(&call(&PUNINSTALL)) && !calls(&d).contains(&call(&MREMOVE)));
        assert_eq!(plugin_record(&d), (Some(String::new()), Some(String::new())));
        fs::remove_dir_all(&d).unwrap();

        // an install from before the plugin was offered (1.2.12 and before: no record; as an
        // update installs now, adding nothing), the plugin added by the person: uninstall says
        // and runs nothing of it, as before
        let (d, s) = setup("plugin-old-install");
        let s = Setup { updating: true, ..s };
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        let cfg = config::read(&d.join("home"));
        assert!(config::get(&cfg, PLUGIN_ANSWER).is_none() && config::get(&cfg, PLUGIN_ADDED).is_none(), "{cfg:?}");
        stub_put(&d, "marketplace-fewer", "scope=user\nrepo=hazemdawahi/fewer\n");
        stub_put(&d, "plugin-fewer@fewer-user", "enabled=true\n");
        let n = calls(&d).len();
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && !says_plugin(&out) && out.ends_with(&gone_said()), "{out}");
        assert_eq!(calls(&d)[n..], [get_call(), call(&MCP_REMOVE)]);
        assert!(stub_has(&d, "plugin-fewer@fewer-user") && stub_has(&d, "marketplace-fewer"));
        assert_eq!(plugin_record(&d), (None, None));
        fs::remove_dir_all(&d).unwrap();

        // Claude Code too old by then: said, with the chat commands; the record kept
        let (d, s) = setup("plugin-back-fails");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        stub_put(&d, "no-plugin-commands", "");
        let (code, out, _) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && flat(&out).contains(&format!("Fewer's plugin and its marketplace were not taken out. {TOO_OLD} To take it out, type in a Claude Code chat: /plugin uninstall fewer@fewer, then /plugin marketplace remove fewer")), "{out}");
        assert_eq!(plugin_record(&d).1.as_deref(), Some("marketplace,plugin"));
        assert!(!stub_has(&d, "chat-started"));
        fs::remove_dir_all(&d).unwrap();

        // Claude Code not found: the commands to run later, the record kept
        let (d, s) = setup("plugin-no-claude");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        let no_claude = Setup { claude: Some(Err("Claude Code (claude) is not on PATH".into())), ..s };
        let (code, out, _) = talk(uninstall, &no_claude, yes, false, "");
        assert!(code == 3 && out.starts_with("Claude Code (claude) is not on PATH, so fewer's MCP server cannot be taken out of Claude Code now. When Claude Code is there, run:\n  claude mcp remove --scope user fewer\n  claude plugin uninstall --scope user fewer@fewer\n  claude plugin marketplace remove --scope user fewer\n"), "{out}");
        assert_eq!(plugin_record(&d).1.as_deref(), Some("marketplace,plugin"));
        assert!(stub_has(&d, "plugin-fewer@fewer-user"));
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_settings_file_fewer_made_goes_with_the_plugin() {
        // (Claude Code 2.1.332 writes the plugin's and its marketplace's lines into the settings it
        // installs them in, and leaves both keys empty once it took them out)
        let rec = r#"{"source":{"source":"github","repo":"hazemdawahi/fewer"}}"#;
        let with = json_of(&format!(r#"{{"enabledPlugins":{{"fewer@fewer":true}},"extraKnownMarketplaces":{{"fewer":{rec}}}}}"#));
        assert!(!settings_empty(&with) && settings_empty(&without_fewers_plugin(&with, &["plugin", "marketplace"])));
        assert!(!settings_empty(&without_fewers_plugin(&with, &["plugin"])));
        let theirs = json_of(r#"{"enabledPlugins":{"fewer@fewer":true,"mine@x":true},"extraKnownMarketplaces":{}}"#);
        assert!(!settings_empty(&without_fewers_plugin(&theirs, &["plugin", "marketplace"])));
        assert!(settings_empty(&json_of("{}")) && !settings_empty(&json_of(r#"{"model":"opus"}"#)) && !settings_empty(&json_of(r#"{"enabledPlugins":[]}"#)));
        // uninstall, fewer having made the file and added the plugin, Claude Code's empty keys
        // left in it as it leaves them: the file goes, no copy kept
        let (d, s) = setup("plugin-made-file");
        assert_eq!(talk(install, &s, Opts::default(), true, "y\ny\n").0, 0);
        let file = d.join("claude").join("settings.json");
        let mut now = json_in(&file);
        now.set("enabledPlugins", json_of("{}"));
        now.set("extraKnownMarketplaces", json_of("{}"));
        fs::write(&file, savers::pretty(&now)).unwrap();
        let (code, out, _) = talk(uninstall, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.contains("; the file goes, as fewer made it and nothing else is in it.\n") && out.contains("\nFewer's plugin and its marketplace are out of Claude Code.\n"), "{out}");
        assert!(!file.exists() && fs::read_dir(d.join("claude")).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().starts_with("settings.json")), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_chat_command_is_never_cut() {
        // (the commands fewer names are those it keeps whole, on one line of the screen)
        assert!(PLUGIN_BY_HAND.contains(CHAT_COMMANDS[0]) && PLUGIN_BY_HAND.contains(CHAT_COMMANDS[1]));
        assert_eq!(plugin_back_by_hand(&["plugin", "marketplace"]), format!("{}, then {}", CHAT_COMMANDS[2], CHAT_COMMANDS[3]));
        let failed = wrapped_whole(&format!("Fewer's plugin and its marketplace were not taken out. Claude Code said: x. To take it out, type in a Claude Code chat: {}", plugin_back_by_hand(&["plugin", "marketplace"])));
        for text in [plugin_no(), plugin_hint(), failed] {
            for c in CHAT_COMMANDS {
                assert_eq!(text.contains(c), text.lines().any(|l| l.contains(c)), "{c}: {text}");
            }
            assert!(text.lines().all(|l| l.chars().count() <= WIDTH), "{text}");
            assert!(!text.contains('\u{1}'), "{text:?}");
        }
        // (a text holding none: as wrapped)
        assert_eq!(wrapped_whole(WINDOW_BACK), wrapped("", "", WINDOW_BACK));
    }

    #[test]
    fn what_claude_code_said_of_a_plugin_command() {
        // (2.1.332 through one pipe as run_claude reads it, probed 2026-12-01: its progress text on
        // stdout has no line end until after the failure on stderr, so the failure comes on that
        // line; with no network, and for a plugin its marketplace does not list)
        let no_network = "Adding marketplace…✘ Failed to add marketplace: Fetching the marketplace from GitHub failed on both attempts. HTTPS (https://github.com/hazemdawahi/fewer.git): Failed to clone marketplace repository: Cloning into '/x/hazemdawahi-fewer..clone'...\nfatal: unable to access 'https://github.com/hazemdawahi/fewer.git/': Failed to connect to github.com port 443 after 2 ms: Couldn't connect to server\n\nSSH (git@github.com:hazemdawahi/fewer.git): Failed to clone marketplace repository: SSH authentication failed. Please ensure your SSH keys are configured for GitHub, or use an HTTPS URL instead.\n\nOriginal error: Cloning into '/x/hazemdawahi-fewer..clone'...\nssh: connect to host github.com port 22: Operation not permitted \nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n\n";
        let added = "Claude Code said: Failed to add marketplace: Fetching the marketplace from GitHub failed on both attempts.";
        let unknown = "Installing plugin \"x@fewer\"...✘ Failed to install plugin \"x@fewer\": Plugin \"x\" not found in marketplace \"fewer\". Your local copy may be out of date — try `claude plugin marketplace update fewer`.\n\n";
        let installed = "Claude Code said: Failed to install plugin \"x@fewer\": Plugin \"x\" not found in marketplace \"fewer\".";
        let gone = "✘ Failed to uninstall plugin \"fewer@fewer\": Plugin \"fewer@fewer\" not found in installed plugins\n";
        let uninstalled = "Claude Code said: Failed to uninstall plugin \"fewer@fewer\": Plugin \"fewer@fewer\" not found in installed plugins.";
        // (each also with × for ✘, as 2.1.332 marks it with TERM=linux, and with the mark at a
        // line's start, as the two streams read apart have it)
        for (text, said) in [(no_network, added), (unknown, installed), (gone, uninstalled)] {
            for t in [text.to_string(), text.replace('✘', "×"), text.replace("…✘", "…\n✘").replace("...✘", "...\n✘")] {
                assert_eq!(plugin_failed(t.as_bytes()), said, "{t:?}");
            }
        }
        // (2.0.11, which has no plugin commands, and 2.1.332 for a command it does not have)
        for old in ["error: unknown option '--json'\n", "✘ unknown command \"plugn\"\n  └ Did you mean claude plugin?\n", "× unknown command \"plugn\"\n"] {
            assert_eq!(plugin_failed(old.as_bytes()), TOO_OLD, "{old:?}");
        }
        // (a mark with nothing after it on its line: as when there is none)
        assert_eq!(plugin_failed("Adding marketplace…✘\nerror: no room\n".as_bytes()), "Claude Code said: error: no room.");
        assert_eq!(plugin_failed(b""), "Claude Code said nothing of why.");
        assert_eq!(plugin_failed(b"something odd\nat the end.\n"), "Claude Code said: at the end.");
        // the list in a --json command's output, also with a warning before or after it
        for text in ["[{\"id\":\"a\"}]", "[\n  {\n    \"id\": \"a\"\n  }\n]\n", "Warning: x\n[\n {\"id\":\"a\"}\n]\n", "[\n {\"id\":\"a\"}\n]\nWarning: y [z]\n"] {
            assert_eq!(json_list_in(text.as_bytes()).map(|l| l.len()), Some(1), "{text:?}");
        }
        assert_eq!(json_list_in(b"[]\n"), Some(Vec::new()));
        assert!(json_list_in(b"error: no\n").is_none() && json_list_in(b"{\"a\":1}\n").is_none() && json_list_in(b"").is_none());
    }

    /// A made-up Homebrew prefix in the test's folder (brew/), fewer `version` in it as Homebrew
    /// installs it: the programs in its Cellar, links to them in bin/ and opt/fewer (brew_link_to).
    /// Its Brew, found from where the program really is.
    #[cfg(unix)]
    fn brew_in(d: &Path, version: &str) -> Brew {
        let prefix = fs::canonicalize(d).unwrap().join("brew");
        let bin = prefix.join("Cellar").join("fewer").join(version).join("bin");
        fs::create_dir_all(&bin).unwrap();
        for name in ["fewer", "fewer-pack"] {
            fs::write(bin.join(name), "#!/bin/sh\n").unwrap();
            fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        brew_link_to(&prefix, version);
        brew_of(&bin.join("fewer"), None, None).unwrap()
    }

    /// Homebrew's links in `prefix` pointed at fewer `version`, relative, as brew link (and an
    /// upgrade) makes them.
    #[cfg(unix)]
    fn brew_link_to(prefix: &Path, version: &str) {
        fs::create_dir_all(prefix.join("bin")).unwrap();
        fs::create_dir_all(prefix.join("opt")).unwrap();
        for name in ["fewer", "fewer-pack"] {
            let _ = fs::remove_file(prefix.join("bin").join(name));
            std::os::unix::fs::symlink(format!("../Cellar/fewer/{version}/bin/{name}"), prefix.join("bin").join(name)).unwrap();
        }
        let _ = fs::remove_file(prefix.join("opt").join("fewer"));
        std::os::unix::fs::symlink(format!("../Cellar/fewer/{version}"), prefix.join("opt").join("fewer")).unwrap();
    }

    /// The setup of Homebrew's install `b` for a test's folder that setup made, as Setup::from_env
    /// makes it: `me` its link, `given` its record.
    #[cfg(unix)]
    fn brew_setup(d: &Path, b: &Brew) -> Setup {
        Setup { me: Ok(b.link().unwrap()), given: brew_places(b), brew: Some(b.clone()), ..setup_again(d) }
    }

    /// A made-up program (a shell script that does nothing) at `p`.
    #[cfg(unix)]
    fn put_program(p: &Path) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, "#!/bin/sh\n").unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn homebrew_is_found_where_fewer_really_is() {
        let p = Path::new;
        let of = |real: &str| brew_of(p(real), None, None).map(|b| (b.prefix.display().to_string(), b.cellar.display().to_string()));
        let pair = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        // (Homebrew's three usual prefixes; a version with a revision)
        assert_eq!(of("/opt/homebrew/Cellar/fewer/1.2.14/bin/fewer"), pair("/opt/homebrew", "/opt/homebrew/Cellar"));
        assert_eq!(of("/usr/local/Cellar/fewer/1.2.14_1/bin/fewer"), pair("/usr/local", "/usr/local/Cellar"));
        assert_eq!(of("/home/linuxbrew/.linuxbrew/Cellar/fewer/1.2.14/bin/fewer"), pair("/home/linuxbrew/.linuxbrew", "/home/linuxbrew/.linuxbrew/Cellar"));
        // (a Cellar of another name, as HOMEBREW_CELLAR and HOMEBREW_PREFIX name it; another
        // Cellar than theirs keeps its own prefix; a relative HOMEBREW_PREFIX is not taken)
        let named = brew_of(p("/data/kegs/fewer/1.2.14/bin/fewer"), Some(p("/data/brew")), Some(p("/data/kegs"))).unwrap();
        assert_eq!((named.prefix, named.cellar), (PathBuf::from("/data/brew"), PathBuf::from("/data/kegs")));
        assert_eq!(brew_of(p("/usr/local/Cellar/fewer/1.2.14/bin/fewer"), Some(p("/opt/homebrew")), Some(p("/opt/homebrew/Cellar"))).map(|b| b.prefix), Some(PathBuf::from("/usr/local")));
        assert_eq!(brew_of(p("/data/kegs/fewer/1.2.14/bin/fewer"), Some(p("data/brew")), Some(p("/data/kegs"))), None);
        // not Homebrew's fewer: the one-line install's, a build, a link's own path, fewer-pack,
        // another formula's program, another folder of the version, a Cellar of another name
        // without the variables, a relative path
        for real in ["/home/me/.local/bin/fewer", "/src/fewer/search/target/release/fewer", "/opt/homebrew/bin/fewer", "/opt/homebrew/opt/fewer/bin/fewer", "/opt/homebrew/Cellar/fewer/1.2.14/bin/fewer-pack", "/opt/homebrew/Cellar/other/1.0/bin/fewer", "/opt/homebrew/Cellar/fewer/1.2.14/libexec/fewer", "/data/kegs/fewer/1.2.14/bin/fewer", "fewer/1.2.14/bin/fewer"] {
            assert_eq!(of(real), None, "{real}");
        }
        // (fewer-pack, beside it in the Cellar, is Homebrew's all the same: uninstall leaves it)
        assert_eq!(cellar_of(p("/opt/homebrew/Cellar/fewer/1.2.14/bin/fewer-pack")), Some(p("/opt/homebrew/Cellar")));
        assert_eq!(cellar_of(p("/home/me/.local/bin/fewer-pack")), None);
    }

    #[cfg(unix)]
    #[test]
    fn homebrews_link_outlives_an_upgrade() {
        let d = tmpdir("brew-link");
        let b = brew_in(&d, "1.2.14");
        let prefix = b.prefix.clone();
        let link = prefix.join("bin").join("fewer");
        assert_eq!((b.bin(), b.link()), (prefix.join("bin"), Some(link.clone())));
        // (found from the link as from the Cellar's path: where it really is)
        assert_eq!(brew_of(&fs::canonicalize(&link).unwrap(), None, None).as_ref(), Some(&b));
        // an upgrade: the new version in a folder of its own, the links pointed at it, the old one
        // removed; the link is the same, and leads to the new version
        let new = prefix.join("Cellar").join("fewer").join("1.2.15").join("bin");
        put_program(&new.join("fewer"));
        brew_link_to(&prefix, "1.2.15");
        fs::remove_dir_all(prefix.join("Cellar").join("fewer").join("1.2.14")).unwrap();
        assert_eq!(b.link(), Some(link.clone()));
        assert!(fs::canonicalize(&link).unwrap().starts_with(&new));
        // unlinked (brew unlink fewer), or another program in the link's place: the opt link
        let opt = prefix.join("opt").join("fewer").join("bin").join("fewer");
        fs::remove_file(&link).unwrap();
        assert_eq!(b.link(), Some(opt.clone()));
        put_program(&link);
        assert_eq!(b.link(), Some(opt));
        // neither leads to fewer in the Cellar: none
        fs::remove_file(prefix.join("opt").join("fewer")).unwrap();
        assert_eq!(b.link(), None);
        // (uninstall's check: Homebrew's programs by where they really are, not another program)
        assert!(homebrews(&new.join("fewer")) && !homebrews(&link) && !homebrews(&d.join("nowhere")));
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_brew_that_upgrades_fewer() {
        let d = tmpdir("brew-program");
        let prefix = d.join("brew");
        let own = prefix.join("bin").join("brew");
        let elsewhere = d.join("elsewhere");
        put_program(&elsewhere.join("brew"));
        let path = std::env::join_paths([PathBuf::from("relative"), elsewhere.clone()]).unwrap();
        // none in the prefix: the first one on PATH, outside development only (no test runs the
        // computer's own brew)
        assert_eq!(brew_program(&prefix, Some(&path), false), Some(elsewhere.join("brew")));
        assert_eq!(brew_program(&prefix, Some(&path), true), None);
        assert_eq!(brew_program(&prefix, None, false), None);
        // the prefix's own first
        put_program(&own);
        assert_eq!(brew_program(&prefix, Some(&path), false), Some(own.clone()));
        assert_eq!(brew_program(&prefix, None, true), Some(own.clone()));
        // (a file that does not run is no brew)
        fs::set_permissions(&own, fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(brew_program(&prefix, None, true), None);
        // what update says without one
        assert_eq!(no_brew(&prefix), format!("fewer update: brew was not found, and Homebrew installed this Fewer (in {}). To update it: brew update && brew upgrade fewer, then fewer install (it brings Claude Code's side up to the new version).", tilde(&prefix)));
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn install_from_homebrew_gives_claude_code_its_link() {
        let (d, _) = setup("brew-install");
        let b = brew_in(&d, "1.2.14");
        let s = brew_setup(&d, &b);
        let link = b.link().unwrap();
        let home = d.join("home");
        // a no keeps nothing, as a plain fewer install's: the person ran it, as the formula says
        let (code, out, _) = talk(install, &s, Opts::default(), true, "n\n");
        assert!(code == 0 && out.ends_with("[y/N] Not registered. Nothing was changed.\n") && !home.exists(), "{out}");
        // the yes: the MCP server, the hooks and the agents' files name the link, never the Cellar
        let (code, out, err) = talk(install, &s, Opts { yes: true, ..Opts::default() }, false, "");
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(out.contains(&format!("\n       claude mcp add --scope user fewer -e FEWER_HOME={} -- {} mcp\n", home.display(), link.display())), "{out}");
        assert_eq!(fs::read_to_string(d.join("stub").join("server-fewer")).unwrap(), format!("scope=user\ncommand={}\narg=mcp\nenv=FEWER_HOME={}\n", link.display(), home.display()));
        let settings = fs::read_to_string(d.join("claude").join("settings.json")).unwrap();
        assert!(settings.contains(&format!("{} hook ", link.display())), "{settings}");
        assert!(!out.contains("Cellar") && left(&d).iter().all(|(_, text)| !text.contains("Cellar")), "{out}");
        // the record, as cmd_install keeps it after the yes
        record_places(&s);
        let cfg = config::read(&home);
        assert_eq!((config::get(&cfg, "install.from"), config::get(&cfg, "install.bin")), (Some("homebrew"), b.bin().to_str()));
        // (by no installer: its no is a plain one; an installer's places it never takes)
        assert!(!by_installer(&s) && by_installer(&from_installer(&d, setup_again(&d))));
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_homebrew_update_leaves_claude_code_while_fewer_is_not_in_it() {
        // (the install a Homebrew update runs: the new version's, FEWER_UPDATE and --yes)
        let (d, _) = setup("brew-update");
        let b = brew_in(&d, "1.2.14");
        let update = Setup { updating: true, ..brew_setup(&d, &b) };
        let yes = Opts { yes: true, ..Opts::default() };
        let not_in = (0, format!("{}\n", wrapped("", "", UPDATE_NOT_SET_UP)), String::new());
        // never put in (nothing recorded): Claude Code left as it is, claude not run, nothing noted
        assert_eq!(talk(install, &update, yes, false, ""), not_in);
        assert!(calls(&d).is_empty() && !d.join("claude").exists() && config_text(&d).is_none());
        // (a dry run of it, as no update runs it: as before)
        let (code, out, _) = talk(install, &update, Opts { dry_run: true, yes: true, ..Opts::default() }, false, "");
        assert!(code == 0 && out.starts_with("fewer will make these changes in Claude Code (a dry run: nothing is changed now):\n"), "{out}");
        // put in: brought up to the new version, as after the release's update
        assert_eq!(talk(install, &brew_setup(&d, &b), yes, false, "").0, 0);
        let (code, out, err) = talk(install, &update, yes, false, "");
        assert!(code == 0 && err.is_empty() && out.starts_with("Claude Code has an MCP server named fewer already (claude mcp get fewer):\n") && out.contains("\nIt is left as it is.\n") && out.contains("fewer is on already in "), "{out}");
        // uninstalled: left as it is again
        assert_eq!(talk(uninstall, &brew_setup(&d, &b), yes, false, "").0, 0);
        let n = calls(&d).len();
        assert_eq!(talk(install, &update, yes, false, ""), not_in);
        assert_eq!(calls(&d).len(), n);
        // (an update of another install, the store saying nothing: as before, Fewer put in)
        let (code, out, _) = talk(install, &Setup { updating: true, ..setup_again(&d) }, yes, false, "");
        assert!(code == 0 && out.starts_with("fewer will make these changes in Claude Code:\n"), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn uninstall_leaves_homebrews_programs_to_it() {
        let (d, _) = setup("brew-uninstall");
        let b = brew_in(&d, "1.2.14");
        let s = brew_setup(&d, &b);
        let yes = Opts { yes: true, ..Opts::default() };
        let home = d.join("home");
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        record_places(&s);
        // (read first, as cmd_uninstall reads it)
        let cfg = config::read(&home);
        let (code, out, err) = talk(uninstall, &s, yes, false, "");
        assert!(code == 0 && err.is_empty() && out.ends_with(&format!("\nRemoved from Claude Code.\n{}\n", wrapped("", "", GONE_CHATS))), "{out}");
        let rest = |s: &Setup, cfg: &[(String, String)], answers: &str| {
            let mut input = Cursor::new(answers.as_bytes().to_vec());
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = remove_the_rest(s, Opts::default(), cfg, &mut Talk { input: &mut input, out: &mut out, err: &mut err, asks: true }).unwrap();
            (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
        };
        let kept = format!("Also delete what fewer saved in {}? [y/N] Kept what fewer saved, in {} (to delete it: rm -r {}).\n", tilde(&home), tilde(&home), tilde(&home));
        let there = || b.bin().join("fewer").exists() && b.bin().join("fewer-pack").exists() && b.link().is_some();
        // the programs stay, Homebrew's to remove: the command that does it said last
        assert_eq!(rest(&s, &cfg, "n\n"), (0, format!("{kept}{BREW_UNINSTALL}\n"), String::new()));
        assert!(there());
        // by the store's record alone (another fewer runs uninstall): the same
        assert_eq!(rest(&setup_again(&d), &cfg, "n\n"), (0, format!("{kept}{BREW_UNINSTALL}\n"), String::new()));
        assert!(there() && rest_said(&cfg).is_none());
        // by where this one is alone, another install recorded: that one's programs go, and the
        // command is said
        let bin = d.join("bin");
        put_program(&bin.join("fewer"));
        put_program(&bin.join("fewer-pack"));
        let release = vec![("install.from".to_string(), "release".to_string()), ("install.bin".to_string(), bin.to_str().unwrap().to_string())];
        assert_eq!(rest(&s, &release, "n\n"), (0, format!("✓ Removed fewer and fewer-pack from {}.\n{kept}{BREW_UNINSTALL}\n", tilde(&bin)), String::new()));
        // (a record naming Homebrew's folder for another install: its links stay all the same, and
        // a no's screen lists none of them)
        let named = vec![("install.from".to_string(), "release".to_string()), ("install.bin".to_string(), b.bin().to_str().unwrap().to_string())];
        assert_eq!(rest(&setup_again(&d), &named, "n\n"), (0, kept.clone(), String::new()));
        assert!(there() && rest_said(&named).is_none());
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn install_says_which_fewer_claude_code_will_use() {
        let (d, _) = setup("two-fewers");
        let b = brew_in(&d, "1.2.14");
        let link = b.link().unwrap();
        let opt = b.prefix.join("opt").join("fewer").join("bin").join("fewer");
        let real = fs::canonicalize(&d).unwrap();
        let other = real.join("local").join("bin").join("fewer");
        put_program(&other);
        // (folders on PATH without fewer, relative ones and the same folder twice are passed over)
        let path = std::env::join_paths([PathBuf::from("relative"), other.parent().unwrap().to_path_buf(), real.join("stub"), b.bin(), b.bin(), opt.parent().unwrap().to_path_buf()]).unwrap();
        let on_path = fewers_on(Some(&path));
        assert_eq!(on_path, [other.clone(), link.clone(), link.clone(), opt.clone()]);
        // Homebrew's runs install, the one-line install's first on PATH
        let both = format!("Another fewer is on your PATH: {}. Claude Code will use this one: {} (Homebrew's). `fewer` in a terminal runs {}, the first on PATH.", tilde(&other), tilde(&link), tilde(&other));
        assert_eq!(others_said(&link, &on_path, true, None, true), Some(both.clone()));
        // the one-line install's runs it: Homebrew's said to be, once (its links are one program)
        assert_eq!(others_said(&other, &on_path, false, None, true), Some(format!("Another fewer is on your PATH: {} (Homebrew's). Claude Code will use this one: {}.", tilde(&link), tilde(&other))));
        // no other: nothing said, by this one's link or another of its links
        assert_eq!(others_said(&link, &on_path[1..], true, None, true), None);
        assert_eq!(others_said(&opt, &on_path[1..], true, None, true), None);
        assert_eq!(others_said(&link, &[], true, None, true), None);
        // two others, this one not on PATH
        let third = real.join("usr-local").join("bin").join("fewer");
        put_program(&third);
        assert_eq!(others_said(&link, &[other.clone(), third.clone()], true, None, true), Some(format!("Other fewer programs are on your PATH: {} and {}. Claude Code will use this one: {} (Homebrew's). `fewer` in a terminal runs {}, the first on PATH.", tilde(&other), tilde(&third), tilde(&link), tilde(&other))));
        // two fewers of other installs, none Homebrew's: nothing said, as before Homebrew
        assert_eq!(others_said(&other, &[third.clone(), other.clone()], false, None, true), None);
        assert_eq!(others_said(&other, &[other.clone(), third.clone()], false, Some(&third), true), None);
        assert_eq!(others_said(&other, &[third.clone(), other.clone()], false, None, false), None);
        // the one-line install recorded in the store, on PATH beside Homebrew's that runs: how to
        // keep Homebrew's alone (that copy's own uninstall); not for another fewer, nor when the
        // one-line install's runs
        let keep = format!(" To keep Homebrew's alone: {} uninstall (it takes Fewer out of Claude Code and removes that copy), then {} install.", tilde(&other), tilde(&link));
        assert_eq!(others_said(&link, &on_path, true, Some(&other), true), Some(format!("{both}{keep}")));
        assert_eq!(others_said(&link, &on_path, true, Some(&third), true), Some(both.clone()));
        assert_eq!(others_said(&other, &on_path, false, Some(&other), true), others_said(&other, &on_path, false, None, true));
        // fewer's MCP server running another (said next by install, and left as it is): which one
        // this is, never that Claude Code will use it
        let this_is = format!("Another fewer is on your PATH: {}. This one is {} (Homebrew's). `fewer` in a terminal runs {}, the first on PATH.", tilde(&other), tilde(&link), tilde(&other));
        assert_eq!(others_said(&link, &on_path, true, None, false), Some(this_is.clone()));
        assert_eq!(others_said(&link, &on_path, true, Some(&other), false), Some(format!("{this_is}{keep}")));
        assert_eq!(others_said(&other, &on_path, false, None, false), Some(format!("Another fewer is on your PATH: {} (Homebrew's). This one is {}.", tilde(&link), tilde(&other))));
        // install says it first, before its screen (a dry run here); nothing without another
        let s = Setup { on_path: on_path.clone(), ..brew_setup(&d, &b) };
        let (code, out, _) = talk(install, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, false, "");
        let said = wrapped("", "", &both);
        assert!(code == 0 && out.starts_with(&format!("{said}\n\nfewer will make these changes in Claude Code (a dry run: nothing is changed now):\n")), "{out}");
        let (_, out, _) = talk(install, &Setup { on_path: on_path[1..].to_vec(), ..brew_setup(&d, &b) }, Opts { dry_run: true, yes: false, ..Opts::default() }, false, "");
        assert!(out.starts_with("fewer will make these changes in Claude Code (a dry run: nothing is changed now):\n"), "{out}");
        // (the store recording the one-line install, whose fewer is there: the way to keep one)
        let home = d.join("home");
        config::set(&home, "install.from", "release").unwrap();
        config::set(&home, "install.bin", other.parent().unwrap().to_str().unwrap()).unwrap();
        let (_, out, _) = talk(install, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, false, "");
        assert!(out.starts_with(&format!("{}\n\nfewer will make these changes", wrapped("", "", &format!("{both}{keep}")))), "{out}");
        // (fewer's MCP server registered with the one-line install's fewer, as after its yes and
        // fewer off: which one this is, then that the server runs another, left as it is)
        fs::write(d.join("stub").join("server-fewer"), format!("scope=user\ncommand={}\narg=mcp\n", other.display())).unwrap();
        let (code, out, _) = talk(install, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, false, "");
        let first = format!("{}\n\nClaude Code has an MCP server named fewer already (claude mcp get fewer):\n", wrapped("", "", &format!("{this_is}{keep}")));
        assert!(code == 0 && out.starts_with(&first) && out.contains(&format!("\nIt runs another fewer than this one ({}). To register this one: fewer uninstall, then fewer install.\n", link.display())), "{out}");
        // (registered with this one: Claude Code will use it, as said)
        fs::write(d.join("stub").join("server-fewer"), format!("scope=user\ncommand={}\narg=mcp\n", link.display())).unwrap();
        let (code, out, _) = talk(install, &s, Opts { dry_run: true, yes: false, ..Opts::default() }, false, "");
        assert!(code == 0 && out.starts_with(&format!("{}\n\nClaude Code has an MCP server named fewer already", wrapped("", "", &format!("{both}{keep}")))) && out.contains("\nIt is left as it is.\n"), "{out}");
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn homebrews_install_keeps_the_record_of_another_install() {
        // the one-line install's record and copy, then Homebrew's fewer install: the record stays
        // the one-line install's while its fewer is there, so that copy's own update and uninstall
        // (1.2.13's too) still find it and never take Homebrew's links for theirs; once it is gone,
        // Homebrew's record
        let (d, _) = setup("brew-over-another");
        let b = brew_in(&d, "1.2.14");
        let s = brew_setup(&d, &b);
        let home = d.join("home");
        let local = d.join("local").join("bin");
        put_program(&local.join("fewer"));
        put_program(&local.join("fewer-pack"));
        let rc = d.join("zshrc");
        let record = [("install.from", "release".to_string()), ("install.bin", local.to_str().unwrap().to_string()), ("install.path_file", rc.to_str().unwrap().to_string())];
        for (k, v) in &record {
            config::set(&home, k, v).unwrap();
        }
        assert_eq!(recorded_other(&config::read(&home)), Some(local.join("fewer")));
        assert_eq!(talk(install, &s, Opts { yes: true, ..Opts::default() }, false, "").0, 0);
        record_places(&s);
        let cfg = config::read(&home);
        assert!(record.iter().all(|(k, v)| config::get(&cfg, k) == Some(v.as_str())), "{cfg:?}");
        // (Homebrew's uninstall then removes that copy, as its record says, and says brew's command)
        let mut input = Cursor::new(Vec::new());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = remove_the_rest(&s, Opts { yes: true, ..Opts::default() }, &cfg, &mut Talk { input: &mut input, out: &mut out, err: &mut err, asks: false }).unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(code == 0 && out.starts_with(&format!("✓ Removed fewer and fewer-pack from {}.\n", tilde(&local))) && out.ends_with(&format!("{BREW_UNINSTALL}\n")), "{out}");
        assert!(b.link().is_some() && b.bin().join("fewer-pack").exists());
        // that copy gone: Homebrew's record
        assert_eq!(recorded_other(&cfg), None);
        record_places(&s);
        let cfg = config::read(&home);
        assert_eq!((config::get(&cfg, "install.from"), config::get(&cfg, "install.bin")), (Some("homebrew"), b.bin().to_str()));
        // (no other install: Homebrew's own record, a record naming Homebrew's links, a record
        // whose folder has no fewer)
        assert_eq!(recorded_other(&cfg), None);
        let named = vec![("install.from".to_string(), "release".to_string()), ("install.bin".to_string(), b.bin().to_str().unwrap().to_string())];
        assert_eq!(recorded_other(&named), None);
        let empty = vec![("install.from".to_string(), "release".to_string()), ("install.bin".to_string(), d.join("nowhere").to_str().unwrap().to_string())];
        assert_eq!(recorded_other(&empty), None);
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn homebrew_leaves_the_record_to_another_fewer() {
        // the one-line install's no (its record and answer), then the install Homebrew's update
        // runs: the no's words, and that record kept whole, so that copy's own update and
        // uninstall (1.2.14's too) still go by it and never take Homebrew's links for its own;
        // with that copy gone too (Homebrew's no records nothing: the no is that installer's)
        let (d, _) = setup("brew-beside-another");
        let b = brew_in(&d, "1.2.14");
        let home = d.join("home");
        let local = d.join("local").join("bin");
        put_program(&local.join("fewer"));
        put_program(&local.join("fewer-pack"));
        let no = format!("install.from = release\ninstall.bin = {}\ninstall.path_file = {}\ninstall.answer = no\n", local.display(), d.join("zshrc").display());
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join("config"), &no).unwrap();
        let update = Setup { updating: true, ..brew_setup(&d, &b) };
        let yes = Opts { yes: true, ..Opts::default() };
        let after_no = (0, format!("{}\n", wrapped("", "", UPDATE_AFTER_NO)), String::new());
        assert_eq!(talk(install, &update, yes, false, ""), after_no);
        assert_eq!(config_text(&d), Some(no.clone()));
        fs::remove_dir_all(&local).unwrap();
        assert_eq!(talk(install, &update, yes, false, ""), after_no);
        assert!(config_text(&d) == Some(no) && calls(&d).is_empty());
        // a fewer on PATH that is not Homebrew's and that the store does not record (1.2.13's
        // after a no, which records nothing): Homebrew's yes writes no record, so that copy's
        // uninstall never finds Homebrew's folder in it; that fewer gone from PATH, Homebrew's
        // record (Homebrew's own links, and another Homebrew's, are no other install's)
        fs::remove_file(home.join("config")).unwrap();
        let old = d.join("old").join("bin").join("fewer");
        put_program(&old);
        let s = Setup { on_path: fewers_on(Some(&std::env::join_paths([old.parent().unwrap().to_path_buf(), b.bin()]).unwrap())), ..brew_setup(&d, &b) };
        assert_eq!(s.on_path, [old.clone(), b.link().unwrap()]);
        assert_eq!(talk(install, &s, yes, false, "").0, 0);
        record_places(&s);
        let cfg = config::read(&home);
        assert!(config::get(&cfg, "savers.on").is_some() && config::get(&cfg, "install.from").is_none() && config::get(&cfg, "install.bin").is_none(), "{cfg:?}");
        fs::create_dir_all(d.join("second")).unwrap();
        let b2 = brew_in(&d.join("second"), "1.2.14");
        let s = Setup { on_path: vec![b2.link().unwrap(), b.link().unwrap(), b.prefix.join("opt").join("fewer").join("bin").join("fewer")], ..brew_setup(&d, &b) };
        assert!(brew_may_record(&s, &cfg));
        record_places(&s);
        let cfg = config::read(&home);
        assert_eq!((config::get(&cfg, "install.from"), config::get(&cfg, "install.bin")), (Some("homebrew"), b.bin().to_str()));
        fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_versioned_folder_of_install_sh_is_not_homebrews() {
        // install.sh into a folder of the Cellar's shape (<somewhere>/fewer/<version>/bin): its
        // programs are its own, and uninstall removes them as anywhere, saying nothing of brew
        let (d, _) = setup("versioned-folder");
        let home = d.join("home");
        let kept = format!("Kept what fewer saved, in {} (to delete it: rm -r {}).\n", tilde(&home), tilde(&home));
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join("config"), "").unwrap();
        for layout in ["opt/fewer/1.2.14/bin", "tools/fewer/current/bin", "share/mise/installs/fewer/1.2.14/bin"] {
            let bin = layout.split('/').fold(fs::canonicalize(&d).unwrap(), |p, c| p.join(c));
            put_program(&bin.join("fewer"));
            put_program(&bin.join("fewer-pack"));
            assert!(!homebrews(&bin.join("fewer")) && !homebrews(&bin.join("fewer-pack")), "{layout}");
            assert_eq!(brew_of(&bin.join("fewer"), None, None), None, "{layout}");
            let record = vec![("install.from".to_string(), d.join("src").to_str().unwrap().to_string()), ("install.bin".to_string(), bin.to_str().unwrap().to_string())];
            assert_eq!(rest_said(&record), Some(format!("fewer and fewer-pack from {}", tilde(&bin))), "{layout}");
            let mut input = Cursor::new(Vec::new());
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = remove_the_rest(&setup_again(&d), Opts { yes: true, ..Opts::default() }, &record, &mut Talk { input: &mut input, out: &mut out, err: &mut err, asks: false }).unwrap();
            assert_eq!((code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap()), (0, format!("✓ Removed fewer and fewer-pack from {}.\n{kept}", tilde(&bin)), String::new()), "{layout}");
            assert_eq!(fs::read_dir(&bin).unwrap().count(), 0, "{layout}");
        }
        // (that folder named by HOMEBREW_CELLAR, as `brew shellenv` sets it, is Homebrew's Cellar)
        let real = fs::canonicalize(&d).unwrap();
        let named = real.join("opt").join("fewer").join("1.2.14").join("bin").join("fewer");
        assert_eq!(keg_of(&named, Some(&real.join("brew")), Some(&real.join("opt"))).map(|k| k.prefix), Some(real.join("brew")));
        assert_eq!(keg_of(&named, Some(&real.join("brew")), Some(&real.join("kegs"))), None);
        fs::remove_dir_all(&d).unwrap();
    }
}
