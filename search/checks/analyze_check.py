"""analyze_check.py SEARCH PACK WORK: `fewer analyze` (the Fewer map), end to end on made-up data only:
made-up Claude Code chats (their transcripts, an Agent helper's and a workflow agent's files, an old
chat past the window) and a made-up store (a run Fewer shortened, with its full size; fewer's own
helper, web and look runs in helpers.jsonl; the config's period). Every number of the map's data
(--json) is checked against Python's own count of the same made-up replies, whose activities are
given here by hand: the activities add up to the total, a reply with two tool calls is split, the
helpers' and workflows' agents are help, a shell command that writes a file is fix and a read-only
one is not, Windows paths are read as such, what the shortened output kept out (once for every
later reply, of the 30,000 characters Claude Code would have kept, as far as the reply's window had
room), the switches only where they apply (the reminder to /clear: a chat past 150K tokens a reply
and no plugin; a smaller start: a skill with a description, while Fewer is on; Fewer off now: what
it saved before in the summary only, no smaller start asked). Then the summary in plain words
(fewer than 10 chats: how many so far; then 10), the page (the template with the data and nothing
else: a chat holding "</script><b>x</b>" does not change it), --json, --no-open and the opener, no
question without a terminal, --days, the help, and a chat Claude Code no longer has counted from
fewer's saved copy (`sessions sync`, fewer-pack: PACK). The agents (Claude Code's own layout:
<session>/subagents/agent-<id>.jsonl, a workflow's under subagents/workflows/<run>/ with its
.meta.json): the same tokens by who did the work (the chats, an Explore helper by the Agent call that
started it, a workflow's agent, fewer's own runs and a chat Claude Code kept of one), each kind's
agents run and what Fewer saved in its replies, and the most at once, against Python's own count;
the data's keys are the page's sample's (map_page/sample.json). Then the estimates of Fewer's
features that keep no record: with none of them in the chats, no switch for them; then made-up chats
showing each (read-ahead's text as Claude Code keeps it, a `fewer read` of a long file with a fold, a
`fewer web` answer read again until a compaction, a helper run as fewer-worker, a /clear with Fewer's
handoff card; not what read-ahead did not give whole, a `fewer web --help`, a `fewer web` in the
background, a `fewer read` Claude Code showed in part), each switch on with Python's own estimate
(capped), the summary's "about" and "estimated"; read-ahead turned off, Fewer off: not theirs. Then
the page's own tests (map_page/run.js) with node or bun when one is found (passed over, and said,
when neither is). Every process gets a made-up HOME and agents' folders (safe_env.py); WORK is a new
scratch folder.
"""
import datetime, importlib.util, json, math, os, pty, re, select, shutil, subprocess, sys, time

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, PACK, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
PROJ, HOME = WORK + "/proj", WORK + "/store"
os.makedirs(PROJ)
os.makedirs(HOME)
IDS = ["test", "fix", "read", "chat", "search", "build", "help", "web"]
NOW = datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0)
LONG = 150000
fails = []


def ok(cond, what):
    if not cond:
        fails.append(what)
        print("FAIL: " + what, flush=True)


def when(days_ago, sec=0, z=True):
    t = NOW - datetime.timedelta(days=days_ago) + datetime.timedelta(seconds=sec)
    return t.strftime("%Y-%m-%dT%H:%M:%S") + (".000Z" if z else "")


ON = when(10, z=False)
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % ON)

# ---- the made-up chats: each reply with the activities of its calls, given by hand
SID_A, SID_B, SID_C = "aaaaaaaa-0000-4000-8000-00000000000a", "bbbbbbbb-0000-4000-8000-00000000000b", "cccccccc-0000-4000-8000-00000000000c"
CLAUDE = safe.agents["claude"]
FOLDER = os.path.join(CLAUDE, "projects", "-made-up-proj")
VIEW = "cargo test: exit 101 after 41 s; 307 lines saved as r12\nproblems: 1 line\n  12 error[E0308]: mismatched types\nthe whole output (307 lines): `fewer tool lines r12:1-40`, any A-B"
FULL = 40000


def tool(tid, name, kind, **inp):
    return {"block": {"type": "tool_use", "id": tid, "name": name, "input": inp}, "kind": kind}


def bash(tid, cmd, kind):
    return tool(tid, "Bash", kind, command=cmd)


class Chat:
    def __init__(self, sid):
        self.sid, self.lines, self.replies, self.events = sid, [], [], []

    def said(self, t, text):
        self.lines.append({"type": "user", "cwd": PROJ, "sessionId": self.sid, "timestamp": t, "message": {"role": "user", "content": text}})
        self.events.append(("said", t))

    def reply(self, mid, t, u, calls=(), talk=False, words="done"):
        blocks = [{"type": "text", "text": words}] + [c["block"] for c in calls]
        for i, b in enumerate(blocks):
            self.lines.append({"type": "assistant", "cwd": PROJ, "sessionId": self.sid, "isSidechain": False, "timestamp": t, "uuid": "%s-%d" % (mid, i),
                               "message": {"id": mid, "role": "assistant", "model": "claude-opus-5-5", "content": [b], "usage": {"input_tokens": u[0], "cache_creation_input_tokens": u[1], "cache_read_input_tokens": u[2], "output_tokens": u[3]}}})
        self.replies.append({"id": mid, "t": t, "u": u, "kinds": [c["kind"] for c in calls], "talk": talk})
        self.events.append(("reply", t, u))

    def result(self, t, tid, text):
        self.lines.append({"type": "user", "cwd": PROJ, "sessionId": self.sid, "timestamp": t, "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": tid, "content": text}]}})
        self.events.append(("result", t, text))

    def started(self, t, tid, agent):
        """An Agent call's result as Claude Code 2.1.332 writes it: it names the helper (agentId)."""
        self.lines.append({"type": "user", "cwd": PROJ, "sessionId": self.sid, "timestamp": t, "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": tid, "content": [{"type": "text", "text": "found it"}]}]},
                           "toolUseResult": {"status": "completed", "agentId": agent, "content": [{"type": "text", "text": "found it"}]}})

    def hook(self, t, event, text):
        # (a hook's text as Claude Code 2.1.332 keeps it: an attachment line)
        self.lines.append({"type": "attachment", "cwd": PROJ, "sessionId": self.sid, "isSidechain": False, "timestamp": t, "version": "2.1.332",
                           "attachment": {"type": "hook_additional_context", "content": [text], "hookName": event, "toolUseID": "hook-1", "hookEvent": event}})

    def compacted(self, t):
        self.lines.append({"type": "user", "cwd": PROJ, "sessionId": self.sid, "isCompactSummary": True, "timestamp": t, "message": {"role": "user", "content": "the summary"}})

    def write(self, rel=None, mtime=None):
        p = os.path.join(FOLDER, rel or self.sid + ".jsonl")
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w") as f:
            f.write("".join(json.dumps(o) + "\n" for o in self.lines))
        if mtime:
            os.utime(p, (mtime, mtime))


def helper_file(sid, rel, replies, meta=None):
    p = os.path.join(FOLDER, sid, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f:
        for mid, t, u, blocks in replies:
            for b in blocks or [{"type": "text", "text": "x"}]:
                f.write(json.dumps({"type": "assistant", "cwd": PROJ, "sessionId": sid, "isSidechain": True, "timestamp": t, "message": {"id": mid, "content": [b], "usage": {"input_tokens": u[0], "cache_creation_input_tokens": u[1], "cache_read_input_tokens": u[2], "output_tokens": u[3]}}}) + "\n")
    if meta is not None:
        with open(p[:-len(".jsonl")] + ".meta.json", "w") as f:
            json.dump(meta, f)
    return [(t, u) for _, t, u, _ in replies]


a = Chat(SID_A)
a.said(when(40), "an old message")
a.reply("a0", when(40, 5), (9, 9, 9, 9), [bash("t0", "cargo build", "build")])
a.said(when(3), "run the tests and read the parser")
a.reply("a1", when(3, 5), (3, 1000, 20000, 501), [bash("t1", "cargo test", "test"), tool("t2", "Read", "read", file_path=PROJ + "/src/a.py")])
a.result(when(3, 6), "t1", "test result: ok. 3 passed")
a.result(when(3, 7), "t2", "def f(): pass")
a.reply("a2", when(3, 10), (2, 500, 21000, 300), [bash("t3", "fewer run --short -- cargo test", "test")])
a.result(when(3, 50), "t3", VIEW)
a.reply("a3", when(3, 60), (1, 200, 22000, 100))
a.reply("a4", when(3, 70), (1, 200, 22500, 100))
a.said(when(3, 80), "now add the file")
a.reply("a5", when(3, 90), (1, 300, 23000, 200), [bash("t5", "mkdir -p src && cat > src/new.py <<'EOF'\nprint('</script>')\ncargo test\nEOF", "fix")])
a.reply("a6", when(3, 100), (1, 300, 23500, 50), [bash("t6", "sed -n '1,5p' src/a.py && wc -l src/a.py", "read")])
a.reply("a7", when(3, 110), (1, 400, 24000, 80), [tool("t7", "Agent", "help", prompt="look", subagent_type="Explore")])
a.started(when(3, 114), "t7", "h1")
a.reply("a8", when(3, 120), (1, 100, 24500, 60), [bash("t8", r"C:\Users\me\.local\bin\fewer.exe read C:\proj\src\main.rs", "read"), bash("t9", r'"C:\Program Files\nodejs\npm.cmd" test', "test"), bash("t10", r"dir C:\proj\src 2> NUL", "search")])
a.reply("a9", when(3, 130), (1, 100, 25000, 40), [tool("t11", "WebFetch", "web", url="https://example.com"), bash("t12", 'fewer web "what changed"', "web"), tool("t13", "Grep", "search", pattern="x"), bash("t14", "grep -rn foo src | head", "search")])
a.reply("a10", when(3, 140), (1, 1000, 180000, 70), [bash("t15", "git status && git diff", "build")])
a.reply("a11", when(3, 150), (5, 5, 5, 5), [tool("t16", "TodoWrite", "chat", todos=[])], talk=True)
a.write()
# (the Agent tool's helper and a workflow's agent: all their replies are help, whatever they ran;
# the helper an Explore agent by the call that started it (its file has no .meta.json), the
# workflow's agent by its folder and its .meta.json)
helpers = [("explore", helper_file(SID_A, "subagents/agent-h1.jsonl", [("h1", when(3, 112), (5, 2000, 0, 50), [{"type": "tool_use", "id": "x1", "name": "Bash", "input": {"command": "cargo test"}}, {"type": "tool_use", "id": "x2", "name": "Edit", "input": {}}]), ("h2", when(3, 113), (1, 100, 2000, 20), None)]))]
helpers.append(("workflow", helper_file(SID_A, "subagents/workflows/wf_r1/agent-w1.jsonl", [("w1", when(3, 115), (7, 3000, 100, 70), None)],
                                        meta={"agentType": "workflow-subagent", "description": "w", "workflowPhase": "Build", "spawnDepth": 1, "inWorkflowRun": True})))

b = Chat(SID_B)
b.said(when(2), "run the unit tests")
b.reply("b1", when(2, 5), (2, 400, 3000, 30), [bash("u1", "npm run test:unit", "test")])
b.reply("b2", when(2, 10), (1, 100, 3500, 20), [tool("u2", "Edit", "fix", file_path="a"), tool("u3", "Write", "fix", file_path="b")])
b.write()
# a chat from before the window, its file from then too: not read
c = Chat(SID_C)
c.said(when(45), "old")
c.reply("c1", when(45, 5), (100, 100, 100, 100), [bash("v1", "cargo test", "test")])
c.write(mtime=time.time() - 45 * 86400)

# ---- the store: the run Fewer shortened (its full size), fewer's own runs, a skill
os.makedirs(HOME + "/projects/proj-1a2b")
with open(HOME + "/projects/proj-1a2b/project", "w") as f:
    f.write("root = %s\nname = proj\nnext = 13\n" % PROJ)
with open(HOME + "/projects/proj-1a2b/runs.jsonl", "w") as f:
    f.write(json.dumps({"id": 12, "kind": "run", "state": "ready", "start": 1, "end": 2, "bytes": FULL, "lines": 307, "cmd": ["cargo", "test"], "cwd": PROJ}) + "\n")
RUNS = [
    {"time": when(2, z=False), "kind": "helper", "ok": True, "turns": 3, "tokens": 12000, "output": 500, "session": "h-1", "parent": SID_A},
    {"time": when(2, 60, z=False), "kind": "web", "ok": True, "turns": 2, "tokens": 9000, "output": 300},
    {"time": when(2, 120, z=False), "kind": "look", "ok": True, "turns": 1, "tokens": 7000, "output": 200},
    {"time": when(40, z=False), "kind": "helper", "ok": True, "turns": 9, "tokens": 99999, "output": 9},
    {"time": when(2, 180, z=False), "kind": "helper", "ok": True, "turns": 9, "tokens": 99999, "output": 9, "session": SID_B},
]
with open(HOME + "/helpers.jsonl", "w") as f:
    f.write("".join(json.dumps(x) + "\n" for x in RUNS))
os.makedirs(CLAUDE + "/skills/deploy")
with open(CLAUDE + "/skills/deploy/SKILL.md", "w") as f:
    f.write("---\nname: deploy\ndescription: %s\n---\nship it\n" % ("d" * 400))


def rround(x):
    return int(x + 0.5)


KINDS = ["main", "workflow", "explore", "review", "general", "fewer", "own"]
PAUSE = 600


def secs(t):
    return int(datetime.datetime.strptime(t[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=datetime.timezone.utc).timestamp())


def stretches(times):
    """An agent's stretches of work: its replies' times (seconds, whether the first after a message
    the person sent), a new stretch after a pause of more than PAUSE or at a message; one agent's
    stretches never touch (a reply in the second its stretch ends goes on with it)."""
    out, cur = [], None
    for t, turn in sorted(times, key=lambda x: x[0]):
        if cur is not None and (not turn or t == cur[1]) and t - cur[1] <= PAUSE:
            cur = (cur[0], max(cur[1], t))
        else:
            if cur is not None:
                out.append(cur)
            cur = (t, t)
    return out + ([cur] if cur is not None else [])


def at_once(spans):
    n = most = 0
    for _, d in sorted([(a, -1) for a, b in spans] + [(b, 1) for a, b in spans]):
        n -= d
        most = max(most, n)
    return most


def whole_parts(parts, total):
    """Whole numbers in proportion to parts that add up to total (the biggest remainders first)."""
    s = sum(max(0.0, x) for x in parts)
    if s <= 0 or total == 0:
        return [0] * len(parts)
    exact = [max(0.0, x) / s * total for x in parts]
    out = [int(math.floor(x)) for x in exact]
    left = total - sum(out)
    for k in sorted(range(len(parts)), key=lambda k: (-(exact[k] - math.floor(exact[k])), k)) * 2:
        if left > 0 and parts[k] > 0:
            out[k], left = out[k] + 1, left - 1
    return out


def expected(chats, days=30):
    """The map's data as Python counts it from the made-up replies."""
    since = when(days, z=False)
    tokens, count, share, longp, short = [0] * 8, [0] * 8, [0.0] * 8, [0.0] * 8, [0.0] * 8
    n_chats = messages = replies = 0
    # (by agent kind; the chats Claude Code kept of fewer's own runs are Fewer's)
    ag_tokens, ag_count, ag_short, spans = [0] * 7, [0] * 7, [0.0] * 7, []
    own = set(x["session"] for x in RUNS if x.get("session"))
    for ch, extra in chats:
        inside = [r for r in ch.replies if r["t"] >= since]
        groups = [(kind, [(t, u) for t, u in reps if t >= since]) for kind, reps in extra]
        if not inside and not any(g for _, g in groups):
            continue
        n_chats += 1
        mine = KINDS.index("fewer" if ch.sid in own else "main")
        ag_count[0] += 0 if ch.sid in own else 1
        for r in inside:
            total = sum(r["u"])
            ag_tokens[mine] += total
            kinds = r["kinds"] or ["chat"]
            n = len(kinds)
            replies += 1
            for i, k in enumerate(kinds):
                j = IDS.index(k)
                tokens[j] += total // n + (1 if i < total % n else 0)
                if not r["talk"]:
                    count[j] += 1
                share[j] += 1.0 / n
                longp[j] += max(0, sum(r["u"][:3]) - LONG) / n
        for kind, got in groups:
            k = mine if ch.sid in own else KINDS.index(kind)
            for t, u in got:
                replies += 1
                tokens[IDS.index("help")] += sum(u)
                share[IDS.index("help")] += 1.0
                ag_tokens[k] += sum(u)
            ag_count[k] += 1 if got and ch.sid not in own else 0
            spans += stretches([(secs(t), False) for t, u in got])
        # (a message the person sent, answered by a reply in the window; a short view kept out of
        # every later reply; the chat's own stretches of work, a new one at each message)
        asked = turn = False
        times = []
        for k, e in enumerate(ch.events):
            if e[0] == "said":
                asked, turn = asked or e[1] >= since, True
            elif e[0] == "reply":
                if e[1] >= since:
                    times.append((secs(e[1]), turn))
                    if asked:
                        messages, asked = messages + 1, False
                turn = False
            elif e[0] == "result" and e[1] >= since and e[2] == VIEW:
                # (Claude Code keeps 30,000 characters of an output; a reply re-reads no more than
                # its window (200K, 1M past it) has room for)
                kept = (min(FULL, 30000) - len(e[2])) / 4.0
                for x in ch.events[k + 1:]:
                    if x[0] == "reply" and x[1] >= since:
                        ctx = sum(x[2][:3])
                        part = min(kept, max(0, (1000000 if ctx > 200000 else 200000) - ctx))
                        short[IDS.index("test")] += part
                        ag_short[mine] += part
        spans += stretches(times)
    for x in RUNS:
        if x["time"] >= since:
            ag_count[KINDS.index("fewer")] += 1
        if x["time"] >= since and x.get("session") not in (SID_A, SID_B) + tuple(d.sid for d in more):
            k = {"web": "web", "look": "read"}.get(x["kind"], "help")
            tokens[IDS.index(k)] += x["tokens"] + x["output"]
            ag_tokens[KINDS.index("fewer")] += x["tokens"] + x["output"]
            replies += x["turns"]
            spans.append((secs(x["time"]), secs(x["time"])))
    switches = []
    if any(rround(s) for s in short):
        switches.append({"id": "short-output", "on": True, "by": "fewer", "effect": {IDS[k]: rround(short[k]) for k in range(8) if rround(short[k])}})
    if any(rround(s) for s in longp):
        switches.append({"id": "clear-reminder", "on": False, "by": "fewer", "effect": {IDS[k]: rround(longp[k]) for k in range(8) if rround(longp[k])}})
    if replies:
        switches.append({"id": "smaller-start", "on": False, "by": "fewer", "effect": {IDS[k]: rround(share[k] * 100) for k in range(8) if rround(share[k] * 100)}})
    saved = [switches[0]["effect"].get(i, 0) if switches and switches[0]["on"] else 0 for i in IDS]
    by_kind = whole_parts(ag_short, sum(saved))
    agents = {"peak": at_once(spans), "kinds": [{"id": KINDS[k], "tokens": ag_tokens[k], "count": ag_count[k], "saved": by_kind[k]} for k in range(7)]}
    return {"v": 1, "days": days, "tokens": sum(tokens), "chats": n_chats, "messages": messages, "replies": replies, "fewerSince": ON + "Z",
            "activities": [{"id": IDS[k], "tokens": tokens[k], "count": count[k], "saved": saved[k]} for k in range(8)], "switches": switches, "estimate": bool(switches), "agents": agents}


more = []
OPENED = WORK + "/opened.txt"
os.makedirs(WORK + "/bin")
with open(WORK + "/bin/opener", "w") as f:
    f.write("#!/bin/sh\necho \"$1\" >> '%s'\n" % OPENED)
os.chmod(WORK + "/bin/opener", 0o755)
env = safe.env(FEWER_HOME=HOME, FEWER_OPEN_BIN=WORK + "/bin/opener")


def run(*args, e=None):
    r = subprocess.run([SEARCH, "analyze"] + list(args), cwd=PROJ, env=e or env, capture_output=True, text=True, stdin=subprocess.DEVNULL)
    return r.returncode, r.stdout, r.stderr


def data_of(page):
    m = re.search(r'<script type="application/json" id="fewer-map-data">(.*?)</script>', page, re.S)
    return m and m.group(1)


def without_made(d):
    d = dict(d)
    d.pop("made", None)
    return d


# 1. the map's data, against Python's own count
code, out, err = run("--json", "--no-open")
ok(code == 0 and err == "", "--json: exit %d %r" % (code, err[:300]))
try:
    got = json.loads(out)
except ValueError:
    got = {}
    ok(False, "--json printed something else than the data:\n%s" % out[:500])
want = expected([(a, helpers), (b, []), (c, [])])
ok(re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", got.get("made", "")) is not None, "made: %r" % got.get("made"))
for k in want:
    ok(got.get(k) == want[k], "%s: %r, want %r" % (k, got.get(k), want[k]))
# (the keys the page's own sample has, in its order: map_page/sample.json, which the page's tests
# read)
SAMPLE = json.load(open(os.path.join(HERE, "map_page", "sample.json")))
ok(list(got) == list(SAMPLE) == ["v", "made", "days", "tokens", "chats", "messages", "replies", "fewerSince", "activities", "switches", "estimate", "agents"], "the data's keys: %r" % list(got))
ag = got.get("agents") or {}
ok(list(ag) == list(SAMPLE["agents"]) and [k["id"] for k in ag.get("kinds", [])] == [k["id"] for k in SAMPLE["agents"]["kinds"]] == KINDS, "the agents' keys and kinds: %r" % ag)
acts = got.get("activities", [])
ok(sum(x["tokens"] for x in acts) == got.get("tokens"), "the activities add up to the total")
ok(sum(k["tokens"] for k in ag.get("kinds", [])) == got.get("tokens") and sum(k["saved"] for k in ag.get("kinds", [])) == sum(x["saved"] for x in acts), "the agent kinds add up to the total and to what was saved")
# (the made-up chats: chat A with its Explore helper and the workflow's agent, at most two at once;
# chat B is a fewer helper run's own session (RUNS): Fewer's, with fewer's other three runs)
kinds = dict((k["id"], (k["tokens"], k["count"])) for k in ag.get("kinds", []))
ok(ag.get("peak") == 2 and kinds.get("main", (0, 0))[1] == 1 and kinds.get("explore", (0, 0))[1] == 1 and kinds.get("workflow", (0, 0))[1] == 1 and kinds.get("fewer", (0, 0))[1] == 4, "the agents: %r" % ag)
print("the data: %s" % json.dumps(got))

# 2. the summary: fewer than 10 chats, what was saved, what could save more, the page
code, out, err = run("--no-open")
print(out)
page_path = HOME + "/map/index.html"
ok(code == 0, "summary: exit %d %r" % (code, err))
ok(out.startswith("Your Claude Code chats of the last 30 days, on this computer:\n  The map says more after 10 chats: 2 chats so far.\n"), "summary: fewer than 10 chats:\n%s" % out)
ok(("tokens Claude read and wrote: 2 chats, 3 messages, %s replies" % format(want["replies"], ",")) in out, "summary: chats, messages, replies:\n%s" % out)
ok("\n  Most went to " in out and "\n  Fewer saved about " in out and "shorter command output (1 output)" in out, "summary: activities and what was saved:\n%s" % out)
ok("\n  Could save more:\n    a reminder to /clear a long chat (Fewer's plugin): about " in out and "    a smaller start: about " in out and "(1 skill listed by name only)" in out, "summary: what could save more:\n%s" % out)
ok(out.endswith("Your Fewer map: %s\n" % page_path), "summary: the page's path last:\n%s" % out)
ok("[y/N]" not in out, "no question without a terminal")
ok(not os.path.exists(OPENED), "--no-open: nothing opened")

# 3. the page: the template with the data in its one element, and nothing else
template = open(os.path.join(HERE, "..", "src", "map_page.html")).read()
page = open(page_path).read()
ok(json.loads(data_of(page) or "{}") == json.loads(json.dumps(without_made(got))) | {"made": json.loads(data_of(page) or "{}").get("made")}, "the page holds the data")
t_data = data_of(template)
ok(t_data is not None and page.replace(data_of(page), "", 1) == template.replace(t_data, "", 1), "the page is the template but for the data")
ok(page.count('id="fewer-map-data"') == 1 and "<b>x</b>" not in page, "one data element")

# 4. a chat that holds "</script><b>x</b>" in its words, a command and a tool's result: the same
# page (the data has numbers and ids only)
before = without_made(json.loads(data_of(page)))
b2 = Chat(SID_B)
b2.said(when(2), "</script><b>x</b>")
b2.reply("b1", when(2, 5), (2, 400, 3000, 30), [bash("u1", "npm run test:unit # </script><b>x</b>", "test")], words="</script><b>x</b>")
b2.result(when(2, 6), "u1", "</script><b>x</b> saved as r12")
b2.reply("b2", when(2, 10), (1, 100, 3500, 20), [tool("u2", "Edit", "fix", file_path="</script><b>x</b>"), tool("u3", "Write", "fix", file_path="b")], words="</script><b>x</b>")
b2.write()
code, out, err = run("--no-open")
page2 = open(page_path).read()
ok(code == 0 and "<b>x</b>" not in page2 and "<b>x</b>" not in out, "a chat with </script>: nothing of it in the page or the summary")
ok(without_made(json.loads(data_of(page2))) == before and page2.replace(data_of(page2), "") == page.replace(data_of(page), ""), "a chat with </script>: the same page")

# 5. the opener: started with the page's path without --no-open, never with it
code, out, err = run()
for _ in range(50):
    if os.path.exists(OPENED):
        break
    time.sleep(0.1)
opened = open(OPENED).read() if os.path.exists(OPENED) else ""
ok(code == 0 and opened == page_path + "\n", "opened: %r" % opened)
os.remove(OPENED)
run("--no-open")
time.sleep(0.5)
ok(not os.path.exists(OPENED), "--no-open: not opened")
# (in development with no opener given, never the system's)
code, out, err = run(e=safe.env(FEWER_HOME=HOME, FEWER_OPEN_BIN=None))
ok(code == 0 and out.endswith("Your Fewer map: %s\n" % page_path), "no opener: the path all the same")

# 6. ten chats: no note; --days; wrong words; the help
for k in range(8):
    d = Chat("dddddddd-0000-4000-8000-%012d" % k)
    d.said(when(1), "hello %d" % k)
    d.reply("d%d" % k, when(1, 5), (1, 100, 1000 + k, 10))
    d.write()
    more.append(d)
code, out, err = run("--json")
got = json.loads(out) if code == 0 else {}
want = expected([(a, helpers), (b2, []), (c, [])] + [(d, []) for d in more])
for k in want:
    ok(got.get(k) == want[k], "10 chats: %s: %r, want %r" % (k, got.get(k), want[k]))
code, out, err = run("--no-open")
ok("The map says more" not in out and "tokens Claude read and wrote: 10 chats" in out, "10 chats: no note:\n%s" % out)
code, out, err = run("--days", "1", "--json")
got = json.loads(out) if code == 0 else {}
want = expected([(a, helpers), (b2, []), (c, [])] + [(d, []) for d in more], days=1)
ok(got.get("days") == 1 and got.get("chats") == 8 and got.get("tokens") == want["tokens"] and got.get("activities") == want["activities"], "--days 1: %r" % got)
for bad in (["--days", "0"], ["--days", "x"], ["--days"], ["--what"]):
    code, out, err = run(*bad)
    ok(code == 2 and "usage: fewer analyze" in err, "%s: exit %d %r" % (bad, code, err))
r = subprocess.run([SEARCH, "--help"], env=env, capture_output=True, text=True)
ok("fewer analyze" in r.stdout, "fewer --help lists analyze")
code, out, err = run("--help")
ok(code == 0 and out.startswith("usage: fewer analyze [--days N] [--no-open] [--json]"), "analyze --help")
# 6b. in a terminal: one yes or no for each of Fewer's switches that is off and applies; yes to
# both: the smaller start turned on as install does (settings.json, its record in the config), the
# plugin's two chat commands said
def in_terminal(args, answers, e):
    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(PROJ)
        os.execve(SEARCH, [SEARCH] + args, e)
    out, sent, end = b"", 0, time.time() + 30
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.2)
        if not r:
            continue
        try:
            chunk = os.read(fd, 4096)
        except OSError:
            break
        if not chunk:
            break
        out += chunk
        while sent < len(answers) and out.count(b"[y/N]") > sent:
            os.write(fd, answers[sent].encode() + b"\n")
            sent += 1
    os.waitpid(pid, 0)
    return out.decode("utf-8", "replace").replace("\r\n", "\n")


out = in_terminal(["analyze", "--no-open"], ["y", "y"], safe.final(env, "analyze in a terminal"))
print(out)
ok("Show you when a long chat should /clear? Fewer's plugin shows it above the prompt, about 31K fewer tokens in 30 days. [y/N] " in out
   and "Type these two in a Claude Code chat:\n  /plugin marketplace add hazemdawahi/fewer\n  /plugin install fewer@fewer\n" in out, "terminal: the plugin's commands:\n%s" % out)
ok("Turn on a smaller start? 1 skill listed by name only (each still works), about " in out and "✓ A smaller start is on for new chats: 1 skill listed by name only" in out, "terminal: the smaller start:\n%s" % out)
settings = json.load(open(CLAUDE + "/settings.json")) if os.path.exists(CLAUDE + "/settings.json") else {}
ok(settings.get("skillOverrides") == {"deploy": "name-only"} and "savers.start = skill:deploy" in open(HOME + "/config").read(), "terminal: the smaller start in settings.json and its record: %r" % settings)
code, out, err = run("--json")
ok(code == 0 and [s["id"] for s in json.loads(out)["switches"]] == ["short-output", "clear-reminder"], "after yes: no smaller start to suggest: %s" % out[-300:])
out = in_terminal(["analyze", "--no-open"], ["n"], safe.final(env, "analyze in a terminal, no"))
ok(out.count("[y/N]") == 1 and "Type these two" not in out, "terminal, no: nothing done:\n%s" % out)

# 6c. Fewer off now (savers.off): what it saved before is no switch's (the map's preview would take
# it off a second time), the summary says it; no smaller start, asked or turned on (`fewer on`
# brings it, and its record alone would read as Fewer on already)
os.makedirs(CLAUDE + "/skills/lint")
with open(CLAUDE + "/skills/lint/SKILL.md", "w") as f:
    f.write("---\nname: lint\ndescription: %s\n---\nlint it\n" % ("l" * 400))
cfg_on = open(HOME + "/config").read()
code, out, err = run("--json")
ok(code == 0 and [s["id"] for s in json.loads(out)["switches"]] == ["short-output", "clear-reminder", "smaller-start"], "a new skill, Fewer on: a smaller start again: %s" % out[-300:])
with open(HOME + "/config", "a") as f:
    f.write("savers.off = %s\n" % when(1, z=False))
code, out, err = run("--json")
off = json.loads(out) if code == 0 else {}
ok([s["id"] for s in off.get("switches", [])] == ["clear-reminder"] and off.get("activities") and all(x["saved"] == 0 for x in off["activities"]), "Fewer off: only the reminder, nothing saved now: %s" % out[-400:])
code, out, err = run("--no-open")
ok("\n  Fewer is off now. While it was on, it saved about " in out and "(shorter command output). fewer on turns it on again.\n" in out and "Fewer saved" not in out and "((" not in out and "a smaller start" not in out, "Fewer off: the summary:\n%s" % out)
settings_before = open(CLAUDE + "/settings.json").read()
out = in_terminal(["analyze", "--no-open"], ["y"], safe.final(env, "analyze in a terminal, Fewer off"))
ok(out.count("[y/N]") == 1 and "Turn on a smaller start" not in out and "Type these two" in out, "Fewer off, in a terminal: only the reminder asked:\n%s" % out)
ok(open(CLAUDE + "/settings.json").read() == settings_before and "skill:lint" not in open(HOME + "/config").read(), "Fewer off: no smaller start turned on")
with open(HOME + "/config", "w") as f:
    f.write(cfg_on)

# 7. a chat Claude Code no longer has: from fewer's saved copy (`sessions sync`), as the token card
# counts it, with the same numbers
e_sync = safe.env(FEWER_HOME=HOME, FEWER_PACK_BIN=PACK, FEWER_TEST_NO_PACK="1", FEWER_PROJECT=PROJ, GIT_CEILING_DIRECTORIES=WORK)
r = subprocess.run([SEARCH, "sessions", "sync"], cwd=PROJ, env=e_sync, capture_output=True, text=True)
ok(r.returncode == 0, "sessions sync: exit %d %r" % (r.returncode, r.stderr[:300]))
code, out, err = run("--json")
both = json.loads(out) if code == 0 else {}
os.remove(os.path.join(FOLDER, SID_B + ".jsonl"))
code, out, err = run("--json")
saved_only = json.loads(out) if code == 0 else {}
ok(both and without_made(saved_only) == without_made(both), "a chat only fewer saved: counted the same:\n%r\n%r" % (both, saved_only))
want_replies = format(both.get("replies", 0), ",")
# (not read while Fewer does not save the chats: says so, the page all the same)
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = off\nsavers.on = %s\n" % ON)
code, out, err = run("--no-open")
ok(code == 0 and "fewer memory sessions on" in out and out.endswith("Your Fewer map: %s\n" % page_path), "sessions off:\n%s" % out)
# (the chats it saved before still counted, from its copies)
ok("tokens Claude read and wrote: 10 chats, 11 messages, %s replies" % want_replies in out, "sessions off: the saved chats:\n%s" % out)

# 8. the estimates of Fewer's features that keep no record: none in the chats (chat A's `fewer read`
# and `fewer web` have no output), no switch for them
EST = ["whole-files", "read-ahead", "web-short", "lean-helpers", "carry-over"]
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % ON)
code, out, err = run("--json")
got = json.loads(out) if code == 0 else {}
ok(code == 0 and got.get("switches") and not [s for s in got["switches"] if s["id"] in EST], "no feature in the chats, no estimate: %s" % out[-400:])
# a chat with read-ahead's text (two files and a command of the four things it gave whole: 3 at
# most; not the outline of many files, nor a test run it stopped), a `fewer read` of 4,500 lines with
# a fold (3 Read calls, 2 spared; the fold 30,000 characters at most) and a `fewer web` answer of
# 2,000 characters, read again until a compaction (the last reply before it with 3,000 tokens of
# room); none of a `fewer web --help`, a `fewer web` in the background (its result Claude Code's
# notice), a `fewer read` Claude Code saved to a file and showed in part
HEAD = re.search(r'pub const HEAD: &str = "(.*?)";', open(os.path.join(HERE, "..", "src", "ahead.rs")).read()).group(1)
AHEAD = (HEAD + "\n$ fewer read d1.py d2.py d3.py d4.py\n4 files, 53,104 bytes together, past the 10,000 characters shown at once: each file's lines\n"
         + "$ fewer test -- pytest -q\nrunning 40 tests\n(still running after 30 seconds: stopped; run it yourself)\n"
         + "$ fewer read src/a.py src/b.py\n== src/a.py (1 line)\n1 x\n$ fewer run --short -- cargo test\nok\n$ fewer web \"(your message)\"\nan answer\n")
TEMPLATE = ["row «a» start", "value «a»", "more «a» text here", "end"]
FOLD = "2-4401: 1100 copies of block T1 (4 lines, no empty line between; copy k (from 0) at line 2+4k), differing only in «a»:\n" + "".join("  | %s\n" % t for t in TEMPLATE) + "  «a» = 1-1100\n"
BIG = "== data/big.txt (4,500 lines)\n1 first\n" + FOLD + "4402 last\n"
SID_E, SID_F, SID_G = "eeeeeeee-0000-4000-8000-00000000000e", "ffffffff-0000-4000-8000-00000000000f", "99999999-0000-4000-8000-000000000009"
e = Chat(SID_E)
e.said(when(1), "read src/a.py and src/b.py, run cargo test")
e.hook(when(1, 1), "UserPromptSubmit", AHEAD)
e.reply("e1", when(1, 5), (1, 1000, 9000, 10), [bash("x1", "fewer read data/big.txt", "read"), bash("x2", 'fewer web "rust 1.90"', "web"), bash("x3", "fewer web --help", "web"),
                                                 tool("x4", "Bash", "web", command='fewer web "rust 1.91"', run_in_background=True), bash("x5", "fewer read data/seq.txt", "read")])
e.result(when(1, 10), "x1", BIG)
e.result(when(1, 11), "x2", "w" * 2000)
e.result(when(1, 12), "x3", "usage: fewer web QUESTION\n" * 80)
e.result(when(1, 13), "x4", "Command running in background with ID: bk3a9x2. Output is being written to: /x/bk3a9x2.output")
e.result(when(1, 14), "x5", "<persisted-output>\nOutput too large (212.7KB). Full output saved to: /x/x5.txt\n\nPreview (first 2KB):\n== data/seq.txt (100,000 lines)\n1 row 1 value\n")
e.reply("e2", when(1, 20), (1, 2000, 18000, 10))
e.reply("e3", when(1, 30), (1, 99, 196900, 10))
e.compacted(when(1, 40))
e.reply("e4", when(1, 50), (1, 100, 1000, 10))
e.write()
# a helper Claude Code ran as fewer-worker (the meta file beside its transcript says so), and one of
# its own
for name, kind in (("lw1", "fewer-worker"), ("lg1", "general-purpose")):
    helper_file(SID_E, "subagents/agent-%s.jsonl" % name, [(name, when(1, 15), (5, 2000, 1000, 95), None)])
    with open(os.path.join(FOLDER, SID_E, "subagents", "agent-%s.meta.json" % name), "w") as f:
        json.dump({"agentType": kind}, f)
# a /clear: the chat it ended read src/c.py (8,000 characters) and changed it; the new chat's card
# names it
fc = Chat(SID_F)
fc.said(when(1, 100), "fix c.py")
fc.reply("f1", when(1, 105), (1, 100, 1000, 10), [tool("y1", "Read", "read", file_path=PROJ + "/src/c.py")])
fc.result(when(1, 106), "y1", "c" * 8000)
fc.reply("f2", when(1, 110), (1, 100, 1000, 10), [tool("y2", "Edit", "fix", file_path=PROJ + "/src/c.py")])
fc.write()
g = Chat(SID_G)
g.hook(when(1, 200), "SessionStart", "Carried over from your chat before /clear: where the person was. fewer keeps that chat whole, word for word.\n  Files changed: src/c.py\n")
g.said(when(1, 205), "go on")
g.reply("g1", when(1, 210), (1, 100, 1000, 10))
g.write()
web_kept = (min(2000 * 407892 / 42473, 30000) - 2000) / 4.0
fold = min(1100 * sum(len(re.sub("«[^»]*»", "a", t)) + 3 for t in TEMPLATE) - len(FOLD.encode()), 30000) / 4.0
want_est = [
    ("whole-files", {"read": rround(2 * 20001 + fold)}),
    ("read-ahead", {"test": 10001, "read": 2 * 10001}),
    ("web-short", {"web": rround(web_kept + 3000)}),
    ("lean-helpers", {"help": (5 + 2000 + 1000 + 95) // 2}),
    ("carry-over", {"read": 8000 // 4}),
]
code, out, err = run("--json")
got = json.loads(out) if code == 0 else {}
est = [(s["id"], s["effect"]) for s in got.get("switches", []) if s["id"] in EST]
ok(est == want_est and all(s["on"] and s["by"] == "fewer" for s in got.get("switches", []) if s["id"] in EST), "the estimates:\n%r\nwant\n%r" % (est, want_est))
on = [s for s in got.get("switches", []) if s["on"]]
ok(got.get("estimate") is True and got.get("activities") and all(a["saved"] == sum(s["effect"].get(a["id"], 0) for s in on) for a in got["activities"]), "the switches on add up to saved: %s" % out[-600:])
print("the estimates: %s" % json.dumps(est))
code, out, err = run("--no-open")
print(out)
for part in ("whole files in one read (about ", "estimated from 1 fewer read of long or repeating files)", "read-ahead (about ", "estimated from 1 message answered with what it read ahead)",
             "short web answers (about ", "estimated from 1 fewer web answer)", "lean helpers (about 1,550 tokens, estimated from 1 helper run as fewer-worker)",
             "the carry-over after /clear (about 2,000 tokens, estimated from 1 /clear with Fewer's handoff)"):
    ok("\n  Fewer saved about " in out and part in out.split("\n  Fewer saved about ", 1)[-1].split("\n", 1)[0], "summary: %s:\n%s" % (part, out))
# read-ahead turned off: not its switch; Fewer off: none of them
with open(HOME + "/config", "a") as f:
    f.write("ahead = off\n")
code, out, err = run("--json")
ok(code == 0 and [s["id"] for s in json.loads(out)["switches"] if s["id"] in EST] == [x for x in EST if x != "read-ahead"], "ahead = off: %s" % out[-400:])
with open(HOME + "/config", "a") as f:
    f.write("savers.off = %s\n" % when(0, -60, z=False))
code, out, err = run("--json")
ok(code == 0 and not [s for s in json.loads(out)["switches"] if s["id"] in EST], "Fewer off: no estimate: %s" % out[-400:])

# 9. the page's own tests (map_page/run.js: the page this fewer writes, run in a fake DOM), with node
# or bun when one is found on the caller's PATH
runner = shutil.which("node", path=safe.caller.get("PATH", "")) or shutil.which("bun", path=safe.caller.get("PATH", ""))
if runner:
    r = subprocess.run([runner, os.path.join(HERE, "map_page", "run.js")], env=safe.env(FEWER_HOME=HOME), capture_output=True, text=True, timeout=300)
    last = (r.stdout.strip().splitlines() or ["no output"])[-1]
    print("the page's tests, with %s: %s" % (os.path.basename(runner), last))
    ok(r.returncode == 0 and re.fullmatch(r"\d+ passed, 0 failed", last) is not None, "the page's tests (%s): exit %d\n%s%s" % (runner, r.returncode, r.stdout[-4000:], r.stderr[-2000:]))
else:
    print("the page's tests: passed over, as neither node nor bun is on PATH (map_page/run.js runs with either)")

print("FAILED: %d" % len(fails) if fails else "ALL PASSED")
sys.exit(1 if fails else 0)
