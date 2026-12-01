"""plugin_check.py SEARCH CLAUDE WORK: Fewer's Claude Code plugin (plugin/, listed by the
marketplace in .claude-plugin/ at the repo root) and the line it shows, with a real Claude Code
(CLAUDE: a Claude Code program, linked or copied into WORK; made with 2.1.332) against a made-up
API on 127.0.0.1, so no model runs and nothing leaves the machine; every process with a made-up
HOME and agents' folders (safe_env.py). Nothing is downloaded: /fewer-install's curl is a
stand-in on PATH, which prints a stand-in install script (or fails as curl does with no network).
- the files: plugin.json's version is Fewer's (search/Cargo.toml), or the next release's while
  CHANGELOG.md's newest part is "Unreleased"; the plugin is thin (its mod and icon only: no
  settings hooks, agents, commands, skills, MCP server or program); plugin/README.md has 40 words
  or more (the plugin directory reads only the plugin's folder), the install lines, and the
  first Fewer that writes the line (later than 1.2.7, not later than the plugin);
- `claude plugin validate`: the marketplace (also --strict), the plugin with --strict, and with
  the plugin directory's profile (--profile directory, also --strict, when this Claude Code has
  it): passed, no finding that blocks (the others are printed);
- `claude plugin test`: the plugin's own tests pass, and write nothing into plugin/;
- a session with --plugin-dir, in stream-json as the VS Code extension and the Agent SDK run
  Claude Code, loads it with no error, lists /fewer-install and reads the line: a line.json with a
  text makes the mod ask for a redraw, an empty one (Fewer off) does not; through FEWER_HOME, and
  through HOME's .fewer; a chat's request to the model is the same as without the plugin;
- /fewer-install: with no one to answer (claude -p) it runs nothing and says how to install by
  hand; its question shows the one-line install and a No runs nothing; a Yes runs it (the
  stand-in gets `--yes`) and, once Fewer is there and on, says to open a new chat; with no
  network, or no curl on PATH (the install ends with 0 having done nothing), it says the install
  did not finish; with the program put in but its setup stopped (Claude Code's `claude` not on
  PATH), it says to run `fewer install` and why, and the next /fewer-install says the same, not
  "installed already"; with Fewer there and on it says so, names fewer update, asks nothing and
  runs nothing, and with Fewer off it names fewer on; no model request in any of them;
- the marketplace from its folder, in the made-up HOME: `plugin marketplace add`, `plugin install
  fewer@fewer`, a session loads fewer@fewer, `plugin uninstall` keeps Fewer's store;
- the line from Fewer (SEARCH): `fewer tokens` writes line.json, the card's words in under 60
  characters, and --here leaves it as it is; --line writes it and prints nothing; with the plugin
  in Claude Code's list of installed plugins, `fewer hook start` starts its count in the
  background when it is 10 minutes old or more and does not wait for it (held up on purpose
  here), and starts none within 10 minutes; without the plugin it starts none; `fewer on` makes it
  due again, `fewer off` empties it, also while a count started before it still runs, and
  `fewer memory clear` deletes it.
It prints the Claude Code version it ran.
"""
import calendar, fcntl, http.server, importlib.util, json, os, re, shutil, subprocess, sys, threading, time

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, CLAUDE_SRC, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
PLUGIN = os.path.join(REPO, "plugin")
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0
SH_LINE = "curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes"
YES = "Yes, install Fewer"


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


# ---------------------------------------------------------------------------- a made-up API
REQS = []


def sse(model):
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_plugin", type="message", role="assistant", model=model, content=[], stop_reason=None, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1)))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="text_delta", text="ok"))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason="end_turn", stop_sequence=None), usage=dict(output_tokens=1))),
        ("message_stop", dict(type="message_stop")),
    ]
    return "".join("event: %s\ndata: %s\n\n" % (n, json.dumps(d)) for n, d in ev).encode()


class Api(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def answer(self, code, kind, data):
        self.send_response(code)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.answer(404, "application/json", b"{}")

    def do_POST(self):
        n = int(self.headers.get("content-length") or 0)
        body = self.rfile.read(n).decode("utf-8", "replace")
        if self.path.split("?")[0].endswith("/count_tokens"):
            return self.answer(200, "application/json", json.dumps(dict(input_tokens=1)).encode())
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        REQS.append(req)
        model = req.get("model", "m")
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(model))
        msg = dict(id="msg_plugin", type="message", role="assistant", model=model, content=[dict(type="text", text="ok")], stop_reason="end_turn", stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
        self.answer(200, "application/json", json.dumps(msg).encode())


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Api)
threading.Thread(target=srv.serve_forever, daemon=True).start()

# ---------------------------------------------------------------------------- the setup
claude = os.path.join(WORK, "real-claude", "claude")
os.makedirs(os.path.dirname(claude))
try:
    os.link(CLAUDE_SRC, claude)
except OSError:
    shutil.copy2(CLAUDE_SRC, claude)
# (the stand-in for curl, first on PATH: it downloads nothing. What it prints is the stand-in
# install script CURL_MODE names: "ok" puts a stand-in fewer where the one-line install puts it
# and records Fewer as on in the store, as `fewer install` does; "noclaude" puts the program in,
# then stops as `fewer install` stops without Claude Code's `claude`; "fail" prints nothing and
# fails, as curl does with no network. Each script writes down that it ran and with what)
stand_in = os.path.join(WORK, "bin")
os.makedirs(stand_in)
CURL_ARGS = os.path.join(WORK, "curl-args")
RAN = os.path.join(WORK, "install-ran")
CURL_MODE = os.path.join(WORK, "curl-mode")
PUT = ("printf '%s\\n' \"stand-in install ran: $*\" >> 'RAN'\n"
       "mkdir -p \"$HOME/.local/bin\"\nprintf '#!/bin/sh\\necho \"fewer 9.9.9\"\\n' > \"$HOME/.local/bin/fewer\"\nchmod 755 \"$HOME/.local/bin/fewer\"\n"
       "echo 'Installed fewer 9.9.9 (a stand-in)'\n").replace("RAN", RAN)
with open(os.path.join(WORK, "install-ok.sh"), "w") as f:
    f.write(PUT + "mkdir -p \"$FEWER_HOME\"\nprintf 'savers.on = 2026-11-30T21:00:00\\n' >> \"$FEWER_HOME/config\"\n")
with open(os.path.join(WORK, "install-noclaude.sh"), "w") as f:
    f.write(PUT + "cat <<'EOF'\nClaude Code's `claude` was not found on PATH: install Claude Code first, or set FEWER_CLAUDE_BIN to the claude program. When Claude Code is installed, run fewer install again.\nEOF\nexit 1\n")
with open(os.path.join(stand_in, "curl"), "w") as f:
    f.write("#!/bin/sh\n# a stand-in for curl: nothing is downloaded\nprintf '%%s\\n' \"$*\" >> '%s'\nmode=$(cat '%s')\n"
            "if [ \"$mode\" = fail ]; then echo 'curl: (6) Could not resolve host: github.com' >&2; exit 6; fi\ncat '%s/install-'\"$mode\"'.sh'\n" % (CURL_ARGS, CURL_MODE, WORK))
os.chmod(os.path.join(stand_in, "curl"), 0o755)
# (a PATH with no curl at all: the system's sh and a few tools, linked)
nocurl = os.path.join(WORK, "nocurl")
os.makedirs(nocurl)
for prog in ("sh", "env", "uname", "git", "ps", "which"):
    for d in safe_env.SYSTEM_PATH:
        if os.path.exists(os.path.join(d, prog)):
            os.symlink(os.path.join(d, prog), os.path.join(nocurl, prog))
            break
proj = os.path.join(WORK, "proj")
os.makedirs(proj)
claude_dir = os.path.join(safe.home, ".claude")
os.makedirs(claude_dir)
PLUG = ["--plugin-dir", PLUGIN]


def cenv(**changes):
    base = dict(CLAUDE_CONFIG_DIR=claude_dir, ANTHROPIC_API_KEY="sk-ant-api03-plugin-check-not-a-key", ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1],
                CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1", TERM="xterm-256color",
                PATH=stand_in + ":" + ":".join(safe_env.SYSTEM_PATH))
    base.update(changes)
    return safe.env(**base)


def run_claude(args, env=None, timeout=180):
    n = len(REQS)
    r = subprocess.run([claude, *args], cwd=proj, env=env or cenv(), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout, r.stderr, len(REQS) - n


def sdk(prompt, args, answer=None, env=None):
    """A session the way the VS Code extension and the Agent SDK run it: stream-json in and out,
    its questions sent to the caller (--permission-prompt-tool stdio), each AskUserQuestion
    answered with `answer` (None: refused). What it said, asked, and how often the mods asked
    for a redraw (ui_invalidate)."""
    n = len(REQS)
    p = subprocess.Popen([claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--permission-prompt-tool", "stdio", *args],
                         cwd=proj, env=env or cenv(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    timer = threading.Timer(180, p.kill)
    timer.start()
    out = dict(asked=[], invalidates=0, result=None, texts=[])

    def send(o):
        p.stdin.write(json.dumps(o) + "\n")
        p.stdin.flush()

    send(dict(type="user", message=dict(role="user", content=[dict(type="text", text=prompt)])))
    for line in p.stdout:
        try:
            j = json.loads(line)
        except ValueError:
            continue
        kind = j.get("type")
        if kind == "system" and j.get("subtype") == "ui_invalidate":
            out["invalidates"] += 1
        if kind == "assistant":
            out["texts"] += [c.get("text", "") for c in (j.get("message") or {}).get("content") or [] if isinstance(c, dict)]
        if kind == "control_request" and (j.get("request") or {}).get("subtype") == "can_use_tool":
            req = j["request"]
            inp = dict(req.get("input") or {})
            if req.get("tool_name") == "AskUserQuestion":
                out["asked"] += [q.get("question", "") for q in inp.get("questions") or []]
            if req.get("tool_name") == "AskUserQuestion" and answer is not None:
                inp["answers"] = {q.get("question", ""): answer for q in inp.get("questions") or []}
                resp = dict(behavior="allow", updatedInput=inp)
            else:
                resp = dict(behavior="deny", message="not now")
            send(dict(type="control_response", response=dict(subtype="success", request_id=j.get("request_id"), response=resp)))
        if kind == "result":
            out["result"] = j.get("result")
            p.stdin.close()
    p.wait()
    timer.cancel()
    out["code"] = p.returncode
    out["requests"] = len(REQS) - n
    out["err"] = p.stderr.read()
    return out


def write_line(store, text):
    os.makedirs(store, exist_ok=True)
    with open(os.path.join(store, "line.json"), "w") as f:
        f.write(json.dumps(dict(v=1, text=text, at="2026-11-30T21:00:00Z")) + "\n")


def problems(debug):
    """The debug log's lines that say the fewer mod failed in some way."""
    text = open(debug).read() if os.path.exists(debug) else ""
    mine = [l for l in text.splitlines() if re.search(r"fewer@inline|fewer@fewer|\(fewer\)|fewer \(user|\] fewer: ", l)]
    return text, [l for l in mine if re.search(r"skipped|threw|refused|timed out|did not load|not loaded|crash|withheld|no implementation|fail|error", l, re.I)]


code, out, err, _ = run_claude(["--version"])
version = out.strip()
ok(code == 0 and version, "claude --version: %d %r %r" % (code, out, err[-300:]))

# ---------------------------------------------------------------------------- the files
cargo = open(os.path.join(REPO, "search", "Cargo.toml")).read()
fewer_version = re.search(r'^version = "([^"]+)"', cargo, re.M).group(1)
manifest = json.load(open(os.path.join(PLUGIN, ".claude-plugin", "plugin.json")))
plugin_version = manifest.get("version", "")
num = lambda v: tuple(int(p) for p in re.findall(r"\d+", v))
# (its users stay on its version until it changes: Fewer's, raised with each release; while the
# changes are not released yet, the release it comes with)
unreleased = next((l for l in open(os.path.join(REPO, "CHANGELOG.md")).read().splitlines() if l.startswith("## ")), "") == "## Unreleased"
ok(manifest.get("name") == "fewer" and (plugin_version == fewer_version or (unreleased and num(plugin_version) > num(fewer_version))), "plugin.json: name fewer, version %s (Fewer's, search/Cargo.toml) or, unreleased, a later one: %r" % (fewer_version, manifest))
market = json.load(open(os.path.join(REPO, ".claude-plugin", "marketplace.json")))
entries = market.get("plugins") or []
ok(market.get("name") == "fewer" and [(e.get("name"), e.get("source")) for e in entries] == [("fewer", "./plugin")] and "version" not in entries[0], "marketplace.json: fewer, one plugin fewer from ./plugin, its version from plugin.json: %r" % market)
files = sorted(os.path.relpath(os.path.join(d, n), PLUGIN) for d, _, ns in os.walk(PLUGIN) for n in ns)
ok(files == [".claude-plugin/plugin.json", "README.md", "hooks/fewer.mjs", "hooks/hooks.json", "icon.svg", "tests/fewer.test.ts"], "the plugin is thin, its mod and icon only: %r" % files)
ok(manifest.get("icon") == "./icon.svg", "plugin.json: the directory's icon, ./icon.svg: %r" % manifest.get("icon"))
hooks = json.load(open(os.path.join(PLUGIN, "hooks", "hooks.json")))
ok(hooks == dict(modules=["./fewer.mjs"]), "hooks.json names the mod and no settings hook: %r" % hooks)
readme = open(os.path.join(PLUGIN, "README.md")).read()
prose = re.sub(r"```.*?```", " ", readme, flags=re.S)
words = len(re.findall(r"[A-Za-z][A-Za-z'-]*", re.sub(r"`[^`]*`", " ", prose)))
ok(words >= 40, "plugin/README.md: 40 words or more outside code (%d)" % words)
ok("/plugin marketplace add hazemdawahi/fewer" in readme and "/plugin install fewer@fewer" in readme and SH_LINE in readme, "plugin/README.md: the install lines and what /fewer-install runs")
m = re.search(r"Fewer (\d+\.\d+\.\d+) or later", readme)
ok(m and (1, 2, 7) < num(m.group(1)) <= num(plugin_version), "plugin/README.md names the first Fewer that writes the line (after 1.2.7, not after the plugin's %s): %r" % (plugin_version, m and m.group(0)))

# ---------------------------------------------------------------------------- validate
code, out, err, _ = run_claude(["plugin", "validate", REPO])
ok(code == 0 and "Validation passed" in out and "marketplace.json" in out, "validate the marketplace: %d %r %r" % (code, out[-600:], err[-300:]))
code, out, err, _ = run_claude(["plugin", "validate", REPO, "--strict"])
ok(code == 0, "validate the marketplace --strict: %d %r %r" % (code, out[-600:], err[-300:]))
code, out, err, _ = run_claude(["plugin", "validate", PLUGIN, "--strict"])
ok(code == 0 and "Validation passed" in out, "validate the plugin --strict: %d %r %r" % (code, out[-600:], err[-300:]))
code, out, err, _ = run_claude(["plugin", "validate", "--help"])
directory = "not in this Claude Code"
if "--profile" in out:
    code, out, err, _ = run_claude(["plugin", "validate", PLUGIN, "--profile", "directory", "--json"])
    try:
        j = json.loads(out)
    except ValueError:
        j = dict()
    findings = (j.get("directory") or {}).get("findings") or []
    ok(code == 0 and j.get("success") is True, "validate the plugin --profile directory: %d %r %r" % (code, out[-600:], err[-300:]))
    ok(not [f for f in findings if f.get("blocking") or f.get("severity") == "error"], "the plugin directory's profile: nothing that blocks: %r" % findings)
    ok(not [f for f in findings if f.get("code") == "README_MISSING"], "the plugin directory's profile: the plugin's own README counts: %r" % findings)
    directory = "passed; its warnings: %s" % (", ".join("%s (%s)" % (f.get("code"), f.get("title")) for f in findings) or "none")
    code, out, err, _ = run_claude(["plugin", "validate", PLUGIN, "--strict", "--profile", "directory"])
    ok(code == 0, "validate the plugin --strict --profile directory (a warning fails it): %d %r %r" % (code, out[-600:], err[-300:]))

# ---------------------------------------------------------------------------- the plugin's own tests
before = files
code, out, err, _ = run_claude(["plugin", "test", PLUGIN], timeout=300)
m = re.search(r"(\d+) pass\s+(\d+) fail", out + err)
ok(code == 0 and m and int(m.group(1)) > 0 and m.group(2) == "0", "claude plugin test: %d %r %r" % (code, out[-900:], err[-300:]))
tests = "%s passed, %s failed" % (m.group(1), m.group(2)) if m else "?"
after = sorted(os.path.relpath(os.path.join(d, n), PLUGIN) for d, _, ns in os.walk(PLUGIN) for n in ns)
ok(after == before, "claude plugin test wrote nothing into plugin/: %r" % sorted(set(after) - set(before)))

# ---------------------------------------------------------------------------- a session loads it and reads the line
lines = os.path.join(WORK, "line-stores")
write_line(lines + "/with", "Fewer: on since Nov 29")
debug = os.path.join(WORK, "debug-session.txt")
s = sdk("hi PLUGIN-CHECK-SAME", [*PLUG, "--debug-file", debug], env=cenv(FEWER_HOME=lines + "/with"))
ok(s["code"] == 0 and s["result"] == "ok" and s["requests"] == 1, "a chat with the plugin: %r" % {k: s[k] for k in ("code", "result", "requests", "err")})
text, bad = problems(debug)
ok("hooks module fewer@inline loaded" in text, "the session loaded the plugin's mod (debug log)")
ok("$.command.register (fewer): /fewer-install listed" in text, "the session lists /fewer-install (debug log)")
ok(not bad, "no error of the plugin in the debug log: %r" % bad[:5])
ok(s["invalidates"] >= 1, "a line.json with a text: the mod read it and asked for a redraw")
with_plugin = [r for r in REQS if r.get("tools") and "PLUGIN-CHECK-SAME" in json.dumps(r.get("messages", []))]
s = sdk("hi PLUGIN-CHECK-SAME", [], env=cenv(FEWER_HOME=lines + "/with"))
plain = [r for r in REQS if r.get("tools") and "PLUGIN-CHECK-SAME" in json.dumps(r.get("messages", []))][len(with_plugin):]
same = lambda r: json.dumps([r.get("system"), r.get("tools"), r.get("messages")], sort_keys=True)
ok(len(with_plugin) == 1 and len(plain) == 1 and same(with_plugin[0]) == same(plain[0]), "a chat's request is the same with the plugin as without it (%s and %s characters)" % ([len(same(r)) for r in with_plugin], [len(same(r)) for r in plain]))
write_line(lines + "/off", "")
s = sdk("hi", PLUG, env=cenv(FEWER_HOME=lines + "/off"))
ok(s["code"] == 0 and s["invalidates"] == 0, "an empty text (Fewer off): no redraw asked, no line: %r" % {k: s[k] for k in ("code", "invalidates", "err")})
# (through HOME's .fewer, FEWER_HOME not set: an empty text there draws nothing; with no store at
# all, the mod has a line to show: Fewer is not installed)
write_line(os.path.join(safe.home, ".fewer"), "")
s = sdk("hi", PLUG, env=cenv(FEWER_HOME=None))
ok(s["code"] == 0 and s["invalidates"] == 0, "HOME's .fewer is Fewer's store when FEWER_HOME is not set: %r" % {k: s[k] for k in ("code", "invalidates", "err")})
shutil.rmtree(os.path.join(safe.home, ".fewer"))
s = sdk("hi", PLUG, env=cenv(FEWER_HOME=None))
ok(s["code"] == 0 and s["invalidates"] >= 1, "no store at all: the mod has a line (Fewer is not installed): %r" % {k: s[k] for k in ("code", "invalidates", "err")})

# ---------------------------------------------------------------------------- /fewer-install
local_bin = os.path.join(safe.home, ".local", "bin")
fewer_config = os.path.join(safe.store, "config")
config_was = open(fewer_config).read() if os.path.exists(fewer_config) else None


def reset(mode="ok"):
    """No stand-in run yet, no Fewer program in ~/.local/bin, the store's config as it was, and the
    stand-in install of `mode` next."""
    for p in (RAN, CURL_ARGS, os.path.join(local_bin, "fewer")):
        if os.path.lexists(p):
            os.remove(p)
    if config_was is None:
        if os.path.exists(fewer_config):
            os.remove(fewer_config)
    else:
        with open(fewer_config, "w") as f:
            f.write(config_was)
    with open(CURL_MODE, "w") as f:
        f.write(mode)


def ran():
    return open(RAN).read() if os.path.exists(RAN) else ""


reset()
code, out, err, n = run_claude(["-p", "/fewer-install", *PLUG])
ok(code == 0 and "Nothing was installed" in out and SH_LINE in out and n == 0, "/fewer-install with no one to answer (claude -p): runs nothing, says how: %d %r %r %d requests" % (code, out[-500:], err[-300:], n))
ok(not os.path.exists(RAN) and not os.path.exists(CURL_ARGS), "/fewer-install with no one to answer ran nothing")
s = sdk("/fewer-install", PLUG, answer="No")
ok(len(s["asked"]) == 1 and SH_LINE in s["asked"][0] and s["asked"][0].endswith("?"), "/fewer-install asks, showing the one-line install: %r" % s["asked"])
ok(all(w in (s["asked"] or [""])[0] for w in ("Fewer's hooks", "allows Fewer's read-only commands", "turns Fewer's own MCP server off", "saves your Claude Code chats")), "its question says what the install changes in Claude Code: %r" % s["asked"])
ok(not os.path.exists(RAN) and not os.path.exists(CURL_ARGS) and "Nothing was installed" in (s["result"] or ""), "a No: nothing runs: %r" % s["result"])
# a Yes: the one-line install runs (its stand-in); Fewer there and on: open a new chat
reset("ok")
s = sdk("/fewer-install", PLUG, answer=YES)
curl = open(CURL_ARGS).read() if os.path.exists(CURL_ARGS) else ""
ok(len(s["asked"]) == 1 and ran() == "stand-in install ran: --yes\n" and curl == "-fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh\n", "a Yes: the one-line install ran (its stand-in): %r %r" % (curl, ran()))
ok("Installed fewer 9.9.9 (a stand-in)" in (s["result"] or "") and (s["result"] or "").endswith("Fewer is installed. Open a new chat to use it: a chat keeps the setup it began with."), "a Yes: what it printed, and open a new chat: %r" % s["result"])
ok(s["code"] == 0 and s["requests"] == 0, "/fewer-install starts no model request: %r" % {k: s[k] for k in ("code", "requests", "err")})
# no network (curl fails), and no curl on PATH: `curl | sh` ends with 0 having done nothing
for what, env in (("no network", None), ("no curl on PATH", cenv(PATH=nocurl))):
    reset("fail")
    s = sdk("/fewer-install", PLUG, answer=YES, env=env)
    r = s["result"] or ""
    ok(len(s["asked"]) == 1 and not ran() and r.endswith("Fewer's install did not finish. To try again, run in a terminal:\n  " + SH_LINE) and "Fewer is installed" not in r, "%s: the install did not finish, and it says so: %r" % (what, r))
# the program put in, its setup stopped (Claude Code's `claude` not on PATH): fewer install, and why
reset("noclaude")
s = sdk("/fewer-install", PLUG, answer=YES)
r = s["result"] or ""
ok(ran() == "stand-in install ran: --yes\n" and "Fewer's program is installed (fewer 9.9.9), but Fewer is not set up in Claude Code yet. Its setup needs Claude Code's `claude` command on your PATH" in r and r.endswith("To set it up, open a new terminal and run:\n  fewer install") and "Fewer is installed." not in r, "the setup stopped with no claude: fewer install, and why: %r" % r)
os.remove(RAN)
s = sdk("/fewer-install", PLUG, answer=YES)
# (Claude Code shows a plugin command's text after the plugin's name: "fewer: ")
ok(not s["asked"] and not ran() and s["result"] in [p + "Fewer's program is installed (fewer 9.9.9), but Fewer is not set up in Claude Code yet. To set it up, open a new terminal and run:\n  fewer install" for p in ("", "fewer: ")], "the next /fewer-install: not set up yet (not \"installed already\"), no question, nothing run: %r" % s["result"])
# Fewer there already, where the one-line install puts it: on, then turned off
reset()
os.makedirs(local_bin, exist_ok=True)
os.symlink(SEARCH, os.path.join(local_bin, "fewer"))
with open(fewer_config, "a") as f:
    f.write("savers.on = 2026-11-29T10:00:00\n")
s = sdk("/fewer-install", PLUG, answer=YES)
ok(not s["asked"] and not ran() and not os.path.exists(CURL_ARGS), "Fewer there already: no question, nothing run: %r" % s["asked"])
ok(re.fullmatch(r"(fewer: )?Fewer is installed already \(fewer \d[^)]*\)\. To get the newest version, run in a terminal:\n  fewer update", s["result"] or ""), "Fewer there already: says so and names fewer update: %r" % s["result"])
with open(fewer_config, "a") as f:
    f.write("savers.off = 2026-11-30T09:00:00\n")
s = sdk("/fewer-install", PLUG, answer=YES)
ok(not s["asked"] and not ran() and re.search(r"\), and turned off\. To turn it on, run in a terminal:\n  fewer on\n", s["result"] or ""), "Fewer there and off: says so and names fewer on: %r" % s["result"])
reset()

# ---------------------------------------------------------------------------- the marketplace, from its folder
mstore = os.path.join(WORK, "market-store")
write_line(mstore, "Fewer: on since Nov 29")
code, out, err, _ = run_claude(["plugin", "marketplace", "add", REPO])
ok(code == 0, "plugin marketplace add (the repo's folder): %d %r %r" % (code, out[-500:], err[-500:]))
code, out, err, _ = run_claude(["plugin", "install", "fewer@fewer"])
ok(code == 0, "plugin install fewer@fewer: %d %r %r" % (code, out[-500:], err[-500:]))
# (Claude Code's list of installed plugins, as Fewer's start hook reads it: kept for that part)
REGISTRY = os.path.join(claude_dir, "plugins", "installed_plugins.json")
registry_with = open(REGISTRY).read() if os.path.exists(REGISTRY) else ""
ok('"fewer@fewer"' in registry_with, "plugin install lists fewer@fewer in Claude Code's plugins/installed_plugins.json: %r" % registry_with[:300])
code, out, err, _ = run_claude(["plugin", "list", "--json"])
try:
    listed = json.loads(out)
except ValueError:
    listed = []
mine = [p for p in (listed if isinstance(listed, list) else listed.get("plugins", [])) if isinstance(p, dict) and p.get("id") == "fewer@fewer"]
ok(len(mine) == 1 and plugin_version in (mine[0].get("version"), mine[0].get("folderVersion")) and mine[0].get("enabled") is True and not mine[0].get("errors"), "plugin list: fewer@fewer, version %s, on, no error: %r" % (plugin_version, mine or out[-500:]))
debug = os.path.join(WORK, "debug-market.txt")
s = sdk("hi", ["--debug-file", debug], env=cenv(FEWER_HOME=mstore))
text, bad = problems(debug)
ok(s["code"] == 0 and "hooks module fewer@fewer loaded" in text and not bad and s["invalidates"] >= 1, "a session loads fewer@fewer from the marketplace and reads the line: %r %r" % ({k: s[k] for k in ("code", "invalidates", "err")}, bad[:3]))
code, out, err, _ = run_claude(["plugin", "uninstall", "fewer@fewer"])
ok(code == 0 and os.path.isfile(os.path.join(mstore, "line.json")), "plugin uninstall: %d %r %r; Fewer's store kept" % (code, out[-300:], err[-300:]))
registry_without = open(REGISTRY).read() if os.path.exists(REGISTRY) else ""
ok(registry_without and "fewer@" not in registry_without, "plugin uninstall takes fewer@fewer out of the list: %r" % registry_without[:300])

# ---------------------------------------------------------------------------- the line, from Fewer
store = os.path.join(WORK, "store")
os.makedirs(store)
on_at = time.time() - 2 * 86400
with open(os.path.join(store, "config"), "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(on_at)))
# (Claude Code's folder for Fewer, its list of installed plugins as `plugin install` left it above:
# the start hook counts the line only with the plugin installed; and as `plugin uninstall` left it)
def claude_folder(name, registry):
    d = os.path.join(WORK, name)
    os.makedirs(os.path.join(d, "plugins"))
    with open(os.path.join(d, "plugins", "installed_plugins.json"), "w") as f:
        f.write(registry)
    return d


fenv = safe.env(FEWER_HOME=store, FEWER_CLAUDE_DIR=claude_folder("claude-with-plugin", registry_with))
no_plugin = safe.env(FEWER_HOME=store, FEWER_CLAUDE_DIR=claude_folder("claude-no-plugin", registry_without))
LINE = os.path.join(store, "line.json")
local = time.localtime(on_at)
day = time.strftime("%b ", local) + str(local.tm_mday) + ("" if local.tm_year == time.localtime().tm_year else ", %d" % local.tm_year)
EXPECT = "Fewer: on since " + day


def fewer(*args, stdin=None, env=None):
    r = subprocess.run([SEARCH, *args], cwd=proj, env=env or fenv, input=stdin, capture_output=True, text=True, timeout=120)
    return r.returncode, r.stdout, r.stderr


def line_now():
    try:
        return json.load(open(LINE))
    except (OSError, ValueError):
        return None


def wait_line(text, seconds=30):
    end = time.time() + seconds
    while time.time() < end:
        j = line_now()
        if j and j.get("text") == text:
            return True
        time.sleep(0.2)
    return False


code, out, err = fewer("tokens")
j = line_now() or dict()
ok(code == 0 and j.get("v") == 1 and j.get("text") == EXPECT and len(EXPECT) < 60, "fewer tokens writes the line, %r: %d %r %r" % (EXPECT, code, j, err[-300:]))
ok(re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", j.get("at", "")), "line.json says when it was counted: %r" % j.get("at"))
was = (open(LINE, "rb").read(), os.stat(LINE).st_mtime_ns)
code, out, err = fewer("tokens", "--here")
ok(code == 0 and (open(LINE, "rb").read(), os.stat(LINE).st_mtime_ns) == was, "fewer tokens --here leaves the line (all projects') as it is")
os.utime(LINE, (0, 0))
code, out, err = fewer("tokens", "--line")
ok(code == 0 and out == "" and os.stat(LINE).st_mtime > time.time() - 60 and (line_now() or {}).get("text") == EXPECT, "fewer tokens --line writes the line and prints nothing: %d %r %r" % (code, out, err[-300:]))
# the start hook without the plugin: no count, even when the line is due
start = json.dumps(dict(session_id="plugin-check-1", transcript_path="/dev/null", cwd=proj, hook_event_name="SessionStart", source="startup"))
write_line(store, "STALE")
old = time.time() - 11 * 60
os.utime(LINE, (old, old))
code, out, err = fewer("hook", "start", stdin=start, env=no_plugin)
time.sleep(2)
ok(code == 0 and (line_now() or {}).get("text") == "STALE" and abs(os.stat(LINE).st_mtime - old) < 2, "without the plugin, fewer hook start counts no line: %r" % line_now())
# the start hook: the line counted again in the background when due, the hook not waiting for it
# (the count saves Claude Code's chats first: it waits while a save holds the store's lock, held
# here on purpose)
write_line(store, "STALE")
os.utime(LINE, (time.time() - 11 * 60, time.time() - 11 * 60))
os.makedirs(os.path.join(store, "raw"), exist_ok=True)
lock = open(os.path.join(store, "raw", "sessions.lock"), "a+")
fcntl.flock(lock, fcntl.LOCK_EX)
t0 = time.time()
code, out, err = fewer("hook", "start", stdin=start)
took = time.time() - t0
held = (line_now() or {}).get("text")
time.sleep(1)
held_later = (line_now() or {}).get("text")
fcntl.flock(lock, fcntl.LOCK_UN)
lock.close()
ok(code == 0 and took < 10 and held == "STALE" and held_later == "STALE", "fewer hook start does not wait for the line's count (%.2f s; the count held up: %r, %r)" % (took, held, held_later))
ok(wait_line(EXPECT), "fewer hook start: the line counted again in the background once it could: %r" % line_now())
# within 10 minutes: no new count
write_line(store, "FRESH")
code, out, err = fewer("hook", "start", stdin=start)
time.sleep(3)
ok(code == 0 and (line_now() or {}).get("text") == "FRESH", "fewer hook start: no new count within 10 minutes: %r" % line_now())
# on; off while the start hook's count runs (held up by a save, as after an update, when the first
# count is long): no line once that count ends; off again; memory clear
code, out, err = fewer("on")
ok(code == 0 and os.stat(LINE).st_mtime < 86400 and (line_now() or {}).get("text") == "FRESH", "fewer on: the line due at the next start, its text kept: %d %r %r" % (code, out[-300:], err[-300:]))
lock = open(os.path.join(store, "raw", "sessions.lock"), "a+")
fcntl.flock(lock, fcntl.LOCK_EX)
fewer("hook", "start", stdin=start)
time.sleep(1)
code, out, err = fewer("off")
off_text, off_time = (line_now() or {}).get("text"), os.stat(LINE).st_mtime_ns
fcntl.flock(lock, fcntl.LOCK_UN)
lock.close()
end = time.time() + 30
while time.time() < end and os.stat(LINE).st_mtime_ns == off_time:
    time.sleep(0.2)
counted = os.stat(LINE).st_mtime_ns != off_time
time.sleep(1.5)
ok(code == 0 and off_text == "" and counted and (line_now() or {}).get("text") == "", "fewer off while the start hook's count runs: no line once the count ends (it ended: %r): %d %r %r %r" % (counted, code, out[-300:], err[-300:], line_now()))
code, out, err = fewer("off")
ok(code == 0 and (line_now() or {}).get("text") == "", "fewer off again (off already): no line: %d %r" % (code, out[-300:]))
code, out, err = fewer("tokens")
ok(code == 0 and (line_now() or {}).get("text") == "", "fewer tokens while Fewer is off: no line: %r" % line_now())
code, out, err = fewer("memory", "clear", "--yes")
ok(code == 0 and not os.path.exists(LINE), "fewer memory clear deletes the line too: %d %r" % (code, out[-400:]))

srv.shutdown()
print("plugin_check: Claude Code %s; claude plugin test: %s; the plugin directory's profile: %s" % (version, tests, directory))
if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("plugin_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("plugin_check: all passed (%d checks)" % checks)
