"""start_check.py SEARCH CLAUDE WORK: the start of a chat is written once. A chat's first request
begins with its tools and its system prompt, and the API's prompt cache gives that start back at
a tenth of the price only while its bytes are the same in every chat: one line there that changed
from chat to chat (a time, a count, a chat's id) would make every chat pay its whole start again.
So everything fewer adds to the start must be the same in every chat, and what is a chat's own
(the start card, with this project's memory) must come after it, in the messages.

It runs a real Claude Code (CLAUDE: a Claude Code program, linked or copied into WORK) against a
made-up API on 127.0.0.1, so no model runs and nothing leaves the machine; every process with a
made-up HOME (safe_env.py). In that home fewer is installed as a person installs it (`fewer
install claude --yes`, the real Claude Code as its claude; its plugin from this repository's
folder, added as the marketplace first, so nothing is fetched). The made-up API keeps every
request (WORK/requests, the body only) and counts what a prompt cache would read of it, by the
API's rules: a start (tools, then system, then messages) that ends at a cache mark is kept, and a
later request reads the longest kept start that ends at one of its own marks or in the LOOK_BACK
blocks the API looks at there, the marked one the first (the least length a model's cache keeps
is not counted there: LEAST, below).

- three new chats of one project with one question (`claude -p`), a made-up minute apart
  (FEWER_NOW, the clock of fewer's hooks: Claude Code's own stays real), the third after a run
  was saved in fewer's store, so its start card differs:
  (a) request 1's system (every block) and tools are the same in all three, character for
      character, as is every other field but the messages and the chat's id; and they name no
      folder of the home or of the project, so the start is the same in every project;
  (b) what differs between them lies in the messages, in the SessionStart hook's context, and
      each differing line is one of the lines of a chat's own named here (OWN; printed);
  (c) against a chat with fewer off in the same home, the system differs only in its last
      block, which with fewer is the lean agent's file as install wrote it, never written again;
  (d) the cache marks: the last one before a chat's first own line is at the end of the system,
      so tools and system are read as one start, long enough for every model's cache to keep
      it (LEAST); the made-up cache reads all of it in the second and third chat, and in the
      third nothing more;
- a helper (the made-up API has the main chat start one, its job about two files): what fewer
  adds to its job (the recipe, what the job names read ahead) is in the helper's first message,
  and its system and tools are the same in two chats;
- the same with 1.3's switches on in fewer's config (compact_tools, remember, short_report,
  learn, pick, review_jobs), a helper of Claude Code's own kind: the tools, sent compact by the
  plugin (as with none set: compact_tools is on by default since 1.3.0), and the system are the
  same in two chats, and what the switches add to the job
  (fewer's ask for the helper's notes, with the job's key) is in the helper's first message;
- an output switch (`one_message = on` in fewer's config, then `fewer on`): the next chat's first
  request holds its sentence once, in the system prompt's last block (fewer's rules), and is
  otherwise chat one's (tools, every other field, the system without the sentence); the line
  taken out and `fewer on` again, the lean agent's file is as install wrote it and the next
  chat's start is chat one's byte for byte.
Claude Code's own first system block is its billing line, which it writes from the letters of
what is asked (2.1.332; it carries no cache mark): the same in the three chats, which ask the
same, and left out where two chats that ask something else are compared.
It prints the Claude Code version it ran, where the cache marks are, the lines of a chat's own
and the sizes (characters of JSON, cache marks left out) of the shared start and of the rest.
"""
import difflib, hashlib, http.server, importlib.util, json, os, re, shutil, subprocess, sys, threading, time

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
# (a real Claude Code reads the instructions of every folder above its own, whatever HOME says)
if safe_env.instructions_above(WORK):
    raise SystemExit("start_check: WORK lies under a folder with Claude Code instructions (%s), which every session here would read: give a WORK outside it, as one under /tmp" % safe_env.instructions_above(WORK))
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0

# What the chats ask (each names rate.py, so fewer reads it ahead), and the job of the helper the
# made-up API has the main chat start.
ASK = "STARTCHECK-Q what is RATE in rate.py?"
ASK_HELPER = "STARTCHECK-H have a helper say what RATE and TAX are in rate.py and tax.py"
JOB = "STARTCHECK-JOB read rate.py and tax.py and say what RATE and TAX are."
# fewer's words in a request: the mark its lean agent's file begins with (savers.rs LEAN_MARK),
# and how Claude Code begins a hook's context (2.1.332)
LEAN = "<!-- fewer's lean mode: written by fewer install; uninstall removes it -->"
BILLING = "x-anthropic-billing-header:"
START_HOOK = "SessionStart hook additional context: "
PROMPT_HOOK = "UserPromptSubmit hook additional context: "
AHEAD = "fewer, before your first reply: what your message names, read and run just now in this folder"
AHEAD_JOB = "fewer, before you started: what your job names, read and run just now in this folder"
RECIPE = "fewer's recipe for fewer steps"
# (with short_report or remember on, a job about two files or more ends with fewer's ask for the
# helper's notes, and in it the job's key: remember.rs KEY_HEAD)
JOB_KEY = "fewer's name for this job: "
AGENT_LINES = "fewer is on here. With Bash: read with one `"
CARD = "fewer's start card (this project's memory; history, search, outline and the other fewer tools give more):"
# The lines of a chat's own: what `fewer hook start` gives a new chat (hook.rs start, the card
# of histtools.rs), each by the words it begins with. tests/start_cli.rs holds the hook to this
# list: a line the card gains is named here first.
OWN = [
    ("the start card's heading", CARD),
    ("the card: what the store holds of this project, and its newest run's time", "history of "),
    ("the card: what fails now", "failing now"),
    ("the card: what passes again", "passing again:"),
    ("the card: the last runs", "last runs: "),
    ("the card: the last session", "last session: "),
    ("the card: a line under one of those (a failing command; what failed or was edited in the session)", "  "),
    ("the card: where more is", "more: history with "),
    ("the card's end", "all shown"),
    ("the card's end, cut", "… (more: fewer history)"),
    ("the folder at a glance (the folder's, not the chat's: it moves under the card)", "this folder"),
]
# Claude Code's own line that changes at midnight (2.1.332: the last line of the messages)
DAY = "Today's date is "
# The blocks the API looks at for a kept start at each cache mark (the marked one the first),
# and the most marks it takes in a request
LOOK_BACK = 20
MARKS_MOST = 4
# The least a cache keeps, in tokens, for the models that ask the most (the API's prompt
# caching page, 2026-12-09: 4,096 for Opus 4.6 and Haiku 4.5; 2,048, 1,024 or 512 for the
# others, 512 for Opus 5.5): a shorter start is sent in full by every chat, mark or no mark.
# Tokens are counted here as the plugin counts them, characters / 4 (fewer than there are: JSON
# takes more tokens than prose).
LEAST = 4096
SWITCHES = ["compact_tools", "remember", "short_report", "learn", "pick", "review_jobs"]
# The longest the made-up model waits before the reply that starts a helper (seconds)
MODEL_WAIT = 10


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


def first_text(req):
    """The text of a request's first message: what the person asked, or a helper's job."""
    msgs = req.get("messages") or []
    return "\n".join(texts(msgs[0].get("content"))) if msgs else ""


def text(v):
    """A value as JSON, as it came (its keys in their order): two are the same when this is."""
    return json.dumps(v, ensure_ascii=False, separators=(",", ":"))


def parts(req):
    """A request's parts in the order a prompt cache reads them (each tool, each system block,
    each block of each message): where it is, in words; its place as a cache counts it (no
    totals, which grow with the chat); its JSON without its cache mark; whether it carries one."""
    out = []
    for i, t in enumerate(req.get("tools") or []):
        out.append(("tool %d of %d (%s)" % (i + 1, len(req["tools"]), t.get("name")), "tool %d" % i, t))
    system = req.get("system") or []
    system = [dict(type="text", text=system)] if isinstance(system, str) else system
    for i, s in enumerate(system):
        out.append(("system block %d of %d" % (i + 1, len(system)), "system %d" % i, s))
    msgs = req.get("messages") or []
    for i, m in enumerate(msgs):
        c = m.get("content")
        blocks = [dict(type="text", text=c)] if isinstance(c, str) else c or []
        for j, b in enumerate(blocks):
            out.append(("message %d of %d (%s), block %d of %d" % (i + 1, len(msgs), m.get("role"), j + 1, len(blocks)), "message %d %s %d" % (i, m.get("role"), j), b))
    return [(where, place, text(dict((k, v) for k, v in b.items() if k != "cache_control")), "cache_control" in b) for where, place, b in out]


def size(req, *fields):
    """The characters of these fields of a request (its parts' JSON, cache marks left out)."""
    starts = dict(tools="tool ", system="system ", messages="message ")
    return sum(len(t) for where, _, t, _ in parts(req) if any(where.startswith(starts[f]) for f in fields))


# ---------------------------------------------------------------------------- a made-up API
REQS = []
# (each request kept as it comes, with what the made-up cache read and wrote of it)
REQUESTS = os.path.join(WORK, "requests")
os.makedirs(REQUESTS)
KEPT = set()
LOCK = threading.Lock()
# (the chat that runs now, and the kind of helper its main chat is made to start)
NOW = ["setup", "fewer-worker"]


def cache_use(req):
    """What a prompt cache reads and writes of a request, in characters (the module's doc): the
    longest start kept before that ends in the LOOK_BACK blocks up to one of its marks is read,
    the rest up to its last mark is written, and each start that ends at a mark is kept."""
    h = hashlib.sha256(text(req.get("model")).encode())
    ends, total = [], 0
    for _, place, t, marked in parts(req):
        h.update((place + "\n" + t + "\n").encode())
        total += len(t)
        ends.append((h.hexdigest(), total, marked))
    marks = [i for i, e in enumerate(ends) if e[2]]
    read = 0
    for m in marks:
        for i in range(m, max(m - LOOK_BACK, -1), -1):
            if ends[i][0] in KEPT:
                read = max(read, ends[i][1])
                break
    for m in marks:
        KEPT.add(ends[m][0])
    return read, (ends[marks[-1]][1] - read if marks else 0), total


def chat_file_holds(req, words):
    """Whether Claude Code has written `words` into the file of the chat a request comes from
    (the chat's id is in the request's metadata, and names its file in the projects folder)."""
    try:
        name = json.loads(req["metadata"]["user_id"])["session_id"] + ".jsonl"
    except (KeyError, TypeError, ValueError):
        return False
    for folder, _, names in os.walk(os.path.join(claude_dir, "projects")):
        if name in names:
            try:
                return words in open(os.path.join(folder, name), errors="replace").read()
            except OSError:
                return False
    return False


def reply_to(req):
    """The made-up model's reply: a main chat asked for a helper starts one, once (the Agent
    tool, its job JOB); every other request is answered "ok"."""
    names = [t.get("name") for t in req.get("tools") or []]
    if ASK_HELPER in first_text(req) and "Agent" in names and '"tool_result"' not in json.dumps(req.get("messages")):
        # (a model takes its time, and Claude Code has by then written the person's message into
        # the chat's file, where fewer's hook reads it for the job's key: the made-up one waits
        # for that; an id as the API makes them: Claude Code refuses ids it keeps for its own calls)
        until = time.time() + MODEL_WAIT
        while not chat_file_holds(req, ASK_HELPER) and time.time() < until:
            time.sleep(0.1)
        return dict(type="tool_use", id="toolu_01StartCheckMainAgentCall01", name="Agent", input=dict(description="RATE in rate.py", prompt=JOB, subagent_type=NOW[1])), "tool_use"
    return dict(type="text", text="ok"), "end_turn"


def sse(req, n, block, stop):
    """One reply as a stream (each with an id of its own: Claude Code takes two replies with one
    id for one message)."""
    tool = block["type"] == "tool_use"
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_startcheck_%04d" % n, type="message", role="assistant", model=req.get("model", "m"), content=[], stop_reason=None, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1)))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(block, input=dict()) if tool else dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="input_json_delta", partial_json=json.dumps(block["input"])) if tool else dict(type="text_delta", text=block["text"]))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason=stop, stop_sequence=None), usage=dict(output_tokens=1))),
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
        body = self.rfile.read(n).decode("utf-8", "replace")
        path = self.path.split("?")[0]
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        if path.endswith("/count_tokens"):
            return self.answer(200, "application/json", json.dumps(dict(input_tokens=1)).encode())
        with LOCK:
            read, written, total = cache_use(req)
            n = len(REQS)
            # (of its headers only the betas it names, which are part of what is asked: never its key)
            REQS.append(dict(session=NOW[0], path=path, betas=self.headers.get("anthropic-beta") or "", read=read, written=written, size=total, body=req))
            with open(os.path.join(REQUESTS, "%02d-%s.json" % (n + 1, NOW[0].replace(" ", "-"))), "w") as f:
                json.dump(REQS[-1], f, indent=1)
        block, stop = reply_to(req)
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(req, n, block, stop))
        msg = dict(id="msg_startcheck_%04d" % n, type="message", role="assistant", model=req.get("model", "m"), content=[block], stop_reason=stop, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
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
# (fewer on PATH, as an install leaves it: its rules and commands then name it `fewer`)
bin_dir = os.path.join(WORK, "bin")
os.makedirs(bin_dir)
os.symlink(SEARCH, os.path.join(bin_dir, "fewer"))
# (the store and Claude Code's folder where a person's are, in the made-up home)
store = os.path.join(safe.home, ".fewer")
claude_dir = os.path.join(safe.home, ".claude")
os.makedirs(claude_dir)
settings = os.path.join(claude_dir, "settings.json")
lean_file = os.path.join(claude_dir, "agents", "fewer-lean.md")
proj = os.path.join(WORK, "proj")
os.makedirs(proj)
for name, lines in (("rate.py", "RATE = 7\n\n\ndef price(n):\n    return n * RATE\n"), ("tax.py", "TAX = 3\n")):
    with open(os.path.join(proj, name), "w") as f:
        f.write(lines)
# (committed, so the project's git status is the same in every chat)
for args in (["init", "-q"], ["add", "rate.py", "tax.py"], ["-c", "user.name=start-check", "-c", "user.email=start-check@example.invalid", "commit", "-q", "-m", "start"]):
    subprocess.run(["git", *args], cwd=proj, check=True, env=safe.env())
BASE = dict(FEWER_HOME=store, FEWER_CLAUDE_DIR=claude_dir, FEWER_CLAUDE_BIN=claude, CLAUDE_CONFIG_DIR=claude_dir, PATH=bin_dir + ":" + ":".join(safe_env.SYSTEM_PATH),
            ANTHROPIC_API_KEY="sk-ant-api03-start-check-not-a-key", ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1],
            CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1")
# (the made-up clock of fewer's hooks: the check's start, and a minute more for each chat)
T0 = int(time.time() * 1000)


def env(minutes=None):
    e = dict(BASE)
    if minutes is not None:
        e["FEWER_NOW"] = str(T0 + int(minutes * 60000))
    return safe.env(**e)


def fewer(*args, minutes=None):
    r = subprocess.run([SEARCH, *args], cwd=proj, env=env(minutes), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=300)
    return r.returncode, r.stdout, r.stderr


def run_claude(args, minutes=None):
    r = subprocess.run([claude, *args], cwd=proj, env=env(minutes), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=300)
    return r.returncode, r.stdout, r.stderr


def chat(label, ask, minutes, helper="fewer-worker"):
    """One new chat of the project (`claude -p`), at the made-up minute `minutes`: its requests,
    in the order they came."""
    NOW[:] = [label, helper]
    n = len(REQS)
    debug = os.path.join(WORK, "debug-%s.txt" % label)
    code, out, err = run_claude(["-p", ask, "--output-format", "json", "--debug-file", debug], minutes)
    NOW[0] = "after " + label
    ok(code == 0, "chat %s: %d %r %r" % (label, code, out[-300:], err[-300:]))
    loaded = os.path.exists(debug) and "hooks module fewer@fewer loaded" in open(debug, errors="replace").read()
    ok(loaded, "chat %s loads fewer's plugin (its debug file says so)" % label)
    return REQS[n:]


def request_one(reqs, mark, what):
    """The first request of the chat whose first message holds `mark` (a title or summary
    request gives Claude no tools), or None."""
    found = [r for r in reqs if r["body"].get("tools") and mark in first_text(r["body"])]
    ok(found, "%s: a request for %s (%d requests in the chat)" % (what, mark, len(reqs)))
    return found[0] if found else None


# ---------------------------------------------------------------------------- what is compared
def system_of(req, billing=True):
    """A request's system blocks; without `billing`, all but Claude Code's own billing line
    (the module's doc)."""
    system = req["body"].get("system") or []
    system = [dict(type="text", text=system)] if isinstance(system, str) else system
    return [s for s in system if billing or not s.get("text", "").startswith(BILLING)]


def fields_of(req):
    """Every field of a request but its system, tools, messages and the chat's id (metadata),
    and the betas it names."""
    return [(k, text(v)) for k, v in req["body"].items() if k not in ("system", "tools", "messages", "metadata")] + [("the betas it names", req["betas"])]


def same_start(a, b, what, billing=True):
    """(a): the two requests' system (every block; without `billing`, for two chats that do
    not ask the same, all but Claude Code's billing line), tools and other fields, character
    for character."""
    sa, sb = system_of(a, billing), system_of(b, billing)
    blocks = [i + 1 for i in range(max(len(sa), len(sb))) if i >= len(sa) or i >= len(sb) or text(sa[i]) != text(sb[i])]
    ok(not blocks, "%s: the system prompt is the same, character for character (its blocks that differ: %r of %d and %d)" % (what, blocks, len(sa), len(sb)))
    ta, tb = a["body"].get("tools") or [], b["body"].get("tools") or []
    tools = [t.get("name") for t, u in zip(ta, tb) if text(t) != text(u)]
    ok(len(ta) == len(tb) and not tools, "%s: the tools are the same, character for character (%d and %d tools; they differ in %r)" % (what, len(ta), len(tb), tools))
    fa, fb = fields_of(a), fields_of(b)
    ok(fa == fb, "%s: every field but the messages and the chat's id is the same (they differ in %r)" % (what, sorted(set(k for k, _ in set(fa) ^ set(fb)))))


def message_lines(req):
    """Every line of a request's messages: (its part, the line)."""
    out = []
    for where, _, t, _ in parts(req["body"]):
        if where.startswith("message "):
            b = json.loads(t)
            out += [(where, l) for l in (b["text"] if b.get("type") == "text" else t).split("\n")]
    return out


def own_lines(lines):
    """Where the SessionStart hook's context is among a request's message lines (Claude Code
    begins it with START_HOOK and ends it with an empty line): the first line's place and the
    place after the last, or None when it is not there once."""
    starts = [i for i, (_, l) in enumerate(lines) if l.startswith(START_HOOK)]
    if len(starts) != 1:
        return None
    end = starts[0]
    while end < len(lines) and lines[end][1] != "":
        end += 1
    return starts[0], end


def context_of(req):
    """The SessionStart hook's context in a request, as `fewer hook start` gave it to the chat:
    its lines, or None when it is not there once."""
    lines = message_lines(req)
    region = own_lines(lines)
    if region is None:
        return None
    return [lines[region[0]][1][len(START_HOOK):]] + [l for _, l in lines[region[0] + 1:region[1]]]


def named(line):
    """The name of a line of a chat's own (OWN), or None."""
    line = line[len(START_HOOK):] if line.startswith(START_HOOK) else line
    return next((name for name, start in OWN if line.startswith(start)), None)


SEEN = dict()


def differing(a, b, what):
    """(b): the lines that differ between two requests' messages, each one in the SessionStart
    hook's context and one of OWN (or Claude Code's own date line). How many differ."""
    la, lb = message_lines(a), message_lines(b)
    n = 0
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, [l for _, l in la], [l for _, l in lb], autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        for lines, lo, hi in ((la, i1, i2), (lb, j1, j2)):
            region = own_lines(lines)
            for i in range(lo, hi):
                where, line = lines[i]
                n += 1
                if line.startswith(DAY):
                    continue
                name = named(line) if region and region[0] <= i < region[1] else None
                ok(name, "%s: a line of the messages that differs is one of a chat's own, in the SessionStart hook's context (%s): %r" % (what, where, line[:200]))
                if name:
                    SEEN.setdefault(name, (where, line[len(START_HOOK):] if line.startswith(START_HOOK) else line))
    return n


def marks_of(req):
    """Where a request's cache marks are, in the order a prompt cache reads it."""
    return [where for where, _, _, marked in parts(req["body"]) if marked]


def grouped(n):
    return "{:,}".format(n)


# ---------------------------------------------------------------------------- fewer, installed
code, out, err = run_claude(["--version"])
version = out.strip()
ok(code == 0 and version, "claude --version: %d %r %r" % (code, out, err[-300:]))
# (this repository as the plugin's marketplace, from its folder: install then adds only the
# plugin, and nothing is fetched from GitHub)
code, out, err = run_claude(["plugin", "marketplace", "add", REPO])
ok(code == 0, "plugin marketplace add (the repository's folder): %d %r %r" % (code, out[-300:], err[-300:]))
code, out, err = fewer("install", "claude", "--yes")
try:
    installed = json.load(open(settings))
except (OSError, ValueError):
    installed = dict()
ok(code == 0 and installed.get("agent") == "fewer-lean" and all(e in installed.get("hooks", dict()) for e in ("SessionStart", "UserPromptSubmit", "PreToolUse")), "fewer install claude --yes: %d %r %r; its agent and hooks in Claude Code's settings: %r" % (code, out[-600:], err[-300:], sorted(installed)))
config = open(os.path.join(store, "config")).read() if os.path.exists(os.path.join(store, "config")) else ""
registry = os.path.join(claude_dir, "plugins", "installed_plugins.json")
ok("savers.plugin_added = plugin\n" in config and os.path.exists(registry) and '"fewer@fewer"' in open(registry).read(), "fewer install added its plugin with Claude Code's own command: %r" % [l for l in config.split("\n") if "plugin" in l])
left_out = [l for l in config.split("\n") if l.startswith("savers.tools = ")]
ok(left_out, "fewer install decided the tools the start leaves out (savers.tools in its config)")
lean = open(lean_file).read() if os.path.exists(lean_file) else ""
ok(LEAN in lean, "fewer install wrote its lean agent, with its mark")

# ---------------------------------------------------------------------------- three chats
one = request_one(chat("one", ASK, 0), ASK, "chat one")
two = request_one(chat("two", ASK, 1), ASK, "chat two")
# (a run in the store, so the third chat's start card has lines to show)
code, out, err = fewer("run", "--short", "--", "echo", "startcheck-seed", minutes=1.5)
ok(code == 0, "fewer run: %d %r %r" % (code, out, err))
three = request_one(chat("three", ASK, 2), ASK, "chat three")
three_chats = [("one", one), ("two", two), ("three", three)]
if None in (one, two, three):
    three_chats = []
ok(open(lean_file).read() == lean if os.path.exists(lean_file) else False, "the lean agent's file is as install wrote it after three chats: no chat writes it again")

for name, r in three_chats:
    b = r["body"]
    system = b.get("system") or []
    start = text(system) + text(b.get("tools"))
    context = context_of(r)
    # fewer's parts are in the request, each where it belongs
    ok(system and system[-1].get("text", "").startswith(LEAN), "chat %s: the lean agent's rules are the last block of the system prompt" % name)
    ok(context is not None, "chat %s: the SessionStart hook's context is in the messages, once" % name)
    ok(context and any(l.startswith("this folder") for l in context), "chat %s: the folder at a glance is in the SessionStart hook's context: %r" % (name, context))
    after = "\n".join(l for _, l in message_lines(r)).split(PROMPT_HOOK)
    ok(len(after) == 2 and after[1].startswith(AHEAD) and "\n1 RATE = 7\n" in after[1], "chat %s: what the question names, read ahead, is in the messages (the UserPromptSubmit hook's context)" % name)
    ok(not any(w in start for w in (CARD, "this folder (", "this folder: ", AHEAD, START_HOOK, PROMPT_HOOK, "RATE = 7")), "chat %s: no line of the start card, of the folder at a glance or of what was read ahead is in the system prompt or the tools" % name)
    ok(not any(p in start for p in (WORK, os.path.realpath(WORK))), "chat %s: the system prompt and the tools name no folder of the home or of the project, so the start is the same in every project" % name)
if three_chats:
    card = context_of(three) or []
    ok(card[:1] == [CARD] and any(l.startswith("last runs: ") and "startcheck-seed" in l for l in card), "chat three: the start card, with the run saved before it: %r" % card)
    # (a)
    same_start(one, two, "chats one and two")
    same_start(one, three, "chats one and three")
    # (b)
    counts = [differing(a, b, "chats %s and %s" % (x, y)) for (x, a), (y, b) in ((three_chats[0], three_chats[1]), (three_chats[0], three_chats[2]), (three_chats[1], three_chats[2]))]
    ok(counts[1] > 0 and counts[2] > 0, "chat three's messages differ from the others' (its start card): %r lines differ" % counts)
    # (d)
    marks = marks_of(one)
    ok(all(marks_of(r) == marks for _, r in three_chats), "the cache marks are in the same places in the three chats: %r" % [marks_of(r) for _, r in three_chats])
    ok(0 < len(marks) <= MARKS_MOST, "a request carries cache marks, %d at most: %r" % (MARKS_MOST, marks))
    ps = [where for where, _, _, _ in parts(three["body"])]
    lines = message_lines(three)
    region = own_lines(lines)
    own_in = lines[region[0]][0] if region else None
    before = [m for m in marks if own_in and ps.index(m) < ps.index(own_in)]
    last_system = [w for w in ps if w.startswith("system ")][-1:]
    ok(before[-1:] == last_system != [], "the last cache mark before a chat's first own line is on the last block of the system prompt, so tools and system are read as one start: the marks %r, the first own line in %s" % (marks, own_in))
    shared = size(one["body"], "tools", "system")
    ok(shared // 4 >= LEAST, "the shared start is long enough for every model's cache to keep it: about %d tokens (%d characters / 4), and the most a model asks is %d" % (shared // 4, shared, LEAST))
    ok(two["read"] >= shared and three["read"] == shared and three["written"] == size(three["body"], "messages"),
       "the made-up cache: chat two reads the whole shared start (%d characters) or more, chat three reads exactly it and writes its messages (%d): read %r, written %r" % (shared, size(three["body"], "messages"), [r["read"] for _, r in three_chats], [r["written"] for _, r in three_chats]))

# ---------------------------------------------------------------------------- a helper
def helper_chats(a, b, minutes, kind, what, asked):
    """Two chats whose main chat starts a helper of `kind`: each one's main request 1 and its
    helper's request 1, compared (`asked`: the job ends with fewer's ask for the helper's notes,
    as with short_report on). The first main chat's request and the two helpers'."""
    found = []
    for label, m in ((a, minutes), (b, minutes + 1)):
        reqs = chat(label, ASK_HELPER, m, kind)
        found.append((request_one(reqs, ASK_HELPER, "chat %s" % label), request_one(reqs, JOB, "chat %s's helper" % label)))
    (m1, h1), (m2, h2) = found
    if None in (m1, m2, h1, h2):
        return None
    same_start(m1, m2, "%s, the main chats" % what)
    same_start(h1, h2, "%s, the helpers" % what)
    for label, h in ((a, h1), (b, h2)):
        # (Claude Code's own context, its git status, is the first block of that message)
        job = next((t for t in texts(h["body"]["messages"][0].get("content")) if t.startswith(JOB)), "")
        start = text(h["body"].get("system")) + text(h["body"].get("tools"))
        ok(RECIPE in job and AHEAD_JOB in job and "\n1 RATE = 7\n" in job, "chat %s's helper: its first message holds its job, then fewer's recipe and what the job names read ahead: %r" % (label, job[:300]))
        ok((JOB_KEY in job) == asked, "chat %s's helper: its job %s: %r" % (label, "ends with fewer's ask for its notes and the job's key (short_report and remember are on)" if asked else "holds no ask for notes (short_report and remember are not set)", job[-400:]))
        ok(not any(w in start for w in (RECIPE, AHEAD_JOB, "RATE = 7", JOB, JOB_KEY)), "chat %s's helper: nothing of its job is in its system prompt or its tools" % label)
        marks = marks_of(h)
        ok(marks and any(m.startswith("system ") for m in marks) and len(marks) <= MARKS_MOST, "chat %s's helper: a cache mark in its system prompt, %d marks at most: %r" % (label, MARKS_MOST, marks))
    shared = size(h1["body"], "tools", "system")
    ok(h2["read"] >= shared, "%s: the made-up cache reads the second helper's whole start (%d characters) or more: %d" % (what, shared, h2["read"]))
    return m1, h1, h2


helpers = helper_chats("helper-1", "helper-2", 3, "fewer-worker", "a helper of fewer's own kind", False)
if helpers and three_chats:
    same_start(one, helpers[0], "a chat that asks something else (Claude Code's billing line left out)", billing=False)

# ---------------------------------------------------------------------------- 1.3's switches on
with open(os.path.join(store, "config"), "a") as f:
    f.write("".join("%s = on\n" % s for s in SWITCHES))
switched = helper_chats("switches-1", "switches-2", 5, "general-purpose", "1.3's switches on, a helper of Claude Code's own kind", True)
if switched and three_chats:
    m1, h1, _ = switched
    ok(text(system_of(m1, False)) == text(system_of(one, False)), "1.3's switches on: the main chat's system prompt is the one without them")
    plain, compact = dict((t.get("name"), t) for t in one["body"]["tools"]), dict((t.get("name"), t) for t in m1["body"]["tools"])
    # (compact_tools is on by default since 1.3.0: chat one's tools were sent compact already, as
    # the switch sends them; the lines it cuts are gone from them, what it keeps is there. Bash
    # goes whole: where the shell stands after a cd is a line an early form of the switch cut)
    cut = [(n, s) for n, s in (("Workflow", "The canonical multi-stage pattern"),) if s in (plain.get(n) or dict()).get("description", "")]
    kept = [(n, s) for n, s in (("Bash", "Outside them the shell returns to the start folder"), ("Bash", "can trigger a permission prompt"), ("Workflow", "ONLY call this tool when the user has explicitly opted into multi-agent orchestration.")) if s not in (plain.get(n) or dict()).get("description", "")]
    ok(list(plain) == list(compact) and size(m1["body"], "tools") == size(one["body"], "tools") and not cut and not kept, "1.3's switches on: the same tools as with none set, sent compact by the plugin by default (it knows Claude Code 2.1.332's descriptions, and this is %s): %d characters, %d with none set; cut lines still there %r, kept lines lost %r" % (version, size(m1["body"], "tools"), size(one["body"], "tools"), cut, kept))
    lines = "\n".join(l for _, l in message_lines(h1))
    ok(AGENT_LINES in lines and AGENT_LINES not in text(h1["body"].get("system")), "1.3's switches on: fewer's tool lines for a helper of Claude Code's own kind are in its messages, not its system prompt")
ok(open(lean_file).read() == lean if os.path.exists(lean_file) else False, "the lean agent's file is as install wrote it after every chat")

# ---------------------------------------------------------------------------- an output switch on
# (one_message, savers.rs ONE_MESSAGE_SWITCH: off unless set, read where fewer writes its agents'
# files; its sentence as savers.rs holds it, ONE_MESSAGE)
found = re.search(r'\nconst ONE_MESSAGE: &str = "([^"\\]+)";\n', open(os.path.join(REPO, "search", "src", "savers.rs")).read())
ok(found, "savers.rs holds one_message's sentence (const ONE_MESSAGE)")
sentence = found.group(1) if found else "(not found)"
config_file = os.path.join(store, "config")
config_before = open(config_file).read()
with open(config_file, "a") as f:
    f.write("one_message = on\n")
code, out, err = fewer("on")
ok(code == 0 and open(lean_file).read().count(sentence) == 1, "one_message = on, then fewer on: the lean agent's file holds the sentence once: %d %r %r" % (code, out, err))
asked = request_one(chat("one-message", ASK, 6), ASK, "a chat with one_message = on")
with open(config_file, "w") as f:
    f.write(config_before)
code, out, err = fewer("on")
ok(code == 0 and open(lean_file).read() == lean, "one_message's line taken out, then fewer on: the lean agent's file is as install wrote it, byte for byte: %d %r %r" % (code, out, err))
asked_off = request_one(chat("one-message-off", ASK, 6.5), ASK, "a chat after one_message's line was taken out")
if asked and asked_off and three_chats:
    s_asked, s_one = system_of(asked), system_of(one)
    ok(text(s_asked).count(sentence) == 1 and s_asked[-1].get("text", "").count(sentence) == 1 and len(s_asked) == len(s_one)
       and [b.get("text", "").replace(sentence, "", 1) for b in s_asked] == [b.get("text", "") for b in s_one],
       "one_message = on: the first request's system holds its sentence once, in its last block (fewer's rules), and is chat one's without it")
    ok(text(asked["body"].get("tools")) == text(one["body"].get("tools")) and fields_of(asked) == fields_of(one), "one_message = on: the tools and every other field are chat one's")
    same_start(one, asked_off, "one_message's line taken out, the next chat against chat one")

# ---------------------------------------------------------------------------- fewer off
code, out, err = fewer("off")
ok(code == 0 and not os.path.exists(lean_file), "fewer off: %d %r %r" % (code, out, err))
off = request_one(chat("off", ASK, 7), ASK, "a chat with fewer off")
if off and three_chats:
    # (c)
    son, soff = one["body"].get("system") or [], off["body"].get("system") or []
    differ = [i + 1 for i in range(max(len(son), len(soff))) if i >= len(son) or i >= len(soff) or text(son[i]) != text(soff[i])]
    ok(len(son) == len(soff) and differ == [len(son)], "fewer off: the system prompt differs from fewer's in its last block only: blocks %r of %d and %d" % (differ, len(son), len(soff)))
    rules = lean.split("\n---\n", 1)[1] if lean.startswith("---\n") and "\n---\n" in lean else ""
    ok(rules.strip() and son and son[-1].get("text", "").strip() == rules.strip(), "that block is, with fewer, the lean agent's file as install wrote it (its text under the front matter, %d characters): the block has %d" % (len(rules.strip()), len(son[-1].get("text", "").strip()) if son else 0))
    ok(soff and LEAN not in text(soff) and not any(START_HOOK in l or PROMPT_HOOK in l for _, l in message_lines(off)), "fewer off: no rules of fewer in the system prompt, and no hook's context in the messages")
    # (fewer and its plugin add no field, no beta and no context edit to the main chat's request)
    ok(fields_of(one) == fields_of(off), "fewer off: every field but the system, the tools, the messages and the chat's id is the one with fewer on (they differ in %r)" % sorted(set(k for k, _ in set(fields_of(one)) ^ set(fields_of(off)))))

srv.shutdown()
print("start_check: Claude Code %s; fewer installed in a made-up home (fewer install claude --yes), its plugin from this repository; %d requests kept in %s" % (version, len(REQS), REQUESTS))
if three_chats:
    b = three["body"]
    lines = message_lines(three)
    region = own_lines(lines)
    own = sum(len(l) + 1 for l in context_of(three) or [])
    print("start_check: a chat's first request: %d tools, %d system blocks (the last: fewer's rules), %d messages; its cache marks: %s" % (len(b["tools"]), len(b["system"]), len(b["messages"]), "; ".join(marks_of(three))))
    print("start_check: the shared start, the same in the three chats: %s characters (tools %s, system %s), all of it up to the cache mark on the last system block" % (grouped(size(b, "tools", "system")), grouped(size(b, "tools")), grouped(size(b, "system"))))
    print("start_check: the rest, a chat's messages: %s characters in chat one, %s in chat three, where %s are the chat's own lines (the SessionStart hook's context, at the top of %s)" % (grouped(size(one["body"], "messages")), grouped(size(b, "messages")), grouped(own), lines[region[0]][0] if region else "?"))
    print("start_check: the lines of a chat's own that differed between the chats (the person's message is the same in this check's chats), of the %d named:" % len(OWN))
    for name, _ in OWN:
        if name in SEEN:
            print("  %s: %s" % (name, SEEN[name][1][:150]))
    print("start_check: what the made-up cache reads of request 1 and writes: " + "; ".join("chat %s %s and %s of %s" % (n, grouped(r["read"]), grouped(r["written"]), grouped(r["size"])) for n, r in three_chats))
if off:
    # (Claude Code's own system prompt names the project's memory folder, 2.1.332: fewer's names none)
    names = sum(text(off["body"].get("system")).count(p) for p in set([WORK, os.path.realpath(WORK)]))
    print("start_check: fewer off, the same home: %d tools (%s characters), system %s%s, messages %s" % (len(off["body"]["tools"]), grouped(size(off["body"], "tools")), grouped(size(off["body"], "system")), ", which names a folder of this home and project (so that block is one project's; fewer's names none)" if names else "", grouped(size(off["body"], "messages"))))
for what, found in (("a helper of fewer's own kind", helpers), ("1.3's switches on, the main chat (compact tools) and a helper of Claude Code's own kind", switched)):
    if found:
        m, h, h2 = found
        start = size(h["body"], "tools", "system")
        # (not a failure of this check: a helper's start is as short as fewer could make it)
        short = "" if start // 4 >= LEAST else "; about %s tokens (characters / 4): under the %s that Opus 4.6 and Haiku 4.5 ask before their cache keeps a start (the others ask 2,048 or less)" % (grouped(start // 4), grouped(LEAST))
        print("start_check: %s: the main chat's start %s characters; the helper's start %s (tools %s, system %s), its messages %s; the second helper reads %s from the made-up cache%s" % (what, grouped(size(m["body"], "tools", "system")), grouped(start), grouped(size(h["body"], "tools")), grouped(size(h["body"], "system")), grouped(size(h["body"], "messages")), grouped(h2["read"]), short))
if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("start_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("start_check: all passed (%d checks)" % checks)
