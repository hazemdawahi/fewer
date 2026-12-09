"""workflow_card_check.py SEARCH CLAUDE WORK: read-ahead's card for a message that asks for a
workflow (1.3; ahead.rs workflow_asked, ondemand.rs WORKFLOW_AHEAD) reaches Claude with the
message, in the first request of the session, both in a plain `claude -p` session and in one
started the way the VS Code extension and the Agent SDK start Claude Code (--input-format
stream-json).

It runs a real Claude Code (CLAUDE: a Claude Code program, linked or copied into WORK; made with
2.1.332) against a made-up API on 127.0.0.1, so no model runs and nothing leaves the machine;
every process with a made-up HOME (safe_env.py). In that home Fewer is installed as a person
installs it (`fewer install claude --yes`; its plugin from this repository's folder, added as the
marketplace first, so nothing is fetched). The made-up model answers every request "ok". The
project holds bench M2's twenty modules (ledger/l01.py to ledger/l20.py, made up here).
- M2's job (bench/bench.py's own text), `claude -p`: the session's first request with tools holds
  the job, what it names read ahead (HEAD's line), and the card once, after them;
- the same job, sent as a stream-json message: the same;
- a message that asks for no workflow and names five modules: what it names read ahead, no card;
- M2's job with `ahead = off` in Fewer's config: neither the card nor anything read ahead;
- M2's job with `workflow_card = off`: what it names read ahead, no card.
tests/workflow_card_cli.rs holds the hook to the words this check looks for (CARD_HEAD,
CARD_END). It prints the Claude Code version it ran and the sizes it found.
"""
import http.server, importlib.util, json, os, re, shutil, subprocess, sys, threading

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, CLAUDE_SRC, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
if safe_env.instructions_above(WORK):
    raise SystemExit("workflow_card_check: WORK lies under a folder with Claude Code instructions (%s), which every session here would read: give a WORK outside it, as one under /tmp" % safe_env.instructions_above(WORK))
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0

# The card's first and last words (ondemand.rs WORKFLOW_AHEAD), and read-ahead's line (ahead.rs HEAD)
CARD_HEAD = "fewer, before your first reply: your message asks for a workflow. A plain fan-out script for Claude Code's Workflow tool:"
CARD_END = "check a file yourself where a report is missing, unsure or may be wrong."
AHEAD = "fewer, before your first reply: what your message names, read and run just now in this folder"
M2 = json.loads(re.search(r'^    "M2": ("[^\n]*"),$', open(os.path.join(REPO, "bench", "bench.py")).read(), re.M).group(1))
PLAIN = "Read ledger/l01.py to ledger/l05.py and list each function that divides."


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


def texts(content):
    """The texts of a message's content (a string, or its text blocks)."""
    if isinstance(content, str):
        return [content]
    return [b.get("text", "") for b in content or [] if isinstance(b, dict) and b.get("type") == "text"]


def messages_text(req):
    return "\n".join(t for m in req.get("messages") or [] for t in texts(m.get("content")))


# ---------------------------------------------------------------------------- a made-up API
REQS = []
LOCK = threading.Lock()


def sse(req, n):
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_cardcheck_%04d" % n, type="message", role="assistant", model=req.get("model", "m"), content=[], stop_reason=None, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1)))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="text_delta", text="ok"))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason="end_turn", stop_sequence=None), usage=dict(output_tokens=1))),
        ("message_stop", dict(type="message_stop")),
    ]
    return "".join("event: %s\ndata: %s\n\n" % (name, json.dumps(d)) for name, d in ev).encode()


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
        try:
            req = json.loads(self.rfile.read(n).decode("utf-8", "replace"))
        except ValueError:
            req = dict()
        if self.path.split("?")[0].endswith("/count_tokens"):
            return self.answer(200, "application/json", json.dumps(dict(input_tokens=1)).encode())
        with LOCK:
            n = len(REQS)
            REQS.append(req)
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(req, n))
        msg = dict(id="msg_cardcheck_%04d" % n, type="message", role="assistant", model=req.get("model", "m"), content=[dict(type="text", text="ok")], stop_reason="end_turn", stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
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
bin_dir = os.path.join(WORK, "bin")
os.makedirs(bin_dir)
os.symlink(SEARCH, os.path.join(bin_dir, "fewer"))
store = os.path.join(safe.home, ".fewer")
claude_dir = os.path.join(safe.home, ".claude")
os.makedirs(claude_dir)
proj = os.path.join(WORK, "proj")
for k in range(1, 21):
    body = "".join("def f%d_%d(a, b):\n    return a / b + %d\n\n\n" % (k, i, i) for i in range(30))
    os.makedirs(os.path.join(proj, "ledger"), exist_ok=True)
    with open(os.path.join(proj, "ledger", "l%02d.py" % k), "w") as f:
        f.write("RATE = %d\nOWNER = 'o%d'\n\n\n%s" % (k, k, body))
for args in (["init", "-q"], ["add", "-A"], ["-c", "user.name=card-check", "-c", "user.email=card-check@example.invalid", "commit", "-q", "-m", "start"]):
    subprocess.run(["git", *args], cwd=proj, check=True, env=safe.env())
BASE = dict(FEWER_HOME=store, FEWER_CLAUDE_DIR=claude_dir, FEWER_CLAUDE_BIN=claude, CLAUDE_CONFIG_DIR=claude_dir, PATH=bin_dir + ":" + ":".join(safe_env.SYSTEM_PATH),
            ANTHROPIC_API_KEY="sk-ant-api03-card-check-not-a-key", ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1],
            CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1")


def run(argv, timeout=300):
    r = subprocess.run(argv, cwd=proj, env=safe.env(**BASE), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout, r.stderr


def first_request(n, ask):
    """The first request since REQS[n] with tools whose messages hold `ask` (a title or summary
    request gives Claude no tools), or None."""
    found = [r for r in REQS[n:] if r.get("tools") and ask in messages_text(r)]
    return found[0] if found else None


def plain_session(ask):
    n = len(REQS)
    code, out, err = run([claude, "-p", ask, "--output-format", "json"])
    ok(code == 0, "claude -p: %d %r %r" % (code, out[-300:], err[-300:]))
    return first_request(n, ask)


def stream_session(ask):
    """A session the way the VS Code extension and the Agent SDK start Claude Code: stream-json in
    and out, the message sent as a user message on its input."""
    n = len(REQS)
    p = subprocess.Popen([claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"],
                         cwd=proj, env=safe.env(**BASE), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    timer = threading.Timer(300, p.kill)
    timer.start()
    p.stdin.write(json.dumps(dict(type="user", message=dict(role="user", content=[dict(type="text", text=ask)]))) + "\n")
    p.stdin.flush()
    result = None
    for line in p.stdout:
        try:
            j = json.loads(line)
        except ValueError:
            continue
        if j.get("type") == "result":
            result = j
            p.stdin.close()
    p.wait()
    timer.cancel()
    ok(p.returncode == 0 and result is not None, "stream-json session: %r %r" % (p.returncode, p.stderr.read()[-300:]))
    return first_request(n, ask)


# ---------------------------------------------------------------------------- Fewer, installed
code, out, err = run([claude, "--version"])
version = out.strip()
ok(code == 0 and version, "claude --version: %d %r %r" % (code, out, err[-300:]))
code, out, err = run([claude, "plugin", "marketplace", "add", REPO])
ok(code == 0, "plugin marketplace add (the repository's folder): %d %r %r" % (code, out[-300:], err[-300:]))
code, out, err = run([SEARCH, "install", "claude", "--yes"])
try:
    installed = json.load(open(os.path.join(claude_dir, "settings.json")))
except (OSError, ValueError):
    installed = dict()
ok(code == 0 and "UserPromptSubmit" in installed.get("hooks", dict()), "fewer install claude --yes: %d %r %r; its hooks: %r" % (code, out[-600:], err[-300:], sorted(installed.get("hooks", dict()))))
config = os.path.join(store, "config")
before = open(config).read() if os.path.exists(config) else ""

# ---------------------------------------------------------------------------- the sessions
sizes = []
for how, session in (("claude -p", plain_session), ("stream-json", stream_session)):
    r = session(M2)
    ok(r is not None, "%s, M2's job: a first request with tools that holds the job (%d requests in all)" % (how, len(REQS)))
    if r:
        t = messages_text(r)
        ok(t.count(CARD_HEAD) == 1 and CARD_END in t, "%s, M2's job: the card once in the first request's messages: %d times" % (how, t.count(CARD_HEAD)))
        ok(AHEAD in t and "l20.py" in t and t.find(AHEAD) < t.find(CARD_HEAD), "%s, M2's job: what it names read ahead, then the card" % how)
        ok(CARD_HEAD not in json.dumps(r.get("system")) + json.dumps(r.get("tools")), "%s, M2's job: the card is in the messages only, not in the system prompt or the tools" % how)
        sizes.append("%s: card %d characters at %d of the messages' %d" % (how, t.find(CARD_END) + len(CARD_END) - t.find(CARD_HEAD), t.find(CARD_HEAD), len(t)))
r = plain_session(PLAIN)
ok(r is not None and AHEAD in messages_text(r) and "l05.py" in messages_text(r) and CARD_HEAD not in messages_text(r) and CARD_END not in messages_text(r), "claude -p, a message that asks for no workflow: what it names read ahead, no card")
with open(config, "w") as f:
    f.write(before + "ahead = off\n")
r = plain_session(M2)
ok(r is not None and CARD_HEAD not in messages_text(r) and AHEAD not in messages_text(r), "claude -p, M2's job with ahead = off: neither the card nor anything read ahead")
with open(config, "w") as f:
    f.write(before + "workflow_card = off\n")
r = plain_session(M2)
ok(r is not None and CARD_HEAD not in messages_text(r) and CARD_END not in messages_text(r) and AHEAD in messages_text(r) and "l20.py" in messages_text(r), "claude -p, M2's job with workflow_card = off: what it names read ahead, no card")
with open(config, "w") as f:
    f.write(before)

print("workflow_card_check: Claude Code %s; %s" % (version, "; ".join(sizes)))
if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("workflow_card_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("workflow_card_check: all passed (%d checks)" % checks)
