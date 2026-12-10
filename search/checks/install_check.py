"""Acceptance checks of `install claude` and `uninstall claude`,
with a stub in place of Claude Code's `claude`, never the real one.

    python3 -I checks/install_check.py BIN WORK

BIN is fewer; WORK a
scratch folder (made fresh; an existing one is cleared only when it holds the
mark file a check leaves). The stub is ../tests/data/claude-stub (next to this folder), copied
into each case's own folder in WORK as `claude`; it records every call's arguments and reads
them as Claude Code 2.1.287 does. Every run gets a clean environment (and safe_env.py checks
it): PATH /usr/bin:/bin (checked to hold no claude), plus the stub's folder only when a case
wants a named claude found on PATH; HOME a folder in WORK (checked to stay empty); FEWER_HOME
in WORK; FEWER_CLAUDE_BIN the stub, unless a case says otherwise; every agent's folder
(FEWER_CLAUDE_DIR, ..., made up and empty) in WORK, unless a case says otherwise. No network;
nothing is left running.

The checks, each in a terminal (Python's pty module) unless
it says otherwise:
- yes: "y" registers; the stub got exactly `mcp get fewer`, then
  `mcp add --scope user fewer -e FEWER_HOME=<home> -- <BIN> mcp`, and read them as claude
  does (user scope, command BIN, args mcp, env FEWER_HOME); claude's output is shown; the
  change is shown before the question; the use line ends the install;
- no: "n", an empty line, an unknown word and the end of input register nothing and ask
  nothing more; y, Y, yes and YES are yeses;
- --dry-run: shown, nothing run but `mcp get` and `plugin list --json` (both only read),
  nothing changed;
- already registered: said, claude's details shown, nothing else run;
- claude missing (FEWER_CLAUDE_BIN not a program, or a name not on PATH): the command to run
  later, exit 0, the stub never run;
- in development, FEWER_CLAUDE_BIN not set: install, its dry run and uninstall exit 2 and say how to
  set it, even with a claude on PATH; nothing is run;
- Claude Code's VS Code extension alone (it keeps its claude off PATH): outside development,
  FEWER_CLAUDE_BIN not set, no claude on PATH, and the stub as the claude of a made-up VS Code
  extension folder in HOME: install finds the newest one that runs, says which one it uses,
  once, registers fewer with it and finishes; the commands shown name it by its path; uninstall
  takes fewer out with it; with a claude on PATH as well, install uses that one, as before;
  nothing else is written into that HOME;
- stdin not a terminal (/dev/null, a pipe): exit 1 without --yes; --yes registers without the
  question and leaves the sessions question unanswered;
- the exact command and arguments, also with spaces and quotes in the paths, and as printed
  for the shell (it reads back to the same arguments); the order `-e VAR=value fewer --` fails with
  the stub as with claude;
- the sessions question names every agent a yes would save (each one whose folder is set,
  and not turned off by a `sessions.<agent> = off` line) with where its sessions are; it sets
  the config: yes sets sessions = on (and sessions.claude = on when that line said off),
  keeping every other line and the file's mode; no changes nothing; not asked when they are
  saved already, or when no agent's folder is set;
- fewer (savers.rs): shown first, turned on under the one question that registers fewer; it writes Claude Code's settings.json in the made-up
  FEWER_CLAUDE_DIR (four hooks naming BIN and the store, the read-ahead one given 120 seconds by
  its "timeout", the smaller start, the lean agent
  setting and environment; no autoCompactWindow) and the three agents' files (fewer-lean,
  fewer-lean-workflow, fewer-worker), keeping the developer's own keys and a copy of the file as it was; the
  hook commands written there work when run as Claude Code runs them (sh -c, the event on
  stdin, no FEWER_HOME in the environment); also when fewer is registered already, not again
  when it is on; a file fewer cannot read is left as it is; uninstall's yes takes it out again;
  then `fewer on` and `fewer off`, again and again, keep a copy of each different file the
  settings passed through, none twice, and every copy as it was (a dry run makes none);
- the read-ahead hook's time: in a home as 1.2.0 to 1.2.3 left it (no "timeout"), the update
  and `fewer on` give it, nothing else changed (over the person's own agent too: fewer's start
  kept); a time the person set on it, and a read-ahead hook of their own, are kept; off and
  uninstall take fewer's hook out whole, and on and install give it the person's time back;
- uninstall: yes removes (`mcp remove --scope user fewer`), no keeps, not registered says so,
  --dry-run, not a terminal, a failure prints the command; install again afterwards; once fewer is
  out of the settings, uninstall and `fewer off` say that a chat begun with Fewer keeps Fewer's
  rules when reopened (start new chats), a dry run does not;
- and: claude mcp add failing (the command is printed, exit 1), no FEWER_HOME (exit 2),
  usage errors (exit 2), FEWER_CLAUDE_BIN a name found on PATH;
- Fewer's Claude Code plugin (the stub answers Claude Code 2.1.332's plugin commands as it
  does): after install's yes and the setup, one more question in a terminal; a yes says it is
  adding it, runs `plugin marketplace add --scope user hazemdawahi/fewer` (only when Claude Code
  does not know the marketplace) and `plugin install --scope user fewer@fewer`, says it in one
  line and records what fewer added; a no is recorded, and an update, an install again and
  `fewer on` never ask again; not asked when Claude Code has the plugin (the person's, or the
  plugin's /fewer-install running install --yes); a dry run lists the question; --yes adds
  nothing and says how to add it in a chat; no network is said in Claude Code's words (also
  with TERM=linux, where it marks a failure ×) with the two chat commands, and install still
  exits 0; a Claude Code without plugin commands (never a chat started) is not asked, said why
  with the two chat commands, and nothing is recorded; `fewer off` leaves it; uninstall takes
  back only what fewer added (a marketplace of the person's stays), and nothing without fewer's
  record;
- a no from the installer (FEWER_FROM, FEWER_BIN_DIR and FEWER_PATH_FILE given, as install.sh
  and get.sh give them): nothing changes in Claude Code; where fewer is and the answer are kept
  in the store's config, and said, with fewer install named for later (as Fewer's plugin names
  it); after Fewer was on and off, the answer is not kept; a plain no keeps nothing, with
  FEWER_BIN_DIR exported too, and so does a no under sudo (SUDO_UID set, without root here),
  whose store root would own. Then `fewer on` is the yes: install's changes listed as
  install lists them (the same words, why first), made, fewer turned on, the map's line last;
  it leaves what a yes leaves, file by file (the stub's records, Claude Code's folder, the
  store's config, times aside), and off, on and uninstall then say and leave what they do after
  a yes (the programs and the PATH line out too); in a terminal it asks the plugin's question,
  as install does after its yes, else says how to add it; `fewer update` after the no (from a
  made-up source folder: a git clone, install.sh and the builds) installs the programs again
  and leaves Claude Code as it is, and after `fewer on` updates as usual; uninstall after the no
  says Fewer put nothing in Claude Code (claude not found: the command that removes an MCP
  server named fewer added by hand, for later, and exit 3, as without claude after a yes) and
  asks about the programs and the PATH line as it asks after a yes (no one to ask, or a no:
  kept, exit 1), then removes them, and the store's folder with its lock on a yes to deleting
  what Fewer saved (after a yes the lock stays, as in 1.2.13); with fewer's MCP server
  registered by hand after the no, `fewer on` forgets the no, and uninstall without claude says
  the command that removes it; records without the answer (a yes, after off, after an
  uninstall, a plain no) keep `fewer on` and the update as they were;
- Homebrew's install, made up in a case's folder (BIN copied into a Cellar as Homebrew installs
  it, its links in bin/ and opt/, and a stand-in brew in bin/; never the computer's own Homebrew
  or brew), run through its link: install's screen and Claude Code's side name the link, never the
  Cellar's path, and the store records install.from = homebrew and install.bin; a no keeps
  nothing; `fewer update` runs the prefix's brew (`update`, then `upgrade fewer`, which moves the
  Cellar's folder), then the new version's install --yes through the link, saying what that
  install says, Claude Code's side unchanged (by the store's record alone too, never the one-line
  install); while Fewer is not set up (never put in, a no, uninstalled) the upgrade alone, Claude
  Code left as it is, said; a brew update that fails said, the upgrade run all the same; with
  HOMEBREW_NO_AUTO_UPDATE set no brew update, said; an upgrade that fails, and no brew, said
  (exit 1); uninstall takes Claude Code's side out, keeps or deletes what Fewer saved, leaves the
  programs and ends with `brew uninstall fewer`; with the one-line install's fewer on PATH too,
  install says which one Claude Code will use (only which one this is while fewer's MCP server
  runs the other) and which one a terminal runs, and the store records no install (two fewers of
  other installs: nothing, as before); over the one-line install's record, whose copy is there,
  Homebrew's install keeps that record and says how to keep Homebrew's alone, and Homebrew's
  update after the one-line install's no keeps it too; that copy's own uninstall removes it and
  its PATH line and leaves Homebrew's links, and Homebrew's uninstall removes that copy too; BIN
  outside a Cellar, with HOMEBREW_PREFIX and HOMEBREW_CELLAR set, or in a folder that only looks
  like one, says and leaves what it does without them; and install.sh's programs in a folder of
  the Cellar's shape (/opt/fewer/1.2.14/bin) are removed by uninstall, and listed after a no, as
  in a plain folder;
- with a BIN that has the MCP server (fewer, wired): the command the stub registered,
  run with its arguments and environment as Claude Code runs it, answers initialize and
  tools/list (what `claude mcp get` checks). Lane B's own test program has no `mcp`
  command: then this check says it is skipped.
"""
import errno
import importlib.util
import json
import os
import pty
import re
import select
import shlex
import shutil
import signal
import stat
import subprocess
import sys
import time

MARK = ".laneb-check-scratch"
HERE = os.path.dirname(os.path.abspath(__file__))
STUB = os.path.normpath(os.path.join(HERE, "..", "tests", "data", "claude-stub"))
# the installer that builds fewer from the source (`fewer update` runs it again there)
INSTALL_SH = os.path.normpath(os.path.join(HERE, "..", "..", "install.sh"))
SYSTEM_PATH = "/usr/bin:/bin"
USE_LINE = "\nNext: in Claude Code, open a new chat and ask it to run your tests and tell you what fails\n  fewer tokens   the tokens fewer saved\n  fewer off      turn fewer off (fewer on turns it back on)"
# the "timeout" fewer's read-ahead hook gets (ahead::HOOK_SECS; Claude Code's own is 30)
AHEAD_SECS = 120


def flat(text):
    """The text with its wrapped lines joined: each line end, and the spaces around it, one space."""
    return " ".join(l.strip() for l in text.split("\n") if l.strip())


READS = ("read", "table", "look", "changes", "tool", "skill")
READS_LINE = "fewer's reading commands (read, table, look, changes, tool, skill) run without asking, as Claude Code's Read tool does"


def read_rules(word):
    """fewer's allow rules for fewer's reading commands (savers::read_rules); none when the
    name of fewer in them has a comma, a quote or a bracket (savers::reads_plan)."""
    return [] if any(ch in word for ch in ",'\"()") else ["Bash(%s %s:*)" % (word, c) for c in READS]
FAILS = []
PASSES = [0]
_spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(safe_env)
# the agents, as the sessions question names them, and their folder settings
AGENTS = [("Claude Code", "FEWER_CLAUDE_DIR", "projects"), ("Codex", "FEWER_CODEX_DIR", "sessions"), ("Aider", "FEWER_AIDER_DIR", ".aider.chat.history.md"), ("Cline", "FEWER_CLINE_DIR", "tasks"), ("Cursor", "FEWER_CURSOR_DIR", "state.vscdb")]
ALL = "Claude Code, Codex, Aider, Cline and Cursor"


def ok(cond, what):
    if cond:
        PASSES[0] += 1
    else:
        FAILS.append(what)
        print("FAIL:", what, flush=True)


def fresh(path):
    if os.path.exists(path):
        if not os.path.exists(os.path.join(path, MARK)):
            sys.exit("refusing to clear %s: it holds no %s (not made by this check)" % (path, MARK))
        shutil.rmtree(path)
    os.makedirs(path)
    open(os.path.join(path, MARK), "w").close()


class Case:
    """A case's own folder: stub/claude (the stub), home/ (FEWER_HOME, not made), fakehome/
    (HOME)."""

    n = 0

    def __init__(self, ctx, name, home_name="home"):
        Case.n += 1
        self.ctx = ctx
        self.base = os.path.join(ctx.work, "%02d-%s" % (Case.n, name))
        self.stub_dir = os.path.join(self.base, "stub")
        self.stub = os.path.join(self.stub_dir, "claude")
        self.home = os.path.join(self.base, home_name)
        self.fakehome = os.path.join(self.base, "fakehome")
        os.makedirs(self.stub_dir)
        os.makedirs(self.fakehome)
        shutil.copyfile(STUB, self.stub)
        os.chmod(self.stub, 0o755)

    def agent_dir(self, setting):
        """A made-up folder of an agent (made only by a yes to the token savers, for Claude
        Code's settings.json; install otherwise only names it)."""
        return os.path.join(self.base, "agents", setting.split("_")[1].lower())

    def settings_file(self):
        return os.path.join(self.agent_dir("FEWER_CLAUDE_DIR"), "settings.json")

    def settings(self):
        """Claude Code's settings.json in the made-up folder, read as JSON; None when there is none."""
        try:
            with open(self.settings_file(), "rb") as f:
                return json.loads(f.read())
        except FileNotFoundError:
            return None

    def env(self, **change):
        e = {"PATH": SYSTEM_PATH, "HOME": self.fakehome, "TERM": "xterm", "LANG": "en_US.UTF-8", "FEWER_HOME": self.home, "FEWER_CLAUDE_BIN": self.stub}
        for _, s, _ in AGENTS:
            e[s] = self.agent_dir(s)
        for k, v in change.items():
            if v is not None:
                e[k] = v
        # (a setting removed on purpose stays removed: safe_env.py)
        return safe_env.without(e, *[k for k, v in change.items() if v is None])

    def where(self):
        """What the sessions question says each agent's sessions are, all folders set."""
        return ", ".join("%s (in %s)" % (n, os.path.join(self.agent_dir(s), sub)) for n, s, sub in AGENTS)

    def calls(self):
        """The stub's calls, each as its list of arguments."""
        return calls_in(self.stub_dir)

    def server(self):
        """The stub's record of the registered server: {scope, command, args, env}, or None."""
        p = os.path.join(self.stub_dir, "server-fewer")
        if not os.path.exists(p):
            return None
        r = {"args": [], "env": []}
        for line in open(p, encoding="utf-8", errors="surrogateescape").read().split("\n")[:-1]:
            k, v = line.split("=", 1)
            if k in ("arg", "env"):
                r[k if k == "env" else "args"].append(v)
            else:
                r[k] = v
        return r

    def config(self):
        p = os.path.join(self.home, "config")
        return open(p, "rb").read() if os.path.exists(p) else None

    def put_config(self, text, mode=None):
        os.makedirs(self.home, exist_ok=True)
        p = os.path.join(self.home, "config")
        open(p, "wb").write(text)
        if mode is not None:
            os.chmod(p, mode)

    def register(self, args=None):
        """Register a server with the stub directly, as if the developer had done it before."""
        args = args or ["mcp", "add", "--scope", "user", "fewer", "--", "/elsewhere/fewer", "mcp"]
        r = subprocess.run([self.stub] + args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env={"PATH": SYSTEM_PATH})
        return r

    def done(self):
        ok(os.listdir(self.fakehome) == [], "%s: the program wrote into HOME: %r" % (self.base, os.listdir(self.fakehome)))

    def tty(self, args, answers, env=None, timeout=60, prog=None):
        """BIN (or PROG: Homebrew's link to a copy of it) with ARGS on a terminal (Python's pty
        module): each time a new "[y/N] " shows, the next answer is typed (None: the end of input,
        Ctrl-D). Returns (exit status, output with "\\r\\n" made "\\n", the number of questions
        seen)."""
        env = env or self.env()
        prog = prog or self.ctx.bin
        pid, fd = pty.fork()
        if pid == 0:
            try:
                os.execve(prog, [prog] + args, env)
            finally:
                os._exit(127)
        out = bytearray()
        asked = 0
        end = time.time() + timeout
        while True:
            r, _, _ = select.select([fd], [], [], 0.05)
            if r:
                try:
                    b = os.read(fd, 65536)
                except OSError as e:
                    if e.errno == errno.EIO:
                        break
                    raise
                if not b:
                    break
                out += b
            seen = out.count(b"[y/N] ")
            while asked < seen:
                a = answers[asked] if asked < len(answers) else None
                os.write(fd, b"\x04" if a is None else a.encode() + b"\n")
                asked += 1
            if time.time() > end:
                os.kill(pid, signal.SIGKILL)
                ok(False, "timed out: %r" % (args,))
                break
        _, st = os.waitpid(pid, 0)
        os.close(fd)
        # ("\r\r\n" too: macOS's terminal driver can send it when a long write is split)
        return code_of(st), re.sub(rb"\r+\n", b"\n", bytes(out)).decode("utf-8", "surrogateescape"), asked

    def pipe(self, args, env=None, stdin=None, prog=None):
        """BIN (or PROG) with ARGS, stdin /dev/null or the given bytes through a pipe (not a
        terminal): (exit status, stdout, stderr)."""
        r = subprocess.run([prog or self.ctx.bin] + args, input=stdin, stdin=None if stdin is not None else subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env or self.env(), timeout=60)
        return r.returncode, r.stdout.decode("utf-8", "surrogateescape"), r.stderr.decode("utf-8", "surrogateescape")


def calls_in(folder):
    """The calls of the stub in this folder (it keeps them beside it), each as its list of
    arguments."""
    p = os.path.join(folder, "calls")
    if not os.path.exists(p):
        return []
    data = open(p, "rb").read()
    return [[a.decode("utf-8", "surrogateescape") for a in c.split(b"\0")[:-1]] for c in data.split(b"\x1e")[:-1]]


def code_of(st):
    return os.waitstatus_to_exitcode(st) if hasattr(os, "waitstatus_to_exitcode") else (os.WEXITSTATUS(st) if os.WIFEXITED(st) else -os.WTERMSIG(st))


class Ctx:
    def __init__(self, binary, work):
        self.bin = binary
        self.work = work


GET = ["mcp", "get", "fewer"]
REMOVE = ["mcp", "remove", "--scope", "user", "fewer"]
# Claude Code's plugin commands, as fewer runs them for its plugin
PLIST = ["plugin", "list", "--json"]
MLIST = ["plugin", "marketplace", "list", "--json"]
MADD = ["plugin", "marketplace", "add", "--scope", "user", "hazemdawahi/fewer"]
PINSTALL = ["plugin", "install", "--scope", "user", "fewer@fewer"]
PUNINSTALL = ["plugin", "uninstall", "--scope", "user", "fewer@fewer"]
MREMOVE = ["plugin", "marketplace", "remove", "--scope", "user", "fewer"]


def wrapped(first, rest, text, width=96):
    """TEXT wrapped as install.rs wraps it at WIDTH columns: its first line after FIRST, the
    others after REST."""
    lines, line, empty = [], first, True
    for w in [w for w in text.split(" ") if w]:
        if not empty and len(line) + 1 + len(w) > width:
            lines.append(line.rstrip())
            line, empty = rest, True
        line += ("" if empty else " ") + w
        empty = False
    lines.append(line.rstrip())
    return "\n".join(lines)


# (1.2.16: `fewer on` after fewer off or an uninstall decides the smaller start's tools again and
# says so; a made-up Claude Code folder has no chats, so the three are left out, Workflow kept)
ON_TOOLS = "✓ Fewer is on. To turn it off: fewer off\n" + wrapped("  ", "  ", "A smaller start: fewer leaves 11 of Claude Code's tools out of Claude's start from the next new chat, as your chats of the last 30 days never used them (about 2,520 tokens less each step; more where Claude Code loads every tool in full). To see them: fewer tools; to bring them back: fewer tools all") + "\n"
# (the tools a made-up home with no chats leaves out: all but those that wait for 10 chats;
# TaskStop never, since 1.3.0: Claude Code names it for a command it moved to the background)
FRESH_TOOLS = "ScheduleWakeup, ReportFindings, ListAgents, Monitor, SendMessage, CronCreate, CronDelete, CronList, RemoteTrigger, PushNotification, DesignSync"

PLUGIN_WHAT = "a savings line above the prompt, and fresh chats when one grows long"
BY_HAND = "/plugin marketplace add hazemdawahi/fewer, then /plugin install fewer@fewer"
CHAT_COMMANDS = ("/plugin marketplace add hazemdawahi/fewer", "/plugin install fewer@fewer", "/plugin uninstall fewer@fewer", "/plugin marketplace remove fewer")


def wrapped_whole(text):
    """TEXT wrapped as install.rs's wrapped_whole wraps it: each chat command whole on one line."""
    for c in CHAT_COMMANDS:
        text = text.replace(c, c.replace(" ", "\x01"))
    return wrapped("", "", text).replace("\x01", " ")


# what install says of the plugin, added by default since 1.2.18: before Claude Code's commands;
# added (the two: PLUGIN_ON); with --no-plugin; an update (it adds nothing to a setup made
# before); a dry run. And Claude Code's commands that add it
PLUGIN_ADDING = wrapped("", "", "Adding Fewer's plugin with Claude Code (a savings line above the prompt, and fresh chats when one grows long; --no-plugin skips it). This can take a minute…") + "\n"
PLUGIN_ADDED = "✓ Fewer's plugin is added: new chats show what Fewer saved above the prompt, and start fresh when one grows long.\n"
PLUGIN_ON = PLUGIN_ADDING + PLUGIN_ADDED
PLUGIN_NO = wrapped_whole("Fewer's plugin is not added (--no-plugin). To add it later, type in a Claude Code chat: " + BY_HAND) + "\n"
PLUGIN_HINT = wrapped_whole("Fewer's plugin (" + PLUGIN_WHAT + ") is not in Claude Code: to add it, type in a Claude Code chat: " + BY_HAND) + "\n"
PLUGIN_DRY = wrapped("", "", "After the setup, it adds Fewer's plugin with Claude Code (" + PLUGIN_WHAT + "); --no-plugin skips it.") + "\n"
PLUGIN_CALLS = [PLIST, MLIST, MADD, PINSTALL]


def says_plugin(out):
    """Whether OUT says anything of Fewer's plugin (the cases' folders, in the paths shown, are
    named for it)."""
    return any(w in out for w in ("Fewer's plugin", "/plugin ", " plugin uninstall ", " plugin marketplace ", PLUGIN_WHAT))


def plugin_record(c):
    """The store's records of the plugin: (the answer, what fewer added), None when not there."""
    cfg = (c.config() or b"").decode("utf-8", "surrogateescape").split("\n")
    get = lambda k: next((l.split("=", 1)[1].strip() for l in cfg if l.split("=", 1)[0].strip() == k), None)
    return get("savers.plugin"), get("savers.plugin_added")


def stub_has(c, state):
    """Whether the stub (Claude Code) has a plugin or marketplace: its state file there
    (plugin-ID-SCOPE, marketplace-NAME)."""
    return os.path.exists(os.path.join(c.stub_dir, state))


def add_call(c, me):
    return ["mcp", "add", "--scope", "user", "fewer", "-e", "FEWER_HOME=" + c.home, "--", me, "mcp"]


def cfg_rest(c):
    """The store's config without fewer's records (savers.* lines, which install now writes by
    itself), its line ends as written; None when nothing else is in it."""
    data = c.config()
    if data is None:
        return None
    keep = b"".join(l for l in data.splitlines(keepends=True) if not l.startswith(b"savers."))
    return keep or None


def same_rest(c, want):
    """Whether the config is `want` once fewer's records are set aside (a last line end that
    install's own lines added is not counted)."""
    got = cfg_rest(c)
    return (got or b"").rstrip(b"\n") == (want or b"").rstrip(b"\n")


# (install saves Claude Code's chats under its one yes: sessions on, every other agent off)
OTHERS_OFF = b"sessions.codex = off\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"
CHATS_ON = b"sessions = on\n" + OTHERS_OFF


def chats_said(c):
    """What install shows of the chats, with the other changes before its question (its wrapped
    lines joined: compare with flat(out))."""
    return "3. Save your Claude Code chats (%s/projects) on this computer too, in %s, with secrets hidden: the token card and the start card come from them (sessions = on in %s/config; to stop: fewer memory sessions off)." % (c.agent_dir("FEWER_CLAUDE_DIR"), c.home, c.home)


TENX_ON = "✓ fewer is on: new Claude Code chats get all of it; older chats you reopen get its shorter\n  outputs and read-ahead.\n"
# what `fewer off` and uninstall say once fewer is out: a chat begun with Fewer keeps Fewer's rules
# when it is reopened (Claude Code keeps the setup a chat began with: oldchat_check.py)
OFF_SAID = "✓ Fewer is off. To turn it on: fewer on\n  Chats begun with Fewer keep Fewer's rules when reopened: start new chats to work without it.\n"
GONE_CHATS = "Chats begun with Fewer keep Fewer's rules when reopened, so Claude may still try Fewer's commands there: start new chats."
# fewer's slash commands, written after fewer (install, and again on an update)
SLASH_ON = "✓ fewer's slash commands are in Claude Code: type /fewer in a chat (/fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory, /fewer-claude-md[-on|-off]).\n"
# (1.3: the CLAUDE.md switch's three by its new name, and its three of 1.2.x, which stay)
SLASH_FILES = ["fewer-analyze.md", "fewer-claude-md-off.md", "fewer-claude-md-on.md", "fewer-claude-md.md", "fewer-memory.md", "fewer-off.md", "fewer-on.md", "fewer-subagents-claude-md-off.md", "fewer-subagents-claude-md-on.md", "fewer-subagents-claude-md.md", "fewer-tokens.md"]
# the Fewer map's line, after all else an install says once Fewer is set up (no chats yet)
MAP_NONE = "Your Fewer map: fewer analyze (after 10 chats; 0 so far)\n"


def slash_said(c):
    """Install's step 4, before its question (its wrapped lines joined: compare with flat(out))."""
    return "4. Add fewer's slash commands to Claude Code (%s/commands): /fewer-tokens, /fewer-analyze, /fewer-off, /fewer-on, /fewer-memory and /fewer-claude-md[-on|-off]. Only you run them: Claude is not told about them." % c.agent_dir("FEWER_CLAUDE_DIR")


def check_yes(ctx):
    c = Case(ctx, "yes")
    code, out, asked = c.tty(["install", "claude"], ["y"])
    ok(code == 0, "yes: exit %r\n%s" % (code, out))
    # (install's question alone: the plugin is added with no question)
    ok(asked == 1, "yes: %d questions" % asked)
    ok("fewer? [y/N]" not in out and TENX_ON in out and (c.settings() or {}).get("agent") == "fewer-lean", "yes: fewer on by itself, not asked:\n%s" % out)
    ok(c.calls() == [GET, add_call(c, ctx.bin)] + PLUGIN_CALLS, "yes: calls %r" % c.calls())
    ok(c.server() == {"scope": "user", "command": ctx.bin, "args": ["mcp"], "env": ["FEWER_HOME=" + c.home]}, "yes: the stub read %r" % c.server())
    # (the MCP server and fewer's changes shown before the one question that covers them,
    # as they are)
    shown = "fewer will make these changes in Claude Code:\n\n  1. Register fewer's MCP server for all your projects (user scope):\n       %s\n\n  2. Turn fewer on, 86%% fewer tokens in our tests" % shlex.join([c.stub] + add_call(c, ctx.bin))
    ok(out.startswith(shown) and ("takes all of this back out. " + chats_said(c) + " " + slash_said(c) + " Register fewer and turn it on (the changes above)? [y/N] ") in flat(out), "yes: the change is shown before the question:\n%s" % out)
    commands = os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "commands")
    ok(SLASH_ON in out and os.path.isdir(commands) and sorted(os.listdir(commands)) == SLASH_FILES and all("disable-model-invocation: true" in open(os.path.join(commands, f)).read() for f in SLASH_FILES), "yes: the slash commands written:\n%s" % out)
    # (the CLAUDE.md switch's three, and their old names' three: each runs fixed words, allowed
    # exactly, so nothing typed after its name reaches its ! line: no $ARGUMENTS, no prefix rule)
    run = "FEWER_HOME=%s %s claude-md" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    old = "FEWER_HOME=%s %s subagents claude-md" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    for name, words in (("fewer-claude-md.md", run), ("fewer-claude-md-on.md", run + " on"), ("fewer-claude-md-off.md", run + " off"), ("fewer-subagents-claude-md.md", old), ("fewer-subagents-claude-md-on.md", old + " on"), ("fewer-subagents-claude-md-off.md", old + " off")):
        md = open(os.path.join(commands, name)).read()
        ok(("\nallowed-tools: Bash(%s)\n" % words) in md and ("\n!`%s`\n" % words) in md and "$" not in md and ":*" not in md, "yes: %s's ! line and rule:\n%s" % (name, md))
    ok("Register fewer and turn it on (the changes above)? [y/N] y\nAdded stdio MCP server fewer with command: %s mcp to user config\nFile modified: %s/.claude.json\n" % (ctx.bin, c.stub_dir) in out, "yes: claude's output shown:\n%s" % out)
    ok(("✓ Your Claude Code chats will be saved (sessions = on in %s/config).\n" % c.home) in out, "yes: the chats:\n%s" % out)
    ok(out.endswith(PLUGIN_ON + USE_LINE + "\n" + MAP_NONE), "yes: the use line, then the map's, last:\n%s" % out)
    ok(cfg_rest(c) == CHATS_ON and b"savers.lean = lean:agent," in (c.config() or b""), "yes: config %r" % c.config())
    ok(sorted(os.listdir(c.home)) == ["config", "config.lock"], "yes: the store holds %r" % os.listdir(c.home))
    c.done()


def check_no(ctx):
    for answer in ["n", "no", "", "yess", "ok", None]:
        c = Case(ctx, "no")
        code, out, asked = c.tty(["install", "claude"], [answer, "y"])
        ok(code == 0, "no %r: exit %r" % (answer, code))
        ok(asked == 1, "no %r: %d questions" % (answer, asked))
        ok(out.endswith("Not registered. Nothing was changed.\n"), "no %r:\n%s" % (answer, out))
        ok(c.calls() == [GET], "no %r: calls %r" % (answer, c.calls()))
        ok(c.server() is None and c.config() is None and not os.path.exists(c.home), "no %r: something changed" % answer)
        c.done()
    for answer in ["y", "Y", "yes", "YES", " Yes "]:
        c = Case(ctx, "yes-words")
        code, out, asked = c.tty(["install", "claude"], [answer])
        # (and no question of the plugin: it is added)
        ok(code == 0 and asked == 1 and c.server() is not None and cfg_rest(c) == CHATS_ON, "yes %r: exit %r, %d questions, %r\n%s" % (answer, code, asked, c.config(), out))
        c.done()


def check_dry_run(ctx):
    c = Case(ctx, "dry-run")
    for run in ("tty", "pipe"):
        if run == "tty":
            code, out, asked = c.tty(["install", "claude", "--dry-run"], ["y", "y"])
        else:
            code, out, _ = c.pipe(["install", "claude", "--dry-run"])
            asked = out.count("[y/N] ")
        ok(code == 0 and asked == 0, "dry run (%s): exit %r, %d questions" % (run, code, asked))
        # (it changes the file, or makes it when there is none yet)
        start = "2. Turn fewer on, 86%% fewer tokens in our tests, with the same answers: it %s %s" % ("changes" if os.path.exists(c.settings_file()) else "makes", c.settings_file())
        ok(start in flat(out) and chats_said(c) in flat(out), "dry run (%s), the start: %r" % (run, out[:1500]))
        ok(out.endswith('Dry run: nothing was changed. `fewer install` asks "Register fewer and turn it on (the changes above)? [y/N]" and makes them on a yes; `fewer off` takes fewer back out.\n'), "dry run (%s), the end: %r" % (run, out[-200:]))
        ok(("\n       %s\n" % shlex.join([c.stub] + add_call(c, ctx.bin))) in out, "dry run (%s): the command:\n%s" % (run, out))
        # (the plugin, which the setup is followed by, listed)
        ok((flat(PLUGIN_DRY) + " Dry run: nothing was changed.") in flat(out), "dry run (%s): the plugin:\n%s" % (run, out))
    ok(c.calls() == [GET, PLIST, GET, PLIST], "dry run: calls %r" % c.calls())
    ok(c.server() is None and not os.path.exists(c.home) and not os.path.exists(c.agent_dir("FEWER_CLAUDE_DIR")), "dry run: something changed")
    # uninstall --dry-run
    c.register()
    code, out, asked = c.tty(["uninstall", "claude", "--dry-run"], ["y"])
    ok(code == 0 and asked == 0 and out.endswith("The command:\n  %s mcp remove --scope user fewer\nDry run: nothing was changed.\n" % c.stub), "uninstall dry run:\n%s" % out)
    ok(c.server() is not None and c.calls()[-1] == GET, "uninstall dry run: removed, or calls %r" % c.calls())
    c.done()


def check_already(ctx):
    c = Case(ctx, "already")
    r = c.register()
    ok(r.returncode == 0, "already: the stub did not register: %r" % r.stderr)
    for run in ("tty", "pipe --yes"):
        n = len(c.calls())
        if run == "tty":
            # (registered by hand, fewer never on: its changes shown and asked about)
            code, out, asked = c.tty(["install", "claude"], ["y"])
            ok(code == 0 and asked == 1 and "Turn fewer on (the changes above)? [y/N] y\n" in out and TENX_ON in out and (c.settings() or {}).get("agent") == "fewer-lean", "already (%s): exit %r, %d questions\n%s" % (run, code, asked, out))
        else:
            code, out, _ = c.pipe(["install", "claude", "--yes"])
            ok(code == 0 and "[y/N]" not in out and out.endswith("fewer is on already in %s.\n%s%s" % (c.settings_file(), SLASH_ON, MAP_NONE)), "already (%s): exit %r\n%s" % (run, code, out))
        if run == "tty":
            ok(out.startswith("Claude Code has an MCP server named fewer already (claude mcp get fewer):\nfewer:\n  Scope: user config\n"), "already (%s):\n%s" % (run, out))
            ok("  Command: /elsewhere/fewer\n" in out and ("\nIt runs another fewer than this one (%s). To register this one: fewer uninstall, then fewer install.\n" % ctx.bin) in out, "already (%s):\n%s" % (run, out))
        else:
            # (fewer on since the first run: Claude Code shows and adds no MCP server, as Claude
            # Code 2.1.287 does, so an update leaves the registration as it is)
            ok(out.startswith("fewer's MCP server is left as it is: fewer keeps it off (Claude runs fewer's commands instead), and Claude Code neither shows nor adds it then (fewer off shows it again).\n"), "already (%s), fewer on:\n%s" % (run, out))
        ok(c.calls()[n:] == [GET], "already (%s): calls %r" % (run, c.calls()[n:]))
    # (the store's config holds only when the token savers went on: tokens reports before and after
    # it; and, 1.2.16, the smaller start's tools as decided, written first; and, 1.3, the record
    # that the default of claude_md came to it, savers.md_news, last; and, 1.3, decided with the
    # smaller start's tools, the ones Fewer's plugin may send by name only, savers.defer)
    ok(c.server()["command"] == "/elsewhere/fewer" and re.fullmatch(rb"savers\.tools = (?:none|[A-Za-z]+(?:, [A-Za-z]+)*)\nsavers\.defer = (?:none|Agent|Workflow|Agent, Workflow)\nsavers\.on = \d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\n(savers\.off = \n)?(savers\.made = settings\.json\n)?(savers\.made_agents = agents\n)?savers\.start = (?:skill:[^,\n]+(?:,skill:[^,\n]+)*)?\nsavers\.lean = lean:agent(,lean:(?:[a-zA-Z_:-]+|allow:Bash\([^()\n]+\)))+\n(savers\.md_news = 1\.3\n)?", c.config() or b"") is not None, "already: something else changed: %r" % c.config())
    c.done()


def check_missing(ctx):
    c = Case(ctx, "missing")
    for d in SYSTEM_PATH.split(":"):
        if os.path.exists(os.path.join(d, "claude")):
            sys.exit("refusing to run: %s/claude exists, and the checks would find it" % d)
    noexec = os.path.join(c.base, "claude-noexec")
    open(noexec, "w").write("#!/bin/sh\n")
    os.chmod(noexec, 0o644)
    cases = [
        ("FEWER_CLAUDE_BIN missing", c.env(FEWER_CLAUDE_BIN=os.path.join(c.base, "nowhere", "claude")), "FEWER_CLAUDE_BIN=%s is not a program" % os.path.join(c.base, "nowhere", "claude"), os.path.join(c.base, "nowhere", "claude")),
        ("FEWER_CLAUDE_BIN not runnable", c.env(FEWER_CLAUDE_BIN=noexec), "FEWER_CLAUDE_BIN=%s is not a program" % noexec, noexec),
        ("FEWER_CLAUDE_BIN a name not on PATH", c.env(FEWER_CLAUDE_BIN="claude"), "FEWER_CLAUDE_BIN=claude was not found on PATH", "claude"),
    ]
    for name, env, why, shown in cases:
        for run in ("tty", "pipe"):
            if run == "tty":
                code, out, asked = c.tty(["install", "claude"], ["y", "y"], env=env)
            else:
                code, out, _ = c.pipe(["install", "claude"], env=env)
                asked = 0
            # (nothing installed: exit 1)
            want = "%s. When Claude Code is installed, run fewer install again (or, for fewer's MCP server alone: the command below).\n  %s\n" % (why, shlex.join([shown] + add_call(c, ctx.bin)))
            ok(code == 1 and asked == 0 and out == want, "missing, %s (%s): exit %r\n%r\nwanted\n%r" % (name, run, code, out, want))
        code, out, _ = c.pipe(["uninstall", "claude"], env=env)
        # (Claude Code not found, nothing of fewer in its settings: exit 3, nothing of fewer runs)
        ok(code == 3 and out == "%s, so fewer's MCP server cannot be taken out of Claude Code now. When Claude Code is there, run:\n  %s mcp remove --scope user fewer\n" % (why, shlex.quote(shown)), "missing, %s: uninstall %r\n%s" % (name, code, out))
    ok(c.calls() == [], "missing: the stub was run: %r" % c.calls())
    c.done()


def check_claude_bin_required(ctx):
    # in development, claude is run only from FEWER_CLAUDE_BIN; without it install, its dry run and
    # uninstall exit 2 and say how to set it, even with a claude (the stub) on PATH
    c = Case(ctx, "claude-bin-required")
    path = c.stub_dir + ":" + SYSTEM_PATH
    for args in (["install", "claude"], ["install", "claude", "--dry-run"], ["install", "claude", "--yes"], ["uninstall", "claude", "--yes"]):
        for run in ("tty", "pipe"):
            env = c.env(FEWER_CLAUDE_BIN=None, PATH=path)
            if run == "tty":
                code, out, asked = c.tty(args, ["y", "y"], env=env)
                err = out
            else:
                code, out, err = c.pipe(args, env=env)
                asked = 0
            ok(code == 2 and asked == 0, "FEWER_CLAUDE_BIN not set, %r (%s): exit %r, %d questions" % (args, run, code, asked))
            ok(("fewer %s: FEWER_CLAUDE_BIN is not set. In development (FEWER_DEV), fewer runs Claude Code's `claude` only from FEWER_CLAUDE_BIN, never from PATH by itself. Set it to the claude program and run this again, for example:\n  FEWER_CLAUDE_BIN=\"$(command -v claude)\" fewer %s\n" % (args[0], args[0])) in err, "FEWER_CLAUDE_BIN not set, %r (%s):\n%s" % (args, run, err))
            if run == "pipe":
                ok(out == "", "FEWER_CLAUDE_BIN not set, %r: nothing on stdout: %r" % (args, out))
    ok(c.calls() == [] and not os.path.exists(c.home), "FEWER_CLAUDE_BIN not set: the stub was run %r, or the store made" % c.calls())
    c.done()


def vscode_platform():
    """This machine as VS Code names the platform of an extension's build (darwin-arm64, linux-x64)."""
    u = os.uname()
    return "%s-%s" % ({"Darwin": "darwin"}.get(u.sysname, u.sysname.lower()), {"x86_64": "x64", "aarch64": "arm64"}.get(u.machine, u.machine))


def check_editor_claude(ctx):
    # Claude Code's VS Code extension alone, which keeps its claude off PATH: outside development
    # (FEWER_DEV removed, so FEWER_OPEN_BIN is a program in WORK, never run), FEWER_CLAUDE_BIN not
    # set, PATH /usr/bin:/bin, and the stub as the claude of a made-up VS Code extension in HOME
    c = Case(ctx, "editor-claude")
    home = os.path.join(c.base, "editor-home")
    ext = os.path.join(home, ".vscode", "extensions")
    claude = os.path.join(ext, "anthropic.claude-code-2.1.333-%s" % vscode_platform(), "resources", "native-binary", "claude")
    # (an older version that runs, and a newer one that does not: passed over)
    for version, mode in (("2.1.333", 0o755), ("2.1.300", 0o755), ("2.1.400", 0o644)):
        p = os.path.join(ext, "anthropic.claude-code-%s-%s" % (version, vscode_platform()), "resources", "native-binary", "claude")
        os.makedirs(os.path.dirname(p))
        shutil.copyfile(STUB, p)
        os.chmod(p, mode)
    no_open = os.path.join(c.base, "no-open")
    open(no_open, "w").write("#!/bin/sh\nexit 1\n")
    os.chmod(no_open, 0o755)
    env = c.env(HOME=home, FEWER_CLAUDE_BIN=None, FEWER_DEV=None, FEWER_OPEN_BIN=no_open)
    bin_dir = os.path.dirname(claude)
    code, out, asked = c.tty(["install", "claude"], ["y"], env=env)
    said = "Claude Code's `claude` is not on PATH, so fewer uses the one that comes with the Claude Code extension in VS Code: ~/%s" % os.path.relpath(claude, home)
    # (install's question and the plugin's)
    ok(code == 0 and asked == 1 and flat(out).startswith(said + " fewer will make these changes in Claude Code:") and out.count("is not on PATH") == 1, "editor's claude: found, said once, first: exit %r, %d questions\n%s" % (code, asked, out))
    ok(("\n       %s\n" % shlex.join([claude] + add_call(c, ctx.bin))) in out and out.endswith(USE_LINE + "\n" + MAP_NONE), "editor's claude: the command names it by its path, and install finishes:\n%s" % out)
    ok(calls_in(bin_dir) == [GET, add_call(c, ctx.bin)] + PLUGIN_CALLS and os.path.exists(os.path.join(bin_dir, "server-fewer")), "editor's claude: registered with it: calls %r" % calls_in(bin_dir))
    ok(not any(calls_in(os.path.join(ext, "anthropic.claude-code-%s-%s" % (v, vscode_platform()), "resources", "native-binary")) for v in ("2.1.300", "2.1.400")), "editor's claude: another version was run")
    code, out, err = c.pipe(["uninstall", "claude", "--yes"], env=env)
    ok(code == 0 and ("The command:\n  %s mcp remove --scope user fewer\n" % shlex.quote(claude)) in out and "is not on PATH" not in out and not os.path.exists(os.path.join(bin_dir, "server-fewer")), "editor's claude: uninstall with it: %r\n%s%s" % (code, out, err))
    # a claude on PATH as well: that one, as before, and nothing said of the editor's
    n = len(calls_in(bin_dir))
    code, out, err = c.pipe(["install", "claude", "--yes"], env=c.env(HOME=home, FEWER_CLAUDE_BIN=None, FEWER_DEV=None, FEWER_OPEN_BIN=no_open, PATH=c.stub_dir + ":" + SYSTEM_PATH))
    ok(code == 0 and "is not on PATH" not in out and ("\n       %s\n" % shlex.join(["claude"] + add_call(c, ctx.bin))) in out and c.calls() == [GET, add_call(c, ctx.bin)] + PLUGIN_CALLS and len(calls_in(bin_dir)) == n, "editor's claude: a claude on PATH comes first: %r %r\n%s%s" % (code, c.calls(), out, err))
    ok(os.listdir(home) == [".vscode"], "editor's claude: the program wrote into HOME: %r" % os.listdir(home))
    c.done()


def check_not_terminal(ctx):
    c = Case(ctx, "not-terminal")
    for name, stdin in [("/dev/null", None), ("a pipe holding yes", b"y\ny\n")]:
        code, out, err = c.pipe(["install", "claude"], stdin=stdin)
        ok(code == 1, "not a terminal (%s): exit %r" % (name, code))
        ok(err == 'fewer install: not registered: stdin is not a terminal, so no one can answer "Register fewer and turn it on (the changes above)? [y/N]". Run it in a terminal, add --yes, or run the command above yourself (fewer\'s MCP server alone).\n', "not a terminal (%s): %r" % (name, err))
        ok(("\n       %s\n" % shlex.join([c.stub] + add_call(c, ctx.bin))) in out, "not a terminal (%s):\n%s" % (name, out))
    ok(c.calls() == [GET, GET] and c.server() is None and not os.path.exists(c.home), "not a terminal: something changed: %r" % c.calls())
    # --yes: registered without the question, the chats saved under it
    code, out, err = c.pipe(["install", "claude", "--yes"], stdin=b"y\ny\n")
    ok(code == 0 and err == "", "--yes: exit %r %r" % (code, err))
    ok(c.calls()[2:] == [GET, add_call(c, ctx.bin)] + PLUGIN_CALLS, "--yes: calls %r" % c.calls())
    ok("[y/N]" not in out and ("✓ Your Claude Code chats will be saved (sessions = on in %s/config).\n" % c.home) in out, "--yes:\n%s" % out)
    # (Fewer's plugin not added: how to add it in a chat)
    ok(out.endswith(TENX_ON + SLASH_ON + PLUGIN_ON + USE_LINE + "\n" + MAP_NONE) and (c.settings() or {}).get("agent") == "fewer-lean", "--yes, fewer on by itself:\n%s" % out)
    ok(cfg_rest(c) == CHATS_ON, "--yes: config %r" % c.config())
    # --yes in a terminal: no question at all
    c2 = Case(ctx, "yes-in-terminal")
    code, out, asked = c2.tty(["install", "claude", "--yes"], ["n"])
    ok(code == 0 and asked == 0 and ("✓ Your Claude Code chats will be saved (sessions = on in %s/config).\n" % c2.home) in out, "--yes in a terminal: %r %d\n%s" % (code, asked, out))
    ok(c2.server() is not None and cfg_rest(c2) == CHATS_ON, "--yes in a terminal: state")
    c.done()
    c2.done()


def check_exact_args(ctx):
    # paths with a space and a quote: the arguments arrive exactly; the printed line reads
    # back to the same arguments in sh
    c = Case(ctx, "exact", home_name="my store's home")
    code, out, asked = c.tty(["install", "claude"], ["y"])
    ok(code == 0 and asked == 1, "exact: exit %r, %d questions\n%s" % (code, asked, out))
    want = add_call(c, ctx.bin)
    ok(c.calls() == [GET, want] + PLUGIN_CALLS, "exact: calls %r" % c.calls())
    ok(c.server() == {"scope": "user", "command": ctx.bin, "args": ["mcp"], "env": ["FEWER_HOME=" + c.home]}, "exact: the stub read %r" % c.server())
    line = [l for l in out.split("\n") if l.startswith("  ") and " mcp add " in l]
    ok(len(line) == 1, "exact: the command line shown:\n%s" % out)
    if line:
        # sh itself reads the printed line: `set -- LINE`, then each argument it got
        script = "set -- %s; for a in \"$@\"; do printf '%%s\\0' \"$a\"; done" % line[0].strip()
        argv = subprocess.run(["/bin/sh", "-c", script], stdout=subprocess.PIPE, env={"PATH": SYSTEM_PATH}).stdout.split(b"\0")[:-1]
        ok([a.decode("utf-8", "surrogateescape") for a in argv] == [c.stub] + want, "exact: the shown line reads back as %r" % argv)
        ok("'FEWER_HOME=%s'" % c.home.replace("'", "'\\''") in line[0], "exact: quoting %r" % line[0])
    # -e before the name: the stub, as claude, takes fewer as a variable
    r = c.register(["mcp", "add", "--scope", "user", "-e", "FEWER_HOME=/x", "fewer", "--", "/abs/fewer", "mcp"])
    ok(r.returncode == 1 and b"Invalid environment variable format: fewer, environment variables should be added as: -e KEY1=value1 -e KEY2=value2" in r.stderr, "-e before the name: %r %r" % (r.returncode, r.stderr))
    c.done()


def check_sessions_config(ctx):
    # Claude Code's chats, saved under install's one yes: the store's config after it (its other
    # lines kept as written, its mode too), and what install said
    cases = [
        # (config before, its mode, answers, config after)
        (b"# my settings\ndna = off\npause = /w/secret folder\nsecret = ACME_ alnum 20\n", 0o600, ["y"], b"# my settings\ndna = off\npause = /w/secret folder\nsecret = ACME_ alnum 20\n" + CHATS_ON),
        (b"sessions = off\r\ndna = on", None, ["yes"], b"sessions = on\r\ndna = on\n" + OTHERS_OFF),
        (b"sessions = on\nsessions.claude = off\n", None, ["Y"], b"sessions = on\nsessions.claude = on\n" + OTHERS_OFF),
        (b"sessions.codex = on\n", None, ["y"], b"sessions.codex = on\nsessions = on\nsessions.aider = off\nsessions.cline = off\nsessions.cursor = off\n"),
        (b"sessions = off\n", None, ["n"], b"sessions = off\n"),
        (b"sessions = on\n", None, ["y"], b"sessions = on\n"),
    ]
    for before, mode, answers, after in cases:
        c = Case(ctx, "sessions")
        c.put_config(before, mode)
        code, out, asked = c.tty(["install", "claude"], answers)
        # (after a yes and the setup, the plugin's question too)
        ok(code == 0 and asked == 1, "chats %r %r: exit %r, %d questions\n%s" % (before, answers, code, asked, out))
        ok(same_rest(c, after), "chats %r %r: config %r" % (before, answers, c.config()))
        if mode is not None:
            m = stat.S_IMODE(os.stat(os.path.join(c.home, "config")).st_mode)
            ok(m == mode, "chats: mode %o" % m)
        if before == b"sessions = on\n":
            ok(("3. Your Claude Code chats: saved already (sessions = on in %s/config)." % c.home) in flat(out), "chats saved already:\n%s" % out)
        elif answers == ["n"]:
            ok(chats_said(c) in flat(out) and "will be saved" not in out, "chats, a no: said, not saved:\n%s" % out)
        else:
            ok(chats_said(c) in flat(out) and ("✓ Your Claude Code chats will be saved (sessions = on in %s/config).\n" % c.home) in out, "chats:\n%s" % out)
        ok(c.server() is not None or answers == ["n"], "chats: not registered")
        c.done()
    # Claude Code's folder not known: said, nothing saved (and no fewer settings, which is written there)
    c = Case(ctx, "sessions-none")
    env = c.env(FEWER_CLAUDE_DIR=None)
    code, out, asked = c.tty(["install", "claude"], ["y"], env=env)
    ok(code == 0 and asked == 1 and "Your Claude Code chats: not saved, as Claude Code's folder is not known (FEWER_CLAUDE_DIR)." in flat(out) and cfg_rest(c) is None, "chats, no folder: exit %r, %d questions, %r\n%s" % (code, asked, c.config(), out))
    c.done()


def check_helper_window(ctx):
    # (1.3) `helper_window = N` in the store's config, off unless set: install (through its one
    # question, in a terminal) writes fewer-flow's file (a Workflow script's agents' own type) with
    # `autoCompactWindow: N`, the last of its front matter, and the rules naming it; fewer-worker's
    # file never gets the line; with no line, a value it does not take or `helper_window = off`, no
    # fewer-flow and the files as without the switch; a refused value is said once, in install's
    # list of changes; `fewer off` takes the files out
    worker = lambda c: open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-worker.md")).read()
    others = lambda c: [open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", n)).read() for n in ("fewer-lean.md", "fewer-lean-workflow.md")]
    flow_path = lambda c: os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-flow.md")
    flow = lambda c: open(flow_path(c)).read() if os.path.exists(flow_path(c)) else None
    texts = dict()
    for name, line in (("plain", b""), ("set", b"helper_window = 100000\n"), ("refused", b"helper_window = 99999\n"), ("off", b"helper_window = off\n")):
        c = Case(ctx, "window-" + name)
        c.put_config(b"dna = off\n" + line)
        code, out, asked = c.tty(["install", "claude"], ["y"])
        ok(code == 0 and asked == 1 and TENX_ON in out, "helper_window %s: exit %r, %d questions\n%s" % (name, code, asked, out))
        texts[name] = (worker(c), others(c), flow(c))
        note = "`helper_window = 99999` is not a whole number of tokens of 100000 or more, so a Workflow script's agents get no compaction point (autoCompactWindow) of their own."
        ok(flat(out).count(note) == (1 if name == "refused" else 0), "helper_window %s: the note said %d times:\n%s" % (name, flat(out).count(note), out))
        if name == "set":
            code, out, err = c.pipe(["off"])
            ok(code == 0 and not os.path.exists(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-worker.md")) and not os.path.exists(flow_path(c)), "helper_window: fewer off takes the files out: %r %r" % (code, err))
        c.done()
    plain = texts["plain"]
    ok("autoCompactWindow" not in plain[0] and plain[2] is None and "agentType: 'fewer-worker' for every" in plain[1][0] and "fewer-flow" not in "".join(plain[1])
       and texts["refused"] == plain and texts["off"] == plain, "helper_window: no line, a refused value or off: no fewer-flow, the files as without the switch:\n%s" % plain[0][:400])
    with_line, flow_set = texts["set"][0], texts["set"][2] or ""
    ok(with_line == plain[0] and texts["set"][1] == [t.replace("agentType: 'fewer-worker'", "agentType: 'fewer-flow'") for t in plain[1]] and "agentType: 'fewer-flow' for every" in texts["set"][1][0],
       "helper_window: the worker's file as without it, the rules naming fewer-flow:\n%s" % with_line[:400])
    ok(flow_set.startswith("---\nname: fewer-flow\ndescription: fewer: one job of a Workflow script\ntools: Bash, Read, Edit, Write\nautoCompactWindow: 100000\n---\n") and "whatever you need word for word" in flow_set
       and flow_set.split("\n---\n", 1)[1].startswith(plain[0].split("\n---\n", 1)[1].rstrip("\n")), "helper_window: fewer-flow's file at the person's number, the worker's rules and one more:\n%s" % flow_set[:400])


def check_uninstall(ctx):
    c = Case(ctx, "uninstall")
    # not registered
    code, out, asked = c.tty(["uninstall", "claude"], ["y"])
    ok(code == 0 and asked == 0 and out == "Claude Code has no MCP server named fewer and no fewer settings: nothing to remove.\n", "uninstall, not registered: %r\n%s" % (code, out))
    # (no to the plugin: check_plugin takes it back)
    # (without the plugin: check_plugin takes it back)
    code, out, asked = c.tty(["install", "claude", "--no-plugin"], ["y"])
    ok(code == 0 and c.server() is not None, "uninstall: install first")
    # no, then not a terminal: kept
    n = len(c.calls())
    code, out, asked = c.tty(["uninstall", "claude"], ["n"])
    # (fewer came on with install: its settings are listed too, under the same yes)
    # (a no: exit 1, so that a script keeps the programs Claude Code runs)
    ok(code == 1 and asked == 1 and ("Claude Code, user scope: remove the MCP server fewer once fewer is out (Claude Code shows no MCP server while it is on)\nThe command:\n  %s mcp remove --scope user fewer\nClaude Code's settings (" % c.stub) in out and (out.endswith("; a copy of the file is kept next to it.\nRemove it? [y/N] n\nNot removed. Nothing was changed.\n") or out.endswith("; the file goes, as fewer made it and nothing else is in it.\nRemove it? [y/N] n\nNot removed. Nothing was changed.\n")), "uninstall no:\n%s" % out)
    code, out, err = c.pipe(["uninstall", "claude"])
    ok(code == 1 and "not removed: stdin is not a terminal" in err, "uninstall, not a terminal: %r %r" % (code, err))
    ok(c.server() is not None and c.calls()[n:] == [GET, GET], "uninstall: kept, calls %r" % c.calls()[n:])
    # yes: removed; the store and its config stay
    code, out, asked = c.tty(["uninstall", "claude"], ["y", "n"])
    ok(code == 0 and asked == 2, "uninstall yes: %r %d" % (code, asked))
    # (fewer out first, then the server Claude Code shows again is removed)
    # (and, once fewer is out, that a chat begun with it keeps its rules: start new chats)
    ok("Remove it? [y/N] y\nfewer is out of " in out and out.index("fewer is out of ") < out.index("\nRemoved MCP server fewer from user config\n") and "\nRemoved from Claude Code.\n" in out and ("Removed from Claude Code. %s Also delete what fewer saved in " % GONE_CHATS) in flat(out) and flat(out).count(GONE_CHATS) == 1 and "? [y/N] n\nKept what fewer saved, in " in out, "uninstall yes:\n%s" % out)
    ok(c.calls()[n + 2:] == [GET, GET, REMOVE] and c.server() is None, "uninstall yes: calls %r" % c.calls()[n + 2:])
    ok(cfg_rest(c) == CHATS_ON and b"savers.lean = \n" in (c.config() or b""), "uninstall: config %r" % c.config())
    # installed again: asked again, the sessions question skipped (saved already), fewer on again;
    # the plugin's question too (an install after an uninstall is a first install)
    code, out, asked = c.tty(["install", "claude"], ["y"])
    # (uninstall forgot the no: the plugin is added this time)
    ok(code == 0 and asked == 1 and PLUGIN_ON in out and c.server() is not None and (c.settings() or {}).get("agent") == "fewer-lean", "install again: %r %d\n%s" % (code, asked, out))
    # a failing remove: the command to run by hand
    open(os.path.join(c.stub_dir, "fail-remove"), "w").close()
    code, out, err = c.pipe(["uninstall", "claude", "--yes"])
    ok(code == 1 and err.endswith("fewer uninstall: claude mcp remove failed (exit status 1). To remove fewer's MCP server yourself, run:\n  %s mcp remove --scope user fewer\n" % c.stub), "uninstall fails: %r\n%s" % (code, err))
    ok(c.server() is not None, "uninstall fails: removed")
    c.done()


def kept_copies(c):
    """The copies of settings.json that fewer kept in a case's made-up Claude Code folder: name,
    bytes."""
    d = c.agent_dir("FEWER_CLAUDE_DIR")
    return dict((n, open(os.path.join(d, n), "rb").read()) for n in os.listdir(d) if n.startswith("settings.json.before-fewer-"))


def check_savers(ctx):
    # yes to both questions: fewer written in the made-up Claude Code folder by itself
    c = Case(ctx, "savers")
    code, out, asked = c.tty(["install", "claude"], ["y"])
    ok(code == 0 and asked == 1, "savers: exit %r, %d questions\n%s" % (code, asked, out))
    cfg = c.settings()
    hooks = (cfg or {}).get("hooks", {})
    # (the store named in the command: Claude Code runs hooks with its own environment, which
    # has no FEWER_HOME)
    post = "FEWER_HOME=%s %s hook post-bash" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    start = "FEWER_HOME=%s %s hook start" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    precompact = "FEWER_HOME=%s %s hook precompact" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    ahead = "FEWER_HOME=%s %s hook ahead" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    end = "FEWER_HOME=%s %s hook end" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    more = [{"hooks": [{"type": "command", "command": "FEWER_HOME=%s %s hook ahead-%d" % (shlex.quote(c.home), shlex.quote(ctx.bin), k)}]} for k in (2, 3, 4, 5)]
    sub = "FEWER_HOME=%s %s hook subagent-start" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    size = "FEWER_HOME=%s %s hook agent-size" % (shlex.quote(c.home), shlex.quote(ctx.bin))
    # (the read-ahead hook with its time, Claude Code's own 30 seconds being too short for it; the
    # others with Claude Code's own; SessionEnd, 1.2.8: which chat a /clear ended, for the handoff;
    # read-ahead's next parts: a long file a message names given whole, each its own 10,000
    # characters in Claude Code; 1.2.15: SubagentStart, fewer's lines for helpers of Claude Code's
    # own kinds, and a second PostToolUse entry, every tool's, for a helper's handoff)
    ok(cfg == {"hooks": {"PostToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": post}]}, {"matcher": "Bash|Read|Edit|MultiEdit|Write|Grep|Glob|NotebookEdit", "hooks": [{"type": "command", "command": size}]}, {"matcher": "Agent", "hooks": [{"type": "command", "command": size.replace("agent-size", "agent-done")}]}], "SessionStart": [{"hooks": [{"type": "command", "command": start}]}], "PreCompact": [{"hooks": [{"type": "command", "command": precompact}]}],
                         "UserPromptSubmit": [{"hooks": [{"type": "command", "command": ahead, "timeout": AHEAD_SECS}]}] + more, "SessionEnd": [{"hooks": [{"type": "command", "command": end}]}],
                         "SubagentStart": [{"hooks": [{"type": "command", "command": sub}]}],
                         # (1.2.16: fewer's recipe added to a helper's job before it starts)
                         "PreToolUse": [{"matcher": "Agent", "hooks": [{"type": "command", "command": sub.replace("subagent-start", "agent-job"), "timeout": AHEAD_SECS}]}]},
               # (Claude Code's own switches stay the user's: no workflows, Artifact or
               # session-title switch, 1.2.0; no autoCompactWindow, 1.2.1)
               "env": {"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT": "0", "CLAUDE_CODE_TOTAL_TOKENS_REMINDER": "off", "FEWER_HOME": c.home},
               "agent": "fewer-lean", "deniedMcpServers": [{"serverName": "fewer"}],
               **({"permissions": {"allow": read_rules(shlex.quote(ctx.bin))}} if read_rules(shlex.quote(ctx.bin)) else {})}, "savers: settings %r" % cfg)
    ok(stat.S_IMODE(os.stat(c.settings_file()).st_mode) == 0o600 and sorted(os.listdir(c.agent_dir("FEWER_CLAUDE_DIR"))) == ["agents", "commands", "settings.json"], "savers: a new file, mode 600, the agent's folder and the slash commands' folder")
    lean = open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-lean.md")).read()
    ok(lean.startswith("---\nname: fewer-lean\n") and ("`%s changes [REV]`" % shlex.quote(ctx.bin)) in lean and ("`%s test [the runner's own test names]`" % shlex.quote(ctx.bin)) in lean and "ending in ` 2>&1 || true` in Bash" in lean and "its tools, as usual (ToolSearch loads them)" in lean and "mcp list" not in lean
       and ("\ndisallowedTools: mcp__fewer, %s\n" % FRESH_TOOLS) in lean and "\ntools:" not in lean.split("\n---\n")[0] and "agentType: 'fewer-worker' for every" in lean and "Change files only with Edit and Write" in lean
       # (the split rule, 1.3: one sentence, once, between the agents' types and the handoff)
       and lean.count("agent() with no schema). When helpers do a job: one helper unless the user says how many or its files do not fit in one (each costs a start and a report). A helper's result that starts with HANDOFF: is not the answer:") == 1
       and lean.count("When helpers do a job") == 1, "savers: the lean agent's file: %r" % lean[:200])
    # (1.2.16, the smaller start: a made-up Claude Code folder with no chats, so the three tools
    # are left out and Workflow kept; the rule names them and the command that brings them back;
    # `fewer tools all` brings them back at once, `fewer tools lean` leaves them out again, and
    # `fewer tools` says which; Claude Code's settings.json stays as it is)
    ok(("`%s tools all` brings them back in a new chat." % shlex.quote(ctx.bin)) in lean and ("savers.tools = %s\n" % FRESH_TOOLS).encode() in (c.config() or b""), "savers: the tools left out: %r" % c.config())
    # (1.3: the tools Fewer's plugin may send by name only with `defer_tools = on`, decided with
    # them: no chats, so both)
    ok(b"\nsavers.defer = Agent, Workflow\n" in (c.config() or b""), "savers: the tools that may go by name only: %r" % c.config())
    before = open(c.settings_file(), "rb").read()
    t_code, t_out, t_err = c.pipe(["tools", "all"])
    lean_all = open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-lean.md")).read()
    ok(t_code == 0 and t_out.startswith("✓ fewer leaves none of Claude Code's tools out") and "\ndisallowedTools: mcp__fewer\n" in lean_all and "Left out of this chat" not in lean_all and b"\ntools = all\n" in b"\n" + (c.config() or b""), "fewer tools all: %r %r %r" % (t_code, t_out, t_err))
    t_code, t_out, t_err = c.pipe(["tools"])
    ok(t_code == 0 and "fewer leaves none of Claude Code's tools out of Claude's start (tools = all in" in flat(t_out), "fewer tools, all: %r %r" % (t_code, t_out))
    t_code, t_out, t_err = c.pipe(["tools", "lean"])
    ok(t_code == 0 and open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-lean.md")).read() == lean and ("fewer leaves %s and DesignSync out of Claude's start from the next new chat" % FRESH_TOOLS.rsplit(", DesignSync", 1)[0]) in flat(t_out), "fewer tools lean: %r %r %r" % (t_code, t_out, t_err))
    t_code, t_out, t_err = c.pipe(["tools", "maybe"])
    ok(t_code == 2 and t_err.startswith("fewer tools: unknown arguments 'maybe'\nusage: fewer tools [all|lean]\n") and open(c.settings_file(), "rb").read() == before, "fewer tools maybe: %r %r" % (t_code, t_err))
    wf = open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-lean-workflow.md")).read()
    ok(wf.startswith("---\nname: fewer-lean-workflow\n") and "tools: Bash, Read, Edit, Write, Workflow, Skill\n" in wf and "agentType: 'fewer-worker'" in wf, "savers: the workflow agent's file: %r" % wf[:200])
    wk = open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", "fewer-worker.md")).read()
    ok(wk.startswith("---\nname: fewer-worker\n") and "tools: Bash, Read, Edit, Write\n" in wk and ("`%s changes [REV]`" % shlex.quote(ctx.bin)) in wk and "mcp list" not in wk, "savers: the worker's file: %r" % wk[:200])
    ok((TENX_ON + SLASH_ON) in out and out.endswith(PLUGIN_ON + USE_LINE + "\n" + MAP_NONE), "savers: what was done:\n%s" % out)
    # the hook commands, run as Claude Code runs them: sh -c, the event on stdin, in the project,
    # with no FEWER_HOME or FEWER_PROJECT in the environment
    proj = os.path.join(c.base, "proj")
    os.makedirs(proj)
    with open(os.path.join(c.home, "config"), "a") as f:
        f.write("dna = off\n")
    lines = ["test t%03d ... ok" % i for i in range(200)] + ["test t200 ... FAILED", "test result: FAILED. 200 passed; 1 failed"]
    event = {"session_id": "s", "transcript_path": "/dev/null", "cwd": proj, "hook_event_name": "PostToolUse", "tool_name": "Bash",
             "tool_input": {"command": "cargo test"}, "tool_response": {"stdout": "\n".join(lines) + "\n", "stderr": "", "interrupted": False, "isImage": False}}
    env = safe_env.without(dict(c.env(), FEWER_TEST_NO_PACK="1"), "FEWER_HOME", "FEWER_PROJECT")
    r = subprocess.run(["/bin/sh", "-c", post], input=json.dumps(event).encode(), cwd=proj, env=env, capture_output=True, timeout=60)
    try:
        view = json.loads(r.stdout)["hookSpecificOutput"]["updatedToolOutput"]["stdout"]
    except (ValueError, KeyError, TypeError):
        view = ""
    ok(r.returncode == 0 and view.startswith("cargo test: done; 202 lines saved as r1\n") and "test t200 ... FAILED" in view, "savers: the PostToolUse hook as written: %r %r %r" % (r.returncode, r.stdout[:300], r.stderr[:300]))
    r = subprocess.run(["/bin/sh", "-c", start], input=json.dumps({"session_id": "s2", "cwd": proj, "hook_event_name": "SessionStart", "source": "compact"}).encode(), cwd=proj, env=env, capture_output=True, timeout=60)
    try:
        card = json.loads(r.stdout)["hookSpecificOutput"]["additionalContext"]
    except (ValueError, KeyError, TypeError):
        card = ""
    ok(r.returncode == 0 and "cargo test" in card, "savers: the SessionStart hook as written: %r %r" % (r.stdout[:300], r.stderr[:300]))
    # installed again: on already, except two made-up skills now there, listed by name only (not
    # asked)
    for name, desc in (("verify", "Use when coding: run the checks."), ("ship", "Ship it.")):
        p = os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "skills", name, "SKILL.md")
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, "w").write("---\nname: %s\ndescription: %s\n---\nbody\n" % (name, desc))
    code, out, asked = c.tty(["install", "claude"], ["y"])
    ok(code == 0 and asked == 0 and "2 skills listed by name only (each still works)" in flat(out), "savers again: %r %d\n%s" % (code, asked, out))
    cfg = c.settings() or {}
    ok(cfg.get("skillOverrides") == {"ship": "name-only", "verify": "name-only"} and "enableArtifact" not in cfg and cfg.get("agent") == "fewer-lean", "the smaller start: %r" % cfg)
    # uninstall: the server and the savers under one yes; the settings.json that fewer made is
    # taken away, not left as {}; the copy of the second install's change stays
    code, out, asked = c.tty(["uninstall", "claude"], ["y", "n"])
    ok(code == 0 and asked == 2 and c.server() is None and c.settings() is None, "savers uninstall: %r %d %r\n%s" % (code, asked, c.settings(), out))
    ok("take out fewer (PostToolUse hook removed, SessionStart hook removed, PreCompact hook removed, UserPromptSubmit hook removed, SessionEnd hook removed, UserPromptSubmit hook removed, UserPromptSubmit hook removed, UserPromptSubmit hook removed, UserPromptSubmit hook removed, SubagentStart hook removed, PostToolUse hook removed, PostToolUse hook removed, PreToolUse hook removed, 2 skills listed in full again, agent removed" in out and not any(os.path.exists(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "agents", f)) for f in ("fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md")), "savers uninstall: shown:\n%s" % out)
    copies = [n for n in os.listdir(c.agent_dir("FEWER_CLAUDE_DIR")) if n.startswith("settings.json.before-fewer-")]
    ok(len(copies) == 1, "savers uninstall: copies %r" % copies)
    c.done()

    # the developer's own settings: kept exactly, numbers as written, the file's mode kept
    c = Case(ctx, "savers-theirs")
    os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
    theirs = '{\n  "model": "opus",\n  "cleanupPeriodDays": 30.0,\n  "statusLine": {"type": "command", "command": "echo \u00e9t\u00e9"},\n  "env": {"A": "1"},\n  "hooks": {"PostToolUse": [{"matcher": "Edit", "hooks": [{"type": "command", "command": "fmt"}]}]}\n}\n'
    with open(c.settings_file(), "w") as f:
        f.write(theirs)
    os.chmod(c.settings_file(), 0o644)
    code, out, asked = c.tty(["install", "claude"], ["y", "n", "y"])
    now = open(c.settings_file(), encoding="utf-8").read()
    ok(code == 0 and '"cleanupPeriodDays": 30.0' in now and stat.S_IMODE(os.stat(c.settings_file()).st_mode) == 0o644, "savers theirs: %r\n%s" % (code, now))
    cfg = json.loads(now)
    ok(cfg["model"] == "opus" and cfg["env"].get("A") == "1" and cfg["statusLine"]["command"] == "echo \u00e9t\u00e9" and cfg["hooks"]["PostToolUse"][0] == {"matcher": "Edit", "hooks": [{"type": "command", "command": "fmt"}]} and len(cfg["hooks"]["PostToolUse"]) == 4, "savers theirs: %r" % cfg)
    copies = [n for n in os.listdir(c.agent_dir("FEWER_CLAUDE_DIR")) if n.startswith("settings.json.before-fewer-")]
    ok(len(copies) == 1 and open(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), copies[0]), encoding="utf-8").read() == theirs, "savers theirs: the copy %r" % copies)
    # the MCP server removed by hand: uninstall still takes the savers out, theirs as before
    c.register(["mcp", "remove", "--scope", "user", "fewer"])
    code, out, asked = c.tty(["uninstall", "claude"], ["y", "n"])
    ok(code == 0 and asked == 2 and json.loads(open(c.settings_file(), encoding="utf-8").read()) == json.loads(theirs), "savers theirs, uninstall: %r %d\n%s" % (code, asked, out))
    # on, off, on, off: a copy of each different file the settings passed through (theirs as they
    # wrote it, fewer's, theirs as fewer writes JSON), none twice, the second on and off none; the
    # copies there before kept as they were; a dry run makes none
    held = kept_copies(c)
    passed = set(held.values())
    code, out, err = c.pipe(["on", "--dry-run"])
    ok(code == 0 and kept_copies(c) == held, "savers theirs, on --dry-run: no copy: %r\n%s" % (sorted(kept_copies(c)), out))
    counts = []
    for way in ("on", "off", "on", "off"):
        was = open(c.settings_file(), "rb").read()
        code, out, err = c.pipe([way])
        ok(code == 0 and err == "" and open(c.settings_file(), "rb").read() != was, "savers theirs, %s: %r %r\n%s" % (way, code, err, out))
        passed.add(was)
        counts.append(len(kept_copies(c)))
    kept_now = kept_copies(c)
    ok(len(held) == 2 and sorted(kept_now.values()) == sorted(passed) and all(kept_now.get(n) == b for n, b in held.items()) and counts[1:] == [counts[1]] * 3,
       "savers theirs, on and off again and again: a copy of each different file, none twice: %r %r" % (counts, sorted(kept_now)))
    c.done()

    # a settings file fewer cannot read: not turned on, left as it is
    c = Case(ctx, "savers-bad")
    os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
    with open(c.settings_file(), "w") as f:
        f.write("{ // mine\n}")
    code, out, asked = c.tty(["install", "claude"], ["y", "n", "y"])
    ok(code == 0 and asked == 1 and "fewer is not turned on: " in out and open(c.settings_file()).read() == "{ // mine\n}", "savers bad: %r %d\n%s" % (code, asked, out))
    c.done()


def check_update_adds_new_rules(ctx):
    """An install made before the reading commands' allow rules (this version's settings and record
    without them), beside the developer's own permissions, one of those rules among them: updated
    (`fewer install` again, as `fewer update` runs it), the other rules are added after theirs,
    recorded and said; `off` takes back only what it added."""
    c = Case(ctx, "update-rules")
    rules = read_rules(shlex.quote(ctx.bin))
    code, out, err = c.pipe(["install", "claude", "--yes"])
    ok(code == 0 and err == "", "update: the first install %r %r\n%s" % (code, err, out))
    if not rules:
        ok("permissions" not in (c.settings() or {}), "update: no rules for a path the rules cannot name: %r" % c.settings())
        c.done()
        return
    s = c.settings()
    theirs = {"allow": ["Bash(ls:*)", rules[2]], "deny": ["Read(./.env)"]}
    s["permissions"] = dict(theirs)
    open(c.settings_file(), "w").write(json.dumps(s, indent=2) + "\n")
    c.put_config(re.sub(r",lean:allow:[^,\n]*", "", (c.config() or b"").decode()).encode())
    code, out, err = c.pipe(["install", "claude", "--yes"])
    flat_out = flat(out)
    ok(code == 0 and err == "" and "fewer is on; this version changes it in" in flat_out and READS_LINE in flat_out and "Your add-ons" not in flat_out
       and "✓ fewer is brought up to this version (a copy of the file before this change: " in flat_out, "update: what the update said:\n%s" % out)
    ok(c.settings().get("permissions") == {"allow": theirs["allow"] + rules[:2] + rules[3:], "deny": theirs["deny"]}, "update: the rules added after theirs: %r" % c.settings().get("permissions"))
    code, out, err = c.pipe(["install", "claude", "--yes"])
    ok(code == 0 and ("fewer is on already in %s.\n" % c.settings_file()) in out, "update: a second update:\n%s" % out)
    code, out, err = c.pipe(["off"])
    ok(code == 0 and (c.settings() or {}).get("permissions") == theirs, "update: off takes back only fewer's rules: %r\n%s" % (c.settings(), out))
    c.done()


WINDOW_BACK = "✓ Took out Fewer's old autoCompactWindow line, so long chats compact as normal again. Restart Claude Code once: in VSCode, run Developer: Reload Window (Cmd/Ctrl+Shift+P); in a terminal, exit claude and start it again (/clear is not enough)."


def restarts(out):
    """How many times `out` says to restart Claude Code (its wrapped lines joined)."""
    return flat(out).count("Restart Claude Code")


def without_time(cfg):
    """Settings `cfg` with fewer's read-ahead hook as 1.2.0 to 1.2.3 wrote it: no "timeout"."""
    for entry in cfg.get("hooks", {}).get("UserPromptSubmit", []):
        for h in entry.get("hooks", []):
            if h.get("command", "").endswith(" hook ahead"):
                h.pop("timeout", None)
    return cfg


def as_1_2_0(c, window=100000, claimed=True):
    """This version's install in case c made into what 1.0.0 to 1.2.0 left there (savers.rs at
    v1.2.0): the line `"autoCompactWindow": window` right after fewer's hooks, the read-ahead hook
    with no time and, when claimed, "lean:window" last in fewer's record (claimed=False: a window
    the developer set before fewer, kept and not recorded). The settings' text as this version
    wrote it."""
    text = open(c.settings_file(), encoding="utf-8").read()
    old = {}
    for k, v in without_time(json.loads(text)).items():
        old[k] = v
        if k == "hooks":
            old["autoCompactWindow"] = window
    open(c.settings_file(), "w", encoding="utf-8").write(json.dumps(old, indent=2) + "\n")
    if claimed:
        c.put_config(re.sub(rb"(?m)^(savers\.lean = .+)$", rb"\1,lean:window", c.config()))
    return text


def check_old_window(ctx):
    """fewer's own old autoCompactWindow line (1.0.0 to 1.2.0 wrote 100000, so Claude Code
    compacted near 67,000 tokens) in a home as 1.2.0 left it: the update (`fewer install` again,
    as `fewer update` runs it) and `fewer on` take it out, say WINDOW_BACK once and keep every
    other setting and fewer's record but its claim; a second update says nothing of it; `off`
    and uninstall take it out with the rest and say it once; a window the developer set before
    fewer or changed since is kept and never mentioned."""
    runs = {"update": ["install", "claude", "--yes"], "on": ["on"], "off": ["off"], "uninstall": ["uninstall", "claude", "--yes"]}
    for way in ("update", "on", "off", "uninstall"):
        c = Case(ctx, "old-window-" + way)
        os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
        open(c.settings_file(), "w").write('{\n  "model": "opus"\n}\n')
        code, out, err = c.pipe(runs["update"])
        ok(code == 0 and "autoCompactWindow" not in out and restarts(out) == 0 and "autoCompactWindow" not in (c.settings() or {}), "old window, %s: the fresh install %r\n%s" % (way, code, out))
        record = c.config()
        mine = as_1_2_0(c)
        code, out, err = c.pipe(runs[way])
        said = flat(out).count(WINDOW_BACK) == 1 and restarts(out) == 1
        if way in ("update", "on"):
            ok(code == 0 and err == "" and said and out.count("autoCompactWindow") == 1, "old window, %s: said once:\n%s%s" % (way, out, err))
            ok(open(c.settings_file(), encoding="utf-8").read() == mine and c.config() == record, "old window, %s: every other setting and the record kept: %r %r" % (way, c.settings(), c.config()))
            if way == "on":
                ok(flat(out) == "✓ Fewer is on. To turn it off: fewer off " + WINDOW_BACK, "old window, on: %r" % out)
            code, out, err = c.pipe(runs["update"])
            ok(code == 0 and ("fewer is on already in %s.\n" % c.settings_file()) in out and "autoCompactWindow" not in out and restarts(out) == 0, "old window, %s: a second update:\n%s" % (way, out))
            code, out, err = c.pipe(["off"])
            ok(code == 0 and out == OFF_SAID and c.settings() == {"model": "opus"}, "old window, %s: off then: %r\n%s" % (way, c.settings(), out))
        else:
            ok(code == 0 and said and c.settings() == {"model": "opus"}, "old window, %s: taken out and said once: %r\n%s%s" % (way, c.settings(), out, err))
            if way == "off":
                ok(out.startswith(OFF_SAID) and flat(out) == flat(OFF_SAID) + " " + WINDOW_BACK, "old window, off: %r" % out)
            else:
                ok(("Removed from Claude Code. %s Kept what fewer saved, in " % GONE_CHATS) in flat(out), "old window, uninstall: start new chats, said once fewer is out: %r" % out)
            code, out, err = c.pipe(runs[way])
            ok(code == 0 and "autoCompactWindow" not in out and restarts(out) == 0, "old window, %s: again:\n%s" % (way, out))
        c.done()
    # the developer's own window: set before fewer (at fewer's old value), or changed since
    for name, theirs in (("own-window", 100000), ("changed-window", 400000)):
        c = Case(ctx, name)
        os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
        open(c.settings_file(), "w").write('{\n  "model": "opus"%s\n}\n' % (',\n  "autoCompactWindow": 100000' if name == "own-window" else ""))
        outs = [c.pipe(runs["update"])]
        if name == "changed-window":
            as_1_2_0(c, window=theirs)
        outs.append(c.pipe(runs["update"]))
        ok((c.settings() or {}).get("autoCompactWindow") == theirs and b"lean:window" not in (c.config() or b"") and b"savers.lean = lean:agent," in (c.config() or b""), "%s: kept, and fewer's claim to it out of the record: %r %r" % (name, c.settings(), c.config()))
        for args in (runs["on"], runs["update"], ["off"]):
            outs.append(c.pipe(args))
        ok(all(r[0] == 0 and "autoCompactWindow" not in r[1] + r[2] and restarts(r[1]) == 0 for r in outs), "%s: never mentioned: %r" % (name, outs))
        ok(c.settings() == {"model": "opus", "autoCompactWindow": theirs}, "%s: kept by off: %r" % (name, c.settings()))
        code, out, err = c.pipe(runs["uninstall"])
        ok(code == 0 and "autoCompactWindow" not in out and c.settings() == {"model": "opus", "autoCompactWindow": theirs}, "%s: uninstall: %r\n%s" % (name, c.settings(), out))
        c.done()


def check_ahead_time(ctx):
    """fewer's read-ahead hook gets "timeout": AHEAD_SECS (Claude Code stops a UserPromptSubmit
    hook at 30 seconds by itself and drops what it found), the other three hooks none. In a home
    as 1.2.0 to 1.2.3 left it (the hook with no time), the update (`fewer install` again, as
    `fewer update` runs it) and `fewer on` give it the time, said as an update, every other
    setting and fewer's record kept; a second update finds fewer on already; `off` and uninstall
    take fewer's hooks out whole. Over the person's own agent and env values, where those versions
    recorded nothing, the same: fewer's start (savers.on) kept. A time the person set on fewer's
    hook, and a read-ahead hook of their own with its time, are kept, and `off` leaves theirs;
    `fewer on` after off, and install after uninstall, give fewer's hook their time back."""
    runs = {"update": ["install", "claude", "--yes"], "on": ["on"], "off": ["off"], "uninstall": ["uninstall", "claude", "--yes"]}
    events = ("PostToolUse", "SessionStart", "PreCompact", "UserPromptSubmit")
    for way in ("update", "on", "off", "uninstall"):
        c = Case(ctx, "ahead-time-" + way)
        os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
        open(c.settings_file(), "w").write('{\n  "model": "opus"\n}\n')
        code, out, err = c.pipe(runs["update"])
        hooks = (c.settings() or {}).get("hooks", {})
        times = dict((ev, [h.get("timeout") for e in hooks.get(ev, []) for h in e.get("hooks", [])]) for ev in events)
        # (read-ahead's next parts with Claude Code's own time; 1.2.15's handoff entry, PostToolUse's
        # second, too)
        # (1.2.16: read-ahead's four next parts)
        ok(code == 0 and times == dict(PostToolUse=[None, None, None], SessionStart=[None], PreCompact=[None], UserPromptSubmit=[AHEAD_SECS, None, None, None, None]), "ahead time, %s: the fresh install's hooks %r\n%s" % (way, times, out))
        mine, record = open(c.settings_file(), encoding="utf-8").read(), c.config()
        open(c.settings_file(), "w", encoding="utf-8").write(json.dumps(without_time(json.loads(mine)), indent=2) + "\n")
        code, out, err = c.pipe(runs[way])
        if way in ("update", "on"):
            ok(code == 0 and err == "" and open(c.settings_file(), encoding="utf-8").read() == mine and c.config() == record, "ahead time, %s: given, the rest kept: %r %r\n%s%s" % (way, c.settings(), c.config(), out, err))
            said = ("✓ fewer is brought up to this version (a copy of the file before this change: " in flat(out) and "turns it on, 86%" not in flat(out)) if way == "update" else out == "✓ Fewer is on. To turn it off: fewer off\n"
            ok(said and "autoCompactWindow" not in out and restarts(out) == 0, "ahead time, %s: said as an update:\n%s" % (way, out))
            code, out, err = c.pipe(runs["update"])
            ok(code == 0 and ("fewer is on already in %s.\n" % c.settings_file()) in out, "ahead time, %s: a second update:\n%s" % (way, out))
            code, out, err = c.pipe(["off"])
        ok(code == 0 and c.settings() == {"model": "opus"}, "ahead time, %s: fewer's hooks out whole: %r\n%s%s" % (way, c.settings(), out, err))
        c.done()
    for way in ("update", "on"):
        c = Case(ctx, "ahead-time-own-" + way)
        os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
        own = {"model": "opus", "agent": "mine", "env": {"CLAUDE_CODE_ATTRIBUTION_ANNOUNCEMENT": "0", "CLAUDE_CODE_TOTAL_TOKENS_REMINDER": "off", "FEWER_HOME": c.home}}
        open(c.settings_file(), "w").write(json.dumps(own, indent=2) + "\n")
        c.pipe(runs["update"])
        mine = open(c.settings_file(), encoding="utf-8").read()
        open(c.settings_file(), "w", encoding="utf-8").write(json.dumps(without_time(json.loads(mine)), indent=2) + "\n")
        c.put_config(re.sub(rb"(?m)^savers\.on = .*$", b"savers.on = 2026-11-20T10:00:00", c.config()))
        record = c.config()
        code, out, err = c.pipe(runs[way])
        ok(code == 0 and err == "" and b"savers.start = \n" in record and open(c.settings_file(), encoding="utf-8").read() == mine and c.config() == record, "ahead time, own agent, %s: given, fewer's start kept: %r %r\n%s%s" % (way, c.settings(), c.config(), out, err))
        said = ("✓ fewer is brought up to this version (a copy of the file before this change: " in flat(out) and "86%" not in out) if way == "update" else out == "✓ Fewer is on. To turn it off: fewer off\n"
        ok(said, "ahead time, own agent, %s: said as an update:\n%s" % (way, out))
        c.done()
    theirs = {"hooks": [{"type": "command", "command": "my-check", "timeout": 10}]}
    for t in (20, 90):
        c = Case(ctx, "ahead-time-theirs-%d" % t)
        os.makedirs(c.agent_dir("FEWER_CLAUDE_DIR"))
        open(c.settings_file(), "w").write('{\n  "model": "opus"\n}\n')
        c.pipe(runs["update"])
        cfg = c.settings()
        cfg["hooks"]["UserPromptSubmit"][0]["hooks"][0]["timeout"] = t
        cfg["hooks"]["UserPromptSubmit"].insert(0, theirs)
        text = json.dumps(cfg, indent=2) + "\n"
        open(c.settings_file(), "w", encoding="utf-8").write(text)
        outs = [c.pipe(runs["update"]), c.pipe(runs["on"])]
        ok(all(r[0] == 0 for r in outs) and outs[1][1] == "Fewer is on already. To turn it off: fewer off\n" and open(c.settings_file(), encoding="utf-8").read() == text, "ahead time, theirs %d: kept: %r %r" % (t, c.settings(), outs))
        code, out, err = c.pipe(["off"])
        ok(code == 0 and c.settings() == {"model": "opus", "hooks": {"UserPromptSubmit": [theirs]}}, "ahead time, theirs %d: off: %r\n%s" % (t, c.settings(), out))
        # fewer on after off, and install after uninstall: fewer's hook back with their time
        # (and read-ahead's next parts after it, with Claude Code's own time)
        back = [theirs, {"hooks": [{"type": "command", "command": "FEWER_HOME=%s %s hook ahead" % (shlex.quote(c.home), shlex.quote(ctx.bin)), "timeout": t}]}] + [
            {"hooks": [{"type": "command", "command": "FEWER_HOME=%s %s hook ahead-%d" % (shlex.quote(c.home), shlex.quote(ctx.bin), k)}]} for k in (2, 3, 4, 5)]
        for way in ("on", "uninstall"):
            if way == "uninstall":
                code, out, err = c.pipe(runs["uninstall"])
                ok(code == 0 and c.settings() == {"model": "opus", "hooks": {"UserPromptSubmit": [theirs]}}, "ahead time, theirs %d: uninstall: %r\n%s%s" % (t, c.settings(), out, err))
                code, out, err = c.pipe(runs["update"])
            else:
                code, out, err = c.pipe(runs["on"])
            got = (c.settings() or {}).get("hooks", {}).get("UserPromptSubmit")
            ok(code == 0 and got == back, "ahead time, theirs %d: back after %s: %r\n%s%s" % (t, way, got, out, err))
        c.done()


def check_install_places(ctx):
    """What install.sh hands `fewer install` (the folder fewer was built from, the one it is in,
    the file it added the PATH line to) is recorded once fewer is in Claude Code; `fewer
    uninstall --yes` then removes the two programs there and that PATH line (only fewer's own
    lines; another program and the developer's lines stay) and keeps what fewer saved; `fewer
    update` with nothing recorded says what to do."""
    c = Case(ctx, "places")
    bindir = os.path.join(c.base, "prefix", "bin")
    os.makedirs(bindir)
    for n in ("fewer", "fewer-pack", "other"):
        open(os.path.join(bindir, n), "w").write("#!/bin/sh\n")
    rc = os.path.join(c.base, "zshrc")
    mine = "alias ll='ls -l'\n"
    open(rc, "w").write(mine + "\n# fewer: its programs on PATH (fewer uninstall takes this out)\nexport PATH=\"%s:$PATH\"\n" % bindir)
    code, out, err = c.pipe(["update"])
    ok(code == 1 and "where Fewer came from is not known" in err, "update, nothing recorded: %r %r" % (code, err))
    code, out, err = c.pipe(["install", "claude", "--yes"], env=c.env(FEWER_FROM=c.base, FEWER_BIN_DIR=bindir, FEWER_PATH_FILE=rc))
    cfg = (c.config() or b"").decode()
    ok(code == 0 and ("install.from = %s\n" % c.base) in cfg and ("install.bin = %s\n" % bindir) in cfg and ("install.path_file = %s\n" % rc) in cfg, "places recorded: %r\n%s" % (cfg, out))
    # (the ready-made programs' installer records "release" as where Fewer came from)
    code, out, err = c.pipe(["install", "claude", "--yes"], env=c.env(FEWER_FROM="release", FEWER_BIN_DIR=bindir, FEWER_PATH_FILE=rc))
    ok(code == 0 and "install.from = release\n" in (c.config() or b"").decode(), "places recorded for the ready-made programs: %r" % c.config())
    code, out, err = c.pipe(["uninstall", "claude", "--yes"])
    ok(code == 0 and sorted(os.listdir(bindir)) == ["other"] and open(rc).read() == mine, "uninstall: the programs and the PATH line out: %r %r %r\n%s" % (code, os.listdir(bindir), open(rc).read(), out))
    ok("✓ Removed fewer and fewer-pack from " in out and "✓ Took fewer's PATH line out of " in out and "Kept what fewer saved, in " in out and os.path.exists(c.home), "uninstall says it, and keeps the data with --yes:\n%s" % out)
    c.done()


def check_add_fails(ctx):
    c = Case(ctx, "add-fails")
    open(os.path.join(c.stub_dir, "fail-add"), "w").close()
    code, out, asked = c.tty(["install", "claude"], ["y", "y"])
    ok(code == 1 and asked == 1, "add fails: exit %r, %d questions" % (code, asked))
    want = "Register fewer and turn it on (the changes above)? [y/N] y\nError: cannot write %s/.claude.json (claude-stub was told to fail)\nfewer install: claude mcp add failed (exit status 1). To register fewer yourself, run:\n  %s\n" % (c.stub_dir, shlex.join([c.stub] + add_call(c, ctx.bin)))
    ok(out.endswith(want), "add fails:\n%s\nwanted the end\n%s" % (out, want))
    ok(c.server() is None and c.config() is None, "add fails: state")
    c.done()


def check_misc(ctx):
    c = Case(ctx, "misc")
    # no store: exit 2, claude not run
    code, out, err = c.pipe(["install", "claude", "--yes"], env=c.env(FEWER_HOME=None))
    ok(code == 2 and "FEWER_HOME is not set" in err and c.calls() == [], "no store: %r %r" % (code, err))
    code, out, err = c.pipe(["install", "claude", "--yes"], env=c.env(FEWER_HOME="relative/home"))
    ok(code == 2 and "FEWER_HOME must be an absolute path" in err and c.calls() == [], "relative store: %r %r" % (code, err))
    # usage errors
    for args in (["install", "codex"], ["install", "claude", "--force"], ["uninstall", "claude", "--yes", "x"]):
        code, out, err = c.pipe(args)
        ok(code == 2 and "usage: fewer " in err, "usage %r: %r %r" % (args, code, err))
    ok(c.calls() == [], "usage: claude run: %r" % c.calls())
    # FEWER_CLAUDE_BIN a name, found on PATH: printed as `claude`
    path = c.stub_dir + ":" + SYSTEM_PATH
    code, out, asked = c.tty(["install", "claude"], ["y", "n"], env=c.env(FEWER_CLAUDE_BIN="claude", PATH=path))
    ok(code == 0 and ("\n       %s\n" % shlex.join(["claude"] + add_call(c, ctx.bin))) in out and c.server() is not None, "PATH: %r\n%s" % (code, out))
    c.done()


def check_registered_command_serves(ctx):
    probe = subprocess.run([ctx.bin, "mcp"], input=b"", stdout=subprocess.PIPE, stderr=subprocess.PIPE, env={"PATH": SYSTEM_PATH}, timeout=60)
    if probe.returncode == 2 and probe.stdout == b"":
        print("check_registered_command_serves: skipped (%s has no mcp command: a test program)" % os.path.basename(ctx.bin), flush=True)
        return
    c = Case(ctx, "serves")
    code, out, asked = c.tty(["install", "claude"], ["y", "n"])
    srv = c.server()
    ok(code == 0 and srv is not None, "serves: install %r\n%s" % (code, out))
    if srv is None:
        return
    env = {"PATH": SYSTEM_PATH, "HOME": c.fakehome}
    for kv in srv["env"]:
        k, v = kv.split("=", 1)
        env[k] = v
    proj = os.path.join(c.base, "proj")
    os.makedirs(proj)
    msgs = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "check_install", "version": "0"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
    ]
    data = "".join(json.dumps(m) + "\n" for m in msgs).encode()
    r = subprocess.run([srv["command"]] + srv["args"], input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env, cwd=proj, timeout=60)
    ok(r.returncode == 0, "serves: the server's exit %r: %r" % (r.returncode, r.stderr[-500:]))
    try:
        lines = [json.loads(line) for line in r.stdout.decode().split("\n") if line.strip()]
    except ValueError as e:
        lines = []
        ok(False, "serves: not JSON: %r %r" % (e, r.stdout[:500]))
    ok(len(lines) == 2 and lines[0].get("id") == 1 and lines[0].get("result", {}).get("serverInfo", {}).get("name") == "fewer", "serves: initialize %r" % lines[:1])
    tools = [x.get("name") for x in lines[1].get("result", {}).get("tools", [])] if len(lines) == 2 else []
    ok("logs" in tools and "search" in tools, "serves: tools %r" % tools)
    c.done()


def check_plugin(ctx):
    """Fewer's Claude Code plugin, added by install by default since 1.2.18 (--no-plugin skips it;
    an update adds nothing to a setup made before)."""
    # added: no question after install's yes and the setup; Claude Code's own commands, one line
    # said, what fewer added recorded
    c = Case(ctx, "plugin-yes")
    code, out, asked = c.tty(["install", "claude"], ["y"])
    ok(code == 0 and asked == 1 and out.endswith(PLUGIN_ON + USE_LINE + "\n" + MAP_NONE) and "Adding marketplace" not in out, "plugin, yes: exit %r, %d questions\n%s" % (code, asked, out))
    ok(c.calls() == [GET, add_call(c, ctx.bin), PLIST, MLIST, MADD, PINSTALL], "plugin, yes: calls %r" % c.calls())
    ok(stub_has(c, "marketplace-fewer") and stub_has(c, "plugin-fewer@fewer-user") and plugin_record(c) == ("yes", "marketplace,plugin"), "plugin, yes: added and recorded: %r" % (plugin_record(c),))
    # an update, fewer off and on: nothing asked, said or run of it; off leaves the plugin
    n = len(c.calls())
    outs = [c.pipe(["install", "claude", "--yes"]), c.pipe(["off"]), c.pipe(["on"])]
    ok(all(r[0] == 0 and not says_plugin(r[1]) for r in outs) and c.calls()[n:] == [GET] and stub_has(c, "plugin-fewer@fewer-user") and plugin_record(c) == ("yes", "marketplace,plugin"), "plugin, yes: update, off, on: %r %r" % (c.calls()[n:], outs))
    # uninstall: listed, then taken back with Claude Code's own commands; the records cleared
    code, out, asked = c.tty(["uninstall", "claude"], ["y", "n"])
    listed = "Claude Code's plugins: take out Fewer's plugin and its marketplace, which fewer added. The commands:\n  %s\n  %s\nRemove it? [y/N] y\n" % (shlex.join([c.stub] + PUNINSTALL), shlex.join([c.stub] + MREMOVE))
    ok(code == 0 and asked == 2 and listed in out and "\nFewer's plugin and its marketplace are out of Claude Code.\n" in out, "plugin, uninstall: %r %d\n%s" % (code, asked, out))
    # (the plugin first, then fewer's own settings, then the MCP server Claude Code shows again)
    ok(c.calls()[-6:] == [PLIST, PUNINSTALL, MLIST, MREMOVE, GET, REMOVE] and not stub_has(c, "marketplace-fewer") and not stub_has(c, "plugin-fewer@fewer-user") and plugin_record(c) == ("", ""), "plugin, uninstall: calls %r, record %r" % (c.calls()[n:], plugin_record(c)))
    c.done()

    # --no-plugin: a no, recorded; an update, an install again, fewer off and on never add it, nor
    # an install that registers fewer again (once per computer)
    c = Case(ctx, "plugin-no")
    code, out, asked = c.tty(["install", "claude", "--no-plugin"], ["y"])
    ok(code == 0 and asked == 1 and out.endswith(PLUGIN_NO + USE_LINE + "\n" + MAP_NONE) and plugin_record(c) == ("no", None) and not stub_has(c, "marketplace-fewer"), "plugin, no: %r %d %r\n%s" % (code, asked, plugin_record(c), out))
    n = len(c.calls())
    outs = [c.pipe(["install", "claude", "--yes"]), c.tty(["install", "claude"], ["y", "y"]), c.pipe(["off"]), c.pipe(["on"])]
    ok(all(r[0] == 0 and not says_plugin(r[1]) for r in outs) and outs[1][2] == 0, "plugin, no: then: %r" % (outs,))
    c.pipe(["off"])
    c.register(REMOVE)
    code, out, asked = c.tty(["install", "claude"], ["y", "y"])
    ok(code == 0 and asked == 1 and not says_plugin(out) and out.endswith(SLASH_ON + USE_LINE + "\n" + MAP_NONE), "plugin, no: registered again: %r %d\n%s" % (code, asked, out))
    ok(all(call[0] == "mcp" for call in c.calls()[n:]) and plugin_record(c) == ("no", None), "plugin, no: calls %r, record %r" % (c.calls()[n:], plugin_record(c)))
    c.done()

    # the person's plugin, added in Claude Code before; and the plugin's /fewer-install, which runs
    # install --yes: not asked, nothing said, run or recorded of it; uninstall, with no record of
    # fewer's, leaves it
    for run in ("tty", "pipe --yes"):
        c = Case(ctx, "plugin-theirs")
        c.register(MADD)
        c.register(PINSTALL)
        n = len(c.calls())
        if run == "tty":
            code, out, asked = c.tty(["install", "claude"], ["y", "y"])
        else:
            code, out, _ = c.pipe(["install", "claude", "--yes"])
            asked = 0
        ok(code == 0 and asked == (1 if run == "tty" else 0) and not says_plugin(out) and out.endswith(SLASH_ON + USE_LINE + "\n" + MAP_NONE), "plugin, theirs (%s): %r %d\n%s" % (run, code, asked, out))
        ok(c.calls()[n:] == [GET, add_call(c, ctx.bin), PLIST] and plugin_record(c) == (None, None), "plugin, theirs (%s): calls %r, record %r" % (run, c.calls()[n:], plugin_record(c)))
        code, out, err = c.pipe(["uninstall", "claude", "--yes"])
        ok(code == 0 and not says_plugin(out) and stub_has(c, "plugin-fewer@fewer-user") and stub_has(c, "marketplace-fewer") and not any(call[0] == "plugin" for call in c.calls()[n + 3:]), "plugin, theirs (%s): uninstall: %r %r\n%s" % (run, code, c.calls()[n + 3:], out))
        c.done()

    # a dry run lists it, with --yes too; --yes (the one-line install) adds it, no question
    c = Case(ctx, "plugin-dry-run")
    code, out, asked = c.tty(["install", "claude", "--dry-run"], ["y", "y"])
    ok(code == 0 and asked == 0 and flat(PLUGIN_DRY) in flat(out), "plugin, dry run:\n%s" % out)
    code, out, err = c.pipe(["install", "claude", "--dry-run", "--yes"])
    ok(code == 0 and flat(PLUGIN_DRY) in flat(out), "plugin, dry run --yes:\n%s" % out)
    ok(c.calls() == [GET, PLIST, GET, PLIST] and not os.path.exists(c.home), "plugin, dry run: calls %r" % c.calls())
    code, out, asked = c.tty(["install", "claude", "--yes"], ["y", "y"])
    ok(code == 0 and asked == 0 and out.endswith(PLUGIN_ON + USE_LINE + "\n" + MAP_NONE) and plugin_record(c) == ("yes", "marketplace,plugin") and stub_has(c, "plugin-fewer@fewer-user"), "plugin, --yes in a terminal: %r %d\n%s" % (code, asked, out))
    c.done()

    # an update (FEWER_UPDATE, as fewer update runs install --yes) adds nothing to a setup made
    # before: it says how, and records nothing
    c = Case(ctx, "plugin-update")
    code, out, err = c.pipe(["install", "claude", "--yes"], env=c.env(FEWER_UPDATE="1"))
    ok(code == 0 and PLUGIN_HINT in out and plugin_record(c) == (None, None) and not stub_has(c, "marketplace-fewer"), "plugin, update: %r %r\n%s" % (code, plugin_record(c), out))
    c.done()

    # no network: said in Claude Code's words (the failure comes on its progress text's line, as
    # 2.1.332 writes them into one pipe; with TERM=linux it is marked × instead of ✘), with the
    # two chat commands; install still exits 0
    for term in ("xterm", "linux"):
        c = Case(ctx, "plugin-no-network")
        open(os.path.join(c.stub_dir, "fail-marketplace"), "w").close()
        code, out, asked = c.tty(["install", "claude"], ["y"], env=c.env(TERM=term))
        said = wrapped_whole("Fewer's plugin was not added. Claude Code said: Failed to add marketplace: Fetching the marketplace from GitHub failed on both attempts. To add it, type in a Claude Code chat: " + BY_HAND)
        ok(code == 0 and asked == 1 and out.endswith(PLUGIN_ADDING + said + "\n" + USE_LINE + "\n" + MAP_NONE), "plugin, no network (TERM=%s): %r %d\n%s" % (term, code, asked, out))
        ok(plugin_record(c) == ("yes", None) and not stub_has(c, "marketplace-fewer"), "plugin, no network (TERM=%s): record %r, calls %r" % (term, plugin_record(c), c.calls()))
        c.done()

    # a Claude Code without plugin commands (as 2.0.11: never a chat started): it cannot list its
    # plugins, so a yes could not be carried out: not asked, said why with the two chat commands,
    # nothing recorded (a later first install asks); install still exits 0
    c = Case(ctx, "plugin-old-claude")
    open(os.path.join(c.stub_dir, "no-plugin-commands"), "w").close()
    code, out, asked = c.tty(["install", "claude"], ["y", "y"])
    said = wrapped_whole("Fewer's plugin cannot be added now. This Claude Code is too old for it: update Claude Code first. To add it, type in a Claude Code chat: " + BY_HAND)
    ok(code == 0 and asked == 1 and out.endswith(SLASH_ON + said + "\n" + USE_LINE + "\n" + MAP_NONE), "plugin, old Claude Code: %r %d\n%s" % (code, asked, out))
    ok(plugin_record(c) == (None, None) and not stub_has(c, "chat-started") and c.calls() == [GET, add_call(c, ctx.bin), PLIST], "plugin, old Claude Code: record %r, calls %r" % (plugin_record(c), c.calls()))
    c.done()

    # the person's marketplace, fewer's plugin: uninstall takes the plugin back, their marketplace
    # stays
    c = Case(ctx, "plugin-their-marketplace")
    c.register(MADD)
    code, out, asked = c.tty(["install", "claude"], ["y", "y"])
    ok(code == 0 and PLUGIN_ADDED in out and MADD not in c.calls()[1:] and plugin_record(c) == ("yes", "plugin"), "plugin, their marketplace: %r %r\n%s" % (c.calls(), plugin_record(c), out))
    code, out, err = c.pipe(["uninstall", "claude", "--yes"])
    ok(code == 0 and "\nFewer's plugin is out of Claude Code.\n" in out and stub_has(c, "marketplace-fewer") and not stub_has(c, "plugin-fewer@fewer-user") and c.calls()[-4:] == [PLIST, PUNINSTALL, GET, REMOVE], "plugin, their marketplace: uninstall %r\n%s" % (c.calls(), out))
    c.done()


def check_map(ctx):
    """The Fewer map's line, after all else install says once Fewer is set up: no chats yet, how
    many so far; ten chats of the last hour, the map's page written and named (an install again,
    as an update does it); never opened, never asked about; a dry run or a no: no line."""
    import datetime
    c = Case(ctx, "map")
    opened = os.path.join(c.base, "opened.txt")
    opener = os.path.join(c.base, "opener")
    with open(opener, "w") as f:
        f.write("#!/bin/sh\necho \"$1\" >> '%s'\n" % opened)
    os.chmod(opener, 0o755)
    env = c.env(FEWER_OPEN_BIN=opener)
    code, out, err = c.pipe(["install", "claude", "--dry-run"], env=env)
    ok(code == 0 and "Your Fewer map" not in out, "map, a dry run: no line:\n%s" % out)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    ok(code == 0 and asked == 1 and "Your Fewer map" not in out, "map, a no: no line:\n%s" % out)
    code, out, err = c.pipe(["install", "claude", "--yes"], env=env)
    ok(code == 0 and out.endswith(PLUGIN_ON + USE_LINE + "\n" + MAP_NONE) and out.count("Your Fewer map") == 1, "map, a first install: the line last:\n%s" % out)
    folder = os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "projects", "-made-up-proj")
    os.makedirs(folder, exist_ok=True)
    t = (datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(hours=1)).strftime("%Y-%m-%dT%H:%M:%S.000Z")

    def chats(n):
        for k in range(n):
            with open(os.path.join(folder, "%08d-0000-4000-8000-000000000000.jsonl" % k), "w") as f:
                f.write(json.dumps({"type": "user", "timestamp": t, "cwd": c.base, "message": {"role": "user", "content": "hello %d" % k}}) + "\n")
                f.write(json.dumps({"type": "assistant", "timestamp": t, "message": {"id": "m%d" % k, "usage": {"input_tokens": 1, "output_tokens": 1}}}) + "\n")

    chats(9)
    page = os.path.join(c.home, "map", "index.html")
    code, out, err = c.pipe(["install", "claude", "--yes"], env=env)
    ok(code == 0 and out.endswith(SLASH_ON + "Your Fewer map: fewer analyze (after 10 chats; 9 so far)\n") and not os.path.exists(page), "map, nine chats: how many so far:\n%s" % out)
    chats(10)
    code, out, asked = c.tty(["install", "claude"], ["y", "y"], env=env)
    ok(code == 0 and asked == 0 and out.endswith(SLASH_ON + "Your Fewer map: %s (fewer analyze shows it again)\n" % page), "map, ten chats: the page's path last:\n%s" % out)
    text = open(page).read() if os.path.exists(page) else ""
    ok(text.count('<script type="application/json" id="fewer-map-data">{"v":1,') == 1 and '"chats":10,' in text, "map, ten chats: the page written: %r" % text[:300])
    # after an uninstall (it leaves savers.on empty), an install answered no: no line, no page
    if os.path.exists(page):
        os.remove(page)
    code, out, err = c.pipe(["uninstall", "claude", "--yes"], env=env)
    ok(code == 0, "map, an uninstall: exit %r\n%s" % (code, out))
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    ok(code == 0 and out.endswith("Not registered. Nothing was changed.\n") and "Your Fewer map" not in out and not os.path.exists(page), "map, a no after an uninstall: no line, no page:\n%s" % out)
    ok(not os.path.exists(opened),"map: nothing opened: %r" % (open(opened).read() if os.path.exists(opened) else ""))
    c.done()


# install's question, as the screen shows it before the answer
QUESTION = "Register fewer and turn it on (the changes above)? [y/N] "
# the person's own line in a made-up shell startup file, which uninstall keeps
RC_MINE = "alias ll='ls -l'\n"
# what `fewer on` says first after a no to install's question, before install's list of changes
ON_WHY = wrapped("", "", "Fewer is not in Claude Code yet, as its install was answered no: fewer on makes these changes in Claude Code:")
# what the install an update runs says after that no, the new programs in place
UPDATE_AFTER_NO = wrapped("", "", "Fewer's install was answered no, so the update leaves Claude Code as it is. To put Fewer into Claude Code: fewer install") + "\n"
# uninstall's first lines after that no, claude found (and no MCP server named fewer)
NOTHING_IN = wrapped("", "", "Fewer's install was answered no, so it put nothing in Claude Code, and Claude Code has no MCP server named fewer: nothing to take out of it.") + "\n"


def nothing_in_without(claude):
    """Uninstall's first lines after that no, CLAUDE (FEWER_CLAUDE_BIN) not a program: the command
    that removes an MCP server named fewer added by hand, for later."""
    return wrapped("", "", "Fewer's install was answered no, so it put nothing in Claude Code. FEWER_CLAUDE_BIN=%s is not a program: if you added fewer's MCP server yourself, run this when Claude Code is there:" % claude) + "\n  %s mcp remove --scope user fewer\n" % claude
# what uninstall says with no one to answer its question (and no --yes)
NO_ONE = "fewer uninstall: not removed: stdin is not a terminal, so no one can answer \"Remove it? [y/N]\". Run it in a terminal, or add --yes.\n"


def no_said(c, noted="this answer and where it is installed"):
    """What install says to a no from the installer: nothing changed in Claude Code, where fewer is
    noted in the store's config (NOTED: the answer too, while Fewer is not set up), and fewer
    install named, as Fewer's plugin names it."""
    return wrapped("", "", "Not registered: nothing was changed in Claude Code. Fewer noted %s in %s/config (for fewer update and fewer uninstall). To put Fewer into Claude Code later: fewer install" % (noted, c.home)) + "\n"


def installer_env(c, frm="release"):
    """The environment an installer gives `fewer install` (get.sh, install.sh): where Fewer came
    from (FRM), the folder it put the programs in (two made-up ones there, which uninstall
    removes) and the shell startup file it added that folder to PATH in (the person's own line,
    then fewer's two). (the environment, the folder, the file)"""
    bindir = os.path.join(c.base, "prefix", "bin")
    os.makedirs(bindir, exist_ok=True)
    for n in ("fewer", "fewer-pack"):
        open(os.path.join(bindir, n), "w").write("#!/bin/sh\n")
    rc = os.path.join(c.base, "zshrc")
    open(rc, "w").write(RC_MINE + "\n# fewer: its programs on PATH (fewer uninstall takes this out)\nexport PATH=\"%s:$PATH\"\n" % bindir)
    return c.env(FEWER_FROM=frm, FEWER_BIN_DIR=bindir, FEWER_PATH_FILE=rc), bindir, rc


def end_state(c):
    """What a case left in Claude Code and in Fewer's store, file by file, to compare with another
    case's: the stub's records (fewer's MCP server, as Claude Code's ~/.claude.json holds it, and
    its plugins; not its calls), every file in the made-up Claude Code folder (settings.json and
    the copies kept of it, the agents' and the slash commands' files) and the store's config. Two
    runs differ only in times, which are masked (the config's savers.on, savers.off and
    savers.periods, the copies' names); the config's lines are sorted (each key is read wherever
    its line is), and the case's folder is written BASE."""
    out = {}
    for root in (c.stub_dir, c.agent_dir("FEWER_CLAUDE_DIR")):
        for folder, _, names in os.walk(root):
            for n in names:
                if folder == c.stub_dir and n in ("calls", "claude"):
                    continue
                p = os.path.join(folder, n)
                rel = re.sub(r"before-fewer-.*$", "before-fewer-TIME", os.path.relpath(p, c.base))
                out[rel] = open(p, encoding="utf-8", errors="surrogateescape").read().replace(c.base, "BASE")
    cfg = (c.config() or b"").decode("utf-8", "surrogateescape").replace(c.base, "BASE")
    out["config"] = sorted(re.sub(r"^(savers\.(?:on|off|periods)) = .+$", r"\1 = TIME", l) for l in cfg.splitlines())
    return out


def diff(a, b):
    """Where two end states differ: each file in one only, or with other text in each."""
    return dict((k, (a.get(k), b.get(k))) for k in sorted(set(a) | set(b)) if a.get(k) != b.get(k))


def check_no_then_on(ctx):
    """After a no from the installer, `fewer on` is the yes (the module's docstring): through a pipe
    beside a yes with --yes, and in a terminal beside a yes in one (no to the plugin's question in
    both)."""
    steps = (["off"], ["on"], ["uninstall", "claude", "--yes"])
    for run in ("pipe", "tty"):
        ref = Case(ctx, "yes-ref-" + run)
        env, _, _ = installer_env(ref)
        if run == "tty":
            code, out_yes, asked = ref.tty(["install", "claude"], ["y", "n"], env=env)
        else:
            code, out_yes, _ = ref.pipe(["install", "claude", "--yes"], env=env)
        ok(code == 0 and out_yes.startswith("fewer will make these changes in Claude Code:\n"), "no then on (%s): the yes: %r\n%s" % (run, code, out_yes))
        states_yes, outs_yes = [end_state(ref)], []
        for args in steps:
            outs_yes.append(ref.pipe(args))
            states_yes.append(end_state(ref))
        ref.done()

        c = Case(ctx, "no-then-on-" + run)
        env, bindir, rc = installer_env(c)
        code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
        ok(code == 0 and asked == 1 and out.endswith(QUESTION + "n\n" + no_said(c)), "no then on (%s): the no:\n%s" % (run, out))
        ok(c.calls() == [GET] and c.server() is None and not os.path.exists(c.agent_dir("FEWER_CLAUDE_DIR")), "no then on (%s): the no changed Claude Code: %r" % (run, c.calls()))
        ok(c.config() == ("install.from = release\ninstall.bin = %s\ninstall.path_file = %s\ninstall.answer = no\n" % (bindir, rc)).encode(), "no then on (%s): the record: %r" % (run, c.config()))
        if run == "tty":
            code, out, asked = c.tty(["on"], ["n"])
        else:
            code, out, _ = c.pipe(["on"])
            asked = 0
        # (why, then install's screen and what its yes says, in the same words: its question aside)
        rest = out[len(ON_WHY) + 1:] if out.startswith(ON_WHY + "\n") else None
        rest_yes = out_yes.split("\n", 1)[1].replace(QUESTION + "y\n", "", 1)
        # (no question in either: the plugin is added by default)
        ok(code == 0 and asked == 0 and rest is not None and rest.replace(c.base, "BASE") == rest_yes.replace(ref.base, "BASE"), "no then on (%s): fewer on said:\n%s\nthe yes said:\n%s" % (run, out, out_yes))
        ok(c.calls() == [GET, GET, add_call(c, ctx.bin)] + PLUGIN_CALLS, "no then on (%s): calls %r" % (run, c.calls()))
        ok(end_state(c) == states_yes[0], "no then on (%s): not what the yes left: %r" % (run, diff(end_state(c), states_yes[0])))
        ok(b"install.answer" not in (c.config() or b""), "no then on (%s): the answer kept: %r" % (run, c.config()))
        code, out, _ = c.pipe(["on"])
        ok(code == 0 and out == "Fewer is on already. To turn it off: fewer off\n", "no then on (%s): on again: %r" % (run, out))
        # off, on and uninstall: what they say and leave after the yes
        for args, (code_yes, said_yes, err_yes), state_yes in zip(steps, outs_yes, states_yes[1:]):
            code, said, err = c.pipe(args)
            same = code == code_yes and said.replace(c.base, "BASE") == said_yes.replace(ref.base, "BASE") and err == err_yes == ""
            ok(same and end_state(c) == state_yes, "no then on (%s), then %s: %r %r\n%s\nafter the yes:\n%s\n%r" % (run, " ".join(args), code, err, said, said_yes, diff(end_state(c), state_yes)))
        ok(os.listdir(bindir) == [] and open(rc).read() == RC_MINE, "no then on (%s), uninstall: the programs and the PATH line: %r %r" % (run, os.listdir(bindir), open(rc).read()))
        c.done()


def make_source(c, binary):
    """A folder install.sh builds fewer in, as `fewer update` finds it: a git clone of a made-up
    repository beside it (so that git pull has where to pull from), with install.sh and the builds
    it puts in place (cargo is not on the checks' PATH, so it takes them; BINARY stands in for
    fewer-pack too). Git gets a home folder of its own in the case's folder."""
    up, src, ghome = os.path.join(c.base, "upstream"), os.path.join(c.base, "src"), os.path.join(c.base, "git-home")
    os.makedirs(ghome)
    git = ["git", "-c", "user.name=check", "-c", "user.email=check@example.invalid", "-c", "commit.gpgsign=false", "-c", "init.defaultBranch=main"]
    genv = c.env(HOME=ghome)
    quiet = dict(env=genv, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    subprocess.run(git + ["init", "-q", up], **quiet)
    open(os.path.join(up, "README"), "w").write("a made-up source of fewer\n")
    subprocess.run(git + ["-C", up, "add", "README"], **quiet)
    subprocess.run(git + ["-C", up, "commit", "-q", "-m", "a made-up source"], **quiet)
    subprocess.run(git + ["clone", "-q", up, src], **quiet)
    shutil.copyfile(INSTALL_SH, os.path.join(src, "install.sh"))
    for rel in ("target/release/fewer-pack", "search/target/release/fewer"):
        p = os.path.join(src, rel)
        os.makedirs(os.path.dirname(p))
        shutil.copyfile(binary, p)
        os.chmod(p, 0o755)
    return src, ghome


def check_no_then_update(ctx):
    """`fewer update` after a no from install.sh: the programs installed again from the source
    folder (its install.sh --yes, FEWER_UPDATE set by update), Claude Code left as the no left it
    (said; claude not run), the record kept; then `fewer on` is the yes, and an update after it
    updates Fewer that is on, as usual."""
    # (install.sh builds with a cargo it finds on PATH, and the made-up source has nothing to build)
    if any(os.path.exists(os.path.join(d, "cargo")) for d in SYSTEM_PATH.split(":")):
        print("check_no_then_update: skipped (cargo is in %s: install.sh would build the made-up source)" % SYSTEM_PATH, flush=True)
        return
    c = Case(ctx, "no-then-update")
    src, ghome = make_source(c, ctx.bin)
    bindir = os.path.join(c.base, "prefix", "bin")
    rc = os.path.join(c.base, "zshrc")
    open(rc, "w").write(RC_MINE)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=c.env(FEWER_FROM=src, FEWER_BIN_DIR=bindir, FEWER_PATH_FILE=rc))
    ok(code == 0 and asked == 1 and out.endswith(no_said(c)), "no then update: the no:\n%s" % out)
    record = c.config()
    # (the programs' folder on the update's PATH, so install.sh adds no PATH line; git's HOME)
    uenv = c.env(PATH=bindir + ":" + SYSTEM_PATH, HOME=ghome)
    code, out, err = c.pipe(["update"], env=uenv)
    ok(code == 0 and out.startswith("Getting the new version (git pull in %s)...\n" % src) and "\nInstalled fewer " in out and out.endswith("\n" + UPDATE_AFTER_NO), "no then update: %r %r\n%s" % (code, err, out))
    ok(sorted(os.listdir(bindir)) == ["fewer", "fewer-pack"], "no then update: the programs: %r" % os.listdir(bindir))
    ok(c.calls() == [GET] and c.server() is None and not os.path.exists(c.agent_dir("FEWER_CLAUDE_DIR")) and c.config() == record, "no then update: Claude Code changed, or the record: %r %r" % (c.calls(), c.config()))
    # fewer on, then an update: as after a yes
    code, out, err = c.pipe(["on"])
    ok(code == 0 and out.startswith(ON_WHY + "\n") and c.server() is not None and b"install.answer" not in (c.config() or b""), "no then update, on: %r %r\n%s" % (code, err, out))
    code, out, err = c.pipe(["update"], env=uenv)
    ok(code == 0 and "[y/N]" not in out and UPDATE_AFTER_NO.strip() not in out and without_plugin_lines(out).endswith(SLASH_ON + MAP_NONE) and (c.settings() or {}).get("agent") == "fewer-lean", "no then update, on, update: %r %r\n%s" % (code, err, out))
    c.done()


def check_no_then_uninstall(ctx):
    """`fewer uninstall` after a no from the installer: nothing of Fewer in Claude Code to take out
    (said; claude not found, the command that removes an MCP server named fewer added by hand, for
    later, and exit 3 once the rest goes on, as without claude after a yes), then what the
    installer put in, asked about as uninstall asks after a yes: kept with no one to ask (no
    --yes) and on a no (exit 1), listed by a dry run, out on a yes or --yes; and what Fewer saved
    kept (--yes) or deleted (a yes in a terminal), the store's folder with its config's lock."""
    for run in ("pipe", "tty", "no-claude"):
        c = Case(ctx, "no-then-uninstall-" + run)
        env, bindir, rc = installer_env(c)
        code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
        ok(code == 0 and out.endswith(no_said(c)), "no then uninstall (%s): the no:\n%s" % (run, out))
        nowhere = os.path.join(c.base, "nowhere", "claude")
        uenv = c.env(FEWER_CLAUDE_BIN=nowhere) if run == "no-claude" else c.env()
        go = 3 if run == "no-claude" else 0
        said = (nothing_in_without(nowhere) if run == "no-claude" else NOTHING_IN) + wrapped("", "", "What Fewer's installer put in: remove fewer and fewer-pack from %s, and fewer's PATH line from %s." % (bindir, rc)) + "\n"
        code, out, err = c.pipe(["uninstall", "claude"], env=uenv)
        ok(code == 1 and out == said and err == NO_ONE, "no then uninstall (%s), no one to ask: %r %r\n%s" % (run, code, err, out))
        code, out, asked = c.tty(["uninstall", "claude"], ["n"], env=uenv)
        ok(code == 1 and asked == 1 and out == said + "Remove it? [y/N] n\nNot removed. Nothing was changed.\n", "no then uninstall (%s), a no: %r\n%s" % (run, code, out))
        code, out, err = c.pipe(["uninstall", "claude", "--dry-run"], env=uenv)
        ok(code == go and out == said + "Dry run: nothing was changed.\n" and err == "", "no then uninstall (%s), a dry run: %r %r\n%s" % (run, code, err, out))
        ok(sorted(os.listdir(bindir)) == ["fewer", "fewer-pack"] and open(rc).read() != RC_MINE and c.config() is not None, "no then uninstall (%s): not kept: %r" % (run, os.listdir(bindir)))
        if run == "tty":
            code, out, asked = c.tty(["uninstall", "claude"], ["y", "y"], env=uenv)
            # (memory clear's own words first: a no saves nothing)
            last = "Remove it? [y/N] y\n✓ Removed fewer and fewer-pack from %s.\n✓ Took fewer's PATH line out of %s.\nAlso delete what fewer saved in %s? [y/N] y\nNothing is saved.\n✓ Deleted what fewer saved.\n" % (bindir, rc, c.home)
        else:
            code, out, _ = c.pipe(["uninstall", "claude", "--yes"], env=uenv)
            last = "✓ Removed fewer and fewer-pack from %s.\n✓ Took fewer's PATH line out of %s.\nKept what fewer saved, in %s (to delete it: rm -r %s).\n" % (bindir, rc, c.home, c.home)
        ok(code == go and out == said + last, "no then uninstall (%s): %r\n%s\nwanted\n%s" % (run, code, out, said + last))
        calls = [GET] if run == "no-claude" else [GET] * 5
        ok(os.listdir(bindir) == [] and open(rc).read() == RC_MINE and c.calls() == calls and c.server() is None and not os.path.exists(c.agent_dir("FEWER_CLAUDE_DIR")), "no then uninstall (%s): %r %r" % (run, os.listdir(bindir), c.calls()))
        ok(os.path.exists(c.home) == (run != "tty") and (c.config() is None) == (run == "tty"), "no then uninstall (%s): the store %r" % (run, os.listdir(c.home) if os.path.exists(c.home) else None))
        c.done()


def check_no_after_on(ctx):
    """A no that `fewer on` would not follow, Fewer set up before it (`fewer on` alone, then `fewer
    off`; there `fewer on` turns fewer on and nothing more): where fewer is kept, the answer not,
    and fewer install named, whose yes makes install's changes. And a plain `fewer install`'s no
    keeps nothing with FEWER_BIN_DIR exported too (get.sh and get.ps1 read it; no installer gives
    FEWER_FROM then)."""
    c = Case(ctx, "no-after-on")
    env, bindir, rc = installer_env(c)
    code, out, err = c.pipe(["on"])
    ok(code == 0 and out == ON_TOOLS, "no after on: on: %r %r" % (out, err))
    code, out, err = c.pipe(["off"])
    ok(code == 0 and out == OFF_SAID, "no after on: off: %r %r" % (out, err))
    # (the Fewer map's line after it, as 1.2.13 prints it there: the store says Fewer was set up)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    ok(code == 0 and asked == 1 and out.endswith(QUESTION + "n\n" + no_said(c, "where it is installed") + MAP_NONE), "no after on: the no:\n%s" % out)
    cfg = c.config() or b""
    ok(b"install.answer" not in cfg and ("install.bin = %s\n" % bindir).encode() in cfg and c.server() is None, "no after on: the record %r" % cfg)
    # (fewer install, as named: its yes makes install's changes)
    code, out, asked = c.tty(["install", "claude"], ["y", "n"])
    ok(code == 0 and asked == 1 and c.server() is not None and b"\nsessions = on\n" in (c.config() or b"") and os.path.exists(os.path.join(c.agent_dir("FEWER_CLAUDE_DIR"), "commands", "fewer-on.md")), "no after on, then fewer install: %r\n%s" % (code, out))
    c.done()
    c = Case(ctx, "plain-no-bin-dir")
    code, out, asked = c.tty(["install", "claude"], ["n"], env=c.env(FEWER_BIN_DIR=os.path.join(c.base, "prefix", "bin")))
    ok(code == 0 and asked == 1 and out.endswith(QUESTION + "n\nNot registered. Nothing was changed.\n") and not os.path.exists(c.home), "a plain no, FEWER_BIN_DIR exported:\n%s" % out)
    c.done()


def check_no_then_registered(ctx):
    """After a no from the installer, fewer's MCP server registered by hand (the command the screen
    gave): `fewer on` turns fewer on through install's step for a server there already and forgets
    the no, so that after an uninstall `fewer on` turns fewer on alone, as after a yes."""
    c = Case(ctx, "no-then-registered")
    env, bindir, rc = installer_env(c)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    ok(code == 0 and out.endswith(no_said(c)), "no then registered: the no:\n%s" % out)
    r = c.register(["mcp", "add", "--scope", "user", "fewer", "-e", "FEWER_HOME=" + c.home, "--", ctx.bin, "mcp"])
    ok(r.returncode == 0 and c.server() is not None, "no then registered: the stub: %r" % (r,))
    code, out, err = c.pipe(["on"])
    ok(code == 0 and out.startswith("Claude Code has an MCP server named fewer already (claude mcp get fewer):\n") and (c.settings() or {}).get("agent") == "fewer-lean" and b"install.answer" not in (c.config() or b""), "no then registered, on: %r %r\n%s\n%r" % (code, err, out, c.config()))
    code, out, err = c.pipe(["uninstall", "claude", "--yes"])
    ok(code == 0 and "\nRemoved from Claude Code.\n" in out and c.server() is None and os.listdir(bindir) == [], "no then registered, uninstall: %r %r\n%s" % (code, err, out))
    code, out, err = c.pipe(["on"])
    ok(code == 0 and out == ON_TOOLS and c.server() is None, "no then registered, uninstall, on: %r %r" % (out, err))
    c.done()


def check_no_then_registered_without_claude(ctx):
    """After a no from the installer, fewer's MCP server registered by hand, then uninstall where
    claude is not found: it cannot look for that server, so it says the command that removes it,
    then takes the programs and the PATH line out (--yes) and exits 3, as without claude after a
    yes; the server stays for that command."""
    c = Case(ctx, "no-then-registered-no-claude")
    env, bindir, rc = installer_env(c)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    ok(code == 0 and out.endswith(no_said(c)), "no, registered, no claude: the no:\n%s" % out)
    r = c.register(["mcp", "add", "--scope", "user", "fewer", "-e", "FEWER_HOME=" + c.home, "--", ctx.bin, "mcp"])
    ok(r.returncode == 0 and c.server() is not None, "no, registered, no claude: the stub: %r" % (r,))
    nowhere = os.path.join(c.base, "nowhere", "claude")
    code, out, err = c.pipe(["uninstall", "claude", "--yes"], env=c.env(FEWER_CLAUDE_BIN=nowhere))
    want = nothing_in_without(nowhere) + wrapped("", "", "What Fewer's installer put in: remove fewer and fewer-pack from %s, and fewer's PATH line from %s." % (bindir, rc)) + "\n"
    want += "✓ Removed fewer and fewer-pack from %s.\n✓ Took fewer's PATH line out of %s.\nKept what fewer saved, in %s (to delete it: rm -r %s).\n" % (bindir, rc, c.home, c.home)
    ok(code == 3 and out == want and err == "", "no, registered, no claude: uninstall: %r %r\n%s\nwanted\n%s" % (code, err, out, want))
    ok(c.server() is not None and os.listdir(bindir) == [] and open(rc).read() == RC_MINE, "no, registered, no claude: %r %r" % (c.server(), os.listdir(bindir)))
    c.done()


def check_no_under_sudo(ctx):
    """The installer run by sudo (SUDO_UID set, as `sudo sh install.sh /usr/local` sets it; here
    without root): a no keeps nothing, as every no of 1.2.13, so root never writes the person's
    store; a record the person's own no left stays as it was."""
    c = Case(ctx, "no-under-sudo")
    env, bindir, rc = installer_env(c)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=dict(env, SUDO_UID="501"))
    ok(code == 0 and asked == 1 and out.endswith(QUESTION + "n\nNot registered. Nothing was changed.\n") and not os.path.exists(c.home), "no under sudo:\n%s" % out)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    record = c.config()
    ok(code == 0 and out.endswith(no_said(c)) and record is not None, "no under sudo: the person's own no:\n%s" % out)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=dict(env, SUDO_UID="501", FEWER_BIN_DIR=os.path.join(c.base, "usr-local", "bin")))
    ok(code == 0 and out.endswith(QUESTION + "n\nNot registered. Nothing was changed.\n") and c.config() == record and c.calls() == [GET] * 3 and c.server() is None, "no under sudo, after the person's no: %r\n%s" % (c.config(), out))
    c.done()


def check_uninstall_deletes_the_store(ctx):
    """A yes to uninstall's question about what Fewer saved: after a yes from the installer the
    store's config goes and its lock stays, as in 1.2.13; after a no from the installer the store's
    folder goes whole, its config's lock too (the programs and the PATH line out first)."""
    c = Case(ctx, "uninstall-store")
    env, bindir, rc = installer_env(c)
    code, out, err = c.pipe(["install", "claude", "--yes"], env=env)
    ok(code == 0 and "config.lock" in os.listdir(c.home), "store: the yes: %r %r %r" % (code, err, os.listdir(c.home)))
    code, out, asked = c.tty(["uninstall", "claude"], ["y", "y"])
    ok(code == 0 and asked == 2 and out.endswith("\n✓ Deleted what fewer saved.\n") and os.listdir(c.home) == ["config.lock"] and os.listdir(bindir) == [], "store: uninstall after a yes: %r %r\n%s" % (code, os.listdir(c.home) if os.path.exists(c.home) else None, out))
    c.done()
    c = Case(ctx, "uninstall-store-no")
    env, bindir, rc = installer_env(c)
    code, out, asked = c.tty(["install", "claude"], ["n"], env=env)
    ok(code == 0 and sorted(os.listdir(c.home)) == ["config", "config.lock"], "store: the no: %r %r" % (code, os.listdir(c.home)))
    code, out, asked = c.tty(["uninstall", "claude"], ["y", "y"])
    ok(code == 0 and asked == 2 and out.endswith("\n✓ Deleted what fewer saved.\n") and not os.path.exists(c.home) and os.listdir(bindir) == [], "store: uninstall after a no: %r %r\n%s" % (code, os.listdir(c.home) if os.path.exists(c.home) else None, out))
    c.done()


def without_plugin_lines(text):
    """An update says what it did with Fewer's plugin, when Claude Code has it (2 lines)."""
    return "".join(l for l in text.splitlines(True) if "Fewer's plugin" not in l)


def check_old_records(ctx):
    """Records 1.0.0 to 1.2.13 leave hold no answer: `fewer on` turns fewer on alone and the install
    an update runs (FEWER_UPDATE) says what it said, after a yes with the installer's places, after
    off, after an uninstall, and after a no that noted nothing (a plain fewer install, as every no
    of 1.2.13 and before)."""
    c = Case(ctx, "old-records")
    env, bindir, rc = installer_env(c)
    code, out, err = c.pipe(["install", "claude", "--yes"], env=env)
    ok(code == 0 and b"install.answer" not in (c.config() or b""), "old records: the yes: %r %r\n%s" % (code, err, out))
    upd = [c.pipe(["install", "claude", "--yes"], env=dict(env, FEWER_UPDATE="1")), c.pipe(["install", "claude", "--yes"], env=env)]
    ok(upd[0][:1] + (without_plugin_lines(upd[0][1]),) + upd[0][2:] == upd[1] and "Fewer's plugin is at the newest version" in upd[0][1] and upd[0][0] == 0 and ("fewer is on already in %s.\n" % c.settings_file()) in upd[0][1], "old records: an update: %r" % upd)
    for args, want in ((["off"], OFF_SAID), (["on"], ON_TOOLS), (["on"], "Fewer is on already. To turn it off: fewer off\n")):
        code, out, err = c.pipe(args)
        ok(code == 0 and out == want, "old records: %s: %r %r" % (" ".join(args), out, err))
    code, out, err = c.pipe(["uninstall", "claude", "--yes"])
    ok(code == 0 and os.listdir(bindir) == [], "old records: uninstall: %r %r\n%s" % (code, err, out))
    # (after the uninstall, its record kept and savers.on emptied: fewer on alone, claude not run)
    n = len(c.calls())
    code, out, err = c.pipe(["on"])
    ok(code == 0 and out == ON_TOOLS and len(c.calls()) == n and c.server() is None, "old records: on after uninstall: %r %r" % (out, c.calls()[n:]))
    c.done()
    c = Case(ctx, "old-no")
    code, out, asked = c.tty(["install", "claude"], ["n"])
    ok(code == 0 and out.endswith(QUESTION + "n\nNot registered. Nothing was changed.\n") and c.config() is None, "old records: a plain no:\n%s" % out)
    code, out, err = c.pipe(["on"])
    ok(code == 0 and out == ON_TOOLS and c.calls() == [GET] and c.server() is None, "old records: on after a plain no: %r %r" % (out, c.calls()))
    c.done()


# Homebrew's install (the formula in packaging/homebrew/): the line uninstall ends with; what update
# says first, and without brew; what the install it runs says while Fewer is not set up
BREW_UNINSTALL = "To remove Fewer's programs too, which Homebrew installed: brew uninstall fewer\n"
BREW_GETS = "Getting the new version of Fewer (brew update, then brew upgrade fewer)...\n"
NO_BREW = "fewer update: brew was not found, and Homebrew installed this Fewer (in %s). To update it: brew update && brew upgrade fewer, then fewer install (it brings Claude Code's side up to the new version).\n"
UPDATE_NOT_SET_UP = wrapped("", "", "Fewer is not in Claude Code, so the update leaves Claude Code as it is. To put Fewer into Claude Code: fewer install") + "\n"
# what the stand-in brew's update says; what update says when brew update fails
BREW_UPDATED = "Already up-to-date.\n"
UPDATE_FAILED = "Error: a made-up fetch failure\nfewer update: brew update did not work (exit status 1), so brew upgrade fewer may not see the newest version.\n"
# what update says first with HOMEBREW_NO_AUTO_UPDATE set (no brew update)
BREW_GETS_SWITCH = "HOMEBREW_NO_AUTO_UPDATE is set, so fewer update does not run brew update: brew upgrade fewer sees the versions Homebrew knew at your last brew update.\nGetting the new version of Fewer (brew upgrade fewer)...\n"
# the brew calls of one fewer update
BREW_UPDATE_CALLS = ["update", "upgrade fewer"]
# a stand-in for Homebrew's brew, in a made-up prefix's bin/: it records its arguments in the
# prefix (brew-calls); `update` finds nothing new, and fails while the prefix holds update-fails;
# `upgrade fewer` fails while the prefix holds brew-fails, else moves fewer's one version in the
# Cellar to a newer folder and points the links at it, as brew upgrade does (the old folder gone)
BREW_STUB = r'''#!/bin/sh
p=$(cd "$(dirname "$0")/.." && pwd)
printf '%s\n' "$*" >> "$p/brew-calls"
if [ "$*" = update ]; then
  if [ -f "$p/update-fails" ]; then echo "Error: a made-up fetch failure" >&2; exit 1; fi
  echo "Already up-to-date."
  exit 0
fi
if [ -f "$p/brew-fails" ]; then echo "Error: a made-up failure" >&2; exit 1; fi
[ "$*" = "upgrade fewer" ] || exit 1
cd "$p/Cellar/fewer" || exit 1
old=$(ls)
new=$old.1
mv "$old" "$new"
for n in fewer fewer-pack; do ln -sfn "../Cellar/fewer/$new/bin/$n" "$p/bin/$n"; done
ln -sfn "../Cellar/fewer/$new" "$p/opt/fewer"
echo "==> Upgrading fewer $old -> $new"
'''


def brew_prefix(c, binary, version="1.2.14"):
    """A made-up Homebrew prefix in the case's folder (brew/), never the computer's own: BINARY
    copied into its Cellar as fewer VERSION (a made-up fewer-pack beside it), the links Homebrew
    makes to them (bin/fewer, bin/fewer-pack, opt/fewer, relative) and the stand-in brew in bin/.
    (the prefix, resolved; its link bin/fewer)"""
    prefix = os.path.join(os.path.realpath(c.base), "brew")
    keg = os.path.join(prefix, "Cellar", "fewer", version, "bin")
    for d in (keg, os.path.join(prefix, "bin"), os.path.join(prefix, "opt")):
        os.makedirs(d)
    shutil.copyfile(binary, os.path.join(keg, "fewer"))
    open(os.path.join(keg, "fewer-pack"), "w").write("#!/bin/sh\n")
    for n in ("fewer", "fewer-pack"):
        os.chmod(os.path.join(keg, n), 0o755)
        os.symlink("../Cellar/fewer/%s/bin/%s" % (version, n), os.path.join(prefix, "bin", n))
    os.symlink("../Cellar/fewer/" + version, os.path.join(prefix, "opt", "fewer"))
    brew = os.path.join(prefix, "bin", "brew")
    open(brew, "w").write(BREW_STUB)
    os.chmod(brew, 0o755)
    return prefix, os.path.join(prefix, "bin", "fewer")


def brew_calls(prefix):
    """The stand-in brew's calls, each its arguments in one line."""
    p = os.path.join(prefix, "brew-calls")
    return open(p).read().splitlines() if os.path.exists(p) else []


def names_cellar(c):
    """The files of Claude Code's side (the stub's records, the made-up Claude Code folder) and of
    the store that name a Cellar folder."""
    found = []
    for root in (c.stub_dir, c.agent_dir("FEWER_CLAUDE_DIR"), c.home):
        for folder, _, names in os.walk(root):
            for n in names:
                p = os.path.join(folder, n)
                if n != "claude" and "Cellar" in open(p, encoding="utf-8", errors="surrogateescape").read():
                    found.append(p)
    return found


def hook_commands(c):
    """The commands of every hook in Claude Code's settings.json."""
    return [h.get("command", "") for hs in ((c.settings() or {}).get("hooks") or {}).values() for e in hs for h in e.get("hooks", [])]


def check_brew_install(ctx):
    """Homebrew's install put into Claude Code by fewer install run through its link, as the
    formula's caveats say: the screen, the question and the end as the one-line install's, the MCP
    server, the hooks, the agents' files, the slash commands and the store naming the link, never
    the Cellar's path, and the store recording Homebrew; the program runs through the link. A no
    keeps nothing, as a plain fewer install's (the person ran it)."""
    c = Case(ctx, "brew-install")
    prefix, link = brew_prefix(c, ctx.bin)
    code, out, asked = c.tty(["install"], ["y", "n"], prog=link)
    ok(code == 0 and asked == 1, "brew install: exit %r, %d questions\n%s" % (code, asked, out))
    shown = "fewer will make these changes in Claude Code:\n\n  1. Register fewer's MCP server for all your projects (user scope):\n       %s\n\n  2. Turn fewer on, 86%% fewer tokens in our tests" % shlex.join([c.stub] + add_call(c, link))
    ok(out.startswith(shown) and out.endswith(PLUGIN_ON + USE_LINE + "\n" + MAP_NONE) and (QUESTION + "y\n") in out, "brew install: the screen and the end:\n%s" % out)
    ok(c.calls() == [GET, add_call(c, link)] + PLUGIN_CALLS and c.server() == {"scope": "user", "command": link, "args": ["mcp"], "env": ["FEWER_HOME=" + c.home]}, "brew install: registered %r %r" % (c.calls(), c.server()))
    hooks = hook_commands(c)
    ok(hooks and all((" %s hook " % link) in h for h in hooks), "brew install: the hooks %r" % hooks)
    ok("Cellar" not in out and names_cellar(c) == [], "brew install: the Cellar named in %r\n%s" % (names_cellar(c), out))
    cfg = (c.config() or b"").decode()
    ok(("\ninstall.from = homebrew\ninstall.bin = %s/bin\n" % prefix) in cfg, "brew install: the record %r" % cfg)
    r = subprocess.run([link, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=c.env(), timeout=60)
    ok(r.returncode == 0 and r.stdout.startswith(b"fewer 1."), "brew install: --version through the link: %r" % (r,))
    c.done()
    c = Case(ctx, "brew-no")
    prefix, link = brew_prefix(c, ctx.bin)
    code, out, asked = c.tty(["install"], ["n"], prog=link)
    ok(code == 0 and asked == 1 and out.endswith(QUESTION + "n\nNot registered. Nothing was changed.\n") and not os.path.exists(c.home) and c.calls() == [GET], "brew install, a no:\n%s" % out)
    c.done()


def check_brew_update(ctx):
    """fewer update for Homebrew's install: the prefix's brew (the stand-in) fetches what is new
    (brew update: brew upgrade alone fetches the taps at most once a day) and upgrades fewer, the
    Cellar's folder moving and the links with it, then the new version's own install --yes runs
    through the link, as the update runs it after the release's install.sh, and says what that
    install says; Claude Code's side is as it was, still naming the link. The store's record alone
    (another fewer running the update) does the same, never the one-line install. A brew update
    that fails: said, the upgrade and the install run all the same. HOMEBREW_NO_AUTO_UPDATE set:
    no brew update, that said, the rest the same (set empty: as not set). An upgrade that fails: said,
    exit 1, the install not run; no brew: what to run, exit 1. While Fewer is not set up (never put
    in, after a no, after an uninstall): the upgrade, then Claude Code left as it is, said, claude
    not run."""
    c = Case(ctx, "brew-update")
    prefix, link = brew_prefix(c, ctx.bin)
    code, out, err = c.pipe(["install", "--yes"], prog=link)
    ok(code == 0, "brew update: the install: %r %r\n%s" % (code, err, out))
    settings, server = open(c.settings_file()).read(), c.server()
    code, out, err = c.pipe(["update"], prog=link)
    head = BREW_GETS + BREW_UPDATED + "==> Upgrading fewer 1.2.14 -> 1.2.14.1\n\n"
    ok(code == 0 and err == "" and out.startswith(head) and "\nfewer is on already in " in out and brew_calls(prefix) == BREW_UPDATE_CALLS, "brew update: %r %r %r\n%s" % (code, err, brew_calls(prefix), out))
    kegs = os.path.join(prefix, "Cellar", "fewer")
    ok(os.listdir(kegs) == ["1.2.14.1"] and os.path.realpath(link) == os.path.join(kegs, "1.2.14.1", "bin", "fewer"), "brew update: the Cellar %r" % os.listdir(kegs))
    ok(c.server() == server and open(c.settings_file()).read() == settings and names_cellar(c) == [], "brew update: Claude Code's side changed: %r" % (c.server(),))
    # (after the upgrade, what the new version's install --yes says, as the update runs it)
    again = c.pipe(["install", "--yes"], env=c.env(FEWER_UPDATE="1"), prog=link)
    ok(again[0] == 0 and out[len(head):] == again[1], "brew update: not the install's own words:\n%s\nthe install says:\n%s" % (out[len(head):], again[1]))
    # the store's record alone: BIN (not Homebrew's) runs the update
    code, out, err = c.pipe(["update"])
    ok(code == 0 and err == "" and out.startswith(BREW_GETS + BREW_UPDATED + "==> Upgrading fewer 1.2.14.1 -> 1.2.14.1.1\n\n") and "curl" not in out and brew_calls(prefix) == BREW_UPDATE_CALLS * 2 and c.server() == server, "brew update by the record: %r %r\n%s" % (code, err, out))
    # a brew update that fails (another tap, say): said, then the upgrade and the install all the same
    open(os.path.join(prefix, "update-fails"), "w").close()
    code, out, err = c.pipe(["update"], prog=link)
    ok(code == 0 and err == UPDATE_FAILED and out.startswith(BREW_GETS + "==> Upgrading fewer 1.2.14.1.1 -> 1.2.14.1.1.1\n\n") and "\nfewer is on already in " in out and brew_calls(prefix) == BREW_UPDATE_CALLS * 3, "brew update, brew update fails: %r %r %r\n%s" % (code, err, brew_calls(prefix), out))
    os.remove(os.path.join(prefix, "update-fails"))
    # HOMEBREW_NO_AUTO_UPDATE set, the person's switch against Homebrew updating itself unasked: no
    # brew update, that said, then the upgrade and the install as before; set empty, as not set
    code, out, err = c.pipe(["update"], env=c.env(HOMEBREW_NO_AUTO_UPDATE="1"), prog=link)
    ok(code == 0 and err == "" and out.startswith(BREW_GETS_SWITCH + "==> Upgrading fewer 1.2.14.1.1.1 -> 1.2.14.1.1.1.1\n\n") and "\nfewer is on already in " in out and brew_calls(prefix) == BREW_UPDATE_CALLS * 3 + ["upgrade fewer"], "brew update, HOMEBREW_NO_AUTO_UPDATE set: %r %r %r\n%s" % (code, err, brew_calls(prefix), out))
    code, out, err = c.pipe(["update"], env=c.env(HOMEBREW_NO_AUTO_UPDATE=""), prog=link)
    ok(code == 0 and err == "" and out.startswith(BREW_GETS + BREW_UPDATED + "==> Upgrading fewer 1.2.14.1.1.1.1 -> 1.2.14.1.1.1.1.1\n\n") and brew_calls(prefix) == BREW_UPDATE_CALLS * 3 + ["upgrade fewer"] + BREW_UPDATE_CALLS, "brew update, HOMEBREW_NO_AUTO_UPDATE empty: %r %r %r\n%s" % (code, err, brew_calls(prefix), out))
    calls_before = brew_calls(prefix)
    # an upgrade that fails: said, the install not run
    open(os.path.join(prefix, "brew-fails"), "w").close()
    n = len(c.calls())
    code, out, err = c.pipe(["update"], prog=link)
    ok(code == 1 and out == BREW_GETS + BREW_UPDATED and err == "Error: a made-up failure\nfewer update: brew upgrade fewer did not work (exit status 1); Claude Code was left as it is.\n" and len(c.calls()) == n and brew_calls(prefix) == calls_before + BREW_UPDATE_CALLS, "brew update, brew fails: %r %r %r" % (code, out, err))
    os.remove(os.path.join(prefix, "brew-fails"))
    # no brew: what to run
    os.remove(os.path.join(prefix, "bin", "brew"))
    code, out, err = c.pipe(["update"], prog=link)
    ok(code == 1 and out == "" and err == NO_BREW % prefix and brew_calls(prefix) == calls_before + BREW_UPDATE_CALLS, "brew update, no brew: %r %r %r" % (code, out, err))
    c.done()
    for how in ("never", "no", "uninstalled"):
        c = Case(ctx, "brew-update-" + how)
        prefix, link = brew_prefix(c, ctx.bin)
        if how == "no":
            c.tty(["install"], ["n"], prog=link)
        elif how == "uninstalled":
            c.pipe(["install", "--yes"], prog=link)
            c.pipe(["uninstall", "--yes"], prog=link)
        n = len(c.calls())
        code, out, err = c.pipe(["update"], prog=link)
        ok(code == 0 and err == "" and out == BREW_GETS + BREW_UPDATED + "==> Upgrading fewer 1.2.14 -> 1.2.14.1\n\n" + UPDATE_NOT_SET_UP and len(c.calls()) == n and c.server() is None, "brew update, not set up (%s): %r %r\n%s" % (how, code, err, out))
        ok(not os.path.exists(c.settings_file()) and (how == "uninstalled") == os.path.exists(c.home), "brew update, not set up (%s): %r" % (how, os.listdir(c.base)))
        c.done()


def check_brew_uninstall(ctx):
    """fewer uninstall for Homebrew's install: Claude Code's side out as after the one-line
    install, what Fewer saved kept (--yes) or deleted (a yes in a terminal), Homebrew's programs
    left as they were (the links, the Cellar), and the command that removes them the last line;
    also when nothing of Fewer is in Claude Code, and by the store's record alone."""
    c = Case(ctx, "brew-uninstall")
    prefix, link = brew_prefix(c, ctx.bin)
    c.pipe(["install", "--yes"], prog=link)
    keg = os.path.join(prefix, "Cellar", "fewer", "1.2.14", "bin")
    code, out, err = c.pipe(["uninstall", "--yes"], prog=link)
    end = "\nRemoved from Claude Code.\n%s\nKept what fewer saved, in %s (to delete it: rm -r %s).\n%s" % (wrapped("", "", GONE_CHATS), c.home, c.home, BREW_UNINSTALL)
    ok(code == 0 and err == "" and out.endswith(end), "brew uninstall: %r %r\n%s" % (code, err, out))
    ok(c.server() is None and not os.path.exists(c.settings_file()) and sorted(os.listdir(keg)) == ["fewer", "fewer-pack"] and os.path.realpath(link) == os.path.join(keg, "fewer") and os.path.islink(os.path.join(prefix, "bin", "fewer-pack")), "brew uninstall: %r" % os.listdir(os.path.join(prefix, "bin")))
    # (the store's record alone: BIN, not Homebrew's, runs it: the same last line)
    code, out, err = c.pipe(["uninstall", "--yes"])
    ok(code == 0 and out == "Claude Code has no MCP server named fewer and no fewer settings: nothing to remove.\nKept what fewer saved, in %s (to delete it: rm -r %s).\n%s" % (c.home, c.home, BREW_UNINSTALL) and os.path.exists(link), "brew uninstall by the record: %r %r\n%s" % (code, err, out))
    c.done()
    c = Case(ctx, "brew-uninstall-tty")
    prefix, link = brew_prefix(c, ctx.bin)
    c.pipe(["install", "--yes"], prog=link)
    code, out, asked = c.tty(["uninstall"], ["y", "y"], prog=link)
    ok(code == 0 and asked == 2 and out.endswith("\n✓ Deleted what fewer saved.\n" + BREW_UNINSTALL) and os.path.exists(link) and not os.path.exists(os.path.join(c.home, "config")), "brew uninstall in a terminal: %r\n%s" % (code, out))
    c.done()
    c = Case(ctx, "brew-uninstall-nothing")
    prefix, link = brew_prefix(c, ctx.bin)
    code, out, err = c.pipe(["uninstall", "--yes"], prog=link)
    ok(code == 0 and err == "" and out == "Claude Code has no MCP server named fewer and no fewer settings: nothing to remove.\n" + BREW_UNINSTALL and os.path.exists(link), "brew uninstall, nothing in Claude Code: %r %r\n%s" % (code, err, out))
    c.done()


def check_brew_both_on_path(ctx):
    """Homebrew's fewer and the one-line install's (a copy of BIN in a made-up .local/bin) both on
    PATH, in either order: install, run by either, says the other's place (Homebrew's said to be),
    that Claude Code will use the one that runs, and which one `fewer` in a terminal runs when
    that is the other (the first on PATH); Claude Code is given the one that ran, and fewer's
    reading rules name it by its path when PATH's first fewer is the other, else by its name. The
    store records no install then (the other, unrecorded, could be a copy of 1.2.13 or older,
    whose uninstall would take Homebrew's links for its own); Homebrew's alone on PATH, Homebrew's
    record. One fewer on PATH, or two of other installs (none Homebrew's): nothing said, as before."""
    for first in ("local", "brew"):
        for runs in ("brew", "local"):
            c = Case(ctx, "brew-both-%s-first-%s-runs" % (first, runs))
            prefix, link = brew_prefix(c, ctx.bin)
            local = os.path.join(os.path.realpath(c.base), "local", "bin")
            os.makedirs(local)
            shutil.copyfile(ctx.bin, os.path.join(local, "fewer"))
            os.chmod(os.path.join(local, "fewer"), 0o755)
            mine = os.path.join(local, "fewer")
            dirs = [local, os.path.join(prefix, "bin")] if first == "local" else [os.path.join(prefix, "bin"), local]
            prog, other = (link, mine) if runs == "brew" else (mine, link)
            code, out, err = c.pipe(["install", "--yes"], env=c.env(PATH=":".join(dirs + [SYSTEM_PATH])), prog=prog)
            said = "Another fewer is on your PATH: %s%s. Claude Code will use this one: %s%s." % (other, " (Homebrew's)" if runs == "local" else "", prog, " (Homebrew's)" if runs == "brew" else "")
            if first != runs:
                said += " `fewer` in a terminal runs %s, the first on PATH." % other
            ok(code == 0 and out.startswith(wrapped("", "", said) + "\n\nfewer will make these changes in Claude Code:\n"), "both on PATH (%s first, %s runs): %r %r\n%s" % (first, runs, code, err, out))
            word = "fewer" if first == runs else prog
            allow = ((c.settings() or {}).get("permissions") or {}).get("allow") or []
            ok((c.server() or {}).get("command") == prog and all(r in allow for r in read_rules(word)), "both on PATH (%s first, %s runs): %r %r" % (first, runs, c.server(), allow))
            ok(b"install." not in (c.config() or b""), "both on PATH (%s first, %s runs): a record %r" % (first, runs, c.config()))
            c.done()
    c = Case(ctx, "brew-alone-on-path")
    prefix, link = brew_prefix(c, ctx.bin)
    code, out, err = c.pipe(["install", "--yes"], env=c.env(PATH=os.path.join(prefix, "bin") + ":" + SYSTEM_PATH), prog=link)
    allow = ((c.settings() or {}).get("permissions") or {}).get("allow") or []
    ok(code == 0 and out.startswith("fewer will make these changes in Claude Code:\n") and all(r in allow for r in read_rules("fewer")), "Homebrew's alone on PATH: %r %r\n%s" % (code, err, out))
    ok(("\ninstall.from = homebrew\ninstall.bin = %s/bin\n" % prefix) in (c.config() or b"").decode(), "Homebrew's alone on PATH: the record %r" % c.config())
    c.done()
    # two fewers of other installs on PATH (two copies of BIN, the second one running), none
    # Homebrew's: nothing said, as before Homebrew
    c = Case(ctx, "two-others-on-path")
    dirs = [os.path.join(os.path.realpath(c.base), d, "bin") for d in ("local", "other")]
    for d in dirs:
        os.makedirs(d)
        shutil.copyfile(ctx.bin, os.path.join(d, "fewer"))
        os.chmod(os.path.join(d, "fewer"), 0o755)
    code, out, err = c.pipe(["install", "--yes"], env=c.env(PATH=":".join(dirs + [SYSTEM_PATH])), prog=os.path.join(dirs[1], "fewer"))
    ok(code == 0 and out.startswith("fewer will make these changes in Claude Code:\n"), "two fewers of other installs on PATH: %r %r\n%s" % (code, err, out))
    c.done()


def one_line_copy(c, binary):
    """The one-line install's copy in the case's folder, as get.sh leaves it: BINARY as
    local/bin/fewer (a made-up fewer-pack beside it), and the folder's PATH line in a made-up shell
    startup file after the person's own line. (the folder, the file, the environment get.sh gives
    the install it runs)"""
    local = os.path.join(os.path.realpath(c.base), "local", "bin")
    os.makedirs(local)
    shutil.copyfile(binary, os.path.join(local, "fewer"))
    open(os.path.join(local, "fewer-pack"), "w").write("#!/bin/sh\n")
    for n in ("fewer", "fewer-pack"):
        os.chmod(os.path.join(local, n), 0o755)
    rc = os.path.join(c.base, "zshrc")
    open(rc, "w").write(RC_MINE + "\n# fewer: its programs on PATH (fewer uninstall takes this out)\nexport PATH=\"%s:$PATH\"\n" % local)
    return local, rc, c.env(PATH=local + ":" + SYSTEM_PATH, FEWER_FROM="release", FEWER_BIN_DIR=local, FEWER_PATH_FILE=rc)


def check_brew_over_one_line(ctx):
    """Homebrew's fewer install over the one-line install (its yes recorded; its copy, a copy of
    BIN, first on PATH): the store keeps the one-line install's record while that copy is there,
    so that its own update and uninstall, 1.2.13's too, find it and never take Homebrew's links
    for theirs; install says which one Claude Code will use and how to keep Homebrew's alone, and
    the hooks are given Homebrew's link. Then that copy's own uninstall removes it and its PATH
    line, says nothing of brew and leaves Homebrew's links, whose update still goes through brew;
    or Homebrew's uninstall removes that copy and its PATH line too, and ends with brew's
    command."""
    for who in ("one-line", "homebrew"):
        c = Case(ctx, "brew-over-one-line-" + who)
        prefix, link = brew_prefix(c, ctx.bin)
        local, rc, genv = one_line_copy(c, ctx.bin)
        mine = os.path.join(local, "fewer")
        code, out, err = c.pipe(["install", "--yes"], env=genv, prog=mine)
        record = ["install.from = release", "install.bin = " + local, "install.path_file = " + rc]
        installs = lambda: [l for l in (c.config() or b"").decode().splitlines() if l.startswith("install.")]
        ok(code == 0 and installs() == record, "over the one-line install (%s): its install %r %r %r\n%s" % (who, code, err, installs(), out))
        both = c.env(PATH=":".join([local, os.path.join(prefix, "bin"), SYSTEM_PATH]))
        code, out, err = c.pipe(["install", "--yes"], env=both, prog=link)
        said = "Another fewer is on your PATH: %s. Claude Code will use this one: %s (Homebrew's). `fewer` in a terminal runs %s, the first on PATH. To keep Homebrew's alone: %s uninstall (it takes Fewer out of Claude Code and removes that copy), then %s install." % (mine, link, mine, mine, link)
        ok(code == 0 and err == "" and out.startswith(wrapped("", "", said) + "\n\n"), "over the one-line install (%s): Homebrew's install %r %r\n%s" % (who, code, err, out))
        hooks = hook_commands(c)
        ok(installs() == record and hooks and all((" %s hook " % link) in h for h in hooks), "over the one-line install (%s): the record %r, the hooks %r" % (who, installs(), hooks))
        if who == "one-line":
            # (that copy's own uninstall, as a terminal runs it: the first fewer on PATH)
            code, out, err = c.pipe(["uninstall", "--yes"], env=both, prog=mine)
            ok(code == 0 and err == "" and ("\n✓ Removed fewer and fewer-pack from %s.\n✓ Took fewer's PATH line out of %s.\n" % (local, rc)) in out and "Homebrew" not in out, "over the one-line install, its uninstall: %r %r\n%s" % (code, err, out))
            # (Homebrew's, left as it was, updates through brew; Fewer is not in Claude Code now)
            code, out, err = c.pipe(["update"], env=c.env(PATH=os.path.join(prefix, "bin") + ":" + SYSTEM_PATH), prog=link)
            ok(code == 0 and err == "" and out == BREW_GETS + BREW_UPDATED + "==> Upgrading fewer 1.2.14 -> 1.2.14.1\n\n" + UPDATE_NOT_SET_UP, "over the one-line install, then Homebrew's update: %r %r\n%s" % (code, err, out))
        else:
            code, out, err = c.pipe(["uninstall", "--yes"], env=both, prog=link)
            ok(code == 0 and err == "" and ("\n✓ Removed fewer and fewer-pack from %s.\n✓ Took fewer's PATH line out of %s.\n" % (local, rc)) in out and out.endswith(BREW_UNINSTALL), "over the one-line install, Homebrew's uninstall: %r %r\n%s" % (code, err, out))
        kegs = os.path.join(prefix, "Cellar", "fewer")
        ok(os.listdir(local) == [] and open(rc).read() == RC_MINE and os.path.realpath(link).startswith(kegs + os.sep) and os.path.realpath(os.path.join(prefix, "bin", "fewer-pack")).startswith(kegs + os.sep) and c.server() is None, "over the one-line install (%s): left %r %r %r" % (who, os.listdir(local), open(rc).read(), c.server()))
        c.done()


def check_brew_beside_one_line(ctx):
    """Homebrew's fewer beside the one-line install's copy (a copy of BIN in a made-up .local/bin,
    first on PATH), in the other ways they meet: the one-line install answered no, then Homebrew's
    fewer update: the upgrade, the no's words, and the one-line install's record kept whole (the
    answer too), so that copy's own uninstall removes it and its PATH line, says nothing of
    Homebrew and leaves Homebrew's links; a copy the store does not record (as 1.2.13's no leaves
    it): Homebrew's yes says which one Claude Code will use, not how to keep one, and writes no
    record, so that no older copy's uninstall finds Homebrew's folder in it (that copy gone,
    Homebrew's record); the one-line install's yes, then fewer off by that copy, then Homebrew's
    install: fewer's MCP server runs that copy, so install says which one this is, not that Claude
    Code will use it, then that the server runs another, left as it is."""
    installs = lambda c: [l for l in (c.config() or b"").decode().splitlines() if l.startswith("install.")]
    kegs = lambda prefix: os.path.join(prefix, "Cellar", "fewer")
    c = Case(ctx, "brew-beside-one-line-no")
    prefix, link = brew_prefix(c, ctx.bin)
    local, rc, genv = one_line_copy(c, ctx.bin)
    mine = os.path.join(local, "fewer")
    code, out, asked = c.tty(["install"], ["n"], env=genv, prog=mine)
    record = ["install.from = release", "install.bin = " + local, "install.path_file = " + rc, "install.answer = no"]
    ok(code == 0 and asked == 1 and installs(c) == record, "beside the one-line install's no: its install %r %r\n%s" % (code, installs(c), out))
    both = c.env(PATH=":".join([local, os.path.join(prefix, "bin"), SYSTEM_PATH]))
    n = len(c.calls())
    code, out, err = c.pipe(["update"], env=both, prog=link)
    ok(code == 0 and err == "" and out == BREW_GETS + BREW_UPDATED + "==> Upgrading fewer 1.2.14 -> 1.2.14.1\n\n" + UPDATE_AFTER_NO and installs(c) == record and len(c.calls()) == n, "beside the one-line install's no, Homebrew's update: %r %r %r\n%s" % (code, err, installs(c), out))
    code, out, err = c.pipe(["uninstall", "--yes"], env=both, prog=mine)
    ok(code == 0 and err == "" and ("✓ Removed fewer and fewer-pack from %s.\n✓ Took fewer's PATH line out of %s.\n" % (local, rc)) in out and "Homebrew" not in out, "beside the one-line install's no, its uninstall: %r %r\n%s" % (code, err, out))
    ok(os.listdir(local) == [] and open(rc).read() == RC_MINE and os.path.realpath(link).startswith(kegs(prefix) + os.sep) and os.path.realpath(os.path.join(prefix, "bin", "fewer-pack")).startswith(kegs(prefix) + os.sep), "beside the one-line install's no, left: %r %r" % (os.listdir(local), os.listdir(os.path.join(prefix, "bin"))))
    c.done()
    c = Case(ctx, "brew-beside-unrecorded")
    prefix, link = brew_prefix(c, ctx.bin)
    local, rc, _ = one_line_copy(c, ctx.bin)
    mine = os.path.join(local, "fewer")
    both = c.env(PATH=":".join([local, os.path.join(prefix, "bin"), SYSTEM_PATH]))
    code, out, err = c.pipe(["install", "--yes"], env=both, prog=link)
    said = "Another fewer is on your PATH: %s. Claude Code will use this one: %s (Homebrew's). `fewer` in a terminal runs %s, the first on PATH." % (mine, link, mine)
    ok(code == 0 and err == "" and out.startswith(wrapped("", "", said) + "\n\nfewer will make these changes in Claude Code:\n") and (c.server() or {}).get("command") == link and installs(c) == [], "beside a copy the store does not record, Homebrew's install: %r %r %r\n%s" % (code, err, installs(c), out))
    for name in ("fewer", "fewer-pack"):
        os.remove(os.path.join(local, name))
    code, out, err = c.pipe(["install", "--yes"], env=both, prog=link)
    ok(code == 0 and installs(c) == ["install.from = homebrew", "install.bin = %s/bin" % prefix], "beside a copy the store does not record, that copy gone: %r %r\n%s" % (code, installs(c), out))
    c.done()
    c = Case(ctx, "brew-beside-one-line-off")
    prefix, link = brew_prefix(c, ctx.bin)
    local, rc, genv = one_line_copy(c, ctx.bin)
    mine = os.path.join(local, "fewer")
    first = c.pipe(["install", "--yes"], env=genv, prog=mine)
    both = c.env(PATH=":".join([local, os.path.join(prefix, "bin"), SYSTEM_PATH]))
    off = c.pipe(["off"], env=both, prog=mine)
    code, out, err = c.pipe(["install", "--yes"], env=both, prog=link)
    said = "Another fewer is on your PATH: %s. This one is %s (Homebrew's). `fewer` in a terminal runs %s, the first on PATH. To keep Homebrew's alone: %s uninstall (it takes Fewer out of Claude Code and removes that copy), then %s install." % (mine, link, mine, mine, link)
    ok(first[0] == 0 and off[0] == 0 and code == 0 and err == "" and out.startswith(wrapped("", "", said) + "\n\nClaude Code has an MCP server named fewer already (claude mcp get fewer):\n") and ("\nIt runs another fewer than this one (%s). To register this one: fewer uninstall, then fewer install.\n" % link) in out and "Claude Code will use this one" not in flat(out), "beside the one-line install, fewer off, Homebrew's install: %r %r %r %r\n%s" % (first[0], off, code, err, out))
    ok((c.server() or {}).get("command") == mine and installs(c) == ["install.from = release", "install.bin = " + local, "install.path_file = " + rc], "beside the one-line install, fewer off, Homebrew's install: %r %r" % (c.server(), installs(c)))
    c.done()


def check_install_sh_versioned_folder(ctx):
    """install.sh's programs in a folder of the Cellar's shape (<somewhere>/fewer/<version>/bin,
    as `sh install.sh /opt/fewer/1.2.14` makes it; Homebrew's Cellar is the folder named Cellar,
    or the one HOMEBREW_CELLAR names), HOMEBREW_PREFIX and HOMEBREW_CELLAR naming a made-up
    Homebrew or not: an installer's yes then uninstall --yes, and an installer's no then uninstall
    --yes, say what they say for a plain folder (the folder written BIN_DIR, the case's BASE, lines
    joined) and leave the same: the programs and the PATH line removed, nothing of brew."""
    runs = dict()
    for layout in ("prefix/bin", "opt/fewer/1.2.14/bin", "tools/fewer/current/bin", "mise/installs/fewer/1.2.14/bin", "opt/fewer/1.2.14/bin+brew-variables"):
        for answer in ("yes", "no"):
            c = Case(ctx, "versioned-%s-%s" % (layout.replace("/", "-").replace("+", "-"), answer))
            bindir = os.path.join(os.path.realpath(c.base), *layout.split("+")[0].split("/"))
            os.makedirs(bindir)
            shutil.copyfile(ctx.bin, os.path.join(bindir, "fewer"))
            open(os.path.join(bindir, "fewer-pack"), "w").write("#!/bin/sh\n")
            for n in ("fewer", "fewer-pack"):
                os.chmod(os.path.join(bindir, n), 0o755)
            prog = os.path.join(bindir, "fewer")
            rc = os.path.join(c.base, "zshrc")
            open(rc, "w").write(RC_MINE + "\n# fewer: its programs on PATH (fewer uninstall takes this out)\nexport PATH=\"%s:$PATH\"\n" % bindir)
            extra = dict()
            if layout.endswith("+brew-variables"):
                prefix, _ = brew_prefix(c, ctx.bin)
                extra = dict(HOMEBREW_PREFIX=prefix, HOMEBREW_CELLAR=os.path.join(prefix, "Cellar"))
            ienv = c.env(FEWER_FROM="release", FEWER_BIN_DIR=bindir, FEWER_PATH_FILE=rc, **extra)
            if answer == "yes":
                first = c.pipe(["install", "--yes"], env=ienv, prog=prog)
            else:
                first = c.tty(["install"], ["n"], env=ienv, prog=prog)
            code, out, err = c.pipe(["uninstall", "--yes"], env=c.env(**extra), prog=prog)
            norm = lambda s: flat(s.replace(bindir, "BIN_DIR").replace(os.path.realpath(c.base), "BASE").replace(c.base, "BASE"))
            runs[(layout, answer)] = (first[0], norm(first[1]), code, norm(out), norm(err))
            ok(code == 0 and os.listdir(bindir) == [] and open(rc).read() == RC_MINE and "Homebrew" not in out + err and "fewer and fewer-pack from" in out,"install.sh in %s (%s), uninstall: %r %r %r\n%s" % (layout, answer, code, err, os.listdir(bindir), out))
            c.done()
    for (layout, answer), said in sorted(runs.items()):
        ok(said == runs[("prefix/bin", answer)], "install.sh in %s (%s): not what a plain folder says:\n%r\n%r" % (layout, answer, said, runs[("prefix/bin", answer)]))


def check_brew_not_otherwise(ctx):
    """Every other install as before: BIN (not in a Cellar) with HOMEBREW_PREFIX and HOMEBREW_CELLAR
    naming a made-up Homebrew, as `brew shellenv` sets them, and a copy of BIN in folders that only
    look like a Cellar's: install, update and uninstall say what BIN says without them, and leave
    the same (each case's folder written BASE, the program ME): no Homebrew record, update still
    says where Fewer came from is not known, uninstall says nothing of brew."""
    runs = []
    for how in ("plain", "brew-variables", "cellar-no-version", "cellar-of-another-name"):
        c = Case(ctx, "not-brew-" + how)
        prog, env = ctx.bin, c.env()
        if how == "brew-variables":
            prefix, _ = brew_prefix(c, ctx.bin)
            env = c.env(HOMEBREW_PREFIX=prefix, HOMEBREW_CELLAR=os.path.join(prefix, "Cellar"))
        elif how != "plain":
            folder = os.path.join(c.base, "Cellar", "fewer", "bin") if how == "cellar-no-version" else os.path.join(c.base, "kegs", "fewer", "1.2.14", "bin")
            os.makedirs(folder)
            prog = os.path.join(folder, "fewer")
            shutil.copyfile(ctx.bin, prog)
            os.chmod(prog, 0o755)
        said = []
        shown = prog.replace(c.base, "BASE")
        for args in (["install", "--yes"], ["update"], ["uninstall", "--yes"]):
            code, out, err = c.pipe(args, env=env, prog=prog)
            said.append((args, code, (out + err).replace(prog, "ME").replace(c.base, "BASE")))
            if args[0] == "install":
                state = dict((k, v.replace(shown, "ME") if isinstance(v, str) else [l.replace(shown, "ME") for l in v]) for k, v in end_state(c).items())
                ok(b"install.from" not in (c.config() or b""), "not Homebrew (%s): a record %r" % (how, c.config()))
        ok(BREW_UNINSTALL.strip() not in said[2][2] and "where Fewer came from is not known" in said[1][2], "not Homebrew (%s):\n%r" % (how, said))
        runs.append((how, said, state))
        c.done()
    for how, said, state in runs[1:]:
        ok(said == runs[0][1], "not Homebrew (%s): not what BIN says:\n%r\n%r" % (how, said, runs[0][1]))
        ok(state == runs[0][2], "not Homebrew (%s): not what BIN leaves: %r" % (how, diff(state, runs[0][2])))


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    binary, work = (os.path.abspath(a) for a in sys.argv[1:3])
    if not os.path.exists(STUB):
        sys.exit("no stub at %s" % STUB)
    for d in SYSTEM_PATH.split(":"):
        if os.path.exists(os.path.join(d, "claude")):
            sys.exit("refusing to run: %s/claude exists, and the checks would find it" % d)
    fresh(work)
    # every process this check starts gets a made-up HOME, agents' folders and claude, inside
    # WORK (safe_env.py)
    safe = safe_env.setup(work)
    ctx = Ctx(binary, work)
    checks = [check_yes, check_no, check_dry_run, check_already, check_missing, check_claude_bin_required, check_editor_claude, check_not_terminal, check_exact_args, check_sessions_config, check_helper_window, check_uninstall, check_savers, check_update_adds_new_rules, check_old_window, check_ahead_time, check_install_places, check_add_fails, check_misc, check_registered_command_serves, check_plugin, check_map, check_no_then_on, check_no_then_update, check_no_then_uninstall, check_old_records, check_no_after_on, check_no_then_registered, check_no_then_registered_without_claude, check_no_under_sudo, check_uninstall_deletes_the_store, check_brew_install, check_brew_update, check_brew_uninstall, check_brew_both_on_path, check_brew_not_otherwise, check_brew_over_one_line, check_brew_beside_one_line, check_install_sh_versioned_folder]
    only = safe.caller.get("CHECK_ONLY")
    for c in checks:
        if only and only not in c.__name__:
            continue
        n0, f0 = PASSES[0], len(FAILS)
        try:
            c(ctx)
        except Exception as e:
            ok(False, "%s raised %r" % (c.__name__, e))
        print("%-24s %3d passed, %d failed" % (c.__name__, PASSES[0] - n0, len(FAILS) - f0), flush=True)
    print("all passed (%d checks)" % PASSES[0] if not FAILS else "%d FAILED of %d" % (len(FAILS), PASSES[0] + len(FAILS)))
    return 1 if FAILS else 0


if __name__ == "__main__":
    sys.exit(main())
