"""short_report_check.py SEARCH CLAUDE WORK: the smaller main chat (`short_report = on` in Fewer's
config, 1.3), with a real Claude Code (CLAUDE: a Claude Code program, linked or copied into WORK;
made with 2.1.332) against a made-up API on 127.0.0.1, so no model runs and nothing leaves the
machine; every process with a made-up HOME (safe_env.py). Fewer's helper hooks (`fewer hook
agent-job`, `fewer hook agent-done`) are in the made-up Claude Code settings as `fewer install`
writes them. A main chat starts one helper in the foreground (the Agent tool); the helper reads
two files and replies with its findings and, under `Notes per file:`, a line for each file.
- with `short_report = on`: the helper's job holds Fewer's ask (the notes, then the short report);
  the Agent tool's result as the main chat's next request carries it has no note's line, and in
  their place Fewer's line with `fewer notes KEY` (Claude Code takes a PostToolUse hook's
  updatedToolOutput for the Agent tool, in the tool's own shape); `fewer notes KEY` prints both
  lines word for word, and `fewer notes KEY FILE` that file's;
- with the switch not set: the job has no ask, the result is the reply as the helper wrote it,
  and no notes are kept.
The made-up API answers as slowly as a model does (seconds for the main chat's reply, a moment for
each of the helper's): Claude Code writes a chat's lines to its file a moment after they happen,
and Fewer's hooks read the person's message and the helper's reads from those files.
It prints the Claude Code version it ran.
"""
import http.server, importlib.util, json, os, re, shutil, subprocess, sys, threading, time

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, CLAUDE_SRC, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


mcpc, safe_env = load("mcpc"), load("safe_env")
# (a real Claude Code reads the instructions of every folder above its own, whatever HOME says)
if safe_env.instructions_above(WORK):
    raise SystemExit("short_report_check: WORK lies under a folder with Claude Code instructions (%s), which every session here would read: give a WORK outside it, as one under /tmp" % safe_env.instructions_above(WORK))
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


# ---------------------------------------------------------------------------- a made-up API
# (the main chat's reply that starts the helper comes after MAIN_SECS, each of the helper's
# after HELPER_SECS)
MAIN_SECS, HELPER_SECS = 2.0, 0.5
REQS = []
# (the helper's job as it got it; the Agent tool's result as the main chat's next request has it)
JOBS = []
RESULTS = []
ASKED = "SPAWN-HELPER: have a helper review a.py and b.py and report each RATE."
JOB = "HELPER-TASK: review a.py and b.py, reading each one whole, and report each RATE."
REPLY = "RATE is 1 in both.\n\nNotes per file:\n- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1."
proj = os.path.join(WORK, "proj")


def sse(req, block, stop):
    """One reply of the made-up API as a stream (each with an id of its own: Claude Code takes
    two replies with one id for one message)."""
    usage = dict(input_tokens=1, output_tokens=1)
    tool = block["type"] == "tool_use"
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_short_%04d" % len(REQS), type="message", role="assistant", model=req.get("model", "m"), content=[], stop_reason=None, stop_sequence=None, usage=usage))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(block, input=dict()) if tool else dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="input_json_delta", partial_json=json.dumps(block["input"])) if tool else dict(type="text_delta", text=block["text"]))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason=stop, stop_sequence=None), usage=dict(output_tokens=1))),
        ("message_stop", dict(type="message_stop")),
    ]
    return "".join("event: %s\ndata: %s\n\n" % (n, json.dumps(d)) for n, d in ev).encode()


def texts_of(content):
    """The texts of a message's content, a tool result's too."""
    if isinstance(content, str):
        return [content]
    out = []
    for b in content or []:
        if isinstance(b, dict) and b.get("type") == "text":
            out.append(b.get("text", ""))
        if isinstance(b, dict) and b.get("type") == "tool_result":
            out += texts_of(b.get("content"))
    return out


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
        users = [m.get("content") for m in req.get("messages") or [] if m.get("role") == "user"]
        said = [json.dumps(c) for c in users] or [""]
        first, last = said[0], said[-1]
        names = [t.get("name") for t in req.get("tools") or []]
        block, stop = dict(type="text", text="ok"), "end_turn"
        if "HELPER-TASK" in first:
            # (the helper's own chat begins with its job: it reads a.py, then b.py, then replies)
            time.sleep(HELPER_SECS)
            if len(users) == 1:
                JOBS.append("\n".join(texts_of(users[0])))
            results = sum(1 for c in users if isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c))
            if results < 2:
                # (ids as the API makes them: Claude Code refuses ids it keeps for its own calls)
                block = dict(type="tool_use", id="toolu_01ShortCheckHelperRead0000%d" % results, name="Read", input=dict(file_path=os.path.join(proj, ("a.py", "b.py")[results])))
                stop = "tool_use"
            else:
                block = dict(type="text", text=REPLY)
        elif "SPAWN-HELPER" in first and "tool_result" not in last and ("Agent" in names or "Task" in names):
            time.sleep(MAIN_SECS)
            block = dict(type="tool_use", id="toolu_01ShortCheckMainAgentCall01", name="Agent" if "Agent" in names else "Task",
                         input=dict(description="a review", prompt=JOB, subagent_type="general-purpose", run_in_background=False))
            stop = "tool_use"
        elif "SPAWN-HELPER" in first and "tool_result" in last:
            RESULTS.append("\n".join(texts_of(users[-1])))
            block = dict(type="text", text="done")
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(req, block, stop))
        msg = dict(id="msg_short_%04d" % len(REQS), type="message", role="assistant", model=req.get("model", "m"), content=[block], stop_reason=stop, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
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
os.makedirs(proj)
for name in ("a.py", "b.py"):
    with open(os.path.join(proj, name), "w") as f:
        f.write("RATE = 1\n")
claude_dir = os.path.join(safe.home, ".claude")
os.makedirs(claude_dir)
# (the two hooks of a helper's job and result, as `fewer install` writes them: savers.rs)
hook = lambda which: dict(matcher="Agent", hooks=[dict(type="command", command="%s hook %s" % (SEARCH, which))])
with open(os.path.join(claude_dir, "settings.json"), "w") as f:
    json.dump(dict(hooks=dict(PreToolUse=[hook("agent-job")], PostToolUse=[hook("agent-done")])), f)


def cenv():
    return safe.env(CLAUDE_CONFIG_DIR=claude_dir, ANTHROPIC_API_KEY="sk-ant-api03-short-report-check-not-a-key", ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1],
                    CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1", TERM="xterm-256color", PATH=":".join(safe_env.SYSTEM_PATH))


def chat(config, label):
    """One main chat with `config` as Fewer's config: how Claude Code ended, and its debug log's
    lines that say a hook's output was not the tool's own shape."""
    del RESULTS[:], JOBS[:], REQS[:]
    with open(os.path.join(safe.store, "config"), "w") as f:
        f.write(config)
    debug = os.path.join(WORK, "debug-%s.log" % label)
    r = subprocess.run([claude, "-p", ASKED, "--output-format", "stream-json", "--verbose", "--debug-file", debug], cwd=proj, env=cenv(), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=240)
    text = open(debug).read() if os.path.exists(debug) else ""
    return r, [l[:400] for l in text.splitlines() if "output shape" in l]


def fewer(*args):
    return subprocess.run([SEARCH, *args], cwd=proj, env=safe.env(), capture_output=True, text=True, timeout=60)


version = subprocess.run([claude, "--version"], cwd=proj, env=cenv(), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=60).stdout.strip()
ok(version, "claude --version")

# ---------------------------------------------------------------------------- the switch on
r, shape = chat("short_report = on\n", "on")
ok(r.returncode == 0, "on: Claude Code ended with %d: %r %r" % (r.returncode, r.stdout[-600:], r.stderr[-300:]))
ok(len(JOBS) == 1 and JOB in JOBS[0] and "end your reply with the line `Notes per file:`" in JOBS[0] and "fewer's name for this job: " in JOBS[0] and "The main chat is given only what your reply says above that line" in JOBS[0],
   "on: the helper's job holds Fewer's ask for its notes and a short report: %r" % [j[-900:] for j in JOBS])
got = RESULTS[0] if RESULTS else ""
ok(len(RESULTS) == 1 and "\n  RATE is 1 in both.\n  \n  Notes per file:\n  fewer: this helper's notes on 2 files are in fewer's store, not shown here: `fewer notes " in got and "- a.py" not in got and "- b.py" not in got,
   "on: the main chat got the helper's reply without its notes' lines, Fewer's line in their place: %r" % RESULTS)
ok("[Subagent hand-back]" in got and "<tools-used-before-summary>Read</tools-used-before-summary>" in got and "\nagentId: " in got, "on: the rest of the Agent tool's result is Claude Code's own: %r" % got)
ok(not shape, "on: Claude Code took the hook's output as the Agent tool's own shape: %r" % shape)
key = (re.search(r"`fewer notes ([0-9a-f]+-\d+)`", got) or [None, ""])[1]
n = fewer("notes", key)
ok(n.returncode == 0 and n.stdout == "- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.\n", "on: fewer notes KEY prints the lines taken out, word for word: %d %r %r" % (n.returncode, n.stdout, n.stderr))
n = fewer("notes", key, "b.py")
ok(n.returncode == 0 and n.stdout == "- b.py: RATE 1, line 1.\n", "on: fewer notes KEY FILE prints that file's: %d %r %r" % (n.returncode, n.stdout, n.stderr))
n = fewer("notes", "0" * 32 + "-1")
ok(n.returncode == 1 and n.stdout == "" and n.stderr.startswith("fewer notes: no notes kept under "), "fewer notes with a key that has none: %d %r %r" % (n.returncode, n.stdout, n.stderr))

# ---------------------------------------------------------------------------- the switch not set
shutil.rmtree(os.path.join(safe.store, "notes"))
r, shape = chat("", "off")
ok(r.returncode == 0, "off: Claude Code ended with %d: %r" % (r.returncode, r.stderr[-300:]))
ok(len(JOBS) == 1 and JOB in JOBS[0] and "Notes per file" not in JOBS[0] and "The main chat is given only" not in JOBS[0], "off: the helper's job has no ask: %r" % [j[:300] + " ... " + j[-400:] for j in JOBS])
got = RESULTS[0] if RESULTS else ""
ok(len(RESULTS) == 1 and "\n  RATE is 1 in both.\n  \n  Notes per file:\n  - a.py: RATE 1, line 1.\n  - b.py: RATE 1, line 1.\nagentId: " in got and "fewer notes" not in got, "off: the main chat got the reply as the helper wrote it: %r" % RESULTS)
ok(not os.path.exists(os.path.join(safe.store, "notes")), "off: no notes are kept")

for f in fails:
    print("FAIL: " + f)
print("short_report_check: Claude Code %s; %d checks, %s" % (version, checks, "%d FAILED" % len(fails) if fails else "all passed"))
sys.exit(1 if fails else 0)
