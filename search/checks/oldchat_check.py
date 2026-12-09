"""oldchat_check.py SEARCH CLAUDE WORK: what a chat gets of fewer when it is reopened. Claude
Code keeps the system prompt a chat began with (2.1.332): a chat begun before fewer was on keeps
Claude Code's own when it is reopened with fewer on, and gets fewer's hooks (its start card,
shorter outputs, read-ahead), not its rules; a chat begun with fewer keeps fewer's rules. (Giving
an old chat the rules as context was measured on 2026-11-30: about 1,200 tokens more a task and
no step saved, so fewer does not.) It runs a real Claude Code (CLAUDE: a Claude Code program,
linked or copied into WORK) against a made-up API on 127.0.0.1, so no model runs and nothing
leaves the machine; every process with a made-up HOME and agents' folders (safe_env.py):
- chat 1, before fewer: `claude -p` in a project; its request holds no lean rules;
- `fewer on`; chat 1 reopened the terminal's way (`claude -p --continue`) and the VS Code way
  (`--resume ID` with stream-json input, as the extension sends it): each request holds chat 1's
  questions (the history kept) and fewer's start card (the SessionStart hook), not its rules;
- a new chat with fewer on: the rules in its system prompt and the card, none of chat 1; reopened:
  the same;
- `fewer off`; chat 1 reopened again: the history kept, no rules, no new start card;
- fewer in a project's own .claude (as bench.py installs it): the same for a chat begun there.
It prints the Claude Code version it ran. Each request is kept only for the markers it is
checked for (OLDCHAT_KEEP=1 keeps their bodies in WORK/requests): no request's headers are kept
or printed.
"""
import http.server, importlib.util, json, os, shutil, subprocess, sys, threading

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, CLAUDE_SRC, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
# (a real Claude Code reads the instructions of every folder above its own, whatever HOME says)
if safe_env.instructions_above(WORK):
    raise SystemExit("oldchat_check: WORK lies under a folder with Claude Code instructions (%s), which every session here would read: give a WORK outside it, as one under /tmp" % safe_env.instructions_above(WORK))
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0
LEAN = "fewer's lean mode"
CARD = "fewer's start card"


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


# ---------------------------------------------------------------------------- a made-up API
REQS = []


def sse(model):
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_oldchat", type="message", role="assistant", model=model, content=[], stop_reason=None, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1)))),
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
        path = self.path.split("?")[0]
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        if path.endswith("/count_tokens"):
            return self.answer(200, "application/json", json.dumps(dict(input_tokens=1)).encode())
        REQS.append(req)
        model = req.get("model", "m")
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(model))
        msg = dict(id="msg_oldchat", type="message", role="assistant", model=model, content=[dict(type="text", text="ok")], stop_reason="end_turn", stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
        self.answer(200, "application/json", json.dumps(msg).encode())


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Api)
threading.Thread(target=srv.serve_forever, daemon=True).start()


def system_text(req):
    s = req.get("system", "")
    return s if isinstance(s, str) else "\n".join(b.get("text", "") for b in s if isinstance(b, dict))


def main_request(mark):
    """The conversation's request for the question holding `mark`: the last request whose
    messages hold it and that gives Claude its tools (a title or summary request gives none)."""
    found = [r for r in REQS if r.get("tools") and mark in json.dumps(r.get("messages", []))]
    return found[-1] if found else None


# ---------------------------------------------------------------------------- the setup
claude = os.path.join(WORK, "real-claude", "claude")
os.makedirs(os.path.dirname(claude))
try:
    os.link(CLAUDE_SRC, claude)
except OSError:
    shutil.copy2(CLAUDE_SRC, claude)
store = WORK + "/store"
os.makedirs(store)
with open(store + "/config", "w") as f:
    f.write("dna = off\nsessions = off\n")
proj = WORK + "/proj"
os.makedirs(proj)
subprocess.run(["git", "init", "-q", proj], check=True, env=safe.env())
claude_dir = os.environ["FEWER_CLAUDE_DIR"]
settings = claude_dir + "/settings.json"
# (a setting of the developer's own, so fewer off leaves a file to read)
with open(settings, "w") as f:
    json.dump(dict(env=dict(OLDCHAT_MINE="1")), f)
fenv = safe.env(FEWER_HOME=store)
cenv = safe.env(FEWER_HOME=store, CLAUDE_CONFIG_DIR=claude_dir, ANTHROPIC_API_KEY="sk-ant-api03-oldchat-made-up",
                ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1], CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
                DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1")


def fewer(*args):
    r = subprocess.run([SEARCH, *args], cwd=proj, env=fenv, capture_output=True, text=True, timeout=120)
    return r.returncode, r.stdout, r.stderr


def run_claude(args, stdin=None):
    r = subprocess.run([claude, *args], cwd=proj, env=cenv, input=stdin, capture_output=True, text=True, timeout=180)
    return r.returncode, r.stdout, r.stderr


def session_id(out):
    """The session id in `claude -p --output-format json`'s answer, or in stream-json's lines."""
    for line in reversed(out.strip().split("\n")):
        try:
            j = json.loads(line)
        except ValueError:
            continue
        if isinstance(j, dict) and j.get("session_id"):
            return j["session_id"]
    return None


def look(mark, what, history, rules, card, absent=()):
    """`rules`: whether fewer's rules are in the chat's system prompt (a chat begun with fewer
    on has them there, and nowhere else); `card` None: not looked at."""
    req = main_request(mark)
    ok(req is not None, "%s: a request for its question (%d requests in all)" % (what, len(REQS)))
    if req is None:
        return
    if safe.caller.get("OLDCHAT_KEEP"):
        # (OLDCHAT_KEEP=1: each checked request kept in WORK/requests, its body only)
        os.makedirs(WORK + "/requests", exist_ok=True)
        with open("%s/requests/%s.json" % (WORK, mark), "w") as f:
            json.dump(req, f, indent=1)
    msgs = json.dumps(req.get("messages", []))
    sys_text = system_text(req)
    for h in history:
        ok(h in msgs, "%s: the history holds %s" % (what, h))
    for a in absent:
        ok(a not in msgs, "%s: not chat 1's: %s" % (what, a))
    ok((LEAN in sys_text) == rules, "%s: fewer's rules in the system prompt: %s expected (its system prompt: %d characters)" % (what, rules, len(sys_text)))
    ok(LEAN not in msgs, "%s: fewer's rules not in the chat's messages" % what)
    if card is None:
        return msgs
    ok((CARD in msgs) == card, "%s: fewer's start card: %s expected" % (what, card))
    return msgs


code, out, err = run_claude(["--version"])
version = out.strip()
ok(code == 0 and version, "claude --version: %d %r %r" % (code, out, err[-300:]))
# (a run in the store, so the start card has a line to show)
code, out, err = fewer("run", "--short", "--", "echo", "oldchat-seed")
ok(code == 0, "fewer run: %d %r %r" % (code, out, err))

# ---------------------------------------------------------------------------- chat 1, before fewer
code, out, err = run_claude(["-p", "OLDCHAT-Q1 say hi", "--output-format", "json"])
sid = session_id(out)
ok(code == 0 and sid, "chat 1: %d %r %r" % (code, out[-300:], err[-300:]))
look("OLDCHAT-Q1", "chat 1 before fewer", ["OLDCHAT-Q1"], rules=False, card=False)

# ---------------------------------------------------------------------------- fewer on
code, out, err = fewer("on")
ok(code == 0 and json.load(open(settings)).get("agent") == "fewer-lean", "fewer on: %d %r %r" % (code, out, err))
lean_file = claude_dir + "/agents/fewer-lean.md"
ok(os.path.exists(lean_file) and LEAN in open(lean_file).read(), "fewer on wrote its lean agent, with its mark")

# the terminal's way: the last chat of this folder
code, out, err = run_claude(["-p", "--continue", "OLDCHAT-Q2 say hi again", "--output-format", "json"])
ok(code == 0, "chat 1 reopened (--continue): %d %r %r" % (code, out[-300:], err[-300:]))
ok(session_id(out) == sid, "--continue reopened chat 1 itself: %r, chat 1 is %r" % (session_id(out), sid))
look("OLDCHAT-Q2", "chat 1 reopened with --continue", ["OLDCHAT-Q1", "OLDCHAT-Q2"], rules=False, card=True)

# VS Code's way: the chat by its id, the message as stream-json
line = json.dumps(dict(type="user", message=dict(role="user", content=[dict(type="text", text="OLDCHAT-Q3 one more")])))
code, out, err = run_claude(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--resume", sid or "none"], stdin=line + "\n")
ok(code == 0, "chat 1 reopened (--resume, stream-json): %d %r %r" % (code, out[-300:], err[-300:]))
look("OLDCHAT-Q3", "chat 1 reopened as VS Code does", ["OLDCHAT-Q1", "OLDCHAT-Q2", "OLDCHAT-Q3"], rules=False, card=True)

# a new chat with fewer on, then reopened
code, out, err = run_claude(["-p", "OLDCHAT-Q4 a new chat", "--output-format", "json"])
sid2 = session_id(out)
ok(code == 0 and sid2 not in (None, sid), "a new chat: %d %r %r" % (code, out[-300:], err[-300:]))
look("OLDCHAT-Q4", "a new chat with fewer on", ["OLDCHAT-Q4"], rules=True, card=True, absent=["OLDCHAT-Q1"])
line = json.dumps(dict(type="user", message=dict(role="user", content=[dict(type="text", text="OLDCHAT-Q6 back to chat 2")])))
code, out, err = run_claude(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--resume", sid2 or "none"], stdin=line + "\n")
ok(code == 0, "chat 2 reopened (--resume, stream-json): %d %r %r" % (code, out[-300:], err[-300:]))
look("OLDCHAT-Q6", "chat 2 (begun with fewer on) reopened as VS Code does", ["OLDCHAT-Q4", "OLDCHAT-Q6"], rules=True, card=True, absent=["OLDCHAT-Q1"])
q3 = json.dumps(main_request("OLDCHAT-Q3").get("messages", [])) if main_request("OLDCHAT-Q3") else ""
cards_before_off = q3.count(CARD)

# ---------------------------------------------------------------------------- fewer off
code, out, err = fewer("off")
ok(code == 0 and "agent" not in json.load(open(settings)) and not os.path.exists(lean_file), "fewer off: %d %r %r" % (code, out, err))
code, out, err = run_claude(["-p", "--resume", sid or "none", "OLDCHAT-Q5 after off", "--output-format", "json"])
ok(code == 0, "chat 1 reopened after fewer off: %d %r %r" % (code, out[-300:], err[-300:]))
# (the start card of an earlier reopening stays in the chat's history: no new one after off)
msgs = look("OLDCHAT-Q5", "chat 1 reopened after fewer off", ["OLDCHAT-Q1", "OLDCHAT-Q3", "OLDCHAT-Q5"], rules=False, card=None)
ok(msgs is None or msgs.count(CARD) <= cards_before_off, "chat 1 reopened after fewer off: no new start card (%d, %d before)" % ((msgs or "").count(CARD), cards_before_off))

# ---------------------------------------------------------------------------- fewer in a project's own .claude
# (as bench.py installs it: the settings and agents in the project, none in Claude Code's folder,
# and no FEWER_CLAUDE_DIR where Claude Code runs)
proj2 = WORK + "/proj2"
os.makedirs(proj2)
subprocess.run(["git", "init", "-q", proj2], check=True, env=safe.env())
penv = safe.env(FEWER_HOME=store, FEWER_CLAUDE_DIR=proj2 + "/.claude")


def fewer2(*args):
    r = subprocess.run([SEARCH, *args], cwd=proj2, env=penv, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)
    return r.returncode, r.stdout, r.stderr


code, out, err = fewer2("install", "claude", "--yes")
ok(code == 0 and os.path.exists(proj2 + "/.claude/agents/fewer-lean.md"), "fewer installed into the project: %d %r %r" % (code, out[-300:], err[-300:]))
# (a run in this project too, so its start card has a line to show)
code, out, err = fewer2("run", "--short", "--", "echo", "oldchat-seed")
ok(code == 0, "fewer run in the project: %d %r %r" % (code, out, err))
code, out, err = fewer2("off")
ok(code == 0, "fewer off in the project: %d %r %r" % (code, out, err))
c2env = safe.env(FEWER_CLAUDE_DIR=None, FEWER_HOME=store, CLAUDE_CONFIG_DIR=claude_dir, ANTHROPIC_API_KEY="sk-ant-api03-oldchat-made-up",
                 ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1], CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
                 DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1")


def run_claude2(args):
    r = subprocess.run([claude, *args, "--setting-sources", "project,local"], cwd=proj2, env=c2env, capture_output=True, text=True, timeout=180)
    return r.returncode, r.stdout, r.stderr


code, out, err = run_claude2(["-p", "OLDCHAT-P1 say hi", "--output-format", "json"])
sid3 = session_id(out)
ok(code == 0 and sid3, "chat 3 (a project with fewer in it, off): %d %r %r" % (code, out[-300:], err[-300:]))
code, out, err = fewer2("on")
ok(code == 0, "fewer on in the project: %d %r %r" % (code, out, err))
code, out, err = run_claude2(["-p", "--resume", sid3 or "none", "OLDCHAT-P2 again", "--output-format", "json"])
ok(code == 0, "chat 3 reopened: %d %r %r" % (code, out[-300:], err[-300:]))
look("OLDCHAT-P2", "chat 3 reopened, fewer in the project's own .claude", ["OLDCHAT-P1", "OLDCHAT-P2"], rules=False, card=True)

srv.shutdown()
print("oldchat_check: Claude Code %s" % version)
if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("oldchat_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("oldchat_check: all passed (%d checks)" % checks)
