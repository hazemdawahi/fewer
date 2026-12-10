"""ondemand_check.py SEARCH WORK: fewer's features on demand and its switch, on made-up
skills and a claude stub; every process with a made-up HOME and agents' folders (safe_env.py):
- `skill NAME`: the user's, the project's and a plugin's skills, by name; one not found sends
  Claude to Claude Code's Skill tool; one for a job whole whatever its size; with
  `safe_skills = part` a long one (over 12,000 bytes) in part, its workflow, rules and pointers
  to its files kept and each piece left out named, a shorter one whole; with
  `safe_skills = off` cut as before (past 6,000 bytes);
- `helper` and `workflow` with a claude stub answering in Claude Code's JSON: the answer printed,
  two jobs at once (in about the time of one), a failed helper (exit 1), the tokens logged in
  helpers.jsonl, FEWER_HELPER_SETTINGS passed as --settings, a helper as fewer's worker only when
  the worker's file is there (Claude Code's folder, or the project's .claude/agents from a
  subfolder), a workflow refused without its agent's file, else its own agent with its
  Workflow tool turned on and allowed; outside development with no claude set or on PATH, a
  helper runs the claude of a made-up VS Code extension, as install finds it;
- the model each one is given (--model), from a made-up chat's transcript (the reply whose call
  has no result yet: Sonnet, while settings.json says opus): `helper`, `workflow`, `look` and
  `web` run on the chat's model; CLAUDE_CODE_SUBAGENT_MODEL comes first for all but a workflow's
  session ("inherit" names none); with no transcript, `helper` and `workflow` get no --model, and
  `look` and `web` settings.json's model, or none when ANTHROPIC_MODEL is set (`web` keeps it in
  its helper's clean environment), and the reply's found at once with a big row after it;
  read-ahead's `web` (FEWER_AHEAD) takes the newest reply's model without waiting for a call;
- `on` and `off` through a made-up Claude Code folder: off leaves the settings as they were, and
  says that chats begun with Fewer keep its rules when reopened;
  on and off, again and again, keep a copy of each different file the settings passed through,
  none twice (a dry run none); the lean rules name no add-on command (Claude uses the add-ons
  through Claude Code itself);
- `mcp` with anything after it: add-ons are not in this version, said so.
"""
import importlib.util, json, os, shutil, stat, subprocess, sys, time

if len(sys.argv) != 3:
    raise SystemExit(__doc__)
SEARCH, WORK = (os.path.abspath(a) for a in sys.argv[1:3])
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


def flat(text):
    """The text with its wrapped lines joined: each line end, and the spaces around it, one space."""
    return " ".join(l.strip() for l in text.split("\n") if l.strip())


# what `fewer off` says once fewer is out: a chat begun with Fewer keeps Fewer's rules when it is
# reopened (Claude Code keeps the setup a chat began with: oldchat_check.py)
OFF_SAID = "✓ Fewer is off. To turn it on: fewer on\n  Chats begun with Fewer keep Fewer's rules when reopened: start new chats to work without it.\n"


def put(path, text, mode=0o644):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)
    os.chmod(path, mode)



store = WORK + "/store"
put(store + "/config", "dna = off\nsessions = off\n")
os.makedirs(WORK + "/state", exist_ok=True)
proj = WORK + "/proj"
sub = proj + "/sub"
os.makedirs(sub)
subprocess.run(["git", "init", "-q", proj], check=True, env=safe.env())
claude_dir = os.environ["FEWER_CLAUDE_DIR"]
# (a setting of the developer's own, kept through on and off)
put(claude_dir + "/settings.json", json.dumps({"enabledMcpjsonServers": ["approved"]}))
env = safe.env(FEWER_HOME=store)


def run(args, cwd=sub, stdin=None, e=None, timeout=60):
    r = subprocess.run([SEARCH, *args], cwd=cwd, env=e or env, input=stdin, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout, r.stderr


def kept():
    """The copies of settings.json that fewer kept in the made-up Claude Code folder: name, bytes."""
    return dict((n, open(os.path.join(claude_dir, n), "rb").read()) for n in os.listdir(claude_dir) if n.startswith("settings.json.before-fewer-"))


# ---------------------------------------------------------------------------- add-ons: Claude Code's own
for args in (["mcp", "list"], ["mcp", "call", "x", "y"], ["mcp", "ask", "x", "q"], ["mcp", "login", "x"]):
    code, out, err = run(args)
    # (no add-on commands: Claude uses the add-ons through Claude Code itself)
    ok(code == 2 and out == "" and "fewer has no commands for add-ons: with fewer on Claude uses your add-ons (MCP servers)" in err and "fewer off" not in err, "%s: said there are none: %d %r" % (args, code, err))

# ---------------------------------------------------------------------------- skills
put(claude_dir + "/skills/gstack/verify/SKILL.md", "---\nname: verify\ndescription: checks\n---\nRun the checks until green.\n")
put(claude_dir + "/plugins/cache/mkt/anthropic-skills/1.0/skills/docx/SKILL.md", "---\nname: docx\n---\nWord files.\n")
put(proj + "/.claude/skills/deploy/SKILL.md", "---\nname: deploy\n---\nShip it.\n")
code, out, err = run(["skill", "verify"])
ok(code == 0 and out == "skill verify: %s/skills/gstack/verify/SKILL.md (its other files are in that folder)\n---\nname: verify\ndescription: checks\n---\nRun the checks until green.\n" % claude_dir, "skill verify: %r %r" % (out, err))
code, out, err = run(["skill", "deploy"])
ok(code == 0 and out.endswith("Ship it.\n"), "the project's skill: %r" % out)
code, out, err = run(["skill", "anthropic-skills:docx"])
ok(code == 0 and out.endswith("Word files.\n"), "a plugin's skill: %r" % out)
code, out, err = run(["skill", "claude-api"])
ok(code == 1 and "load one with Claude Code's Skill tool (skill: \"claude-api\"); a person can type /claude-api in Claude Code." in err, "a built-in skill: %r" % err)
# a skill for a job: whole whatever its size (a part chosen for the job can leave out a step it
# needs); with safe_skills = part, a long one (over 12,000 bytes) in part, its workflow, its rules
# and the lines that name its other files kept, each piece left out named in its place, from
# 6,000 to 12,000 bytes whole; with safe_skills = off, cut as before (past 6,000 bytes)
FILL = "Background text about other matters, kept here for reference only.\n"


def skill_md(name, backgrounds):
    return ("---\nname: %s\ndescription: lab units\n---\n\n# Units\n\n## Overview\n\nOne unit for each lab feature.\n" % name
            + "\n## When to use\n\nHarmonize each lab feature of a CSV to one unit, two decimals.\n"
            + "\n## Core Workflow\n\n### Step 0: Drop incomplete rows\n\n```python\ndf = df.dropna()\n```\n"
            + "\n## Ranges\n\nThe ranges: reference/ranges.md\nNEVER round before the conversion.\n"
            + "".join("\n## Background %d\n\n%s" % (k, FILL * 30) for k in range(backgrounds)))


long_md, mid_md = skill_md("units", 8), skill_md("mid", 4)
put(claude_dir + "/skills/units/SKILL.md", long_md)
put(claude_dir + "/skills/units/reference/ranges.md", "| feature | range |\n")
put(claude_dir + "/skills/mid/SKILL.md", mid_md)
ok(len(long_md) > 12000 and 6000 < len(mid_md) <= 12000, "the made-up skills' sizes: %d %d" % (len(long_md), len(mid_md)))
job = "harmonize the lab features in labs.csv to one unit each, two decimals"
code, out, err = run(["skill", "units", job])
ok(code == 0 and out.split("\n", 1)[1] == long_md, "a long skill for a job: whole: %r" % out[:300])
put(WORK + "/store-part/config", "safe_skills = part\n")
in_part = safe.env(FEWER_HOME=WORK + "/store-part")
code, out, err = run(["skill", "units", job], e=in_part)
said, part = out.split("\n", 2)[1:] if out.count("\n") >= 2 else ("", "")
ok(code == 0 and said.startswith("(in part for this job, %d of %d bytes: its start, every heading, the lines in the shapes it knows for steps" % (len(part.encode()), len(long_md)))
   and "a step written in another shape can be left out" in said and len(part) * 4 < len(long_md) * 3, "safe_skills = part: a long skill in part: %r" % out[:600])
ok("## Core Workflow\n\n### Step 0: Drop incomplete rows\n\n```python\ndf = df.dropna()\n```\n" in part and "The ranges: reference/ranges.md\nNEVER round before the conversion.\n" in part, "its workflow, rules and pointers kept: %r" % part)
ok(all(('## Background %d\n… (left out here: %d bytes of "## Background %d"; all of it: ' % (k, 30 * len(FILL) + (1 if k == 7 else 2), k)) in part for k in range(8)) and " skill units --all)\n" in part and FILL not in part, "each piece left out named: %r" % part)
code, out, err = run(["skill", "units", job, "--all"], e=in_part)
ok(code == 0 and out.split("\n", 1)[1] == long_md, "--all: all of it: %r" % out[:300])
code, out, err = run(["skill", "mid", job], e=in_part)
ok(code == 0 and out.split("\n", 1)[1] == mid_md, "a skill of 6,000 to 12,000 bytes whole: %r" % out[:300])
put(WORK + "/store-before/config", "safe_skills = off\n")
before = safe.env(FEWER_HOME=WORK + "/store-before")
for name, md in (("mid", mid_md), ("units", long_md)):
    code, out, err = run(["skill", name, job], e=before)
    ok(code == 0 and out.split("\n", 2)[1].startswith("(its start and the parts for this job: ") and "Step 0" not in out and "left out here" not in out, "safe_skills = off: %s as before: %r" % (name, out[:400]))

# ---------------------------------------------------------------------------- helpers and workflows
STUB = r'''#!/usr/bin/python3
import json, os, sys, time
# (`web` gives its helper a clean environment: then the log in WORK/state, the stub being in WORK/bin)
log = os.environ.get("STUB_LOG") or os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "state", "stub-calls")
with open(log, "a") as f:
    f.write(json.dumps(sys.argv[1:]) + "\n")
# (the model settings it got from its environment)
with open(log + ".env", "a") as f:
    f.write(json.dumps(dict((k, os.environ.get(k)) for k in ("ANTHROPIC_MODEL", "CLAUDE_CODE_SUBAGENT_MODEL"))) + "\n")
# (the job after "--", last, as fewer passes it now; before, right after -p)
job = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else sys.argv[sys.argv.index("-p") + 1]
time.sleep(1.0)
fail = "FAIL" in job
print(json.dumps({"type": "result", "subtype": "error_during_execution" if fail else "success", "is_error": fail, "num_turns": 2,
                  "result": "answer to: " + job, "total_cost_usd": 0.01,
                  "modelUsage": {"m": {"inputTokens": 10, "outputTokens": 5, "cacheReadInputTokens": 100, "cacheCreationInputTokens": 50}}}))
sys.exit(1 if fail else 0)
'''
stub = WORK + "/bin/claude-json"
put(stub, STUB, 0o755)
stub_log = WORK + "/state/stub-calls"
hs = WORK + "/helper-settings.json"
put(hs, json.dumps({"permissions": {"allow": ["Bash(python3:*)"]}}))
henv = safe.env(FEWER_CLAUDE_BIN=stub, FEWER_HOME=store, STUB_LOG=stub_log, FEWER_HELPER_SETTINGS=hs)
code, out, err = run(["helper", "find the retry limit"], e=henv)
ok((code, out) == (0, "answer to: find the retry limit\n"), "one helper: %d %r %r" % (code, out, err))
calls = [json.loads(l) for l in open(stub_log)]
ok(calls[-1][:4] == ["-p", "find the retry limit", "--output-format", "json"] and calls[-1][4] == "--settings" and json.loads(calls[-1][5]) == {"permissions": {"allow": ["Bash(python3:*)"]}}, "the helper's arguments: %r" % calls[-1])
ok("--agent" not in calls[-1], "no worker's file anywhere: the helper is the session's own agent: %r" % calls[-1])
t0 = time.time()
code, out, err = run(["helper", "review the first half", "review the second half"], e=henv)
took = time.time() - t0
ok((code, out) == (0, "== helper 1 of 2 ==\nanswer to: review the first half\n== helper 2 of 2 ==\nanswer to: review the second half\n"), "two helpers: %r" % out)
ok(took < 1.9, "two helpers at once take about the time of one: %.2f s" % took)
code, out, err = run(["helper", "review", "the", "code"], e=henv)
ok(out == "answer to: review the code\n", "words without spaces are one job: %r" % out)
code, out, err = run(["helper", "this one will FAIL now"], e=henv)
ok(code == 1 and "the helper ended with an error (error_during_execution)" in err, "a failed helper: %d %r" % (code, err))
n_calls = len(open(stub_log).readlines())
code, out, err = run(["workflow", "review everything with a workflow"], e=henv)
ok(code == 1 and out == "" and "workflow agent (fewer-lean-workflow.md), which is not there: fewer on" in err and len(open(stub_log).readlines()) == n_calls,
   "a workflow without its agent's file: refused, claude not started: %d %r" % (code, err))
# the agents' files in the project's .claude/agents, the jobs started from a subfolder
put(proj + "/.claude/agents/fewer-worker.md", "---\nname: fewer-worker\n---\nlean\n")
put(proj + "/.claude/agents/fewer-lean-workflow.md", "---\nname: fewer-lean-workflow\n---\nlean\n")
code, out, err = run(["helper", "find the retry limit"], cwd=sub, e=henv)
helper = [json.loads(l) for l in open(stub_log)][-1]
# (a worker starts with no add-ons: fewer keeps them on for the main chat, and a helper's every step
# would re-read their instructions)
ok(code == 0 and helper[4:7] == ["--agent", "fewer-worker", "--strict-mcp-config"] and helper[7] == "--settings", "the worker's file in the project: the helper is fewer's worker, with no add-ons: %r %r" % (helper, err))
code, out, err = run(["workflow", "review everything with a workflow"], cwd=sub, e=henv)
ok((code, out) == (0, "answer to: review everything with a workflow\n"), "a workflow: %r %r" % (out, err))
wf = [json.loads(l) for l in open(stub_log)][-1]
ok(wf[4:9] == ["--agent", "fewer-lean-workflow", "--allowedTools", "Workflow", "--strict-mcp-config"] and wf[9] == "--settings"
   and json.loads(wf[10]) == {"permissions": {"allow": ["Bash(python3:*)"]}, "env": {"CLAUDE_CODE_DISABLE_WORKFLOWS": "0"}}, "the workflow's arguments: %r" % wf)
used = [json.loads(l) for l in open(store + "/helpers.jsonl")]
ok(len(used) == 7 and [u["kind"] for u in used].count("workflow") == 1 and all(u["tokens"] == 160 and u["output"] == 5 for u in used) and [u["ok"] for u in used].count(False) == 1, "helpers.jsonl: %r" % used)
code, out, err = run(["helper", "x y"], e=safe.env(FEWER_CLAUDE_BIN=None, FEWER_HOME=store))
ok(code == 1 and "FEWER_CLAUDE_BIN is not set" in err, "a helper without FEWER_CLAUDE_BIN: %r" % err)
# Claude Code's VS Code extension alone (its claude off PATH): outside development (FEWER_DEV
# removed, so FEWER_OPEN_BIN is a program in WORK, never run), FEWER_CLAUDE_BIN not set, a helper
# runs the claude of a made-up VS Code extension in HOME, as install finds it
ehome = WORK + "/editor-home"
put(ehome + "/.vscode/extensions/anthropic.claude-code-2.1.333/resources/native-binary/claude", STUB, 0o755)
put(WORK + "/bin/no-open", "#!/bin/sh\nexit 1\n", 0o755)
n_calls = len(open(stub_log).readlines())
code, out, err = run(["helper", "find the retry limit"], e=safe.env(HOME=ehome, FEWER_CLAUDE_BIN=None, FEWER_DEV=None, FEWER_OPEN_BIN=WORK + "/bin/no-open", FEWER_HOME=store, STUB_LOG=stub_log))
ok((code, out) == (0, "answer to: find the retry limit\n") and len(open(stub_log).readlines()) == n_calls + 1, "a helper with only an editor's claude: %d %r %r" % (code, out, err))

# ---------------------------------------------------------------------------- the chat's model
# a made-up chat (Claude Code 2.1.332's rows, cut to what counts): begun on Opus, then switched to
# Sonnet (/model), whose reply's call is the command running now (no result yet); a helper's own
# row on Haiku after it; settings.json still says opus
SESSION, NO_FILE = "5e55a0de-0000-4000-8000-00000000c4a7", "5e55a0de-0000-4000-8000-00000000dead"


def asked(model, call, side=False):
    return {"type": "assistant", "isSidechain": side, "requestedModel": model, "message": {"model": model, "content": [{"type": "tool_use", "id": call, "name": "Bash", "input": {"command": "x"}}]}}


def answered(call):
    return {"type": "user", "isSidechain": False, "message": {"content": [{"type": "tool_result", "tool_use_id": call, "content": "ok"}]}}


chat_rows = [{"type": "user", "isSidechain": False, "message": {"role": "user", "content": "find the retry limit"}},
             {"type": "api-request", "querySource": "sdk", "params": {"model": "claude-opus-5-5"}}, asked("claude-opus-5-5", "toolu_1"), answered("toolu_1"),
             {"type": "api-request", "querySource": "sdk", "params": {"model": "claude-sonnet-5-5"}}, asked("claude-sonnet-5-5", "toolu_2"),
             asked("claude-haiku-5-5", "toolu_h", side=True)]
chat_file = claude_dir + "/projects/-made-up-proj/" + SESSION + ".jsonl"
put(chat_file, "".join(json.dumps(r) + "\n" for r in chat_rows) + "not json\n")
settings_before = open(claude_dir + "/settings.json").read()
put(claude_dir + "/settings.json", json.dumps({"model": "opus", "enabledMcpjsonServers": ["approved"]}))
pic = WORK + "/pic.png"
with open(pic, "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n")
# (`web` from under a made-up claude: fewer reads its session's command line from the claude above
# it, and this one has nothing of the developer's)
fake = WORK + "/fakeparent"
put(fake + "/claude", '#!/bin/sh\n"$FEWER_WEB_BIN" web --search "$FEWER_WEB_Q"\n', 0o755)


def last(suffix=""):
    return json.loads(open(stub_log + suffix).read().splitlines()[-1])


def model_given(args):
    """The --model a call was given; None: none."""
    return args[args.index("--model") + 1] if "--model" in args else None


def started(what, e):
    """`what` (helper, workflow, look or web) run once with environment `e`: its claude's
    arguments, the model settings in its environment, the seconds it took."""
    n = len(open(stub_log).readlines())
    t0 = time.time()
    if what == "web":
        r = subprocess.run(["/bin/sh", fake + "/claude"], cwd=sub, env=dict(e, FEWER_WEB_BIN=SEARCH, FEWER_WEB_Q="what is the tallest mountain on earth"), capture_output=True, text=True, timeout=60)
    else:
        args = {"helper": ["helper", "find the retry limit"], "workflow": ["workflow", "review everything with a workflow"], "look": ["look", pic, "what does it say"]}[what]
        r = subprocess.run([SEARCH, *args], cwd=sub, env=e, capture_output=True, text=True, timeout=60)
    took = time.time() - t0
    if len(open(stub_log).readlines()) != n + 1:
        return None, None, took, r.stderr
    return last(), last(".env"), took, r.stderr


menv = dict(henv, CLAUDE_CODE_SESSION_ID=SESSION)
for what in ("helper", "workflow", "look", "web"):
    args, env_seen, took, err = started(what, menv)
    ok(args is not None and model_given(args) == "claude-sonnet-5-5", "%s: the chat's model (Sonnet, not settings.json's opus, nor its helper's Haiku): %r %r" % (what, args, err[-300:]))
    if what == "helper":
        # (found at once: the stub takes 1 s, the helper no more)
        ok(args is not None and args[4:10] == ["--agent", "fewer-worker", "--strict-mcp-config", "--model", "claude-sonnet-5-5", "--settings"] and took < 1.9, "the helper: the model after its agent, before its settings, without a wait: %r %.2f s" % (args, took))
    if what == "workflow":
        ok(args is not None and args[4:11] == ["--agent", "fewer-lean-workflow", "--allowedTools", "Workflow", "--strict-mcp-config", "--model", "claude-sonnet-5-5"], "the workflow's arguments: %r" % args)
# the user's model for Claude Code's helpers: before the chat's, but for a workflow's own session
for what, want in (("helper", "haiku"), ("look", "haiku"), ("web", "haiku"), ("workflow", "claude-sonnet-5-5")):
    args, env_seen, took, err = started(what, dict(menv, CLAUDE_CODE_SUBAGENT_MODEL="haiku"))
    ok(args is not None and model_given(args) == want, "CLAUDE_CODE_SUBAGENT_MODEL=haiku, %s: %r, want %r: %r" % (what, model_given(args or []), want, err[-300:]))
for value in ("inherit", "Default", " "):
    args, env_seen, took, err = started("helper", dict(menv, CLAUDE_CODE_SUBAGENT_MODEL=value))
    ok(args is not None and model_given(args) == "claude-sonnet-5-5", "CLAUDE_CODE_SUBAGENT_MODEL=%r names no model: the chat's: %r" % (value, args))
# no transcript (--no-session-persistence, another config folder): helper and workflow as before,
# with no --model; look and web settings.json's; with ANTHROPIC_MODEL set, none (it comes first,
# and web's helper keeps it)
nenv = dict(henv, CLAUDE_CODE_SESSION_ID=NO_FILE)
for what, want in (("helper", None), ("workflow", None), ("look", "opus"), ("web", "opus")):
    args, env_seen, took, err = started(what, nenv)
    ok(args is not None and model_given(args) == want and took < 4, "no transcript, %s: %r, want %r (%.2f s): %r" % (what, model_given(args or []), want, took, err[-300:]))
for what in ("look", "web", "helper"):
    args, env_seen, took, err = started(what, dict(nenv, ANTHROPIC_MODEL="claude-fable-5-2"))
    ok(args is not None and model_given(args) is None and env_seen.get("ANTHROPIC_MODEL") == "claude-fable-5-2", "no transcript, ANTHROPIC_MODEL set, %s: no --model, the variable kept: %r %r" % (what, args, env_seen))
args, env_seen, took, err = started("look", safe_env.without(henv, "CLAUDE_CODE_SESSION_ID"))
ok(args is not None and model_given(args) == "opus" and took < 1.9, "outside a session: settings.json's model, no wait: %r %.2f s" % (args, took))
# every call answered (a command in the background, a `!` command): the newest reply's model
put(chat_file, "".join(json.dumps(r) + "\n" for r in chat_rows + [answered("toolu_2")]))
args, env_seen, took, err = started("helper", menv)
ok(args is not None and model_given(args) == "claude-sonnet-5-5", "every call answered: the newest reply's model: %r" % args)
# read-ahead's `fewer web` (FEWER_AHEAD: its hook runs before Claude replies, so no call can be
# pending): the newest reply's model at once, no wait for a call (the stub takes 1 s)
args, env_seen, took, err = started("web", dict(menv, FEWER_AHEAD="1"))
ok(args is not None and model_given(args) == "claude-sonnet-5-5" and took < 1.9, "read-ahead's web: the newest reply's model without a wait: %r %.2f s %r" % (model_given(args or []), took, err[-300:]))
# the reply whose call runs now, then a row bigger than the end of the transcript read first (a
# parallel call's result, such as an image it read): its model all the same, at once
big = {"type": "user", "isSidechain": False, "message": {"content": [{"type": "tool_result", "tool_use_id": "toolu_img", "content": "z" * (700 * 1024)}]}}
put(chat_file, "".join(json.dumps(r) + "\n" for r in chat_rows + [big]))
args, env_seen, took, err = started("helper", menv)
ok(args is not None and model_given(args) == "claude-sonnet-5-5" and took < 1.9, "a big row after the reply: its model at once: %r %.2f s" % (args, took))
put(claude_dir + "/settings.json", settings_before)

# ---------------------------------------------------------------------------- on and off
tenv = safe.env(FEWER_HOME=store)
settings = claude_dir + "/settings.json"
before = open(settings).read()
theirs = open(settings, "rb").read()
code, out, err = run(["on", "--dry-run"], e=tenv)
ok(code == 0 and out.endswith("Dry run: nothing was changed. fewer on turns it on; fewer off turns it off.\n") and open(settings).read() == before and not kept(), "on --dry-run changes nothing: %r %r" % (out[-200:], kept()))
code, out, err = run(["on"], e=tenv)
# (1.2.16: the smaller start's tools decided and said; a made-up Claude Code folder with no chats)
ON_SAID = ("✓ Fewer is on. To turn it off: fewer off\n", "A smaller start: fewer leaves 12 of Claude Code's tools out of Claude's start from the next new chat", "to bring them back: fewer tools all")
said = lambda o: o.startswith(ON_SAID[0]) and ON_SAID[1] in " ".join(o.split()) and " ".join(o.split()).endswith(ON_SAID[2]) and o.count("\n") <= 5
ok(code == 0 and said(out), "on: %r %r" % (out[-300:], err))
fewers = open(settings, "rb").read()
s = json.load(open(settings))
# (the add-ons stay as they were, fewer's own MCP server alone kept off)
ok(s.get("agent") == "fewer-lean" and s.get("enabledMcpjsonServers") == ["approved"] and "CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH" not in s["env"]
   and s.get("deniedMcpServers") == [{"serverName": "fewer"}] and "allowedMcpServers" not in s, "the settings after on: %r" % s)
lean = open(claude_dir + "/agents/fewer-lean.md").read()
ok("its tools, as usual (ToolSearch loads them)" in lean and ("`%s web \"question, or a page's address and question\"`" % SEARCH) in lean and "mcp list" not in lean and "mcp ask" not in lean, "the lean agent names fewer by its path (not on the safe PATH), and no add-on command")
worker = open(claude_dir + "/agents/fewer-worker.md").read()
ok(("`%s changes [REV]`" % SEARCH) in worker and "mcp list" not in worker and "helper \"" not in worker, "the worker: the lean rules for one job, without the features: %r" % worker[-400:])
ok("agentType: 'fewer-worker'" in open(claude_dir + "/agents/fewer-lean-workflow.md").read() and not os.path.exists(claude_dir + "/agents/fewer-flow.md"), "the workflow agent gives its agents the worker's type (1.3: fewer-flow only with helper_window = N)")
os.remove(proj + "/.claude/agents/fewer-worker.md")
code, out, err = run(["helper", "find the retry limit"], e=henv)
helper = [json.loads(l) for l in open(stub_log)][-1]
ok(code == 0 and helper[4:6] == ["--agent", "fewer-worker"], "the worker's file in Claude Code's folder (fewer on): the helper is fewer's worker: %r" % helper)
code, out, err = run(["off"], e=tenv)
ok(code == 0 and out == OFF_SAID, "off: %r %r" % (out, err))
ok(json.load(open(settings)) == json.loads(before), "off leaves the settings as they were: %r" % open(settings).read())
ok(not any(os.path.exists(claude_dir + "/agents/" + f) for f in ("fewer-lean.md", "fewer-lean-workflow.md", "fewer-worker.md", "fewer-flow.md")), "off removes the agents' files")
copies = [n for n in os.listdir(claude_dir) if n.startswith("settings.json.before-fewer-")]
ok(len(copies) == 2, "a copy of the settings each time: %r" % copies)
# (theirs as fewer writes JSON: another file than theirs as they wrote it)
theirs_written = open(settings, "rb").read()
code, out, err = run(["off"], e=tenv)
ok((code, out) == (0, "fewer is off already.\n"), "off again: %r" % out)
code, out, err = run(["on", "sideways"], e=tenv)
ok(code == 2, "on with a wrong word is a usage error")
# `on` and `off` once more (off let go of the tools it left out: decided again, and said)
code, out, err = run(["on"], e=tenv)
ok(code == 0 and said(out), "on: %r %r" % (out[-300:], err))
code, out, err = run(["on"], e=tenv)
ok(code == 0 and out == "Fewer is on already. To turn it off: fewer off\n", "on when it is on: said so: %r" % out[-300:])
code, out, err = run(["off"], e=tenv)
ok(code == 0 and out == OFF_SAID, "off: %r %r" % (out, err))
ok(json.load(open(settings)) == json.loads(before), "off leaves the settings as they were: %r" % open(settings).read())
code, out, err = run(["off"], e=tenv)
ok((code, out) == (0, "fewer is off already.\n"), "off again: %r" % out)
# on and off once more: on, off, on, off, on, off kept a copy of each different file the settings
# passed through (theirs as they wrote it, fewer's, theirs as fewer writes JSON), none twice
for way in ("on", "off"):
    code, out, err = run([way], e=tenv)
    ok(code == 0 and err == "", "%s once more: %r %r" % (way, out, err))
ok(open(settings, "rb").read() == theirs_written and sorted(kept().values()) == sorted([theirs, fewers, theirs_written]) and theirs_written != theirs,
   "on and off again and again: a copy of each different file, none twice: %r" % sorted(kept()))

if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("ondemand_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("ondemand_check: all passed (%d checks)" % checks)
