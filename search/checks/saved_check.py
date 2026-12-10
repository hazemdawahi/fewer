"""saved_check.py SEARCH PACK WORK: what Fewer saved (1.3, search/src/saved.rs), end to end on
made-up data only: a made-up person's Claude Code chats of the last days, written as Claude Code
2.1.332 writes them, and a made-up store, counted by `fewer analyze --json` and `fewer tokens
--json` and set against this program's own count of the same chats, which must agree to the token.
Each thread (a chat's main thread, one helper's own chat) is replayed as it would have been
without what Fewer did: d, how many tokens larger the thread would be, grows by what an output
given short kept out (the store's run: its full size, of the 30,000 characters Claude Code keeps;
the chat's view: the size after; a quarter of the bytes, rounded down), by B - A where Fewer made
the chat small (its own /clear: Claude Code's line for the message the plugin held back, "Prompt
dropped by a hook: Fewer: ...", after the old chat's last reply, and the new chat's /clear in the
same folder within 60 seconds; a compaction its mark in the store's saved-marks.jsonl names; a
fresh helper whose job holds Fewer's record of the helper before it); d is 0 after Claude Code's
own compaction or one the person typed; once the reply's size and d reach where Claude Code
compacts this chat (its own compaction's preTokens, else the person's on the model, else the
window less 33,000), d is the size a compaction leaves (the person's middle one) less the reply's.
Saved: d summed over the replies in the span; a program's session (entrypoint sdk-cli) left out.
The card's first lines (always the saving, a number, and what it is counted from), the line above
the prompt, the map's two switches on (their effects add up to the count), and the same chats
with a store from before 1.3 (no marks: the compaction is Claude Code's, nothing saved by it).
What each way of making chats small WOULD have saved (saved.rs `would`), the same threads replayed
forward: a fresh chat at a message of 4 words or more once the main thread's last reply read 80,000
and no work runs in the background (a command's backgroundTaskId, ended by its notification); a
compaction at a turn's end while work runs once it read 150,000 (its call reads the chat once); a
fresh agent once its step read 100,000 and 30,000 past its own first reply and a note of 2,000, when
it went on (its note one more reply); the size left: the person's middle first reply of a main
thread (or the chat's own, the larger), their middle size after Claude Code's own compactions, the
agent's start and the note; then the real growth. The map's and the card's numbers, and the card's
lines for what is not in the chats already.
Every process gets a made-up HOME and agents' folders (safe_env.py); WORK is a new scratch folder.
"""
import calendar, importlib.util, json, os, subprocess, sys, time

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, PACK, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
for name in ("mcpc", "safe_env"):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    globals()[name] = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(globals()[name])
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
PROJ, HOME, CDIR = WORK + "/proj", WORK + "/store", WORK + "/claude"
FOLDER = CDIR + "/projects/-made-up-proj"
for d in (PROJ, HOME, FOLDER):
    os.makedirs(d)
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = 2026-11-23T18:00:00\n")
env = safe.env(FEWER_HOME=HOME, FEWER_CLAUDE_DIR=CDIR, FEWER_PROJECT=PROJ, FEWER_TEST_NO_PACK="1", FEWER_PACK_BIN=PACK, GIT_CEILING_DIRECTORIES=WORK)
fails = []
checks = 0


def ok(cond, what):
    global checks
    checks += 1
    print(("ok   " if cond else "FAIL ") + what)
    if not cond:
        fails.append(what)


T0 = int(time.time()) - 3 * 86400
DROP = "Prompt dropped by a hook: Fewer: this chat re-reads 100K tokens a reply, so your message goes to a fresh chat; where you were is carried over"
CLEAR = "<command-name>/clear</command-name>\n            <command-message>clear</command-message>\n            <command-args></command-args>"
RECORD = "fewer's record of the helper before you"
VIEW = "cargo test: exit 101 after 41 s; 307 lines saved as r12\nproblems: 1 line\n  12 error[E0308]: mismatched types"
FULL = 40_000
OUT = 50


def ts(sec):
    return time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(T0 + sec)) + ".000Z"


class Chat:
    """A made-up session's lines (and the spec this program counts from: each thread's steps)."""

    def __init__(self, sid, entry="cli"):
        self.sid, self.entry, self.lines, self.helpers = sid, entry, [], {}
        self.n = 0

    def base(self, sec, agent=None):
        o = {"timestamp": ts(sec), "sessionId": self.sid, "cwd": PROJ, "entrypoint": self.entry, "isSidechain": agent is not None}
        if agent:
            o["agentId"] = agent
        return o

    def put(self, o, agent):
        (self.helpers.setdefault(agent, []) if agent else self.lines).append(o)

    def reply(self, sec, s, agent=None, tools=()):
        self.n += 1
        mid = "msg_%s_%d" % (self.sid[:6], self.n)
        u = {"input_tokens": 100, "cache_creation_input_tokens": 900, "cache_read_input_tokens": s - 1000, "output_tokens": OUT}
        # (a tool: (id, command), or (id, command, True) for one run in the background)
        content = [{"type": "text", "text": "done"}] + [{"type": "tool_use", "id": t[0], "name": "Bash", "input": dict({"command": t[1]}, **({"run_in_background": True} if t[2:] == (True,) else {}))} for t in tools]
        self.put(dict(self.base(sec, agent), type="assistant", message={"id": mid, "model": "claude-opus-5-5", "role": "assistant", "content": content, "usage": u}), agent)

    def ran(self, sec, tool, res):
        self.lines.append(dict(self.base(sec), type="user", toolUseResult=res, message={"role": "user", "content": [{"type": "tool_result", "tool_use_id": tool, "content": "started"}]}))

    def queued(self, sec, task, how):
        self.lines.append(dict(self.base(sec), type="queue-operation", operation="enqueue", content="<task-notification>\n<task-id>%s</task-id>\n<status>%s</status>\n</task-notification>" % (task, how)))

    def said(self, sec, text, agent=None):
        self.put(dict(self.base(sec, agent), type="user", message={"role": "user", "content": text}), agent)

    def result(self, sec, tool, text, agent=None):
        self.put(dict(self.base(sec, agent), type="user", message={"role": "user", "content": [{"type": "tool_result", "tool_use_id": tool, "content": text}]}), agent)

    def system(self, sec, sub, extra):
        self.lines.append(dict(self.base(sec), type="system", subtype=sub, **extra))

    def compact(self, sec, trigger, pre):
        self.system(sec, "compact_boundary", {"content": "Conversation compacted", "compactMetadata": {"trigger": trigger, "preTokens": pre}})
        self.lines.append(dict(self.base(sec), type="user", isCompactSummary=True, message={"role": "user", "content": "This session is being continued from a previous conversation."}))

    def write(self):
        with open(os.path.join(FOLDER, self.sid + ".jsonl"), "w") as f:
            f.write("".join(json.dumps(o, separators=(",", ":")) + "\n" for o in self.lines))
        for agent, ls in self.helpers.items():
            d = os.path.join(FOLDER, self.sid, "subagents")
            os.makedirs(d, exist_ok=True)
            with open(os.path.join(d, "agent-%s.jsonl" % agent), "w") as f:
                f.write("".join(json.dumps(dict(o, isSidechain=True), separators=(",", ":")) + "\n" for o in ls))


SID = lambda k: "5a7ed000-0000-4000-8000-%012d" % k
chats = []
# (a) Fewer's own /clear: A ends at 100,000 with Claude Code's line for the held message; B, in the
# same folder, begins with the /clear 2 seconds later, at 20,000
a = Chat(SID(1))
a.said(0, "fix the parser")
for k, s in enumerate((40_000, 60_000, 100_000)):
    a.reply(10 + k, s)
a.system(100, "informational", {"content": DROP, "level": "info"})
b = Chat(SID(2))
b.said(102, CLEAR)
b.said(103, "now review the lexer")
for k, s in enumerate((20_000, 30_000, 40_000)):
    b.reply(110 + k, s)
# (b) Fewer's own compaction (its mark), then Claude Code's own at 160,000
c = Chat(SID(3))
c.said(1_000, "go on")
c.reply(1_010, 150_000)
c.compact(1_020, "manual", 150_001)
c.reply(1_030, 30_000)
c.reply(1_031, 50_000)
c.compact(1_040, "auto", 160_000)
c.reply(1_050, 25_000)
c.reply(1_051, 35_000)
MARKS = [{"v": 1, "kind": "compact", "session": c.sid, "ms": (T0 + 1_025) * 1000, "started": True}]
# (c) a helper that handed off, and the fresh helper whose job names it
dch = Chat(SID(4))
dch.said(2_000, "find the leak")
dch.reply(2_001, 10_000)
dch.said(2_002, "the job", agent="x")
for k, s in enumerate((20_000, 60_000, 100_000)):
    dch.reply(2_010 + k, s, agent="x")
dch.said(2_020, "the job\n\n%s (it handed off; agent x): go on from its note, and do not redo its work." % RECORD, agent="y")
for k, s in enumerate((10_000, 20_000, 30_000)):
    dch.reply(2_030 + k, s, agent="y")
dch.reply(2_040, 12_000)
# (d) an output Fewer gave short: the store's run 12 holds its 40,000 bytes
e = Chat(SID(5))
e.said(3_000, "run the tests")
e.reply(3_001, 10_000, tools=[("t1", "fewer run --short -- cargo test")])
e.result(3_002, "t1", VIEW)
for k in range(3):
    e.reply(3_010 + k, 10_000)
# (e) a program's sessions (claude -p), with a /clear of Fewer's between them: left out
p1, p2 = Chat(SID(6), "sdk-cli"), Chat(SID(7), "sdk-cli")
p1.said(4_000, "a job")
p1.reply(4_001, 100_000)
p1.system(4_002, "informational", {"content": DROP, "level": "info"})
p2.said(4_003, CLEAR)
p2.reply(4_004, 20_000)
# (f) what each way would have saved: a main chat with a command in the background (a typed
# message at 160,000 while it runs: a compaction; at 180,000 once it ended: a fresh chat; a short
# answer: neither), and a helper z of its whose step passes 100,000 and goes on
f = Chat(SID(8))
f.said(5_000, "build it and run the checks")
f.reply(5_001, 30_000, tools=[("b1", "cargo build", True)])
f.ran(5_002, "b1", {"backgroundTaskId": "bt1"})
f.reply(5_003, 160_000)
f.said(5_010, "now look at the lexer too")
f.reply(5_011, 170_000)
f.reply(5_012, 180_000)
f.queued(5_020, "bt1", "completed")
f.said(5_030, "and then the parser please")
f.reply(5_031, 190_000)
f.reply(5_032, 200_000)
f.said(5_040, "yes")
f.reply(5_041, 210_000)
f.said(5_050, "the job", agent="z")
for k, s in enumerate((20_000, 60_000, 110_000, 120_000, 130_000)):
    f.reply(5_060 + k, s, agent="z")
for ch in (a, b, c, dch, e, p1, p2, f):
    ch.write()
    chats.append(ch)
os.makedirs(HOME + "/projects/proj-1a2b")
with open(HOME + "/projects/proj-1a2b/project", "w") as f:
    f.write("root = %s\nname = proj\nnext = 13\n" % PROJ)
with open(HOME + "/projects/proj-1a2b/runs.jsonl", "w") as f:
    f.write(json.dumps({"id": 12, "kind": "run", "state": "ready", "start": 1, "end": 2, "bytes": FULL, "lines": 307, "cmd": ["cargo", "test"], "cwd": PROJ}) + "\n")


def write_marks(marks):
    with open(HOME + "/saved-marks.jsonl", "w") as f:
        f.write("".join(json.dumps(m) + "\n" for m in marks))


# ---- this program's own count, from the spec (the lines above), by the rules in the docstring


def threads_of():
    """Each thread's steps, from the lines written: ('r', s), ('k', tokens), ('c', auto, pre, at),
    and a main thread's turn ends ('t', typed, busy): before a message or a notice once it replied,
    whether Fewer's fresh chat would move it (4 words, no /, ! or #, no @file) and whether a task
    started in the background (its backgroundTaskId) still ran (its notification: ended)."""
    out = []
    for ch in chats:
        for agent, ls in [("", ch.lines)] + sorted(ch.helpers.items()):
            t = {"chat": ch.sid, "agent": agent, "program": ch.entry == "sdk-cli", "drop": None, "clear": None, "from": None, "steps": []}
            calls, tasks = set(), set()
            for o in ls:
                sec = calendar.timegm(time.strptime(o["timestamp"][:19], "%Y-%m-%dT%H:%M:%S"))
                replied = any(st[0] == "r" for st in t["steps"])
                if o["type"] == "queue-operation":
                    task, how = o["content"].split("<task-id>")[1].split("<")[0], o["content"].split("<status>")[1].split("<")[0]
                    if how in ("completed", "failed", "killed", "stopped"):
                        tasks.discard(task)
                    continue
                if o["type"] == "user" and "toolUseResult" in o:
                    if o["message"]["content"][0]["tool_use_id"] in calls and o["toolUseResult"].get("backgroundTaskId"):
                        tasks.add(o["toolUseResult"]["backgroundTaskId"])
                    continue
                if o["type"] == "user" and not agent and replied and isinstance(o["message"]["content"], str) and not o.get("isCompactSummary"):
                    text = o["message"]["content"]
                    words = text.split()
                    typed = not text.startswith("<task-notification>") and len(words) >= 4 and text[:1] not in "/!#" and not any(w.startswith("@") and len(w) > 1 for w in words)
                    t["steps"].append(("t", typed, bool(tasks)))
                if o["type"] == "assistant":
                    u = o["message"]["usage"]
                    t["steps"].append(("r", u["input_tokens"] + u["cache_creation_input_tokens"] + u["cache_read_input_tokens"]))
                    t["drop"] = None
                    calls |= set(p["id"] for p in o["message"]["content"] if p["type"] == "tool_use" and p["input"].get("run_in_background"))
                elif o["type"] == "system" and o["subtype"] == "compact_boundary":
                    t["steps"].append(("c", o["compactMetadata"]["trigger"] == "auto", o["compactMetadata"]["preTokens"], sec))
                elif o["type"] == "system" and o.get("content", "").startswith("Prompt dropped by a hook: Fewer: this chat re-reads"):
                    t["drop"] = sec
                elif o["type"] == "user" and isinstance(o["message"]["content"], list):
                    text = o["message"]["content"][0]["content"]
                    if " saved as r12" in text:
                        t["steps"].append(("k", (min(FULL, 30_000) - len(text.encode())) // 4))
                elif o["type"] == "user" and not o.get("isCompactSummary") and not replied:
                    text = o["message"]["content"]
                    if not agent and "<command-name>/clear</command-name>" in text:
                        t["clear"] = sec
                    if agent and RECORD in text:
                        t["from"] = text.split("; agent ", 1)[1].split(")", 1)[0]
            out.append(t)
    return out


def count(threads, marks):
    threads = [t for t in threads if not t["program"]]
    # (a mark names one compaction: its session's, of its kind (Fewer's own is a command's, manual;
    # its answer to Claude Code's own, auto), the latest from 30 s after the mark to 300 s before)
    named = {}
    for m in marks:
        at = [st[3] for t in threads if t["chat"] == m["session"] for st in t["steps"] if st[0] == "c" and st[1] != m["started"] and -30 <= m["ms"] // 1000 - st[3] <= 300]
        if at:
            named[(m["session"], max(at))] = m["started"]
    fewers = lambda chat, at: named.get((chat, at))
    pres, afters = [], []
    for t in threads:
        wait = False
        for st in t["steps"]:
            if st[0] == "c":
                wait = st[1] and fewers(t["chat"], st[3]) is None
                if wait and st[2] > 0:
                    pres.append(st[2])
            elif st[0] == "r" and wait:
                afters.append(st[1])
                wait = False
    mid = lambda v: sorted(v)[len(v) // 2] if v else None
    # (joins: Fewer's /clear, unique both ways; a fresh helper named by its record)
    nxt = {}
    for i, t in enumerate(threads):
        if t["agent"] or t["drop"] is None:
            continue
        news = [j for j, u in enumerate(threads) if j != i and not u["agent"] and u["clear"] is not None and 0 <= u["clear"] - t["drop"] <= 60]
        if len(news) == 1 and sum(1 for k, v in enumerate(threads) if not v["agent"] and v["drop"] is not None and 0 <= threads[news[0]]["clear"] - v["drop"] <= 60) == 1:
            nxt[i] = news[0]
    for j, u in enumerate(threads):
        if u["from"]:
            olds = [i for i, t in enumerate(threads) if t["chat"] == u["chat"] and t["agent"] == u["from"]]
            if len(olds) == 1 and olds[0] not in nxt:
                nxt[olds[0]] = j
    starts = [i for i in range(len(threads)) if i not in nxt.values()]
    total = {"used": 0, "saved": 0, "fresh": 0, "compact": 0, "handoff": 0, "short": 0}
    for i in starts:
        chain = [i]
        while chain[-1] in nxt:
            chain.append(nxt[chain[-1]])
        sizes = [st[1] for k in chain for st in threads[k]["steps"] if st[0] == "r"]
        own = [st[2] for k in chain for st in threads[k]["steps"] if st[0] == "c" and st[1] and st[2] > 0 and fewers(threads[k]["chat"], st[3]) is None]
        if own:
            point = min(own)
        elif pres:
            point = mid(pres)
        else:
            point = (1_000_000 if max(sizes) > 200_000 else 200_000) - 33_000
        after = min(mid(afters) if afters else sizes[0], point)
        # (each stretch with no compaction of Claude Code's or the person's: its largest reply)
        tops, stretch = [0], 0
        for k in chain:
            for st in threads[k]["steps"]:
                if st[0] == "c" and fewers(threads[k]["chat"], st[3]) is None:
                    tops.append(0)
                elif st[0] == "r":
                    tops[-1] = max(tops[-1], st[1])
        d, last, pend, did = 0, None, None, None
        for pos, k in enumerate(chain):
            if pos:
                pend, did = "add", ("handoff" if threads[k]["agent"] else "fresh")
            for st in threads[k]["steps"]:
                if st[0] == "k":
                    d += st[1]
                    total["short"] += 1
                elif st[0] == "c":
                    f = fewers(threads[k]["chat"], st[3])
                    pend, did = ("add", "compact") if f is True else ("after", "compact") if f is False else ("reset", None)
                    stretch += f is None
                elif st[0] == "r":
                    s = st[1]
                    if pend == "add" and last is not None:
                        d += last - s
                    elif pend == "reset":
                        d = 0
                    elif pend == "after":
                        d = after - s
                    pend = None
                    if did:
                        total[did] += 1
                        did = None
                    if d > 0 and s + d >= max(point, tops[stretch] + 1):
                        d = after - s
                    total["used"] += s
                    total["saved"] += max(d, min(s, sizes[0], after) - s)
                    last = s
    total["after"] = mid(afters) or 0
    return total


def would(threads, way, compacted):
    """`way` ("fresh", "compact", "agents") replayed forward, by the rules in the docstring: the
    tokens of the threads it touches, what they would re-read with it, the times it came, and
    every thread's tokens."""
    threads = [t for t in threads if not t["program"]]
    mid = lambda v: sorted(v)[len(v) // 2] if v else None
    sizes = lambda t: [st[1] for st in t["steps"] if st[0] == "r"]
    first_mid = mid([sizes(t)[0] for t in threads if not t["agent"] and sizes(t)]) or 0
    w = {"all": 0, "tokens": 0, "with": 0, "times": 0}
    for t in threads:
        touch = (way == "agents") == bool(t["agent"])
        al = sizes(t)
        start, most = (al[0], max(al)) if al else (0, 0)
        hi = max(most + 1, (1_000_000 if most > 200_000 else 200_000) - 33_000)
        grow, prev = [], None
        for st in t["steps"]:
            if st[0] == "r":
                if prev is not None and st[1] > prev:
                    grow.append(st[1] - prev)
                prev = st[1]
            elif st[0] == "c":
                prev = None
        grow = mid(grow) or 0
        after = {"fresh": max(first_mid, start), "compact": 80_000 if compacted is None else compacted, "agents": start + 2_000}[way]
        r, last, made, real, armed, due = 0, None, False, None, True, None
        for st in t["steps"]:
            if st[0] == "c":
                real = (True if real is None else real) and st[1]
            elif st[0] == "t" and last is not None:
                f = last[1]
                ok = (way == "fresh" and st[1] and not st[2] and f >= 80_000) or (way == "compact" and st[2] and armed and f >= 150_000)
                if touch and ok and not made and real is None:
                    made = True
                    if way == "compact":
                        armed = False
                        w["with"] += f
                    w["times"] += 1
            elif st[0] == "r":
                s = st[1]
                if due is not None:
                    made, due = True, None
                    w["with"] += last[1]
                    w["times"] += 1
                if last is None:
                    fs = s
                elif real is not None:
                    fs = max((after if made else last[1]) + grow, s) if real and r > 0 else s
                elif made:
                    fs = after + max(s - last[0], 0)
                else:
                    fs = max(s - r, min(s, after))
                real, made = None, False
                if fs > s and fs >= hi:
                    fs = s
                r = s - fs
                w["all"] += s
                if touch:
                    w["tokens"] += s
                    w["with"] += fs
                if fs < 150_000:
                    armed = True
                if touch and way == "agents" and fs >= 100_000 and fs >= after + 30_000:
                    due = True
                last = (s, fs)
    w["saved"] = w["tokens"] - w["with"]
    return w


def run(*args):
    r = subprocess.run([SEARCH] + list(args), cwd=PROJ, env=env, capture_output=True, text=True)
    return r.returncode, r.stdout, r.stderr


def human(n):
    """As the card says a count: 9,870, 870K, 3.1M, 1.2B."""
    one = lambda v, unit: ("%.1f" % v).removesuffix(".0") + unit
    if n <= 9_999:
        return "{:,}".format(n)
    if n <= 999_499:
        return "%dK" % round(n / 1e3)
    if n <= 999_949_999:
        return one(n / 1e6, "M")
    return one(n / 1e9, "B")


def plain_count(n):
    """As the plain card says a count: 9,870, 870,000, 3.1 million, 1.2 billion."""
    h = human(n)
    ends = dict(K=",000", M=" million", B=" billion")
    return h[:-1] + ends[h[-1]] if h[-1] in ends else h


THREADS = threads_of()
MAP_TOKENS = sum(st[1] + OUT for t in THREADS for st in t["steps"] if st[0] == "r")
for label, marks in (("with the plugin's mark", MARKS), ("a store from before 1.3 (no marks)", None)):
    if marks is None:
        os.remove(HOME + "/saved-marks.jsonl")
    else:
        write_marks(marks)
    want = count(THREADS, marks or [])
    code, out, err = run("analyze", "--json", "--days", "7", "--no-open")
    ok(code == 0, "%s: fewer analyze --json runs (%s)" % (label, err.strip()[:200]))
    m = json.loads(out) if code == 0 and out.strip().startswith("{") else {}
    got = m.get("counted", {})
    ok(all(got.get(k) == want[k] for k in want), "%s: the map counts what this program counts: %s, it: %s" % (label, want, dict((k, got.get(k)) for k in want)))
    acts = m.get("activities", [])
    ok(sum(x["saved"] for x in acts) == max(0, want["saved"]) and m.get("tokens") == MAP_TOKENS, "%s: the map's activities hold the saving (%d) and its tokens are the chats' (%d): %s, %s" % (label, max(0, want["saved"]), MAP_TOKENS, sum(x["saved"] for x in acts), m.get("tokens")))
    ons = sorted(s["id"] for s in m.get("switches", []) if s["on"])
    ok(ons == ["short-output", "smaller-chats"], "%s: the switches on, the shortened outputs' and the smaller chats': %s" % (label, ons))
    code, out, err = run("tokens", "--json")
    j = json.loads(out) if code == 0 and out.strip().startswith("{") else {}
    s = j.get("saved") or {}
    ok(s.get("saved") == max(0, want["saved"]) and s.get("lost") == max(0, -want["saved"]) and s.get("used") == MAP_TOKENS, "%s: fewer tokens --json: saved %s lost %s used %s, this program %d of %d" % (label, s.get("saved"), s.get("lost"), s.get("used"), want["saved"], MAP_TOKENS))
    ok((s.get("fresh_chats"), s.get("made_small"), s.get("fresh_helpers"), s.get("outputs_short")) == (want["fresh"], want["compact"], want["handoff"], want["short"]), "%s: what it is counted from: %s" % (label, (s.get("fresh_chats"), s.get("made_small"), s.get("fresh_helpers"), s.get("outputs_short"))))
    # (1.3: the plain card's first line says it, as saved.rs counts it; --why holds the full
    # card's lines, under "All the details:")
    code, out, err = run("tokens")
    plain = out.splitlines()
    kept, lost = max(0, want["saved"]), max(0, -want["saved"])
    if s.get("part") == "less than 0.1%":
        saying = "  Saved in the last 7 days: no difference you can measure" + (" (Fewer started no new chat or helper)" if want["fresh"] == 0 and want["handoff"] == 0 else " (within 0.1%)")
    elif lost:
        saying = "  Saved in the last 7 days: none; your chats re-read %s more than without Fewer (%s)" % (plain_count(lost), s.get("part"))
    elif kept == 0:
        saying = "  Saved in the last 7 days: none; your chats re-read the same as without Fewer"
    else:
        saying = "  Saved in the last 7 days: %s fewer tokens than without Fewer (%s tokens)" % (s.get("part"), plain_count(kept))
    ok(len(plain) > 2 and plain[1] == "" and plain[2] == saying and all(len(x) <= 100 or x.endswith("/config") for x in plain) and plain[-3] == "  More: run fewer tokens --why in a terminal"
       and "helper_window" not in out, "%s: the plain card: %r (want %r)" % (label, out[:900], saying))
    code, out, err = run("tokens", "--why")
    lines = out.split("\nAll the details:\n", 1)[-1].splitlines()
    lines.insert(0, "fewer: your Claude Code tokens, all projects")
    first ="  fewer saved you %s tokens in the last 7 days: %s of what your chats would have re-read without it" % (human(max(0, want["saved"])), s.get("part"))
    ok(len(lines) > 2 and lines[1] == first, "%s: the card's first line: %r (want %r)" % (label, lines[1] if len(lines) > 1 else out, first))
    words = lambda n, one, many: "%d %s" % (n, one if n == 1 else many)
    second = "  counted from your chats' own records: %s, %s, %s, %s" % (words(want["fresh"], "fresh chat", "fresh chats"), words(want["compact"], "chat made small", "chats made small"), words(want["handoff"], "fresh helper", "fresh helpers"), words(want["short"], "output given short", "outputs given short"))
    ok(len(lines) > 2 and lines[2] == second, "%s: what it is counted from, in words: %r" % (label, lines[2] if len(lines) > 2 else out))
    line = json.load(open(HOME + "/line.json")).get("text", "") if os.path.exists(HOME + "/line.json") else ""
    ok(line == "Fewer: saved %s tokens in 7 days, %s" % (human(max(0, want["saved"])), s.get("part")), "%s: the line above the prompt: %r" % (label, line))
    # (what each way would have saved, replayed forward: the map's data, the card's --json, and the
    # card's lines for what is not in the chats already, the largest first)
    ids = (("fresh", "fresh-chat"), ("compact", "busy-compact"), ("agents", "fresh-agents"))
    ways = [(way, wid, would(THREADS, way, want["after"] or None)) for way, wid in ids]
    keys = ("tokens", "saved", "all", "times")
    mine = [dict([("id", wid)] + [(k, w[k]) for k in keys]) for way, wid, w in ways]
    ok(m.get("would") == mine, "%s: the map's would: %s, this program: %s" % (label, m.get("would"), mine))
    ok(s.get("would") == mine and s.get("would_days") == 7, "%s: fewer tokens --json would: %s in %s days" % (label, s.get("would"), s.get("would_days")))
    ok(all(w["times"] == 1 and w["saved"] > 0 for _, _, w in ways), "%s: each way comes once and saves: %s" % (label, mine))
    kept = max(0, want["saved"])
    expect = []
    for way, wid, w in ways:
        on = dict(fresh=want["fresh"], compact=want["compact"], agents=want["handoff"])[way] > 0
        if kept * 100 >= 50 * (MAP_TOKENS + kept) or on or w["saved"] <= 0 or w["saved"] * 100 < w["all"]:
            continue
        pct = lambda of: (w["saved"] * 100 + of // 2) // of
        what, whose, todo = dict(
            fresh=("a fresh chat at your next message once a chat re-reads 80K and no work runs in the background", "your main chats'", "it comes with this version"),
            compact=("Claude Code's own compaction once a chat re-reads 150K, also while work runs,", "your main chats'", "add the line busy = compact to "),
            agents=("a fresh helper or workflow agent once its own chat re-reads 100K", "your helpers' and workflow agents'", "not built yet"),
        )[way]
        expect.append((w["saved"], "  %s would have saved about %d%% of %s tokens (%d%% of all your tokens) on your own last 7 days: %s" % (what, pct(w["tokens"]), whose, pct(w["all"]), todo)))
    expect = [x for _, x in sorted(expect, key=lambda e: -e[0])]
    said = [x for x in lines if " would have saved about " in x]
    ok(len(said) == len(expect) and all(x == e or (e.endswith(" to ") and x.startswith(e) and x.endswith("/config")) for x, e in zip(said, expect)), "%s: the card's lines of what would save more: %r, this program: %r" % (label, said, expect))
    print("  %s: this program counts %s; would %s" % (label, want, mine))

print("\n%d checks, %d failed" % (checks, len(fails)))
if fails:
    raise SystemExit("saved_check: FAILED: " + "; ".join(fails))
print("saved_check: ALL PASSED")
