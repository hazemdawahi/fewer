"""analyze_check.py SEARCH PACK WORK: `fewer analyze` (the Fewer map), end to end on made-up data only:
made-up Claude Code chats (their transcripts, an Agent helper's and a workflow agent's files, an old
chat past the window) and a made-up store (a run Fewer shortened, with its full size; fewer's own
helper, web and look runs in helpers.jsonl; the config's period). Every number of the map's data
(--json) is checked against Python's own count of the same made-up replies, whose activities are
given here by hand: the activities add up to the total, a reply with two tool calls is split, the
helpers' and workflows' agents are help, a shell command that writes a file is fix and a read-only
one is not, Windows paths are read as such, what the shortened output kept out (once for every
later reply, of the 30,000 characters Claude Code would have kept, a quarter of the bytes rounded
down, while the chat without Fewer stays under where Claude Code compacts it: 1.3, saved.rs, whose
own check is saved_check.py), the switches only where they apply (the reminder to /clear: a chat past 150K tokens a reply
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
background, a `fewer read` Claude Code showed in part), each with Python's own estimate (capped),
said apart in the summary's own line ("Estimated, not counted (in no total)", each with "about"
and "estimated") and in no number of the data (1.3: no switch for an estimate, the shortened
outputs' the only switch on, what was saved in each activity that switch's alone; of the helper
run as fewer-worker no number at all); before and after (the page's rings): each activity's
tokens without Fewer, its tokens and what the shortened outputs kept out of it, exact everywhere
(also where an estimate lies beside them), and the percent the token card says Fewer saved, of the same two numbers as
the map of its days, which the page's tests then draw: its center says that percent, and so does
the badge `fewer badge` writes into a folder of its own, with its line of Markdown; read-ahead
turned off, Fewer off: not theirs. Then
the page's own tests (map_page/run.js) with node or bun when one is found (passed over, and said,
when neither is). Then the helpers on another model (the model estimate), in a store and a Claude
Code folder of their own: helpers and a workflow's agent on Opus 5.5, Sonnet 5.5, Haiku 5.5 (a
prompt of 100K tokens and one past it), Fable 5.2 and a model with no list price, cache writes kept
an hour, a fork of the chat and a `fewer workflow` run's own session (on their own model's prices
on every model: no setting moves them), a fewer helper run with no transcript, the chat itself never
counted: --json's block (cents to the hundredth, the system, Claude Code's folder the usual one or
another, what CLAUDE_CODE_SUBAGENT_MODEL and its FORCE set already, from settings.json or the
environment, and which of the two holds each, whatever it says) against Python's own copy of the API
list prices, the summary's line (only the lines not set already), the page;
nothing with all that moves on Haiku 5.5, no helper, or under 10 cents. Then the three reports
(`reports`, the data's last key, and a line each in the summary), in a store and a Claude Code
folder of their own, against Python's own count: the cache (the tokens read from it, written to
it and plain, the part read, each in dollars and the reads as plain input, a model with no list
price left out of the dollars); tool search (12 MCP tools sent whole with a chat's first request,
as Claude Code's api-request-shape line names them: in how many chats, their definitions'
tokens; none with no MCP tools; a start's size alone where no record names the tools, and none
where one shows tools deferred); cache time (the replies 5 to 60 minutes after the one before:
their tokens, the chats' cache writes and reads with the 5-minute cache and with the 1-hour one,
which is cheaper, which is in use; none with no such pause; a person for whom the 1-hour cache
costs more). Every process gets a made-up HOME and agents' folders (safe_env.py); WORK is a new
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

    def reply(self, mid, t, u, calls=(), talk=False, words="done", model="claude-opus-5-5", hour=None):
        """A reply on `model`; `hour`, when given: how many of its cache writes are kept an hour (the usage's cache_creation)."""
        blocks = [{"type": "text", "text": words}] + [c["block"] for c in calls]
        usage = {"input_tokens": u[0], "cache_creation_input_tokens": u[1], "cache_read_input_tokens": u[2], "output_tokens": u[3]}
        if hour is not None:
            usage["cache_creation"] = {"ephemeral_5m_input_tokens": u[1] - hour, "ephemeral_1h_input_tokens": hour}
        for i, b in enumerate(blocks):
            self.lines.append({"type": "assistant", "cwd": PROJ, "sessionId": self.sid, "isSidechain": False, "timestamp": t, "uuid": "%s-%d" % (mid, i),
                               "message": {"id": mid, "role": "assistant", "model": model, "content": [b], "usage": usage}})
        self.replies.append({"id": mid, "t": t, "u": u, "kinds": [c["kind"] for c in calls], "talk": talk, "model": model, "hour": hour or 0})
        self.events.append(("reply", t, u))

    def shape(self, t, tools):
        """The tools a request sent whole, as Claude Code 2.1.332 writes them into a chat's own file."""
        self.lines.append({"type": "api-request-shape", "sessionId": self.sid, "shapeHash": "0" * 64, "timestamp": t, "version": "2.1.332", "shape": {"system": [{"type": "text", "text": "the system prompt"}], "tools": tools}})

    def deferred(self, t, names):
        """Tools deferred, as Claude Code writes them into a chat's own file while its tool search works."""
        self.lines.append({"type": "attachment", "cwd": PROJ, "sessionId": self.sid, "isSidechain": False, "timestamp": t, "version": "2.1.332",
                           "attachment": {"type": "deferred_tools_delta", "addedNames": names, "addedLines": names, "removedNames": [], "pendingMcpServers": []}})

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
# (past 150K, for the reminder to /clear; under where a chat of a 200K window compacts, 167,000,
# also with what the shortened output kept out: 1.3, saved.rs)
a.reply("a10", when(3, 140), (1, 1000, 158000, 70), [bash("t15", "git status && git diff", "build")])
CHAT_A = a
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
                # (Claude Code keeps 30,000 characters of an output; in tokens a quarter of the
                # bytes, rounded down; 1.3, saved.rs: read again by every later reply of the thread
                # while the chat without Fewer is under where Claude Code compacts it: the window
                # less 33,000 (200K: 1M past it), or the chat's own largest reply and one more;
                # none of these chats reaches it)
                kept = (min(FULL, 30000) - len(e[2])) // 4
                later = [x for x in ch.events[k + 1:] if x[0] == "reply"]
                top = max([sum(x[2][:3]) for x in ch.events if x[0] == "reply"])
                point = max((1000000 if top > 200000 else 200000) - 33000, top + 1)
                assert all(sum(x[2][:3]) + kept < point for x in later), "a chat that reaches its point: count it as saved.rs does"
                for x in later:
                    if x[1] >= since:
                        short[IDS.index("test")] += kept
                        ag_short[mine] += kept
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
    # (before and after: each activity's tokens without Fewer, exact here: all that was saved is of
    # the output Fewer shortened and kept whole, its own record)
    return {"v": 1, "days": days, "tokens": sum(tokens), "chats": n_chats, "messages": messages, "replies": replies, "fewerSince": ON + "Z",
            "activities": [{"id": IDS[k], "tokens": tokens[k], "count": count[k], "saved": saved[k], "before": tokens[k] + saved[k], "exact": True} for k in range(8)],
            "switches": switches, "estimate": bool(switches), "agents": agents}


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
# (then the three reports' block, which the page does not show: section 11 checks it against Python's own count of these
# replies: chat A's and chat B's on Opus 5.5, the helpers' naming no model)
ok(list(got) == list(SAMPLE) + ["reports", "counted", "would"] and list(SAMPLE) == ["v", "made", "days", "tokens", "chats", "messages", "replies", "fewerSince", "activities", "switches", "estimate", "agents", "observe"], "the data's keys: %r" % list(got))
OBSERVE = got.get("observe")
BASE_REPORTS = got.get("reports")
BASE_REPLIES = [(r["model"], r["u"], 0) for ch in (a, b) for r in ch.replies if r["t"] >= when(30, z=False)] + [(None, u, 0) for _, reps in helpers for _, u in reps]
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

# 1b. where the tokens go (observe), against Python's own count of chat A's replies and its two
# agents' (chat B is a fewer run's own session and chat C is past the window: neither is the
# person's chat here)
def observe_expected():
    since = when(30, z=False)
    mine = [r for r in a.replies if r["t"] >= since]
    agents = [(kind, t, u) for kind, reps in helpers for t, u in reps if t >= since]
    rows = [("chat", r["t"], r["u"]) for r in mine] + [("workflow" if kind == "workflow" else "helper", t, u) for kind, t, u in agents]
    ctx = lambda u: u[0] + u[1] + u[2]
    band = lambda c: sum(c >= x for x in (60000, 200000, 500000))
    days = {}
    for who, t, u in rows:
        days.setdefault(t[:10], {}).setdefault(who, [0, 0, 0, 0])
        days[t[:10]][who] = [x + y for x, y in zip(days[t[:10]][who], u)]
    day_list = [(NOW - datetime.timedelta(days=i)).strftime("%Y-%m-%d") for i in range(29, -1, -1)]
    zero = [0, 0, 0, 0]
    want = {"kinds": ["input", "write", "read", "output"], "tokens": sum(sum(u) for _, _, u in rows), "chats": 1,
            "days": [{"d": d, "chat": days.get(d, {}).get("chat", zero), "helper": days.get(d, {}).get("helper", zero), "workflow": days.get(d, {}).get("workflow", zero)} for d in day_list],
            "who": [{"id": w, "replies": sum(1 for x in rows if x[0] == w), "tokens": sum(sum(u) for x, _, u in rows if x == w)} for w in ("chat", "helper", "workflow")],
            "bands": [{"id": i, "upto": up, "replies": sum(1 for _, _, u in rows if band(ctx(u)) == n), "tokens": sum(sum(u) for _, _, u in rows if band(ctx(u)) == n)}
                      for n, (i, up) in enumerate([("under60k", 60000), ("60to200k", 200000), ("200to500k", 500000), ("over500k", None)])]}
    cs = sorted(ctx(r["u"]) for r in mine)
    own_tokens = sum(sum(r["u"]) for r in mine)
    agent_tokens = sum(sum(u) for _, _, u in agents)
    top = {"name": "proj", "first": a.lines[0]["timestamp"][:10], "id": SID_A[:6], "replies": len(mine), "tokens": own_tokens,
           "helperReplies": len(agents), "helperTokens": agent_tokens, "small": {"code": 0, "person": 0, "fewer": 0},
           "told": 0, "toldTokens": 0, "busy": 0, "busyTokens": 0, "median": cs[len(cs) // 2], "max": cs[-1]}
    want["top"] = [top]
    want["curves"] = [{"chat": 0, "replies": len(mine), "points": [[i + 1, ctx(r["u"])] for i, r in enumerate(mine)], "marks": []}]
    kinds = []
    ex = [x for x in agents if x[0] == "explore"]
    kinds.append({"id": "main", "count": 1, "replies": len(mine), "tokens": own_tokens, "median": cs[len(cs) // 2]})
    wf = [x for x in agents if x[0] == "workflow"]
    for name, grp in (("workflow", wf), ("explore", ex)):
        if grp:
            m = sorted(ctx(u) for _, _, u in grp)
            kinds.append({"id": name, "count": 1, "replies": len(grp), "tokens": sum(sum(u) for _, _, u in grp), "median": m[len(m) // 2]})
    want["agents"] = kinds
    allctx = sorted(ctx(u) for _, _, u in agents)
    want.update({"replies": len(mine), "told": 0, "busy": 0, "chatTokens": own_tokens, "toldTokens": 0, "busyTokens": 0, "small": {"code": 0, "person": 0, "fewer": 0},
                 "chatMax": cs[-1], "chatMedian": cs[len(cs) // 2], "agentMedian": allctx[len(allctx) // 2]})
    return want


WANT_OBS = observe_expected()
ok(isinstance(OBSERVE, dict), "observe is in the data: %r" % (OBSERVE,))
for k in WANT_OBS:
    ok((OBSERVE or {}).get(k) == WANT_OBS[k], "observe.%s: %r, want %r" % (k, (OBSERVE or {}).get(k), WANT_OBS[k]))
ok(list(OBSERVE or {}) == list(SAMPLE["observe"]), "observe's keys are the page's sample's, in its order: %r" % list(OBSERVE or {}))
ok("fewer-" + "x" not in json.dumps(OBSERVE), "numbers and ids only")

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
ok("Show you when a long chat should /clear? Fewer's plugin shows it above the prompt, about 9,001 fewer tokens in 30 days. [y/N] " in out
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
# (1.3, 2026-12-09, the founder: never a number that was not counted. An estimate is no switch of
# the map's and in none of its numbers: the summary says the estimates in a line of their own,
# "Estimated, not counted (in no total)". And of a helper run as fewer-worker the map says no
# number at all: half of its tokens, a rate nothing had measured, was the map's guess once)
EST = ["whole-files", "read-ahead", "web-short", "carry-over"]
GONE = "lean-helpers"
APART = "  Estimated, not counted (in no total): "
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % ON)
code, out, err = run("--json")
got = json.loads(out) if code == 0 else {}
ok(code == 0 and got.get("switches") and not [s for s in got["switches"] if s["id"] in EST + [GONE]], "no feature in the chats, no estimate: %s" % out[-400:])
code, out, err = run("--no-open")
ok(code == 0 and "Estimated" not in out and "estimated" not in out, "no feature in the chats: no line of estimates:\n%s" % out)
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
    ("carry-over", {"read": 8000 // 4}),
]
# (each estimate as the summary names it, and what it was estimated from)
EST_WORDS = {"whole-files": ("whole files in one read", "1 fewer read of long or repeating files"), "read-ahead": ("read-ahead", "1 message answered with what it read ahead"),
             "web-short": ("short web answers", "1 fewer web answer"), "carry-over": ("the carry-over after /clear", "1 /clear with Fewer's handoff")}


def short_tokens(n):
    """A count of tokens as the summary says it: 9,870, 870K, 3.1M."""
    return format(n, ",") if n < 10000 else "%dK" % int(n / 1000 + 0.5) if n < 999500 else ("%.1f" % (n / 1e6)).replace(".0", "") + "M"


def est_line(ids):
    parts = ["%s (about %s tokens, estimated from %s)" % (EST_WORDS[i][0], short_tokens(sum(e.values())), EST_WORDS[i][1]) for i, e in want_est if i in ids]
    return APART + (parts[0] if len(parts) == 1 else ", ".join(parts[:-1]) + " and " + parts[-1])


code, out, err = run("--json")
got = json.loads(out) if code == 0 else {}
# (in the data: no switch for an estimate, nor for the helper run as fewer-worker; the one switch on
# is the shortened outputs', and what was saved in each activity is that switch's alone)
ok(code == 0 and [s["id"] for s in got.get("switches", []) if s["id"] in EST + [GONE]] == [] and all(w not in out for w in EST + [GONE, "estimated", "fewer-worker"]),
   "an estimate is no switch, and in no part of the data: %s" % out[-600:])
on = [s for s in got.get("switches", []) if s["on"]]
ok([s["id"] for s in on] == ["short-output"] and got.get("estimate") is True and got.get("activities") and all(a["saved"] == sum(s["effect"].get(a["id"], 0) for s in on) for a in got["activities"]),
   "what Fewer saved is what its shortened outputs kept out, and nothing else: %s" % out[-600:])
code, out, err = run("--no-open")
print(out)
# (in the summary: Python's own estimate of each, capped, in a line of their own after what Fewer
# saved, which names the shortened outputs alone; nothing of the helper run as fewer-worker)
saved_line = out.split("\n  Fewer saved about ", 1)[-1].split("\n", 1)[0]
ok("\n  Fewer saved about " in out and saved_line.endswith(" tokens: shorter command output (1 output)") and "estimated" not in saved_line, "summary: what Fewer saved, the shortened output alone:\n%s" % out)
ok("\n" + est_line(EST) + "\n" in out and out.index(est_line(EST)) > out.index("\n  Fewer saved about ") and out.count("stimated, not counted") == 1, "summary: the estimates, apart:\n%s\nwant\n%s" % (out, est_line(EST)))
ok("lean" not in out and "fewer-worker" not in out and "1,550" not in out, "summary: no number for the helper run as fewer-worker:\n%s" % out)
print("the estimates, apart: %s" % est_line(EST).strip())
# 8b. before and after (the page's rings): each activity's tokens without Fewer are its tokens and
# what the shortened outputs kept out of it, by Fewer's own records: exact everywhere, also where an
# estimate lies beside them (running tests: read-ahead's estimate there is in no number).
# And the token card: the map of the card's own days (7) and the percent `fewer tokens` says Fewer
# saved, which is of the map's two numbers (the tokens used, the tokens saved); the page's tests
# below get both, and draw that map: its center says the card's percent
acts = got.get("activities", [])
est_ids = set(i for _, e in want_est for i in e)
short = dict((i, n) for s in on if s["id"] == "short-output" for i, n in s["effect"].items())
ok(acts and all(x.get("before") == x["tokens"] + x["saved"] and x.get("exact") is True and x["saved"] == short.get(x["id"], 0) for x in acts), "before and after, all counted: %r" % acts)
ok(est_ids == {"test", "read", "web"} and set(short) == {"test"} and sum(x["saved"] for x in acts) == sum(short.values()) > 0,
   "the estimates' activities %r hold none of them; the shortened output's %r" % (sorted(est_ids), sorted(short)))
code, out, err = run("--days", "7", "--json")
week = json.loads(out) if code == 0 else {}
used, saved7 = week.get("tokens", 0), sum(x["saved"] for x in week.get("activities", []))
# (1.3: the plain card says it first; --why holds the full card's line)
r = subprocess.run([SEARCH, "tokens", "--why"], cwd=PROJ, env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL)
m = re.search(r"\n  fewer saved you \S+ tokens in the last 7 days: (\d+)% of what your chats would have re-read without it\n", r.stdout)
ok(m is not None and re.search(r"^fewer: your Claude Code tokens, all projects\n\n  Saved in the last 7 days: %s%% fewer tokens than without Fewer \([^()]+ tokens\)\n" % m.group(1), r.stdout) is not None, "the plain card says it first:\n%s" % r.stdout[:600])
ok(m is not None and saved7 > 0, "the token card says what Fewer saved:\n%s%s" % (r.stdout, r.stderr[-300:]))
CARD_PCT = int(m.group(1)) if m else -1
ok(CARD_PCT == (saved7 * 100 + (used + saved7) // 2) // max(used + saved7, 1), "the card's percent is of the map's two numbers: %d%%, %d saved, %d used" % (CARD_PCT, saved7, used))
# and the badge (`fewer badge`, only when asked): the card's percent on it and the day it was counted,
# its picture written beside in a folder of its own, where nothing else is made
BADGE = WORK + "/badge"
os.makedirs(BADGE)
r = subprocess.run([SEARCH, "badge"], cwd=BADGE, env=env, capture_output=True, text=True, stdin=subprocess.DEVNULL)
svg = open(BADGE + "/fewer-badge.svg").read() if os.path.exists(BADGE + "/fewer-badge.svg") else ""
line = r"\[!\[tokens saved with Fewer: %d%% in the last 7 days, counted \d{4}-\d\d-\d\d\]\(fewer-badge\.svg\)\]\(https://github\.com/hazemdawahi/fewer\)\n" % CARD_PCT
ok(r.returncode == 0 and re.fullmatch(line, r.stdout) is not None and ">%d%%</text>" % CARD_PCT in svg and "<!-- fewer badge:" in svg and os.listdir(BADGE) == ["fewer-badge.svg"],
   "fewer badge: the card's percent, and its picture beside it:\n%s%s%s" % (r.stdout, r.stderr[-300:], svg[:300]))
# (1.3) what Fewer saved, counted (saved.rs): the map's data holds the count, the card's --json
# every number of the card: the same saving, the map's tokens as used, and what it is counted from
# (here the one shortened output: once for each later reply of its thread in the 7 days)
counted = week.get("counted", {})
later7 = [x for x in CHAT_A.events[[k for k, e in enumerate(CHAT_A.events) if e[0] == "result" and e[2] == VIEW][0] + 1:] if x[0] == "reply" and x[1] >= when(7)]
kept7 = (min(FULL, 30000) - len(VIEW)) // 4
ok(counted.get("saved") == kept7 * len(later7) == saved7 and (counted.get("fresh"), counted.get("compact"), counted.get("handoff"), counted.get("short")) == (0, 0, 0, 1),
   "the map's count of what Fewer saved: %r, want %d x %d" % (counted, kept7, len(later7)))
j = json.loads(subprocess.run([SEARCH, "tokens", "--json"], cwd=PROJ, env=env, capture_output=True, text=True).stdout or "{}")
s7 = j.get("saved") or {}
ok((s7.get("saved"), s7.get("used"), s7.get("lost"), s7.get("outputs_short"), s7.get("part")) == (saved7, used, 0, 1, "%d%%" % CARD_PCT), "fewer tokens --json: the card's numbers: %r" % s7)
WEEK = WORK + "/week.json"
with open(WEEK, "w") as f:
    json.dump(week, f)
print("before and after: %s; the token card: %d%% of %d" % (json.dumps([(x["id"], x["tokens"], x["before"], x["exact"]) for x in acts if x["saved"]]), CARD_PCT, used + saved7))
# read-ahead turned off: not its estimate; Fewer off: none of them; never a switch
with open(HOME + "/config", "a") as f:
    f.write("ahead = off\n")
code, out, err = run("--no-open")
ok(code == 0 and "\n" + est_line([x for x in EST if x != "read-ahead"]) + "\n" in out and "read-ahead" not in out, "ahead = off: the other estimates:\n%s" % out)
with open(HOME + "/config", "a") as f:
    f.write("savers.off = %s\n" % when(0, -60, z=False))
code, out, err = run("--no-open")
ok(code == 0 and "stimated" not in out, "Fewer off: no estimate:\n%s" % out)
code, out, err = run("--json")
ok(code == 0 and not [s for s in json.loads(out)["switches"] if s["id"] in EST + [GONE]], "Fewer off: no estimate in the data: %s" % out[-400:])

# 9. the page's own tests (map_page/run.js: the page this fewer writes, run in a fake DOM), with node
# or bun when one is found on the caller's PATH; with them 8b's map of the card's days, drawn by the
# page: its center says the percent the token card said
runner = shutil.which("node", path=safe.caller.get("PATH", "")) or shutil.which("bun", path=safe.caller.get("PATH", ""))
if runner:
    r = subprocess.run([runner, os.path.join(HERE, "map_page", "run.js")], env=safe.env(FEWER_HOME=HOME, FEWER_MAP_DATA=WEEK, FEWER_MAP_SAVED=str(CARD_PCT)), capture_output=True, text=True, timeout=300)
    last = (r.stdout.strip().splitlines() or ["no output"])[-1]
    print("the page's tests, with %s: %s" % (os.path.basename(runner), last))
    ok(r.returncode == 0 and re.fullmatch(r"\d+ passed, 0 failed", last) is not None, "the page's tests (%s): exit %d\n%s%s" % (runner, r.returncode, r.stdout[-4000:], r.stderr[-2000:]))
    ok("\nok   this fewer's own map: its center says what its token card says Fewer saved" in "\n" + r.stdout, "the page drew this fewer's own map and said the card's %d%%:\n%s" % (CARD_PCT, r.stdout[-1500:]))
else:
    print("the page's tests: passed over, as neither node nor bun is on PATH (map_page/run.js runs with either)")

# 10. the helpers on another model: what the helpers' and workflows' replies cost at the API's list
# prices on the model each ran on, and the same tokens on each model the benchmark measured, in
# cents to the hundredth; never the chat itself. In a store and a Claude Code folder of their own
# (in a made-up home folder of its own, as ~/.claude: "usual" with that home, "set" with another).
PRICES = {  # dollars per million tokens: input, cache writes kept 5 minutes, kept an hour, cache reads, output
    "claude-fable-5-2": (8, 10, 16, 0.20, 40), "claude-opus-5-5": (4, 5, 8, 0.20, 20),
    "claude-sonnet-5-5": (2, 2.5, 4, 0.10, 10), "claude-haiku-5-5": (0.10, 0.125, 0.20, 0.01, 0.50),
}
HAIKU_PAST = (0.50, 0.625, 1.00, 0.05, 2.50)  # Haiku 5.5, a prompt past 100K tokens
BENCHED = ["claude-fable-5-2", "claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"]
NAMES = {"claude-fable-5-2": "Fable 5.2", "claude-opus-5-5": "Opus 5.5", "claude-sonnet-5-5": "Sonnet 5.5", "claude-haiku-5-5": "Haiku 5.5"}


def price(model, u, hour):
    r = HAIKU_PAST if model == "claude-haiku-5-5" and u[0] + u[1] + u[2] > 100000 else PRICES[model]
    return (u[0] * r[0] + (u[1] - hour) * r[1] + hour * r[2] + u[2] * r[3] + u[3] * r[4]) / 1e6


def units(d):
    """Dollars in whole hundredths of a cent, as fewer counts the estimate."""
    return int(d * 10000 + 0.5)


def dollars(u):
    c = (u + 50) // 100
    return "under $0.01" if c == 0 else "$%s" % format((u + 5000) // 10000, ",") if c >= 10000 else "$%d.%02d" % (c // 100, c % 100)


def and_list(v):
    return v[0] if len(v) == 1 else ", ".join(v[:-1]) + " and " + v[-1]


# (the system fewer runs on, as its data names it: Rust's std::env::consts::OS)
OS_ID = {"darwin": "macos", "win32": "windows"}.get(sys.platform, sys.platform)
M_WORK = WORK + "/models"
M_HOME, M_CLAUDE = M_WORK + "/store", M_WORK + "/home/.claude"
M_FOLDER = os.path.join(M_CLAUDE, "projects", "-made-up-proj")
os.makedirs(M_HOME)
os.makedirs(M_FOLDER)
with open(M_HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % ON)
SID_M = "12121212-0000-4000-8000-000000000012"
m = Chat(SID_M)
m.said(when(1), "look into the parser, review it, and run the release workflow")
m.reply("mm1", when(1, 5), (3, 40000, 300000, 2000), [tool("z1", "Agent", "help", prompt="look", subagent_type="Explore"), tool("z2", "Workflow", "help", script="release"),
                                                       tool("z3", "Agent", "help", prompt="try it", subagent_type="fork")])
with open(os.path.join(M_FOLDER, SID_M + ".jsonl"), "w") as f:
    f.write("".join(json.dumps(o) + "\n" for o in m.lines))


def helper_on(rel, model, replies, meta, moves=True, sid=SID_M, folder=None):
    """A helper's own file in Claude Code's layout (of chat `sid`), each reply on `model`, its cache writes by how long they
    are kept: its replies as (model, usage, hour, whether a setting moves them)."""
    p = os.path.join(folder or M_FOLDER, sid, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f:
        for mid, t, u, hour in replies:
            usage = {"input_tokens": u[0], "cache_creation_input_tokens": u[1], "cache_read_input_tokens": u[2], "output_tokens": u[3],
                     "cache_creation": {"ephemeral_5m_input_tokens": u[1] - hour, "ephemeral_1h_input_tokens": hour}}
            f.write(json.dumps({"type": "assistant", "cwd": PROJ, "sessionId": sid, "isSidechain": True, "timestamp": t,
                                "message": {"id": mid, "model": model, "role": "assistant", "content": [{"type": "text", "text": "x"}], "usage": usage}}) + "\n")
    with open(p[:-len(".jsonl")] + ".meta.json", "w") as f:
        json.dump(meta, f)
    return [(model, u, hour, moves) for _, _, u, hour in replies]


def helpers_on(models):
    """The helpers, each on the model `models` gives it (by its kind; a fork of the chat by the call that started it, which
    no setting moves): their replies as (model, usage, hour, moves)."""
    return (helper_on("subagents/agent-e1.jsonl", models["explore"], [("e1a", when(1, 10), (120, 24000, 90000, 5000), 24000), ("e1b", when(1, 20), (60, 12000, 110000, 7000), 0)], {"agentType": "Explore", "isBuiltIn": True})
            + helper_on("subagents/workflows/wf_1/agent-w1.jsonl", models["workflow"], [("w1a", when(1, 30), (250, 35000, 160000, 9000), 35000)], {"agentType": "workflow-subagent", "inWorkflowRun": True})
            + helper_on("subagents/agent-g1.jsonl", models["general"], [("g1a", when(1, 40), (1000, 9000, 90000, 3000), 0), ("g1b", when(1, 50), (1000, 9000, 95000, 3000), 0)], {"agentType": "general-purpose", "isBuiltIn": True})
            + helper_on("subagents/agent-r1.jsonl", models["review"], [("r1a", when(1, 60), (20, 6000, 50000, 1500), 6000)], {"agentType": "code-reviewer"})
            + helper_on("subagents/agent-o1.jsonl", models["own"], [("o1a", when(1, 70), (9, 900, 9000, 90), 0)], {"agentType": "my-agent", "isBuiltIn": False})
            + helper_on("subagents/agent-k1.jsonl", models["fork"], [("k1a", when(1, 75), (30, 8000, 60000, 2500), 8000)], {"toolUseId": "z3"}, moves=False))


replies = helpers_on({"explore": "claude-opus-5-5", "workflow": "claude-sonnet-5-5", "general": "claude-haiku-5-5", "review": "claude-fable-5-2", "own": "claude-opus-4-7", "fork": "claude-opus-5-5"})
# (a `fewer workflow` run Claude Code kept as a chat of its own: its own session's reply on Opus 5.5, on the chat's model
# whatever the settings say, and its workflow agent's, which they move)
SID_F = "13131313-0000-4000-8000-000000000013"
fw = Chat(SID_F)
fw.said(when(1, 85), "run the release workflow")
fw.reply("fm1", when(1, 86), (5, 12000, 70000, 1500), [tool("y1", "Workflow", "help", script="release")])
with open(os.path.join(M_FOLDER, SID_F + ".jsonl"), "w") as f:
    f.write("".join(json.dumps(o) + "\n" for o in fw.lines))


def flow_agent(model):
    """The workflow run's agent, on `model`."""
    return helper_on("subagents/workflows/wf_2/agent-w9.jsonl", model, [("w9a", when(1, 90), (40, 9000, 80000, 2000), 0)], {"agentType": "workflow-subagent", "inWorkflowRun": True}, sid=SID_F)


replies += [("claude-opus-5-5", (5, 12000, 70000, 1500), 0, False)] + flow_agent("claude-opus-5-5")
# (a fewer helper run of which no transcript is kept: helpers.jsonl names no model; the workflow run's line, its tokens
# counted from its chat)
with open(M_HOME + "/helpers.jsonl", "w") as f:
    f.write(json.dumps({"time": when(1, 80, z=False), "kind": "helper", "ok": True, "turns": 2, "tokens": 30000, "output": 1000, "session": "", "parent": SID_M}) + "\n")
    f.write(json.dumps({"time": when(1, 95, z=False), "kind": "workflow", "ok": True, "turns": 2, "tokens": 180000, "output": 3500, "session": SID_F, "parent": SID_M}) + "\n")
ran, unpriced, stays, on = {}, 31000, 0, [0.0] * 4
for model, u, hour, moves in replies:
    if model not in PRICES:
        unpriced += sum(u)
        continue
    tokens, cost = ran.get(model, (0, 0.0))
    here = price(model, u, hour)
    ran[model] = (tokens + sum(u), cost + here)
    stays += 0 if moves else sum(u)
    for j, other in enumerate(BENCHED):
        on[j] += price(other, u, hour) if moves else here
ran_list = sorted(([BENCHED.index(k), k, t, units(c)] for k, (t, c) in ran.items()), key=lambda x: (-x[2], x[0]))
now = sum(x[3] for x in ran_list)
on_units = [units(x) for x in on]
# (cents to the hundredth; Claude Code's folder not the one in the safe home folder: "set")
want_models = {"ran": [{"id": k, "tokens": t, "cents": u / 100} for _, k, t, u in ran_list], "unpriced": unpriced, "stays": stays,
               "on": [{"id": BENCHED[j], "cents": on_units[j] / 100} for j in range(4)], "os": OS_ID, "claudeDir": "set", "setModel": "", "setForce": False,
               "setModelFrom": "", "setForceFrom": ""}
# (no hundredth of a cent of it near a half, where the two sums could round apart)
ok(all(abs(x * 10000 - math.floor(x * 10000) - 0.5) > 0.01 for x in on + [c for _, c in ran.values()]), "the made-up costs are clear of half a hundredth of a cent: %r" % on)
m_env = safe.env(FEWER_HOME=M_HOME, FEWER_CLAUDE_DIR=M_CLAUDE, FEWER_OPEN_BIN=WORK + "/bin/opener")
code, out, err = run("--json", e=m_env)
got = json.loads(out) if code == 0 else {}
ok(got.get("models") == want_models, "the model estimate:\n%r\nwant\n%r" % (got.get("models"), want_models))
# (the same with the home folder the Claude Code folder is in, as ~/.claude: "usual")
code, out, err = run("--json", e=safe.env(FEWER_HOME=M_HOME, FEWER_CLAUDE_DIR=M_CLAUDE, FEWER_OPEN_BIN=WORK + "/bin/opener", HOME=M_WORK + "/home"))
ok(code == 0 and json.loads(out).get("models") == dict(want_models, claudeDir="usual"), "Claude Code's folder in the home folder: %s" % out[-400:])
SAMPLE_MODELS = json.load(open(os.path.join(HERE, "map_page", "sample_models.json")))
ok(list(got) == list(SAMPLE_MODELS) + ["reports", "counted", "would"] and list(SAMPLE_MODELS) == list(SAMPLE) + ["models"], "the data's keys, the block after them, then the reports' and what Fewer saved, counted: %r" % list(got))
ok(list(got.get("models", {})) == list(SAMPLE_MODELS["models"]), "the block's keys in the sample's order, where each is set last: %r" % list(got.get("models", {})))
helper_tokens = sum(k["tokens"] for k in got.get("agents", {}).get("kinds", []) if k["id"] != "main")
ok(sum(x["tokens"] for x in got.get("models", {}).get("ran", [])) + got.get("models", {}).get("unpriced", -1) == helper_tokens, "priced or not, the helpers' tokens: %r" % got.get("agents"))
print("the model estimate: %s" % json.dumps(got.get("models")))
less = ["%s on %s" % (dollars(on_units[j]), NAMES[BENCHED[j]]) for j in range(4) if on_units[j] < now]
cheapest = max((j for j in range(4) if on_units[j] == min(on_units)))
# (after a blank line below what could save more: no saving of Fewer's)
head = ("\n\n  Helpers and workflows on another model, at API list prices (December 2026): about %s as they ran (%s; left out: %sK tokens whose model has no list price here or is not recorded), %s. "
        "Forks of your chats and fewer workflow's own sessions (%sK tokens) stay on the chat's model, so each amount has them as they ran. Answers may differ. On a Claude plan, a smaller model also uses less of its limits. ") % (
    dollars(now), and_list([NAMES[k] for _, k, _, _ in ran_list]), round(unpriced / 1000), and_list(less), round(stays / 1000))
want_line = head + ("To try %s: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"%s\" and \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json "
                    "(the second moves Explore, Plan and the helpers given a model of their own too).\n") % (NAMES[BENCHED[cheapest]], BENCHED[cheapest])
code, out, err = run("--no-open", e=m_env)
print(out)
ok(code == 0 and out.count(want_line) == 1 and out.index(want_line) < out.index("Your Fewer map: "), "the summary's line:\n%s\nwant\n%s" % (out, want_line))
page = open(M_HOME + "/map/index.html").read()
ok(json.loads(data_of(page) or "{}").get("models") == want_models, "the page holds the block")
# what is set already: CLAUDE_CODE_SUBAGENT_MODEL in the "env" of Claude Code's settings.json (an alias), FORCE's line
# alone; FORCE in fewer's environment too (on as Claude Code takes it: 1, true, yes or on, in any letter case), or both
# in settings.json, nothing to add; another model there and one in the environment: settings.json's (its value takes the
# place of a shell's), both lines; FORCE there not on ("no") and on in the environment: settings.json's, so off, both
# lines; the model "inherit" there: none named, but set there; both in the environment alone (a dated id, FORCE on): the
# model's line alone; FORCE alone: the same
def m_env_with(**v):
    return safe.env(FEWER_HOME=M_HOME, FEWER_CLAUDE_DIR=M_CLAUDE, FEWER_OPEN_BIN=WORK + "/bin/opener", **v)


with open(M_CLAUDE + "/settings.json", "w") as f:
    json.dump({"env": {"CLAUDE_CODE_SUBAGENT_MODEL": "haiku"}}, f)
code, out, err = run("--json", e=m_env)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setModel="claude-haiku-5-5", setModelFrom="settings"), "set in settings.json: %s" % out[-400:])
code, out, err = run("--no-open", e=m_env)
force_line = head + "CLAUDE_CODE_SUBAGENT_MODEL names Haiku 5.5 already; to move Explore, Plan and the helpers given a model of their own too: \"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\" in the \"env\" of Claude Code's settings.json.\n"
ok(code == 0 and out.count(force_line) == 1, "set in settings.json: FORCE's line alone:\n%s" % out)
both_line = head + "CLAUDE_CODE_SUBAGENT_MODEL and CLAUDE_CODE_SUBAGENT_MODEL_FORCE put them on Haiku 5.5 already: what ran on another model most likely ran before they were set.\n"
for force in ["1", "yes", "On", "TRUE"]:
    code, out, err = run("--no-open", e=m_env_with(CLAUDE_CODE_SUBAGENT_MODEL_FORCE=force))
    ok(code == 0 and out.count(both_line) == 1, "both set (FORCE %r): nothing to add:\n%s" % (force, out))
with open(M_CLAUDE + "/settings.json", "w") as f:
    json.dump({"env": {"CLAUDE_CODE_SUBAGENT_MODEL": "haiku", "CLAUDE_CODE_SUBAGENT_MODEL_FORCE": "yes"}}, f)
code, out, err = run("--json", e=m_env)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setModel="claude-haiku-5-5", setForce=True, setModelFrom="settings", setForceFrom="settings"),
   "both in settings.json, FORCE yes: %s" % out[-400:])
with open(M_CLAUDE + "/settings.json", "w") as f:
    json.dump({"env": {"CLAUDE_CODE_SUBAGENT_MODEL": "sonnet"}}, f)
e_other = m_env_with(CLAUDE_CODE_SUBAGENT_MODEL="haiku")
code, out, err = run("--json", e=e_other)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setModel="claude-sonnet-5-5", setModelFrom="settings"), "settings.json's model, not the environment's: %s" % out[-400:])
code, out, err = run("--no-open", e=e_other)
ok(code == 0 and out.count(want_line) == 1 and "export " not in out, "settings.json's model, not the environment's: both lines, in settings.json:\n%s" % out)
ok(json.loads(data_of(open(M_HOME + "/map/index.html").read()) or "{}").get("models", {}).get("setModelFrom") == "settings", "the page holds where it is set")
with open(M_CLAUDE + "/settings.json", "w") as f:
    json.dump({"env": {"CLAUDE_CODE_SUBAGENT_MODEL_FORCE": "no"}}, f)
e_force_off = m_env_with(CLAUDE_CODE_SUBAGENT_MODEL_FORCE="1")
code, out, err = run("--json", e=e_force_off)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setForceFrom="settings"), "FORCE off in settings.json, on in the environment: %s" % out[-400:])
code, out, err = run("--no-open", e=e_force_off)
ok(code == 0 and out.count(want_line) == 1 and "export " not in out, "FORCE off in settings.json: both lines, in settings.json:\n%s" % out)
ok(json.loads(data_of(open(M_HOME + "/map/index.html").read()) or "{}").get("models", {}).get("setForceFrom") == "settings", "the page holds where FORCE is set")
with open(M_CLAUDE + "/settings.json", "w") as f:
    json.dump({"env": {"CLAUDE_CODE_SUBAGENT_MODEL": "inherit"}}, f)
code, out, err = run("--json", e=e_other)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setModelFrom="settings"), "\"inherit\" in settings.json, a model in the environment: %s" % out[-400:])
code, out, err = run("--no-open", e=e_other)
ok(code == 0 and out.count(want_line) == 1, "\"inherit\" in settings.json: both lines:\n%s" % out)
os.remove(M_CLAUDE + "/settings.json")
e_both = m_env_with(CLAUDE_CODE_SUBAGENT_MODEL="claude-sonnet-5-5-20261201", CLAUDE_CODE_SUBAGENT_MODEL_FORCE="true")
code, out, err = run("--json", e=e_both)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setModel="claude-sonnet-5-5", setForce=True, setModelFrom="shell", setForceFrom="shell"),
   "set in the environment: %s" % out[-400:])
model_line = head + ("To try %s: \"CLAUDE_CODE_SUBAGENT_MODEL\": \"%s\" in the \"env\" of Claude Code's settings.json (CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: "
                     "it moves Explore, Plan and the helpers given a model of their own too).\n") % (NAMES[BENCHED[cheapest]], BENCHED[cheapest])
code, out, err = run("--no-open", e=e_both)
ok(code == 0 and out.count(model_line) == 1, "FORCE on already, another model: the model's line alone:\n%s" % out)
e_force = m_env_with(CLAUDE_CODE_SUBAGENT_MODEL_FORCE="on")
code, out, err = run("--json", e=e_force)
ok(code == 0 and json.loads(out).get("models") == dict(want_models, setForce=True, setForceFrom="shell"), "FORCE alone, on: %s" % out[-400:])
code, out, err = run("--no-open", e=e_force)
ok(code == 0 and out.count(model_line) == 1, "FORCE alone: the model's line alone:\n%s" % out)
# all of them a setting moves on Haiku 5.5, the cheapest (the one past 100K tokens at its dearer price too), the fork and
# the workflow run's own session on Opus 5.5 still: none of it
helpers_on({"explore": "claude-haiku-5-5", "workflow": "claude-haiku-5-5", "general": "claude-haiku-5-5", "review": "claude-haiku-5-5", "own": "claude-opus-4-7", "fork": "claude-opus-5-5"})
flow_agent("claude-haiku-5-5")
code, out, err = run("--json", e=m_env)
ok(code == 0 and "models" not in json.loads(out), "all on Haiku 5.5: no block: %s" % out[-300:])
code, out, err = run("--no-open", e=m_env)
ok(code == 0 and "another model" not in out, "all on Haiku 5.5: no line:\n%s" % out)
# no helper at all (the chat on Opus 5.5 alone, and the fewer runs with no model): none of it
shutil.rmtree(os.path.join(M_FOLDER, SID_M))
shutil.rmtree(os.path.join(M_FOLDER, SID_F))
os.remove(os.path.join(M_FOLDER, SID_F + ".jsonl"))
code, out, err = run("--json", e=m_env)
ok(code == 0 and "models" not in json.loads(out) and "another model" not in run("--no-open", e=m_env)[1], "no helper: none of it: %s" % out[-300:])
# one Explore helper on Opus 5.5 for $0.00554, under 10 cents (82% more on Fable 5.2, half on
# Sonnet 5.5: too little to tell apart to the cent): none of it
little = helper_on("subagents/agent-e1.jsonl", "claude-opus-5-5", [("e1a", when(1, 10), (10, 100, 5000, 200), 0)], {"agentType": "Explore", "isBuiltIn": True})
ok(units(price(*little[0][:3])) == 55, "the little helper's cost: %r" % (price(*little[0][:3]),))
code, out, err = run("--json", e=m_env)
ok(code == 0 and "models" not in json.loads(out) and "another model" not in run("--no-open", e=m_env)[1], "under 10 cents: none of it: %s" % out[-300:])

# 11. the three reports (the cache, tool search, cache time), each against Python's own count of the same made-up replies,
# in the data (`reports`, the last key) and in the summary's words; in a store and a Claude Code folder of their own.


def human(n):
    return format(n, ",") if n < 10000 else "%dK" % int(n / 1000 + 0.5) if n < 999500 else ("%.1f" % (n / 1e6)).replace(".0", "") + "M"


def usd(u):
    return "$0" if u == 0 else dollars(u)


def cache_block(replies):
    """The cache report as Python counts it, from replies as (model, usage, how many of its cache writes are kept an hour):
    the tokens read from the cache, written to it and plain; the part read in whole percent; each kind at the list prices
    of its reply's model, and the reads as plain input, in cents; the tokens on a model with no list price. With the
    dollars, to see them clear of a half."""
    tok, cost, as_plain, unpriced = [0, 0, 0], [0.0, 0.0, 0.0], 0.0, 0
    for model, u, hour in replies:
        for k in range(3):
            tok[k] += u[k]
        if model not in PRICES:
            unpriced += sum(u[:3])
            continue
        r = HAIKU_PAST if model == "claude-haiku-5-5" and sum(u[:3]) > 100000 else PRICES[model]
        cost[0] += u[0] * r[0] / 1e6
        cost[1] += ((u[1] - hour) * r[1] + hour * r[2]) / 1e6
        cost[2] += u[2] * r[3] / 1e6
        as_plain += u[2] * r[0] / 1e6
    total = sum(tok)
    cents = {"read": units(cost[2]) / 100, "written": units(cost[1]) / 100, "plain": units(cost[0]) / 100, "readAsPlain": units(as_plain) / 100}
    return {"read": tok[2], "written": tok[1], "plain": tok[0], "hitPercent": (tok[2] * 100 + total // 2) // total, "cents": cents, "unpriced": unpriced}, cost + [as_plain]


def cache_line(c):
    total = c["read"] + c["written"] + c["plain"]
    pct = (c["read"] * 100 + total // 2) // total
    part = "0%" if c["read"] == 0 else "<1%" if pct == 0 else "%d%%" % pct
    left = "; left out: %s tokens on a model with no list price here" % human(c["unpriced"]) if c["unpriced"] else ""
    u = dict((k, int(round(v * 100))) for k, v in c["cents"].items())
    return ("  The cache: of the %s tokens your chats read, %s (%s) came from the prompt cache, %s were written to it and %s were plain input. At API list prices (December 2026), "
            "about: %s for the cache reads (%s had they been plain input), %s for the cache writes and %s for the plain input%s.\n") % (
        human(total), human(c["read"]), part, human(c["written"]), human(c["plain"]), usd(u["read"]), usd(u["readAsPlain"]), usd(u["written"]), usd(u["plain"]), left)


def time_block(threads):
    """The cache-time report as Python counts it, from each chat's own thread as (seconds, model, usage, hour) in turn, all on
    priced models: a reply more than 5 minutes and no more than an hour after the one before (on the same model) is one
    the two caches treat apart: of its prompt's cache part, what the reply before had left there (the smaller of the
    two) is read with the 1-hour cache and written again with the 5-minute one. Its record is the 1-hour way when the
    thread's last reply with a cache write (the chat's first apart) kept all of it an hour, or, when none says, when it
    read all of that; the other way moves those tokens. Every write at the cache's own price."""
    n = moved_all = 0
    cost, wrote = [0.0, 0.0], [0, 0]
    for thread in threads:
        before, kind = None, None
        for i, (at, model, u, hour) in enumerate(thread):
            written, read = u[1], u[2]
            five, long = (written, read), (written, read)
            if before and model == before[2] and 300 < at - before[0] <= 3600:
                kept = min(before[1], written + read)
                held = kind if kind is not None else read >= kept
                moved = min(kept, read) if held else kept - read
                if held:
                    five = (written + moved, read - moved)
                else:
                    long = (written - moved, read + moved)
                if moved:
                    n, moved_all = n + 1, moved_all + moved
            if i and written:
                kind = hour >= written
                wrote[1 if kind else 0] += written
            r = PRICES[model]
            cost[0] += (five[0] * r[1] + five[1] * r[3]) / 1e6
            cost[1] += (long[0] * r[2] + long[1] * r[3]) / 1e6
            before = (at, written + read, model)
    five, hour = units(cost[0]), units(cost[1])
    now = "1h" if wrote[1] > wrote[0] else "5m" if wrote[0] > wrote[1] else ""
    return {"replies": n, "tokens": moved_all, "cents": {"fiveMinutes": five / 100, "oneHour": hour / 100}, "cheaper": "1h" if hour < five else "5m", "now": now}, cost


def time_line(t):
    cheap, other = ("1-hour", "5-minute") if t["cheaper"] == "1h" else ("5-minute", "1-hour")
    if t["now"] == t["cheaper"]:
        advice = "The %s cache is cheaper for you, and your chats use it now." % cheap
    else:
        advice = "The %s cache is cheaper for you; your chats use the %s one now. To switch: \"promptCacheTtl\": \"%s\" in Claude Code's settings.json (Claude Code 2.1.242 or later)." % (cheap, other, t["cheaper"])
    return ("  Cache time: %s came 5 to 60 minutes after the reply before. By then the 5-minute cache has dropped the chat and writes it again (%s tokens); the 1-hour cache still holds it, "
            "and charges more for every write. Your chats' cache writes and reads, at API list prices (December 2026): about %s with the 5-minute cache, %s with the 1-hour one. %s\n") % (
        "1 reply" if t["replies"] == 1 else "%d replies" % t["replies"], human(t["tokens"]), dollars(int(round(t["cents"]["fiveMinutes"] * 100))), dollars(int(round(t["cents"]["oneHour"] * 100))), advice)


TOOL_SEARCH = ("Claude Code's tool search would keep them out of the start, loading a tool only when it is needed. To turn it on: \"ENABLE_TOOL_SEARCH\": \"true\" in the \"env\" of Claude Code's "
               "settings.json (it stays off while CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS is set, ToolSearch is denied, or a server has alwaysLoad).\n")


def thread_of(ch):
    return [(secs(r["t"]), r["model"], r["u"], r["hour"]) for r in ch.replies]


def all_of(ch):
    return [(r["model"], r["u"], r["hour"]) for r in ch.replies]


def clear_of_a_half(what, amounts):
    ok(all(abs(x * 10000 - math.floor(x * 10000) - 0.5) > 0.01 for x in amounts), "%s: the made-up costs are clear of half a hundredth of a cent: %r" % (what, amounts))


# (the first data of this check: the cache alone; no chat of the person's begun in the window, no pause)
want_cache, costs = cache_block(BASE_REPLIES)
clear_of_a_half("the first chats", costs)
ok(BASE_REPORTS == {"cache": want_cache}, "the first chats: the cache report alone:\n%r\nwant\n%r" % (BASE_REPORTS, want_cache))
R_WORK = WORK + "/reports"
R_HOME, R_CLAUDE = R_WORK + "/store", R_WORK + "/home/.claude"
R_FOLDER = os.path.join(R_CLAUDE, "projects", "-made-up-proj")
os.makedirs(R_HOME)
os.makedirs(R_FOLDER)
with open(R_HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % ON)
r_env = safe.env(FEWER_HOME=R_HOME, FEWER_CLAUDE_DIR=R_CLAUDE, FEWER_OPEN_BIN=WORK + "/bin/opener")


def put(ch):
    with open(os.path.join(R_FOLDER, ch.sid + ".jsonl"), "w") as f:
        f.write("".join(json.dumps(o) + "\n" for o in ch.lines))


def tool_def(name):
    return {"name": name, "description": "It does a made-up thing for the check.", "input_schema": {"type": "object", "properties": {"a": {"type": "string", "description": "the first value"}}, "required": ["a"]}}


OWN_TOOLS = [tool_def(n) for n in ("Bash", "Read", "Edit")]
MCP_TOOLS = [tool_def("mcp__probe__tool_%02d" % i) for i in range(1, 13)]
# a chat of the person's on the 5-minute cache, with 12 MCP tools sent whole with its first request: its start kept an hour
# (15,000 tokens), the rest 5 minutes; a reply 10 minutes after the first and one 30 minutes later write the chat again
# (but its start, which they read), the others read it; the last, 2 hours later, writes all of it again either way. Its
# helpers: one on Sonnet 5.5, one on a model with no list price
SID_R = "14141414-0000-4000-8000-000000000014"
rc = Chat(SID_R)
rc.shape(when(1), OWN_TOOLS + MCP_TOOLS)
rc.said(when(1), "go")
rc.reply("rr1", when(1, 5), (20, 200000, 0, 300), hour=15000)
rc.reply("rr2", when(1, 605), (20, 187000, 15000, 300), hour=0)
rc.reply("rr3", when(1, 665), (20, 1600, 202000, 300), hour=0)
rc.reply("rr4", when(1, 2465), (20, 190000, 15000, 300), hour=15000)
rc.reply("rr5", when(1, 2525), (20, 2000, 205000, 300), hour=0)
rc.reply("rr6", when(1, 9725), (20, 207000, 0, 300), hour=15000)
put(rc)
r_helpers = (helper_on("subagents/agent-e1.jsonl", "claude-sonnet-5-5", [("re1", when(1, 100), (300, 20000, 100000, 800), 0)], {"agentType": "Explore", "isBuiltIn": True}, sid=SID_R, folder=R_FOLDER)
             + helper_on("subagents/agent-o1.jsonl", "claude-opus-4-7", [("ro1", when(1, 110), (9, 900, 9000, 90), 0)], {"agentType": "my-agent", "isBuiltIn": False}, sid=SID_R, folder=R_FOLDER))
# a second chat: its record names its tools, none of an MCP server; replies half a minute apart
SID_Q = "15151515-0000-4000-8000-000000000015"
qc = Chat(SID_Q)
qc.shape(when(1, 20000), OWN_TOOLS)
qc.said(when(1, 20000), "go")
qc.reply("qq1", when(1, 20005), (10, 30000, 0, 100), hour=0)
qc.reply("qq2", when(1, 20035), (10, 500, 30000, 100), hour=0)
put(qc)
helpers_all = [(m_, u, h) for m_, u, h, _ in r_helpers]
want_cache, costs = cache_block(all_of(rc) + all_of(qc) + helpers_all)
want_time, t_costs = time_block([thread_of(rc), thread_of(qc)])
clear_of_a_half("the reports", costs + t_costs)
# (the 12 tools' definitions as fewer holds them, without a space: their characters / 4)
mcp_chars = sum(len(json.dumps(t, separators=(",", ":"))) for t in MCP_TOOLS)
want_tools = {"told": True, "chats": 1, "of": 2, "tools": 12, "tokens": mcp_chars // 4}
want_reports = {"cache": want_cache, "toolSearch": want_tools, "cacheTime": want_time}
code, out, err = run("--json", e=r_env)
got = json.loads(out) if code == 0 else {}
ok(got.get("reports") == want_reports, "the three reports:\n%r\nwant\n%r" % (got.get("reports"), want_reports))
ok(list(got)[-3:] == ["reports", "counted", "would"] and [w.get("id") for w in got.get("would", [])] == ["fresh-chat", "busy-compact", "fresh-agents"] and list(got.get("reports", {})) == ["cache", "toolSearch", "cacheTime"], "the reports' block last but what Fewer saved, counted (1.3), and what each way would save, its parts in order: %r" % list(got))
# (what the made-up chat shows: two replies after a pause, the 1-hour cache cheaper, the 5-minute one in use)
ok((want_time["replies"], want_time["tokens"], want_time["cheaper"], want_time["now"]) == (2, 185000 + 188600, "1h", "5m"), "the made-up pauses: %r" % want_time)
ok(want_cache["unpriced"] == 9909 and want_cache["read"] == 15000 + 202000 + 15000 + 205000 + 30000 + 100000 + 9000, "the made-up cache reads: %r" % want_cache)
print("the three reports: %s" % json.dumps(got.get("reports")))
tools_line = "  Tool search: in 1 of 2 chats, about 12 MCP tools load in full at the start: about %s tokens that every reply reads again. %s" % (human(mcp_chars // 4), TOOL_SEARCH)
want_text = "\n\n" + cache_line(want_cache) + tools_line + time_line(want_time) + "Your Fewer map: "
code, out, err = run("--no-open", e=r_env)
print(out)
ok(code == 0 and out.count(want_text) == 1 and out.count("\n\n") == 1, "the summary's three lines, after a blank line:\n%s\nwant\n%s" % (out, want_text))
ok(json.loads(data_of(open(R_HOME + "/map/index.html").read()) or "{}").get("reports") == want_reports, "the page's data holds the block (the page does not show it)")
# no MCP tools, no long gaps (the second chat alone): the cache report alone
os.remove(os.path.join(R_FOLDER, SID_R + ".jsonl"))
shutil.rmtree(os.path.join(R_FOLDER, SID_R))
want_cache, costs = cache_block(all_of(qc))
code, out, err = run("--json", e=r_env)
ok(code == 0 and json.loads(out).get("reports") == {"cache": want_cache}, "no MCP tools, no long gaps: the cache alone: %s" % out[-600:])
code, out, err = run("--no-open", e=r_env)
ok(code == 0 and out.count("\n\n" + cache_line(want_cache) + "Your Fewer map: ") == 1 and "Tool search" not in out and "Cache time" not in out, "no MCP tools, no long gaps: one line:\n%s" % out)
# a person for whom the 1-hour cache costs more, on it now: one pause of 20 minutes in a chat that writes much
SID_P = "16161616-0000-4000-8000-000000000016"
pc = Chat(SID_P)
pc.shape(when(1, 30000), OWN_TOOLS)
pc.said(when(1, 30000), "go")
pc.reply("pp1", when(1, 30000), (10, 30000, 0, 100), hour=30000)
pc.reply("pp2", when(1, 30060), (10, 2000, 30000, 100), hour=2000)
pc.reply("pp3", when(1, 31260), (10, 2000, 32000, 100), hour=2000)
pc.reply("pp4", when(1, 31320), (10, 1000, 34000, 100), hour=1000)
pc.reply("pp5", when(1, 37200), (10, 35000, 0, 100), hour=35000)
put(pc)
want_time, t_costs = time_block([thread_of(qc), thread_of(pc)])
clear_of_a_half("the 1-hour cache costs more", t_costs)
ok((want_time["replies"], want_time["tokens"], want_time["cheaper"], want_time["now"]) == (1, 32000, "5m", "1h"), "the made-up person for whom the 1-hour cache costs more: %r" % want_time)
code, out, err = run("--json", e=r_env)
got = json.loads(out) if code == 0 else {}
ok(got.get("reports", {}).get("cacheTime") == want_time and list(got.get("reports", {})) == ["cache", "cacheTime"], "the 1-hour cache costs more: %r\nwant\n%r" % (got.get("reports"), want_time))
code, out, err = run("--no-open", e=r_env)
ok(code == 0 and out.count(time_line(want_time)) == 1 and "\"promptCacheTtl\": \"5m\"" in time_line(want_time), "the 1-hour cache costs more: the line:\n%s\nwant\n%s" % (out, time_line(want_time)))
# chats whose records do not name their tools (an older Claude Code): on the size of a chat's start alone, said so; none
# when a record shows tools deferred (tool search at work)
for sid in (SID_Q, SID_P):
    os.remove(os.path.join(R_FOLDER, sid + ".jsonl"))
SID_U = "17171717-0000-4000-8000-000000000017"
uc = Chat(SID_U)
uc.said(when(1, 40000), "go")
uc.reply("uu1", when(1, 40005), (10, 44990, 0, 100), hour=0)
uc.reply("uu2", when(1, 40035), (10, 500, 44990, 100), hour=0)
put(uc)
code, out, err = run("--json", e=r_env)
ok(code == 0 and json.loads(out).get("reports", {}).get("toolSearch") == {"told": False, "start": 45000}, "no record names the tools: the start's size: %s" % out[-600:])
code, out, err = run("--no-open", e=r_env)
start_line = "  Tool search: a new chat starts at 45,000 tokens, and your chats' records do not name the tools it loads. If many MCP tools load there: " + TOOL_SEARCH
ok(code == 0 and out.count(start_line) == 1, "no record names the tools: the line:\n%s\nwant\n%s" % (out, start_line))
uc.deferred(when(1, 40001), ["WebFetch", "mcp__probe__tool_01"])
put(uc)
code, out, err = run("--json", e=r_env)
ok(code == 0 and list(json.loads(out).get("reports", {})) == ["cache"], "tools deferred: tool search is at work, nothing to say: %s" % out[-600:])

print("FAILED: %d" % len(fails) if fails else "ALL PASSED")
sys.exit(1 if fails else 0)
