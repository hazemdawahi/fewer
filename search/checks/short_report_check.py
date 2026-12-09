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
Then a main chat starts the same helper in the background (how Claude Code starts helpers by
default now): its report reaches the main chat past PostToolUse, in Claude Code's notification, a
message of its own. Fewer's plugin (plugin/, loaded with --plugin-dir; Fewer's program where the
plugin looks for it, FEWER_BIN_DIR) runs `fewer hook agent-done` on the report (agent.report):
- with the plugin and `short_report = on`: the Agent tool's own result is Claude Code's note that
  the helper started; the notification's result has no note's line, and in their place Fewer's
  line with `fewer notes KEY`, which prints both lines word for word; no fault of the plugin in
  Claude Code's debug log;
- with the plugin and the switch not set: the notification has the reply as the helper wrote it,
  no notes are kept, and the plugin ran no program;
- with the switch on and no plugin: the reply as the helper wrote it too, and no notes are kept
  (Fewer's hook alone does not see a background helper's report: nothing lost, nothing saved);
- with the plugin and `remember = on` alone (no `short_report`): the plugin runs Fewer's hook on
  the report too, which keeps the helper's notes and gives nothing back: the notification has the
  reply as the helper wrote it, and both notes are in Fewer's store;
- with the plugin and the switch on, the Agent call saying nothing of the background (as a model
  that leaves it to Claude Code writes it): whichever way Claude Code starts the helper, the main
  chat gets its report once, without the notes' lines. The last line says which way it was.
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
# (a background helper's report as the main chat's request has it: Claude Code's notification)
NOTICES = []
ASKED = "SPAWN-HELPER: have a helper review a.py and b.py and report each RATE."
ASKED_BEHIND = "SPAWN-HELPER IN-THE-BACKGROUND: have a helper review a.py and b.py and report each RATE."
ASKED_EITHER = "SPAWN-HELPER NO-WORD-ON-THE-BACKGROUND: have a helper review a.py and b.py and report each RATE."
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
        elif "SPAWN-HELPER" in first and "<task-notification>" in last:
            # (a helper in the background has ended: Claude Code's notification of it carries its
            # report, in a message of its own)
            NOTICES.append("\n".join(texts_of(users[-1])))
            block = dict(type="text", text="read")
        elif "SPAWN-HELPER" in first and "tool_result" not in last and ("Agent" in names or "Task" in names):
            time.sleep(MAIN_SECS)
            call = dict(description="a review", prompt=JOB, subagent_type="general-purpose", run_in_background="IN-THE-BACKGROUND" in first)
            if "NO-WORD-ON-THE-BACKGROUND" in first:
                # (the call as a model that leaves it to Claude Code writes it)
                del call["run_in_background"]
            block = dict(type="tool_use", id="toolu_01ShortCheckMainAgentCall01", name="Agent" if "Agent" in names else "Task", input=call)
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

# ---------------------------------------------------------------------------- a helper in the background
# (how Claude Code starts helpers by default now) Its report reaches the main chat past
# PostToolUse, in Claude Code's notification of it. With Fewer's plugin, whose agent.report hook
# runs `fewer hook agent-done` on the report, it is cut as a foreground helper's result is.
PLUGIN = os.path.normpath(os.path.join(HERE, "..", "..", "plugin"))
# (Fewer's program where the plugin looks for it: FEWER_BIN_DIR; Fewer on, as its install records it)
bin_dir = os.path.join(WORK, "fewer-bin")
os.makedirs(bin_dir)
os.symlink(SEARCH, os.path.join(bin_dir, "fewer"))
FEWER_ON = "savers.on = 2026-12-09T00:00:00\n"
notes_dir = os.path.join(safe.store, "notes")


def behind(config, label, plugin=True, asked=ASKED_BEHIND):
    """One main chat with `config` as Fewer's config whose helper runs in the background (or, with
    another `asked`, as that says), with Fewer's plugin or without it: how Claude Code ended, its
    debug log, and the log's lines that say the plugin failed in some way."""
    del RESULTS[:], JOBS[:], REQS[:], NOTICES[:]
    with open(os.path.join(safe.store, "config"), "w") as f:
        f.write(config)
    debug = os.path.join(WORK, "debug-%s.log" % label)
    args = [claude, "-p", asked, "--output-format", "stream-json", "--verbose", "--debug-file", debug] + (["--plugin-dir", PLUGIN] if plugin else [])
    r = subprocess.run(args, cwd=proj, env=dict(cenv(), FEWER_BIN_DIR=bin_dir), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=240)
    # (the check's own folder may hold any word: taken out of the lines first)
    text = (open(debug).read() if os.path.exists(debug) else "").replace(WORK, "WORK")
    mine = [l for l in text.splitlines() if re.search(r"fewer@inline|\(fewer\)|fewer \(user|\] fewer: ", l)]
    return r, text, [l[:400] for l in mine if re.search(r"skipped|threw|refused|timed out|did not load|not loaded|crash|withheld|no implementation|fail|error", l, re.I)]


def noted():
    """What the plugin wrote down of the smaller main chat in the session that just ended
    (plugin-log.json in Fewer's store: for Fewer's own checks and the benchmark)."""
    try:
        with open(os.path.join(safe.store, "plugin-log.json")) as f:
            return [n.get("what", "") for n in json.load(f) if "the smaller main chat" in n.get("what", "")]
    except (OSError, ValueError):
        return []


# with the plugin and the switch on
r, text, bad = behind(FEWER_ON + "short_report = on\n", "behind-on")
ok(r.returncode == 0, "behind, on: Claude Code ended with %d: %r %r" % (r.returncode, r.stdout[-600:], r.stderr[-300:]))
ok(len(JOBS) == 1 and JOB in JOBS[0] and "end your reply with the line `Notes per file:`" in JOBS[0] and "fewer's name for this job: " in JOBS[0] and "The main chat is given only what your reply says above that line" in JOBS[0],
   "behind, on: the helper's job holds Fewer's ask for its notes and a short report: %r" % [j[-900:] for j in JOBS])
ok(len(RESULTS) == 1 and "agentId: " in RESULTS[0] and "RATE is 1" not in RESULTS[0], "behind, on: the Agent tool's own result is Claude Code's note that the helper started, with no report in it: %r" % RESULTS)
got = NOTICES[0] if NOTICES else ""
ok(len(NOTICES) == 1 and "<result>RATE is 1 in both.\n\nNotes per file:\nfewer: this helper's notes on 2 files are in fewer's store, not shown here: `fewer notes " in got and "- a.py" not in got and "- b.py" not in got,
   "behind, on: Claude Code's notification has the helper's report without its notes' lines, Fewer's line in their place: %r" % NOTICES)
ok("<task-notification>" in got and "<status>completed</status>" in got and "prints them (with FILE... after it: those files' only).</result>" in got, "behind, on: the rest of the notification is Claude Code's own: %r" % got)
key = (re.search(r"`fewer notes ([0-9a-f]+-\d+)`", got) or [None, ""])[1]
n = fewer("notes", key)
ok(n.returncode == 0 and n.stdout == "- a.py: RATE 1, line 1.\n- b.py: RATE 1, line 1.\n", "behind, on: fewer notes KEY prints the lines taken out, word for word: %d %r %r" % (n.returncode, n.stdout, n.stderr))
ok("hooks module fewer@inline loaded" in text and "$.process.run (fewer)" in text and not bad, "behind, on: the session loaded Fewer's plugin, which ran Fewer's program, and no fault of it is in the debug log: %r" % bad[:5])
ok(len(noted()) == 1 and re.fullmatch(r"the smaller main chat: a background helper's report without its kept notes \(%d characters: \d+\)" % len(REPLY), noted()[0]), "behind, on: the plugin wrote down what it did, the two sizes: %r" % noted())

# with the plugin and the switch not set
shutil.rmtree(notes_dir)
r, text, bad = behind(FEWER_ON, "behind-off")
ok(r.returncode == 0, "behind, off: Claude Code ended with %d: %r" % (r.returncode, r.stderr[-300:]))
ok(len(JOBS) == 1 and JOB in JOBS[0] and "Notes per file" not in JOBS[0] and "The main chat is given only" not in JOBS[0], "behind, off: the helper's job has no ask: %r" % [j[:300] + " ... " + j[-400:] for j in JOBS])
got = NOTICES[0] if NOTICES else ""
ok(len(NOTICES) == 1 and "<result>" + REPLY + "</result>" in got and "fewer notes" not in got, "behind, off: Claude Code's notification has the reply as the helper wrote it: %r" % NOTICES)
ok(not os.path.exists(notes_dir), "behind, off: no notes are kept")
ok("hooks module fewer@inline loaded" in text and "$.process.run (fewer)" not in text and not bad and not noted(), "behind, off: the session loaded Fewer's plugin, which ran no program and wrote nothing down of the smaller main chat, and no fault of it is in the debug log: %r %r" % (bad[:5], noted()))

# with the switch on and no plugin: Fewer's hook alone does not see a background helper's report
r, text, bad = behind("short_report = on\n", "behind-no-plugin", plugin=False)
got = NOTICES[0] if NOTICES else ""
ok(r.returncode == 0 and len(JOBS) == 1 and "fewer's name for this job: " in JOBS[0], "behind, on, no plugin: Claude Code ended with %d, the helper's job holding Fewer's ask: %r" % (r.returncode, [j[-400:] for j in JOBS]))
ok(len(NOTICES) == 1 and "<result>" + REPLY + "</result>" in got and "fewer notes" not in got and not os.path.exists(notes_dir),
   "behind, on, no plugin: Claude Code's notification has the reply as the helper wrote it, and no notes are kept (nothing lost, nothing saved): %r" % NOTICES)

# with the plugin and `remember = on` alone: Fewer's hook is run on the report too, keeps the
# helper's notes and gives nothing back, so the main chat gets the report as the helper wrote it
r, text, bad = behind(FEWER_ON + "remember = on\n", "behind-remember")
got = NOTICES[0] if NOTICES else ""
ok(r.returncode == 0 and len(JOBS) == 1 and "end your reply with the line `Notes per file:`" in JOBS[0] and "fewer's name for this job: " in JOBS[0] and "The main chat is given only" not in JOBS[0],
   "behind, remember: Claude Code ended with %d, the helper's job holding Fewer's ask for its notes and no ask for a short report: %r" % (r.returncode, [j[-600:] for j in JOBS]))
ok(len(NOTICES) == 1 and "<result>" + REPLY + "</result>" in got and "fewer notes" not in got, "behind, remember: Claude Code's notification has the reply as the helper wrote it: %r" % NOTICES)


def kept_notes():
    """The notes in Fewer's store: (file, note) each, in order."""
    out = []
    for name in sorted(os.listdir(notes_dir)) if os.path.isdir(notes_dir) else []:
        if name.endswith(".jsonl"):
            with open(os.path.join(notes_dir, name)) as f:
                out += [(n.get("path"), n.get("note")) for n in map(json.loads, f.read().splitlines())]
    return sorted(out)


ok(kept_notes() == [("a.py", "RATE 1, line 1."), ("b.py", "RATE 1, line 1.")], "behind, remember: the background helper's notes are in Fewer's store: %r" % kept_notes())
ok("hooks module fewer@inline loaded" in text and "$.process.run (fewer)" in text and not bad and not noted(), "behind, remember: the plugin ran Fewer's program, wrote nothing down of the smaller main chat, and no fault of it is in the debug log: %r %r" % (bad[:5], noted()))

# with the plugin and the switch on, the call saying nothing of the background: whichever way
# Claude Code starts the helper, the main chat gets its report once, without the notes' lines
r, text, bad = behind(FEWER_ON + "short_report = on\n", "either", asked=ASKED_EITHER)
came = [t for t in RESULTS + NOTICES if "RATE is 1 in both." in t]
ok(r.returncode == 0 and len(came) == 1 and "\nfewer: this helper's notes on 2 files are in fewer's store, not shown here: `fewer notes " in came[0] and "- a.py" not in came[0] and "- b.py" not in came[0] and not bad,
   "a call with no word on the background: the main chat got the helper's report once, without its notes' lines: %d %r %r" % (r.returncode, RESULTS + NOTICES, bad[:5]))
default = "in the background" if NOTICES else "in the foreground"

for f in fails:
    print("FAIL: " + f)
print("short_report_check: Claude Code %s (a helper whose call says nothing of the background ran %s); %d checks, %s" % (version, default, checks, "%d FAILED" % len(fails) if fails else "all passed"))
sys.exit(1 if fails else 0)
