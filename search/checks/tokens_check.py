"""tokens_check.py SEARCH PACK WORK: `fewer tokens`, end to end on made-up data: a made-up Claude Code session of the
project with its helpers' transcripts (the Agent tool's under subagents/, a workflow run's three
folders down, a workflow journal beside them), saved by `sessions sync`; then the report for the
project, split at the time in the store's config (`savers.on`, as install sets it) and at a
time given, and for every project; every number checked against Python's own count of the same
lines (1.2.7: per message the person sends, each reply once by its message id, helpers' replies
and fewer's own runs (helpers.jsonl) with the message they ran in, a run without a parent by its
time, a `fewer helper` Claude Code saved as a session of its own as that run, not a chat; the
lines written as Claude Code writes them, with no spaces); the card on top (too few chats to
compare: why, the chats and messages since, the benchmark; the model each side's chat ran on, as Python's own count of its own replies'
message.model has it, its helpers' Haiku not counted: Opus before, Sonnet since) and the table (chats, messages, replies, a chat's first reply; no tokens
per message), in plain words: no UTC, no API prices. The counts kept in the store: the same card
again (its models' line too), not written again when nothing is new; counted
anew after new lines, other periods or a broken file; a chat Claude Code deleted, from its kept
counts, and with none kept, from fewer's saved copy; a chat whose saved copy was forgotten, still
counted from Claude Code's own file; 1.2.6's file deleted. One chat with most of the tokens with
fewer (1.3): its share as Python counts it, and why it never moved to a fresh chat only when its
own counts say so and Fewer's fresh chats are on; counts kept before 1.3 still load. Then
`memory --total` in plain words, and `memory clear`. Every process gets a made-up HOME and agents' folders (safe_env.py); WORK is a
new scratch folder.
"""
import importlib.util, json, os, re, subprocess, sys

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
with open(HOME + "/config", "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = 2026-11-23T18:00:00\n")
# fewer's own runs (helper, workflow, look, web), one line a run in the store's helpers.jsonl:
# counted with the chat that started them (`parent`, up through a run started from a run), with
# the message they ran in, also when Claude Code saved the run as a session of its own (HELPER
# below); a line without a parent (an older one) by its time, and with --here by its folder's
# git root
MAIN = "7a0e5c11-0000-4000-8000-0000000070c3"  # the made-up session SID below, which is saved
HSID = "7a0e5c11-0000-4000-8000-0000000070c5"  # the made-up helper's session HELPER below, saved too
RUNS = [
    {"time": "2026-11-22T11:00:00", "kind": "web", "ok": True, "turns": 2, "tokens": 9000, "output": 300, "cost_usd": 0.02, "cwd": PROJ, "input": 1000, "cache_write": 3000, "cache_read": 5000, "session": "w-1", "parent": MAIN},
    {"time": "2026-11-24T09:40:00", "kind": "helper", "ok": True, "turns": 2, "tokens": 121000, "output": 500, "cost_usd": 0.03, "cwd": PROJ, "input": 2000, "cache_write": 40000, "cache_read": 79000, "session": HSID, "parent": MAIN},
    {"time": "2026-11-24T09:42:00", "kind": "helper", "ok": True, "turns": 1, "tokens": 4000, "output": 50, "cwd": PROJ + "/sub", "session": "h-inner", "parent": HSID},
    {"time": "2026-11-24T09:45:00", "kind": "workflow", "ok": True, "turns": 1, "tokens": 20000, "output": 800, "cwd": PROJ},
    {"time": "2026-11-24T09:50:00", "kind": "look", "ok": False, "turns": 2, "tokens": 7000, "output": 200, "cwd": WORK + "/elsewhere"},
    # started from a session that is not a chat fewer knows: not counted
    {"time": "2026-11-24T09:52:00", "kind": "helper", "ok": True, "turns": 4, "tokens": 8000, "output": 90, "cwd": PROJ, "session": "h-2", "parent": "never-saved"},
    # a run Claude Code saved as a session of its own (started outside it): that chat, not a run
    {"time": "2026-11-24T09:55:00", "kind": "helper", "ok": True, "turns": 5, "tokens": 99999, "output": 1, "cwd": PROJ, "session": MAIN},
]
with open(HOME + "/helpers.jsonl", "w") as f:
    f.write("".join(json.dumps(x) + "\n" for x in RUNS))
# (git looks no higher than WORK: a run's project is found by its folder's git root)
env = safe.env(FEWER_HOME=HOME, FEWER_PROJECT=PROJ, FEWER_TEST_NO_PACK="1", FEWER_PACK_BIN=PACK, GIT_CEILING_DIRECTORIES=WORK)
fails = []


def ok(cond, what):
    if not cond:
        fails.append(what)
        print("FAIL: " + what, flush=True)


SID = "7a0e5c11-0000-4000-8000-0000000070c3"


def reply(mid, ts, side, i, w, r, out, workflow=False, sid=SID, model=None):
    content = [{"type": "text", "text": "ok"}]
    if workflow:
        content.append({"type": "tool_use", "id": "w" + mid, "name": "Workflow", "input": {"script": "x"}})
    o = {"type": "assistant", "cwd": PROJ, "sessionId": sid, "isSidechain": side, "timestamp": ts, "uuid": "u" + mid,
         "message": {"id": mid, "role": "assistant", "content": content, "usage": {"input_tokens": i, "cache_creation_input_tokens": w, "cache_read_input_tokens": r, "output_tokens": out}}}
    if model:
        o["message"]["model"] = model
    return o


OPUS, SONNET, HAIKU = "claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5"


def user(ts, text, extra=None, sid=SID):
    o = {"type": "user", "cwd": PROJ, "sessionId": sid, "timestamp": ts, "uuid": "q" + ts, "message": {"role": "user", "content": text}}
    o.update(extra or {})
    return o


def jl(o):
    """A transcript's line as Claude Code writes it: JSON with no spaces (fewer reads a user line
    by its `"type":"user"`)."""
    return json.dumps(o, separators=(",", ":")) + "\n"


# (before fewer the chat ran on Opus, its helper on Haiku; with fewer on Sonnet, a workflow's agent
# on Haiku: the card names the chat's own model on each side, never its helpers')
main = [user("2026-11-22T10:00:00Z", "start"),
        reply("m1", "2026-11-22T10:00:05Z", False, 3, 47000, 0, 900, workflow=True, model=OPUS),
        reply("m1", "2026-11-22T10:00:05Z", False, 3, 47000, 0, 900, model=OPUS),  # the same message again: once
        user("2026-11-22T10:00:20Z", [{"tool_use_id": "t1", "type": "tool_result", "content": "ok"}]),  # a tool's result: no message
        reply("m2", "2026-11-22T10:01:00Z", False, 2, 3000, 47003, 400, model=OPUS),
        user("2026-11-22T10:02:00Z", "and the tests?"),  # the chat's second message
        reply("m2b", "2026-11-22T10:02:05Z", False, 1, 600, 3000, 150, model=OPUS),
        # resumed with fewer on: Claude Code names the agent the session runs with from here
        {"type": "agent-setting", "agentSetting": "fewer-lean", "sessionId": SID},
        user("2026-11-23T19:00:00Z", "summary", {"isCompactSummary": True}),
        reply("m3", "2026-11-23T19:00:10Z", False, 1, 20000, 26000, 300, model=SONNET),
        reply("m4", "2026-11-23T19:01:00Z", False, 1, 1500, 46001, 200, model=SONNET)]
helper = [reply("h1", "2026-11-22T10:00:30Z", True, 4, 36000, 0, 700, model=HAIKU), reply("h2", "2026-11-22T10:00:40Z", True, 1, 2000, 36004, 300, model=HAIKU)]
flow = [reply("f1", "2026-11-23T19:00:30Z", True, 2, 30000, 0, 500, model=HAIKU)]
# a `fewer helper` the chat ran with fewer (RUNS: session HSID, parent MAIN), which Claude Code saved
# as a session of its own too (2.1.333 saves a `claude -p` that a chat's command starts): fewer's
# run, with the chat's message it ran in, not a chat of its own; its job is no message the person
# sent, and its Haiku (most of the tokens since fewer) is not the chat's model
HELPER = [{"type": "agent-setting", "agentSetting": "fewer-worker", "sessionId": HSID},
          user("2026-11-24T09:39:30Z", "find the retry limit", sid=HSID),
          reply("x1", "2026-11-24T09:39:35Z", False, 1000, 40000, 0, 300, sid=HSID, model=HAIKU),
          reply("x2", "2026-11-24T09:39:50Z", False, 1000, 0, 79000, 200, sid=HSID, model=HAIKU)]
claude = env["FEWER_CLAUDE_DIR"]
folder = os.path.join(claude, "projects", "-made-up-proj")
for rel, ls in ((SID + ".jsonl", main), (SID + "/subagents/agent-a1.jsonl", helper), (SID + "/workflows/r1/agents/agent-f1.jsonl", flow), (HSID + ".jsonl", HELPER)):
    p = os.path.join(folder, rel)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f:
        f.write("".join(jl(o) for o in ls))
with open(os.path.join(folder, SID, "workflows", "r1", "journal.jsonl"), "w") as f:
    f.write(json.dumps({"agent": "f1", "result": "done"}) + "\n")
r = subprocess.run([SEARCH, "sessions", "sync"], cwd=PROJ, env=env, capture_output=True)
ok(r.returncode == 0, "sessions sync: %r" % r.stderr[:300])
subprocess.run([SEARCH, "pack-pending", "--wait"], cwd=PROJ, env=env, capture_output=True)


def sent(o):
    """A message the person sent (these made-up lines: a main-thread user line that is not
    Claude Code's own and not a tool's result)."""
    c = o["message"]["content"]
    if o["type"] != "user" or o.get("isMeta") or o.get("isCompactSummary") or o.get("isSidechain"):
        return False
    return bool(c) if isinstance(c, str) else not any(p.get("type") == "tool_result" for p in c)


def count(sessions, split=None, periods=None, here=False, by_mode=False):
    """Python's own count: [before, after], each {sessions, messages, replies, helpers, tokens,
    starts, compactions, workflows}; `sessions`: each chat's lines (its transcript's, then its
    helpers'). A message: sent(); a reply with no message before it, or on the other side of a
    switch, a message of its own; a message nothing answered is none. Helpers' replies and fewer's
    runs (RUNS, with the chat that started them, up through a run started from a run; none without
    a parent whose own session is a chat) go with the message they ran in (the last one sent at or
    before their time; the first one for one before it), on its side; a run without a parent by
    its own time (`here`: only those in PROJ); a session that is the own session of a run with a
    parent is that run, no chat. `by_mode`: by how each chat ran (from an agent-setting line
    naming fewer's agent on, with fewer: from the time of the first line after it; a chat naming
    none, by when it began, in fewer's `periods`), else each by its own time (from `split` on, or
    in `periods`)."""
    sides = [dict(sessions=0, messages=0, replies=0, helpers=0, tokens=0, starts=[], compactions=0, workflows=0, models=dict()) for _ in range(2)]

    def add_model(t, m, tok):
        # (each of the chat's own replies' tokens by its message.model; "<synthetic>" and none
        # left out; helpers' replies are not the chat's model: not counted)
        if m.get("model") and not m["model"].startswith("<"):
            t["models"][m["model"]] = t["models"].get(m["model"], 0) + tok

    def in_time(ts):
        if periods is not None:
            return any(ts >= f and (u is None or ts < u) for f, u in periods)
        return bool(split) and ts >= split

    def mode_of(sess):
        switches, pending, start = [], None, None
        for o in sess:
            if o["type"] == "agent-setting":
                pending = o["agentSetting"].startswith("fewer-")
                continue
            ts = o.get("timestamp")
            if ts:
                if start is None or ts < start:
                    start = ts
                if pending is not None:
                    switches.append((ts, pending))
                    pending = None
        return sorted(switches), start

    def side_at(mode, ts):
        if not by_mode:
            return 1 if in_time(ts) else 0
        switches, start = mode
        if switches:
            on = False
            for at, lean in switches:
                if at <= ts:
                    on = lean
            return 1 if on else 0
        return 1 if start is not None and in_time(start) else 0

    ids = set(next(o["sessionId"] for o in s if o.get("sessionId")) for s in sessions)
    runs_own = set(x["session"] for x in RUNS if x.get("session") and x.get("parent") and x["parent"] != x["session"])
    sessions = [s for s in sessions if next(o["sessionId"] for o in s if o.get("sessionId")) not in runs_own]
    up = dict((x["session"], x.get("parent", "")) for x in RUNS if x.get("session"))
    by_chat, loose = dict(), []
    for x in RUNS:
        if x.get("session") in ids and x.get("session") not in runs_own:
            continue
        p = x.get("parent", "")
        for _ in range(16):
            if up.get(p) and up[p] != p:
                p = up[p]
            else:
                break
        if p:
            by_chat.setdefault(p, []).append(x)
        else:
            loose.append(x)

    def add_run(t, x):
        t["replies"] += x["turns"]
        t["helpers"] += x["turns"]
        t["tokens"] += x["tokens"]
        t["workflows"] += 1 if x["kind"] == "workflow" else 0

    for sess in sessions:
        sid = next(o["sessionId"] for o in sess if o.get("sessionId"))
        mode = mode_of(sess)
        msgs, seen, started, used = [], set(), False, [False, False]  # msgs: [time, side, tokens, replies]
        for o in sess:
            if o["type"] == "agent-setting" or (o["type"] == "assistant" and o["isSidechain"]):
                continue
            ts = o.get("timestamp", "")
            k = side_at(mode, ts)
            if o["type"] == "user":
                if o.get("isCompactSummary"):
                    sides[k]["compactions"] += 1
                elif sent(o):
                    msgs.append([ts, k, 0, 0])
                continue
            m = o["message"]
            sides[k]["workflows"] += sum(1 for p in m["content"] if p.get("type") == "tool_use" and p.get("name") == "Workflow")
            if m["id"] in seen:
                continue
            seen.add(m["id"])
            if not msgs or msgs[-1][1] != k:
                msgs.append([ts, k, 0, 0])
            u = m["usage"]
            tok = u["input_tokens"] + u["cache_creation_input_tokens"] + u["cache_read_input_tokens"]
            msgs[-1][2] += tok
            msgs[-1][3] += 1
            sides[k]["replies"] += 1
            sides[k]["tokens"] += tok
            add_model(sides[k], m, tok)
            if not started:
                started = True
                sides[k]["starts"].append(tok)
            used[k] = True

        def place(t):
            return max(sum(1 for x in msgs if x[0] <= t) - 1, 0) if msgs else None

        for o in sess:
            if o["type"] != "assistant" or not o["isSidechain"] or o["message"]["id"] in seen:
                continue
            seen.add(o["message"]["id"])
            u = o["message"]["usage"]
            tok = u["input_tokens"] + u["cache_creation_input_tokens"] + u["cache_read_input_tokens"]
            at = place(o["timestamp"])
            k = side_at(mode, o["timestamp"]) if at is None else msgs[at][1]
            if at is not None:
                msgs[at][2] += tok
            sides[k]["replies"] += 1
            sides[k]["helpers"] += 1
            sides[k]["tokens"] += tok
            used[k] = True
        for x in by_chat.get(sid, []):
            at = place(x["time"])
            k = side_at(mode, x["time"]) if at is None else msgs[at][1]
            if at is not None:
                msgs[at][2] += x["tokens"]
            add_run(sides[k], x)
        for x in msgs:
            if x[2] > 0 or x[3] > 0:
                sides[x[1]]["messages"] += 1
                used[x[1]] = True
        for k in (0, 1):
            sides[k]["sessions"] += int(used[k])
    for x in loose:
        # (no parent: by the git root of its folder; these made-up folders are no repositories)
        if here and x["cwd"] != PROJ:
            continue
        add_run(sides[1 if in_time(x["time"]) else 0], x)
    return sides


def table(text):
    """The table's rows: {row name: [cells]}: the lines after its header (the line naming the
    columns), up to the empty line under it."""
    rows = {}
    lines = text.split("\n")
    start = next((i for i, l in enumerate(lines) if l.strip() in ("before fewer      with fewer", "all") or (l.startswith(" ") and "before" in l and "after" in l)), 0) + 1
    for l in lines[start:]:
        if not l.strip():
            break
        m = re.match(r"^(\S.*?)\s{2,}(.*)$", l)
        if m:
            rows.setdefault(m.group(1).strip(), []).append(m.group(2).split())
    return rows


def model_words(mid):
    """A model's name as the card says it: claude-opus-5-5 is Opus 5.5 (a date, a provider's
    version and what comes before "claude-" left out); another name as it is."""
    low = mid.lower()
    k = low.find("claude-")
    if k < 0:
        return mid
    parts = [p for p in re.split("[-@]", low[k + len("claude-"):]) if not (len(p) == 8 and p.isdigit()) and not (p.startswith("v") and p[1:2].isdigit())]
    word = lambda p: p != "" and p.isascii() and p.isalpha()
    names, numbers = [p for p in parts if word(p)], [p for p in parts if not word(p)]
    if len(names) == 1 and numbers and all(len(n) <= 2 and n.isdigit() for n in numbers):
        return names[0][:1].upper() + names[0][1:] + " " + ".".join(numbers)
    return mid


def models_line(sides):
    """The card's line when the two sides' main models differ: each one's share of its side's
    own replies' tokens counted by model, in whole percent rounded down (the names that read the
    same are one; of two alike, the first by name); None when they do not, or a side names none."""
    mains = []
    for s in sides:
        by = dict()
        for m, n in s["models"].items():
            by[model_words(m)] = by.get(model_words(m), 0) + n
        total = sum(by.values())
        if not total:
            return None
        top = max(sorted(by), key=lambda w: by[w])
        mains.append((top, by[top] * 100 // total))
    (b, bp), (a, ap) = mains
    if a == b:
        return None
    return "  your chats' model changed too: %s now (%d%% of their own replies' tokens), %s before (%d%%); some of the difference is the model's, not fewer's" % (a, ap, b, bp)


def g(n):
    return "{:,}".format(n)


def rround(x):
    """Rust's round: halves away from zero."""
    return int(x + 0.5) if x >= 0 else -int(-x + 0.5)


every = main + helper + flow
for args, split, label in ((["tokens", "--here"], "2026-11-23T18:00:00", "split at savers.on"), (["tokens", "--here", "--split", "2026-11-22 10:00:35"], "2026-11-22T10:00:35", "split given"), (["tokens"], "2026-11-23T18:00:00", "everything")):
    r = subprocess.run([SEARCH] + args, cwd=PROJ, env=env, capture_output=True, text=True)
    print(r.stdout)
    ok(r.returncode == 0, "%s: exit %d %r" % (label, r.returncode, r.stderr[:200]))
    given = "--split" in args
    want = count([every, HELPER], split=split if given else None, periods=None if given else [(split, None)], here="--here" in args, by_mode=not given)
    rows = table(r.stdout)
    got = lambda name, k: rows.get(name, [[]])[0][k] if rows.get(name) else None
    for k in (0, 1):
        w = want[k]
        for name, key in (("chats", "sessions"), ("messages", "messages"), ("replies", "replies")):
            ok(got(name, k) == g(w[key]), "%s: %s %s, want %s" % (label, name, got(name, k), w[key]))
        # (no tokens per message: a chat's length moves it more than fewer does)
        ok(got("tokens per message", k) is None, "%s: tokens per message %s, want no such row" % (label, got("tokens per message", k)))
        starts = sorted(w["starts"])
        ok(rows.get("a chat's first reply", [[]])[0][k] == (g(starts[len(starts) // 2]) if starts else "-"), "%s: first reply %r, want %s" % (label, rows.get("a chat's first reply"), starts))
    b, a = want
    ok(b["messages"] >= 1 and a["messages"] >= 1, "%s: a message on each side: %r" % (label, want))
    # the card on top (1.2.7): one chat a side is too few to compare (it takes 10 a side, at the
    # same point in a chat: tokens.rs card_compares_the_same_point_in_a_chat), so no percent; why,
    # the chats, messages and a new chat's start since, and the benchmark's result
    starts = sorted(a["starts"])
    since = "%s, %s%s" % ("1 chat" if a["sessions"] == 1 else g(a["sessions"]) + " chats", "1 message" if a["messages"] == 1 else g(a["messages"]) + " messages",
                          "; a new chat starts at %s tokens" % g(starts[len(starts) // 2]) if starts else "")
    lines = r.stdout.split("\n")
    ok(r.stdout.startswith("fewer: your Claude Code tokens, ") and lines[1].startswith("  too few chats before ") and lines[1].endswith(" to compare yet (%d; it needs 10)" % b["sessions"])
       and lines[2].startswith("  since ") and lines[2].endswith(since) and lines[3] == "  same tasks with and without fewer, on clean machines: 86% fewer (github.com/hazemdawahi/fewer#benchmark)"
       and " tokens per message you send since " not in r.stdout and "UTC" not in r.stdout and "API" not in r.stdout
       and r.stdout.rstrip("\n").endswith("Counted on this computer, from your own Claude Code chats."), "%s: the card: %r" % (label, r.stdout[:600]))
    # the chat ran on Opus before and on Sonnet since (with the split given, Opus's m2 since too):
    # said under the benchmark's line, as Python's count has them; its helpers' Haiku (most of the
    # tokens before the split given) is not the chat's model
    said = models_line(want)
    ok(said is not None and lines[4] == said and lines[5] == "" and "Haiku" not in r.stdout, "%s: the models' line %r, want %r" % (label, lines[4], said))
# the journal is not a transcript: not saved; the helpers' transcripts are pieces of the session
# (and fewer's helper saved as a session of its own is saved as one: the card leaves it out)
runs = [json.loads(l) for d in os.listdir(HOME + "/projects") for l in open(os.path.join(HOME, "projects", d, "runs.jsonl"))]
sessions = [x for x in runs if x.get("kind") == "session"]
ok(len([x for x in sessions if x.get("session") == SID]) == 3 and sorted(x.get("session") for x in sessions) == [SID] * 3 + [HSID], "three pieces of one session: %r" % [(x.get("session"), os.path.basename(x.get("source", ""))) for x in sessions])
ok(not any("journal" in x.get("source", "") for x in sessions), "the journal is not saved")
# no saved session in another folder: the report says so
os.makedirs(WORK + "/empty")
r = subprocess.run([SEARCH, "tokens", "--here"], cwd=WORK + "/empty", env=dict(env, FEWER_PROJECT=WORK + "/empty"), capture_output=True, text=True)
ok(r.returncode == 0 and "no saved Claude Code chat" in r.stdout, "an empty project: %r" % r.stdout[-200:])
r = subprocess.run([SEARCH, "tokens", "--split", "yesterday"], cwd=PROJ, env=env, capture_output=True, text=True)
ok(r.returncode == 2 and "--split takes a UTC time" in r.stderr, "a bad --split is a usage error")

# the counts kept in the store (tokens-chats.jsonl from Claude Code's files, 1.2.7; tokens-cache.jsonl
# from the store's pieces): the card again is the same; after a chat's new lines, fewer's periods
# changed or a broken file, the same as counting everything from nothing; --split keeps nothing
CHATS = HOME + "/tokens-chats.jsonl"
KEPT = HOME + "/tokens-cache.jsonl"
BEFORE = HOME + "/tokens-before.jsonl"


def card_now(args=("tokens",)):
    r = subprocess.run([SEARCH] + list(args), cwd=PROJ, env=env, capture_output=True, text=True)
    return r.returncode, r.stdout


def from_nothing(args=("tokens",)):
    for p in (CHATS, KEPT):
        if os.path.exists(p):
            os.remove(p)
    return card_now(args)


ok(os.path.exists(CHATS), "each chat's counts are kept in the store")
with open(BEFORE, "w") as f:
    f.write('{"v":1,"until":"2026-11-23T18:00:00"}\n')
first = card_now()
ok(not os.path.exists(BEFORE), "1.2.6's counts of the chats from before fewer are deleted")
ok(first[0] == 0 and first == card_now() and first == from_nothing(), "the card from the counts kept is the card counted from nothing: %r" % (first,))
# (nothing new since: no chat counted again, the kept counts not written again)
was = os.stat(CHATS)
ok(card_now() == first and (os.stat(CHATS).st_ino, os.stat(CHATS).st_mtime_ns) == (was.st_ino, was.st_mtime_ns), "nothing new: the kept counts are not written again")
# counts kept by a fewer from before the card named models (no "bm" and "am"): a chat whose files
# are there is counted again, so the card still names them
kept_lines = open(CHATS).read().splitlines()
with open(CHATS, "w") as f:
    for i, l in enumerate(kept_lines):
        o = json.loads(l)
        if i:
            o.pop("bm", None)
            o.pop("am", None)
        f.write(json.dumps(o, separators=(",", ":")) + "\n")
ok(card_now() == first and all("bm" in json.loads(l) and "am" in json.loads(l) for l in open(CHATS).read().splitlines()[1:]), "counts kept without models: counted again, the same card: %r" % open(CHATS).read()[:400])
with open(os.path.join(folder, SID + ".jsonl"), "a") as f:
    f.write(jl(reply("m5", "2026-11-24T10:00:00Z", False, 2, 1000, 47000, 100, model=SONNET)))
subprocess.run([SEARCH, "sessions", "sync"], cwd=PROJ, env=env, capture_output=True)
subprocess.run([SEARCH, "pack-pending", "--wait"], cwd=PROJ, env=env, capture_output=True)
again = card_now()
ok(again[0] == 0 and again != first and again == from_nothing(), "a chat with new lines is counted again: %r" % (again,))
with open(HOME + "/config", "a") as f:
    f.write("savers.off = 2026-11-24T09:59:00\n")
off = card_now()
ok(off[0] == 0 and off != again and off == from_nothing(), "fewer's periods changed: all counted again: %r" % (off,))
with open(CHATS, "w") as f:
    f.write("not json\n")
ok(card_now() == off, "a broken file of kept counts: all counted again")
os.remove(CHATS)
r = subprocess.run([SEARCH, "tokens", "--split", "2026-11-22"], cwd=PROJ, env=env, capture_output=True, text=True)
ok(r.returncode == 0 and not os.path.exists(CHATS), "--split counts in full and keeps nothing: %r" % r.stdout[-200:])
ok(card_now() == off and os.path.exists(CHATS), "the counts are kept again")
# a chat Claude Code deleted: counted from what was kept; with nothing kept, from fewer's saved
# copy of it (the store's pieces)
away = WORK + "/away-proj"
os.rename(folder, away)
ok(card_now() == off, "a chat Claude Code deleted: from its kept counts")
for p in (CHATS, KEPT):
    if os.path.exists(p):
        os.remove(p)
gone = card_now()
ok(gone == off and os.path.exists(KEPT), "a chat Claude Code deleted, nothing kept: from fewer's saved copy, the same: %r %r" % (gone[1][:700], off[1][:700]))
os.rename(away, folder)
ok(card_now() == off, "back on disk: counted from Claude Code's own files again")

# a chat whose saved copy fewer was told to forget (memory forget, or an uninstall that deleted
# what fewer saved, then an install again): still counted, from Claude Code's own file, once
SID2 = "7a0e5c11-0000-4000-8000-0000000070c4"
old = [user("2026-11-21T09:00:00Z", "start", sid=SID2), reply("o1", "2026-11-21T09:00:05Z", False, 2, 30000, 0, 100, sid=SID2, model=OPUS), reply("o2", "2026-11-21T09:01:00Z", False, 1, 1000, 30002, 50, sid=SID2, model=OPUS)]
with open(os.path.join(folder, SID2 + ".jsonl"), "w") as f:
    f.write("".join(jl(o) for o in old))


def before_column(out):
    rows = table(out)
    return [int(rows[n][0][0].replace(",", "")) for n in ("chats", "messages", "replies")]


held = card_now()  # (the card saves the new chat first)
ok(held[0] == 0 and before_column(held[1]) == [a + b for a, b in zip(before_column(off[1]), [1, 1, 2])], "a new chat from before fewer: counted once: %r" % (held[1][:900],))
r = subprocess.run([SEARCH, "memory", "forget", "--session", SID2, "--yes"], cwd=PROJ, env=env, capture_output=True, text=True)
ok(r.returncode == 0, "memory forget --session: %r" % (r.stdout[-300:] + r.stderr[-300:]))
ok(card_now() == held, "its saved copy forgotten: still counted, from Claude Code's own file")
os.remove(CHATS)
ok(card_now() == held, "counted again from Claude Code's own files: the same")

# one chat with half or more of the tokens with fewer (1.3): the card says its share, as Python's
# own count has it, and why that chat never moved to a fresh one when its own counts say it for
# sure (its main thread ran a command in the background, then went on for 100 replies or more of
# 200K tokens or more each) and Fewer's fresh chats are on (fewer on, its plugin in Claude Code,
# `autoclear` not off); else its share alone, then the card's advice. Numbers only: the kept
# counts hold two a side beside the others ("bh", "ah": the replies after that call, and their
# tokens). Counts kept before 1.3 (neither) still load: only a chat that can have been held back
# that long is counted again, while Claude Code has its files; with --split, a time of the
# person's own, there is no such line, nor in the line above the prompt
SID3, SID4 = "7a0e5c11-0000-4000-8000-0000000070c6", "7a0e5c11-0000-4000-8000-0000000070c7"
ON = "dna = off\nsessions = on\nsavers.on = 2026-11-23T18:00:00\n"
WHY = ": it never moved to a fresh chat because it had started work in the background; from Fewer 1.3 such a chat moves once that work has ended"
LONGEST = "  your longest chats re-read about 400K tokens every reply: a new chat for each new task saves the most"


def long_chat(sid, tag, n, each, call_at=0):
    """A made-up chat with fewer: a message, then `n` main-thread replies of `each` tokens; reply
    number `call_at` runs a command in the background."""
    out = [user("2026-11-25T08:00:00Z", "run them all", sid=sid)]
    for k in range(1, n + 1):
        o = reply("%s%d" % (tag, k), "2026-11-25T08:%02d:%02dZ" % (k // 60, k % 60), False, 0, 0, each, 1, sid=sid)
        if k == call_at:
            o["message"]["content"].append({"type": "tool_use", "id": "bg" + tag, "name": "Bash", "input": {"command": "cargo test --workspace", "run_in_background": True}})
        out.append(o)
    return out


def tokens_of(o):
    u = o["message"]["usage"]
    return u["input_tokens"] + u["cache_creation_input_tokens"] + u["cache_read_input_tokens"]


def held_of(sess):
    """Python's own count of what a chat's main thread re-read after it first started work in the
    background (a Bash call with run_in_background true, or a Monitor): its replies after that
    one, each once by its message id, and their tokens."""
    began, seen, n, tok = False, set(), 0, 0
    for o in sess:
        if o["type"] != "assistant" or o["isSidechain"]:
            continue
        m = o["message"]
        if m["id"] not in seen:
            seen.add(m["id"])
            if began:
                n, tok = n + 1, tok + tokens_of(o)
        began = began or any(p.get("type") == "tool_use" and (p.get("name") == "Monitor" or (p.get("name") == "Bash" and p.get("input", {}).get("run_in_background") is True)) for p in m["content"])
    return [n, tok]


def one_chat(out):
    """The card's line about one chat, and the line under it."""
    ls = out.split("\n")
    at = next((i for i, l in enumerate(ls) if l.startswith("  one chat is ")), None)
    return (None, None) if at is None else (ls[at], ls[at + 1])


def kept_chats():
    return dict((json.loads(l)["k"], json.loads(l)) for l in open(CHATS).read().splitlines()[1:])


def before_1_3():
    """The kept counts as a fewer from before 1.3 wrote them: no "bh" and "ah"."""
    ls = open(CHATS).read().splitlines()
    with open(CHATS, "w") as f:
        for l in ls:
            o = json.loads(l)
            o.pop("bh", None)
            o.pop("ah", None)
            f.write(json.dumps(o, separators=(",", ":")) + "\n")


# (a long chat of 52M tokens, 120 replies of 400K after its command in the background, and one of
# 2M; fewer on again)
big, other = long_chat(SID3, "b", 130, 400000, call_at=10), long_chat(SID4, "c", 5, 400000)
for sid, ls in ((SID3, big), (SID4, other)):
    with open(os.path.join(folder, sid + ".jsonl"), "w") as f:
        f.write("".join(jl(o) for o in ls))
with open(HOME + "/config", "w") as f:
    f.write(ON)
now = [every + [reply("m5", "2026-11-24T10:00:00Z", False, 2, 1000, 47000, 100, model=SONNET)], HELPER, old, big, other]


def share(here=False):
    """The long chat's share of the tokens with fewer, in whole percent, rounded down."""
    return sum(tokens_of(o) for o in big if o["type"] == "assistant") * 100 // count(now, periods=[("2026-11-23T18:00:00", None)], here=here, by_mode=True)[1]["tokens"]


plugins = os.path.join(claude, "plugins", "installed_plugins.json")
said = "  one chat is %d%% of your tokens with fewer" % share()
alone = card_now()
ok(not os.path.exists(plugins) and alone[0] == 0 and one_chat(alone[1]) == (said, LONGEST) and WHY not in alone[1] and 50 <= share() < 100,
   "one chat with most of the tokens, without Fewer's plugin: its share alone (%s), then the card's advice: %r" % (said, alone[1][:900]))
os.makedirs(os.path.dirname(plugins), exist_ok=True)
with open(plugins, "w") as f:
    json.dump({"version": 2, "plugins": {"fewer@fewer": [{"scope": "user"}]}}, f)
why = card_now()
print(why[1])
ok(why[0] == 0 and one_chat(why[1]) == (said + WHY, LONGEST) and why[1].replace(WHY, "") == alone[1], "with Fewer's fresh chats on: why it never moved: %r" % (why[1][:900],))
ok(card_now() == why and from_nothing() == why, "the same chats give the same card, from the kept counts and from nothing")
kept = kept_chats()
ok(kept[SID3].get("ah") == held_of(big) == [120, 120 * 400000] and kept[SID3].get("bh") == [0, 0] and kept[SID4].get("ah") == [0, 0],
   "what the long chat re-read after its command in the background is kept, each side's: %r" % ((kept[SID3].get("bh"), kept[SID3].get("ah")),))
ok(all(w not in open(p).read() for p in (CHATS, HOME + "/line.json") for w in ("cargo test", "run them all")) and "one chat" not in open(HOME + "/line.json").read(),
   "numbers only in the kept counts, and nothing of it in the line above the prompt")
# counts kept before 1.3: they load as they are, and only the long chat is counted again
before_1_3()
ok(card_now() == why, "counts kept before 1.3: the same card")
again = kept_chats()
ok(sorted(again) == sorted(kept) and again[SID3] == kept[SID3] and all("bh" not in o and "ah" not in o and dict(kept[k], bh=0, ah=0) == dict(o, bh=0, ah=0) for k, o in again.items() if k != SID3),
   "counts kept before 1.3: only the chat that can have been held back is counted again: %r" % sorted((k, sorted(o)) for k, o in again.items()))
# (Claude Code's files gone: the counts kept before 1.3 hold, with no why; back: counted again)
before_1_3()
os.rename(folder, away)
ok(card_now() == alone, "counts kept before 1.3 of a chat Claude Code deleted: they hold, its share alone")
os.rename(away, folder)
ok(card_now() == why, "its files back: counted again, why it never moved")
# fresh chats turned off: no chat moves, so no why; on again
with open(HOME + "/config", "a") as f:
    f.write("autoclear = off  # for now\n")
ok(card_now() == alone, "autoclear = off: the share alone")
with open(HOME + "/config", "w") as f:
    f.write(ON)
ok(card_now() == why, "autoclear on again: why again")
# this project alone; a time of the person's own to split at
here = card_now(("tokens", "--here"))
ok(here[0] == 0 and one_chat(here[1]) == ("  one chat is %d%% of your tokens with fewer" % share(True) + WHY, LONGEST), "--here: the share of this project's tokens: %r" % (here[1][:900],))
split = card_now(("tokens", "--split", "2026-11-23T18:00"))
ok(split[0] == 0 and "one chat" not in split[1] and LONGEST in split[1], "--split: no line about one chat: %r" % (split[1][:900],))

# the totals alone (/fewer-memory): no project's lines
r = subprocess.run([SEARCH, "memory", "--total"], cwd=PROJ, env=env, capture_output=True, text=True)
ok(r.returncode == 0 and r.stdout.startswith("fewer's memory, in ") and " outputs, files and chats, from " in r.stdout and "no size limit: nothing is deleted on its own" in r.stdout and "  1. " not in r.stdout, "memory --total: %r" % r.stdout[-400:])
r = subprocess.run([SEARCH, "memory", "clear", "--yes"], cwd=PROJ, env=env, capture_output=True, text=True)
ok(r.returncode == 0, "memory clear: %r" % r.stdout[-300:])
ok(not os.path.exists(KEPT) and not os.path.exists(CHATS), "memory clear deletes the kept counts too")
print("FAILED: %d" % len(fails) if fails else "ALL PASSED")
sys.exit(1 if fails else 0)
