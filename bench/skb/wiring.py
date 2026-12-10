"""The wiring check of the SkillsBench test, free: one task's trial on the Fewer side exactly as the
paid steps run it (run.sh fewer TASK: Harbor, the task's own container, Claude Code 2.1.332 as
Harbor installs and starts it, Fewer installed by install-fewer.sh from FEWER_BIN and this
checkout's plugin), with a made-up API on this machine in place of Anthropic's: no login, no real
model, nothing spent. It shows
  1. that Fewer's start reaches the model's first request (the lean agent's rules close its system
     prompt, the SessionStart hook's context is in its messages),
  2. that the plugin loads and runs in the container (its hook's work in a helper's job, its log),
  3. that the trial's JSON line (record.json, collect.py) holds every value stats.py reads,
  4. that a helper's tokens are counted: the made-up model has the main chat start one helper, and
     the record's tokens are exactly the made-up replies' usage, the helper's in, and Claude Code's
     own dollar total holds the helper's,
  5. that the task's skills reach the Fewer side as the plain side gets them (run.sh with the
     skills on): each is in the main chat's first request's skill list with its description; the
     record says skills on, names them, counts them listed and holds the Fewer side's skills check;
     and `fewer skill NAME`, which the made-up model calls in the main chat after the helper, finds
     the task's first skill in Claude Code's folder in the container (and the record counts it).
  6. with SKB_WIRING_ARM=NAME (an arm of bench/skb/arms/), the trial is that arm's (run.sh
     fewer+NAME with SKB_ARMS=NAME): the container's Fewer config, as the trial kept it
     (agent/fewer/config), holds each of the arm's lines once, and the record says the arm, its
     lines and its check's good verdict.
It also prints what Fewer's start says about skills (its rules and its SessionStart context).
    FEWER_BIN=DIR [SKB_WIRING_ARM=NAME] python3 bench/skb/wiring.py [TASK]
TASK: a task of tasks.txt (citation-check unless given; the task's own tests then score the
made-up model's empty work 0). Needs what run.sh needs; SKB_WIRING_HOST: the address the task's
container reaches this machine at (this machine's own outward address unless given). Its results
in run.sh's out folder: wiring.txt (the verdicts) and wiring/ (each request the made-up API got).
Exit 0 when every check holds."""

import http.server
import json
import os
import re
import socket
import subprocess
import sys
import threading

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import collect  # noqa: E402
import plan  # noqa: E402
import stats  # noqa: E402

TASK = sys.argv[1] if len(sys.argv) > 1 else "citation-check"
# the arm the trial runs with (none unless given): its side fewer+NAME
WIRING_ARM = os.environ.get("SKB_WIRING_ARM", "")
SIDE = "fewer+" + WIRING_ARM if WIRING_ARM else "fewer"
WORK = os.environ.get("WORK") or os.path.join(os.environ.get("RUNNER_TEMP") or "/tmp", "skb")
OUT = os.path.join(WORK, "out")
JOB = "SKBWIRING-JOB say ok."
LEAN = "<!-- fewer's lean mode: written by fewer install; uninstall removes it -->"
START_HOOK = "SessionStart hook additional context: "
RECIPE = "fewer's recipe for fewer steps"
# Claude Code's skill list in a request (a system reminder of the first user message)
LISTING = "The following skills are available for use with the Skill tool:"
AGENT_CALL = "toolu_01SkbWiringMainAgentCall0001"
SKILL_CALL = "toolu_01SkbWiringFewerSkillCall01"
ASKED = []
# (the made-up usage of each reply, by whose request it answers: a helper's much bigger than the
# main chat's, so a total with or without it tells; any other request (none expected) costs 0)
USE = dict(
    main=dict(input_tokens=110, cache_creation_input_tokens=1200, cache_read_input_tokens=1300, output_tokens=14),
    helper=dict(input_tokens=2100, cache_creation_input_tokens=22000, cache_read_input_tokens=23000, output_tokens=240),
    other=dict(input_tokens=0, cache_creation_input_tokens=0, cache_read_input_tokens=0, output_tokens=0),
)
KINDS = dict(input="input_tokens", cache_write="cache_creation_input_tokens", cache_read="cache_read_input_tokens", output="output_tokens")
# (Claude Sonnet 5, dollars per million tokens: the price page's, as JETBRAINS_TEST.md has them)
PRICE = dict(input_tokens=2.0, cache_creation_input_tokens=2.5, cache_read_input_tokens=0.2, output_tokens=10.0)
LOCK = threading.Lock()
REQS = []
SENT = dict(main=[], helper=[], other=[])
STARTED = []


def task_skills():
    """The task's skills as run.sh gives them (the fetched task's environment/skills/: each folder
    that holds a SKILL.md, by name)."""
    d = os.path.join(WORK, "skillsbench", "tasks", TASK, "environment", "skills")
    return sorted(n for n in os.listdir(d) if os.path.isfile(os.path.join(d, n, "SKILL.md"))) if os.path.isdir(d) else []


def results(msgs, call):
    """The tool_result blocks that answer the tool call CALL, in any of the messages (Claude Code
    may send a message of its own after the one that carries them)."""
    return [b for m in msgs if isinstance(m, dict) and isinstance(m.get("content"), list)
            for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result" and b.get("tool_use_id") == call]


def answers(msgs, call):
    """Whether the messages answer the tool call CALL (its tool_result)."""
    return bool(results(msgs, call))


def reply_to(req):
    """Whose request it is and the made-up model's reply: the main chat's first request starts one
    helper (Claude Code's own Agent tool, the job JOB); the helper's result is answered with a Bash
    call of `fewer skill` on the task's first skill; the rest are answered "ok"."""
    msgs = req.get("messages") or []
    said = json.dumps(msgs)
    names = [t.get("name") for t in req.get("tools") or []]
    if msgs and JOB in json.dumps(msgs[0]):
        return "helper", dict(type="text", text="ok"), "end_turn"
    if "Agent" in names and not STARTED and "tool_result" not in said:
        STARTED.append(1)
        return "main", dict(type="tool_use", id=AGENT_CALL, name="Agent", input=dict(description="say ok", prompt=JOB, subagent_type="general-purpose")), "tool_use"
    if "Agent" in names and not ASKED and answers(msgs, AGENT_CALL) and task_skills():
        ASKED.append(1)
        command = 'fewer skill %s "what the task asks"' % task_skills()[0]
        return "main", dict(type="tool_use", id=SKILL_CALL, name="Bash", input=dict(command=command, description="the task's skill")), "tool_use"
    return ("main" if "Agent" in names else "other"), dict(type="text", text="ok"), "end_turn"


def sse(mid, model, block, stop, usage):
    tool = block["type"] == "tool_use"
    ev = [
        ("message_start", dict(type="message_start", message=dict(id=mid, type="message", role="assistant", model=model, content=[], stop_reason=None, stop_sequence=None, usage=dict(usage, output_tokens=1)))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(block, input=dict()) if tool else dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="input_json_delta", partial_json=json.dumps(block["input"])) if tool else dict(type="text_delta", text=block["text"]))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason=stop, stop_sequence=None), usage=usage)),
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
        body = self.rfile.read(int(self.headers.get("content-length") or 0)).decode("utf-8", "replace")
        path = self.path.split("?")[0]
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        if path.endswith("/count_tokens"):
            return self.answer(200, "application/json", b'{"input_tokens": 1}')
        with LOCK:
            who, block, stop = reply_to(req)
            mid = "msg_skbwiring_%04d" % len(REQS)
            SENT[who].append(USE[who])
            REQS.append(dict(who=who, path=path, body=req))
            os.makedirs(os.path.join(OUT, "wiring"), exist_ok=True)
            with open(os.path.join(OUT, "wiring", "%02d-%s.json" % (len(REQS), who)), "w", encoding="utf-8") as f:
                json.dump(REQS[-1], f, indent=1)
        model = req.get("model", "m")
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(mid, model, block, stop, USE[who]))
        msg = dict(id=mid, type="message", role="assistant", model=model, content=[block], stop_reason=stop, stop_sequence=None, usage=USE[who])
        self.answer(200, "application/json", json.dumps(msg).encode())


def outward():
    """This machine's own address toward the world (no packet is sent)."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.connect(("192.0.2.1", 9))
        return s.getsockname()[0]
    finally:
        s.close()


def text(x):
    if isinstance(x, str):
        return x
    if isinstance(x, list):
        return "\n".join(text(b) for b in x)
    if isinstance(x, dict):
        return text(x.get("text") or x.get("content") or "")
    return ""


def listing(t):
    """The skills of the first skill list in a request's text: name -> description."""
    at = t.find(LISTING)
    if at < 0:
        return dict()
    block = t[at + len(LISTING):]
    block = block[: block.find("</system-reminder>")] if "</system-reminder>" in block else block
    out = dict()
    for line in block.splitlines():
        if line.startswith("- "):
            name, _, about = line[2:].partition(":")
            out[name.strip()] = about.strip()
    return out


def about_skills(t, most=4):
    """What a text says about skills: up to MOST pieces around the word, on one line each."""
    out, end = [], -1
    for m in re.finditer(r"(?i)skill", t):
        if m.start() < end:
            continue
        a, end = max(0, m.start() - 160), m.end() + 160
        out.append(" ".join(t[a:end].split()))
        if len(out) == most:
            break
    return out


def result_of(msgs, call):
    """The text of the tool_result that answers CALL, or None."""
    found = results(msgs, call)
    return "\n".join(text(b) for b in found) if found else None


def arm_lines_kept():
    """The arm's lines and how many times each is in the container's Fewer config as the trial
    kept it (agent/fewer/config of the one trial under the out folder's jobs/)."""
    want = plan.arm_lines(WIRING_ARM)
    found = collect.trials(os.path.join(OUT, "jobs"))
    try:
        with open(os.path.join(found[0][0], "agent", "fewer", "config"), encoding="utf-8") as f:
            config = f.read().split("\n")
    except (IndexError, OSError):
        config = None
    return want, [config.count(line) if config is not None else None for line in want]


def main():
    if WIRING_ARM:
        try:
            plan.arm_lines(WIRING_ARM)
        except ValueError as e:
            sys.exit("SKB_WIRING_ARM: %s" % e)
    srv = http.server.ThreadingHTTPServer(("0.0.0.0", 0), Api)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    host = os.environ.get("SKB_WIRING_HOST") or outward()
    env = dict(os.environ, ANTHROPIC_API_KEY="sk-ant-api03-skb-wiring-not-a-key", ANTHROPIC_BASE_URL="http://%s:%d" % (host, srv.server_address[1]), SKB_STEP="ten", SKB_SKILLS="on", WORK=WORK, SKB_ARMS=WIRING_ARM)
    env.pop("CLAUDE_CODE_OAUTH_TOKEN", None)
    code = subprocess.run(["bash", os.path.join(HERE, "run.sh"), SIDE, TASK, "1"], env=env).returncode
    srv.shutdown()
    lines, bad = ["run.sh %s %s: exit %d; the made-up API at %s got %d requests (%s)" % (SIDE, TASK, code, env["ANTHROPIC_BASE_URL"], len(REQS), ", ".join("%s %d" % (k, len(v)) for k, v in SENT.items()))], []

    def ok(cond, what):
        lines.append(("ok   " if cond else "FAIL ") + what)
        if not cond:
            bad.append(what)

    try:
        rec = json.load(open(os.path.join(OUT, "record.json"), encoding="utf-8"))
    except (OSError, ValueError):
        rec = dict()
    first = next((r["body"] for r in REQS if r["who"] == "main"), dict())
    system = first.get("system") if isinstance(first.get("system"), list) else [dict(text=first.get("system") or "")]
    ok(bool(system) and text(system[-1]).startswith(LEAN), "1. the main chat's first request: the lean agent's rules close its system prompt")
    ok(START_HOOK in text(first.get("messages")),"1. the main chat's first request: Fewer's SessionStart context is in its messages")
    helper = next((r["body"] for r in REQS if r["who"] == "helper"), dict())
    ok(bool(helper), "2. the made-up model's helper ran (Claude Code's Agent tool in the container)")
    ok(RECIPE in text(helper.get("messages")), "2. Fewer's hook ran in the container: its recipe is in the helper's job")
    ok(rec.get("fewer_installed") and bool(rec.get("fewer_version")), "2. the record: Fewer installed (%r, %r), its log kept: %r" % (rec.get("fewer_installed"), rec.get("fewer_version"), rec.get("fewer_plugin_log")))
    ok(rec.get("claude_code_seen") == "2.1.332", "2. Claude Code's version in the trial: %r" % rec.get("claude_code_seen"))
    need = ["task", "side", "run", "score"] + [k for k, _ in stats.MEASURES]
    missing = [k for k in need if stats.value(rec, k) is None and k not in ("task", "side", "run")] + [k for k in ("task", "side", "run") if rec.get(k) is None]
    ok(not missing and rec.get("clean") is True, "3. the record holds what stats.py reads (missing: %r; clean %r, why %r)" % (missing, rec.get("clean"), rec.get("why")))
    want = dict((k, sum(u[v] for u in SENT["main"] + SENT["helper"])) for k, v in KINDS.items())
    got = rec.get("tokens") or dict()
    ok(got == want and rec.get("helpers", 0) >= 1, "4. the record's tokens are the main chat's and the helper's, each once: %r, made up %r; helper chat files %r" % (got, want, rec.get("helpers")))
    price = lambda us: sum(u[k] * p for u in us for k, p in PRICE.items()) / 1e6  # noqa: E731
    main_only, both = price(SENT["main"]), price(SENT["main"] + SENT["helper"])
    d = rec.get("dollars")
    ok(isinstance(d, (int, float)) and abs(d - both) < abs(d - main_only), "4. Claude Code's own dollar total holds the helper's: $%s; at Sonnet 5's prices the main chat alone $%.6f, with the helper $%.6f" % (d, main_only, both))
    skills = task_skills()
    listed = listing(text(first.get("messages")))
    ok(bool(skills) and all(listed.get(n) for n in skills), "5. the task's skills (%s) are in the main chat's first request's skill list, each with its description (%d listed there: %s)" % (
        ", ".join(skills) or "none found", len(listed), ", ".join(sorted(listed))))
    ok(rec.get("skills") == "on" and rec.get("skills_given") == skills and rec.get("skills_listed") == len(skills) and str(rec.get("skills_check") or "").startswith("ok "),
       "5. the record: skills %r, given %r, listed %r; the Fewer side's skills check: %r" % (rec.get("skills"), rec.get("skills_given"), rec.get("skills_listed"), rec.get("skills_check")))
    found = next((r for r in (result_of(q["body"].get("messages") or [], SKILL_CALL) for q in REQS if q["who"] == "main") if r is not None), None)
    name = skills[0] if skills else "-"
    ok(found is not None and ("skill %s: " % name) in found and ("/skills/%s/SKILL.md" % name) in found,
       "5. `fewer skill %s` in the container finds the task's skill in Claude Code's folder: %r" % (name, (found or "no result").strip().splitlines()[0][:300] if (found or "").strip() else found))
    ok(rec.get("fewer_skill_calls") == 1 and rec.get("skill_calls") == 0, "5. the record counts that call: `fewer skill` %r, the Skill tool %r" % (rec.get("fewer_skill_calls"), rec.get("skill_calls")))
    if WIRING_ARM:
        want, times = arm_lines_kept()
        ok(bool(want) and times == [1] * len(want), "6. the container's Fewer config (agent/fewer/config) holds each of the arm %s's lines once: %s" % (
            WIRING_ARM, "; ".join("%r %s times" % (x, n) for x, n in zip(want, times))))
        ok(rec.get("side") == SIDE and rec.get("arm") == WIRING_ARM and rec.get("arms") == WIRING_ARM and rec.get("arm_lines") == want and str(rec.get("arm_check") or "").startswith("ok "),
           "6. the record says the arm: side %r, arm %r, arms %r, lines %r; its check: %r" % (rec.get("side"), rec.get("arm"), rec.get("arms"), rec.get("arm_lines"), rec.get("arm_check")))
    said = text(first.get("messages"))
    at = said.find(START_HOOK)
    context = said[at: said.find("</system-reminder>", at) if "</system-reminder>" in said[at:] else len(said)] if at >= 0 else ""
    lines.append("info Fewer's start about skills, its rules: %s" % (" | ".join(about_skills(text(system[-1]) if system else "")) or "nothing"))
    lines.append("info Fewer's start about skills, its SessionStart context: %s" % (" | ".join(about_skills(context)) or "nothing"))
    h = rec.get("harbor") or dict()
    lines.append("info Harbor's own count: input %r, cache %r, output %r, dollars %r (%r); differs from the record's: %r; project folders %r" % (h.get("n_input"), h.get("n_cache"), h.get("n_output"), h.get("dollars"), h.get("cost_source"), rec.get("tokens_differ"), rec.get("project_folders")))
    report = "\n".join(lines) + "\n"
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "wiring.txt"), "w", encoding="utf-8") as f:
        f.write(report)
    print(report, end="")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
