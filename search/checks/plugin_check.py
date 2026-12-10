"""plugin_check.py SEARCH CLAUDE WORK: Fewer's Claude Code plugin (plugin/, listed by the
marketplace in .claude-plugin/ at the repo root) and the line it shows, with a real Claude Code
(CLAUDE: a Claude Code program, linked or copied into WORK; made with 2.1.332) against a made-up
API on 127.0.0.1, so no model runs and nothing leaves the machine; every process with a made-up
HOME and agents' folders (safe_env.py). Nothing is downloaded: /fewer-install's curl is a
stand-in on PATH, which prints a stand-in install script (or fails as curl does with no network).
- the files: plugin.json's version is Fewer's (search/Cargo.toml), or the next release's while
  CHANGELOG.md's newest part is "Unreleased"; the plugin is thin (its mod and icon only: no
  settings hooks, agents, commands, skills, MCP server or program); plugin/README.md has 40 words
  or more (the plugin directory reads only the plugin's folder), the install lines, and the
  first Fewer that writes the line (later than 1.2.7, not later than the plugin);
- `claude plugin validate`: the marketplace (also --strict), the plugin with --strict, and with
  the plugin directory's profile (--profile directory, also --strict, when this Claude Code has
  it): passed, no finding that blocks (the others are printed);
- `claude plugin test`: the plugin's own tests pass, and write nothing into plugin/;
- a session with --plugin-dir, in stream-json as the VS Code extension and the Agent SDK run
  Claude Code, loads it with no error, lists /fewer-install and reads the line: a line.json with a
  text makes the mod ask for a redraw, an empty one (Fewer off) does not; through FEWER_HOME, and
  through HOME's .fewer; a chat's request to the model is the same as without the plugin;
- the chat's size, in such a session whose band is asked for as the VS Code extension asks
  (ui_render), each reply of the made-up API reading the tokens its prompt names: the line Fewer
  wrote at 99,999 tokens a reply, the size from 100,000 (149,999 without /clear yet), "/clear when
  you start your next task" from 150,000; a helper's reply (the Agent tool) that read 500,000 does
  not count; a compaction takes the size away (the mod's 30-second look), /clear at once, and the
  next reply brings its own; each change asks for a redraw; a resumed chat (--continue) shows its
  size before its first reply; with Fewer off, no line whatever the size;
- fresh chats after background work (1.3), in such a session with `autoclear = on`, `busy = off`
  and a chat that re-reads 90,000 tokens a reply: while a command its reply started in the background runs,
  the next message stays in the chat; once the command has ended and Claude Code's notification
  of it is in the chat, the next message goes to a fresh chat (its request holds nothing of the
  chat before); the same when the command ended while Claude was still working; and once a
  monitor was stopped at its time limit, of which no notification comes (Claude Code no longer
  lists it at the next reply's end);
- the fresh chat while work runs (1.3, the default: no `busy` line), in such a session: a reply
  read 90,000 tokens while a command and a helper started in the background run; the next message
  goes to a fresh chat holding nothing of the chat before, told of both; the helper hands off
  there, and its report comes into the fresh chat with the job it was given, whole; its chat is in
  two parts, found from the fresh chat's path back to the one before as Fewer's hooks find them
  (helper_parts); the fresh chat's first request read 120,000 tokens, so the messages typed there
  stay until a reply there read 150,000 (one answered at 125,000 stays too); the command's end
  comes into it; then the next message goes to a second fresh chat, told of nothing; the plugin's
  log has the first fresh chat's sizes;
- the fresh chat while a workflow's agents run (1.3, the default), in such a session: with two
  monitors asked for as persistent running (Claude Code 2.1.332 gives each a 5-minute time limit
  all the same), a reply that read 90,000 tokens starts a workflow whose first agent waits; the
  next message goes to a fresh chat holding nothing of the chat before, told of the workflow by its
  task id and of each monitor with its time limit; there the first agent
  ends and two agents start at once after the last reply's end, and once a reply read 90,000 the
  next message goes to a second fresh chat, told of the same; the workflow's end comes into it, its
  result holding each agent's report, each agent's own chat (inWorkflowRun in its .meta.json)
  holding its job and its report; the plugin's log has both fresh chats' sizes;
- the small chat while work runs (1.3), in such a session with `busy = compact`: a reply that read
  160,000 tokens started a command in the background, and right after it the plugin's /compact
  compacts the chat (Claude Code's own summary, the made-up API's); the command goes on, its
  notification comes into the compacted chat, which answers it, and that request holds nothing of
  the long prompt before (its messages under a quarter of the characters); the plugin's log has
  the sizes before and after, numbers only;
- web answers in short (1.3), in such a session, where `fewer web` reads nothing and Claude uses
  WebFetch: the made-up API's reply asks for a WebFetch of a page that a made-up https server on
  127.0.0.1 serves (its certificate made here with openssl and trusted through
  NODE_EXTRA_CA_CERTS; Claude Code's own check of the host with api.anthropic.com turned off by
  its setting skipWebFetchPreflight, so nothing leaves the machine), and the small model's answer
  about the page is the made-up API's too, the page's text. Allowed at Claude Code's question:
  Claude reads Fewer's short version, at most half of WebFetch's answer, the whole is in Fewer's
  store, and the command the short version names reads on in it; with `web_short = off`: the
  whole answer, nothing kept; refused at the question, or denied by a rule for the host: Claude
  Code's own refusal, the page not fetched, nothing kept;
- /fewer-install: with no one to answer (claude -p) it runs nothing and says how to install by
  hand; its question shows the one-line install and a No runs nothing; a Yes runs it (the
  stand-in gets `--yes`) and, once Fewer is there and on, says to open a new chat; with no
  network, or no curl on PATH (the install ends with 0 having done nothing), it says the install
  did not finish; with the program put in but its setup stopped (no Claude Code's `claude` on PATH
  or in an editor's extension), it says to run `fewer install` and why, and the next
  /fewer-install says the same, not "installed already"; with Fewer there and on it says so,
  names fewer update, asks nothing and runs nothing, and with Fewer off it names fewer on; no
  model request in any of them;
- compact tool descriptions (1.3), with `claude -p` as the benchmark runs Claude Code: one prompt
  whose reply asks for a helper, which reads a file and asks ToolSearch for a number of results
  with 16 digits after its point, so the main chat asks twice and the helper three times. Without
  the plugin; with it, Fewer on and `compact_tools = off`, where each request has the tools, the
  system and every other field it has without the plugin; with the switch not set (on by
  default, 1.3.0), where every tool is there with its name, its input schema and every field but
  the description as they were, five descriptions whole and the others shorter, what asks for
  the user's yes or guards the user's work word for word and Bash's part on git untouched; and
  with message threads on (CLAUDE_CODE_TETHER_LIVE=1), without the plugin and with the switch
  not set, where each request
  starts or continues its thread as without the plugin. In every run each request of the main
  chat holds one tool list, character for character, and each request of the helper another,
  whatever the chat holds; the first requests' sizes before and after are printed. The plugin's
  log says why a start goes as Claude Code wrote it: with `compact_tools = off`, once; with
  background tasks off (CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1, which words Agent and Bash
  otherwise), Agent's and Bash's descriptions go whole, as without the plugin, the log names
  Agent's once (Bash's the plugin never shortens), and the others go as compact as with
  background tasks on;
- the first request's cache mark (1.3.x), with SlopCodeBench's flags and variables (`--print --
  MESSAGE`): Fewer's read-ahead hook notes a message that surely asks for a change (not a
  question, not with `first_mark = off`); with the note, the chat's first request carries one mark
  more than Claude Code's three, a copy of its own on the last block, and is otherwise what Claude
  Code wrote with `first_mark = off`; the second request goes as it came after a first reply of
  one call and marks the same block again after one of twelve; the question, `first_mark = off`
  and a chat without the plugin carry Claude Code's three marks alone; the marks' places printed;
- the marketplace from its folder, in the made-up HOME: `plugin marketplace add`, `plugin install
  fewer@fewer`, a session loads fewer@fewer, `plugin uninstall` keeps Fewer's store;
- the line from Fewer (SEARCH): `fewer tokens` writes line.json, the card's words in under 60
  characters, and --here leaves it as it is; --line writes it and prints nothing; with the plugin
  in Claude Code's list of installed plugins, `fewer hook start` starts its count in the
  background when it is 10 minutes old or more and does not wait for it (held up on purpose
  here), and starts none within 10 minutes; without the plugin it starts none; `fewer on` makes it
  due again, `fewer off` empties it, also while a count started before it still runs, and
  `fewer memory clear` deletes it;
- an agent's own compaction point (1.3), with `claude -p`: with `helper_window = 100000` in
  Fewer's config, `fewer on` writes `autoCompactWindow: 100000` into fewer-flow's file (never
  fewer-worker's), and a workflow's agent with agentType 'fewer-flow' that reads 40 files one a
  step is compacted near that point, never reads 100,000 tokens in a request, and finishes its job
  right; without the line no fewer-flow, the rules name fewer-worker, and the Agent tool's helper
  is never compacted;
- deep mode's clearing (1.3), with `claude -p`: `main_memory = on`, `main_memory_beta = on` and
  `main_memory_at = 30000` in Fewer's config, message threads off and
  CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1 (Claude Code then sends no context-management beta, as
  in SlopCodeBench's harness, and `main_memory_beta = on` is the yes to the plugin adding it); the main chat reads
  10 files of about 6,500 tokens one a step. Claude Code goes to Anthropic's own host,
  api.anthropic.com, on a port where nothing listens there, through a made-up proxy on 127.0.0.1
  that answers for that host with a certificate made here (trusted through NODE_EXTRA_CA_CERTS)
  and hands each request to the made-up API, which only records it: should the proxy go unused,
  the connection fails and nothing is sent. Each request past 30,000 tokens with 20,000 of old
  tool uses carries the beta and the clearing edit, none carries the beta without the edit, the
  job finishes right, and the plugin's log has one line each time, numbers only; with
  `main_memory` not on, or against the made-up API's own address (as a gateway), nothing is added;
  with no `main_thinking` line, no old-thinking edit; with `main_memory = on` but no
  `main_memory_beta = on`, no request carries the beta or the edit, and the plugin's log says once
  what to type;
- deep mode's old thinking (1.3), the same run with `main_thinking = 1` too: each request that
  carries the clearing edit carries the old-thinking edit first (clear_thinking_20251015, keep 1
  thinking turn), none without it, the job finishes right, the plugin's line says the thinking
  turns kept and, once, that the API took the edit; with `main_thinking = two`, the clearing edit
  alone and one plain note in the plugin's log;
- whole files in one step (1.3), with `claude -p`: a workflow's agent (agentType 'fewer-worker')
  whose job asks for its five files whole, together past one output, gets in its first request
  the parts of them and after them the `fewer read` commands that read them all whole, sent
  together in one message: every file once, in the job's order, each command's output whole
  within 28,000 characters; with `ahead = off` neither.
It prints the Claude Code version it ran.
"""
import calendar, fcntl, http.server, importlib.util, json, os, queue, re, shlex, shutil, socketserver, ssl, subprocess, sys, threading, time, uuid

if len(sys.argv) != 4:
    raise SystemExit(__doc__)
SEARCH, CLAUDE_SRC, WORK = (os.path.abspath(a) for a in sys.argv[1:4])
HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.normpath(os.path.join(HERE, "..", ".."))
PLUGIN = os.path.join(REPO, "plugin")
spec = importlib.util.spec_from_file_location("mcpc", os.path.join(HERE, "mcpc.py"))
mcpc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mcpc)
spec = importlib.util.spec_from_file_location("safe_env", os.path.join(HERE, "safe_env.py"))
safe_env = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safe_env)
# (a real Claude Code reads the instructions of every folder above its own, whatever HOME says)
if safe_env.instructions_above(WORK):
    raise SystemExit("plugin_check: WORK lies under a folder with Claude Code instructions (%s), which every session here would read: give a WORK outside it, as one under /tmp" % safe_env.instructions_above(WORK))
mcpc.fresh_work(WORK)
safe = safe_env.setup(WORK)
fails = []
checks = 0
SH_LINE = "curl -fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh | sh -s -- --yes"
YES = "Yes, install Fewer"


def ok(cond, what):
    global checks
    checks += 1
    if not cond:
        fails.append(what)


# ---------------------------------------------------------------------------- a made-up API
REQS = []
# (a prompt that says SIZE=n: its reply read n tokens, as the API reports them; one that says
# SPAWN-HELPER: its reply asks for a helper (the Agent tool, in the foreground), whose own reply
# reads HELPER_SIZE. What each helper's reply read is kept in HELPERS)
HELPER_SIZE = 500000
HELPERS = []


# The fresh chat's background helper's report: a handoff (HANDOFF_LINE in search/src/hook.rs first)
FRESH_HANDOFF = ("HANDOFF: not finished. Do not send this helper more (its chat is full): start a new general-purpose helper with the Agent tool, "
                 "giving it the original job and this note.\nDONE: FRESH-HELPER-REPORT the gate is there. OPEN: the report. FACTS: none. NEXT: report.")
# (the same, of the helper that runs through two fresh chats in a row)
TWICE_HANDOFF = FRESH_HANDOFF.replace("FRESH-HELPER-REPORT", "TWICE-HELPER-REPORT")


def usage_of(req):
    """The reply's usage: SIZE=n in the last of the person's texts that names one (n tokens read:
    1 input, 1000 written to the prompt cache, the rest read from it), else 1 token in."""
    for m in reversed(req.get("messages") or []):
        c = m.get("content") if m.get("role") == "user" else None
        texts = [c] if isinstance(c, str) else [b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text"]
        sizes = [int(n) for t in texts for n in re.findall(r"SIZE=(\d+)", t)]
        if sizes:
            return dict(input_tokens=1, cache_creation_input_tokens=1000, cache_read_input_tokens=sizes[-1] - 1001, output_tokens=1)
    return dict(input_tokens=1, output_tokens=1)


# (compact tool descriptions: every request as it came, in its order: the helper that its
# x-claude-code-agent-id header names (None: the main chat's own), its body as read, how many
# characters it had, and its tool list as the body wrote it, character for character. A prompt
# that says COMPACT-SPAWN: its reply asks for a helper in the foreground, whose task says
# COMPACT-READ; the helper's first reply reads COMPACT_FILE in the made-up project and its second
# asks ToolSearch for COMPACT_NUMBER results, a number with 16 digits after its point, as a sum
# of fractions has. So the main chat asks twice and the helper three times, and where whole chats
# are sent the helper's third request holds that number. With message threads on, a later request
# holds the newest message alone: whose it is, only the header says)
COMPACT_SENT = []
# (the compact start's own runs: `refuse`, each request whose tool list is compact refused (400);
# `off`, the run's config, where the main chat's first request turns Fewer off)
COMPACT_MODE = dict()
COMPACT_MARK = "Deferred tools appear by name in a message from the system; until fetched, one has no parameter schema"
COMPACT_FILE = "compact-check.txt"
COMPACT_NUMBER = 2.0000000000000004
COMPACT_CALLS = dict(helper="toolu_01CompactCheckHelperCall001", read="toolu_01CompactCheckReadCall00001", search="toolu_01CompactCheckSearchCall001")


def compact_tools_text(body, tools):
    """A request's tool list as its body wrote it: the text of the "tools" key whose value reads
    as `tools`, the list read from the body (None: no such key)."""
    at = body.find('"tools":') if isinstance(tools, list) else -1
    while at >= 0:
        start = at + len('"tools":')
        try:
            value, end = json.JSONDecoder().raw_decode(body, start)
            if value == tools:
                return body[start:end]
        except ValueError:
            pass
        at = body.find('"tools":', start)
    return None


def compact_reply(req, last):
    """The made-up API's reply to this part's own prompts and to their results: the helper asked
    for, its Read, then its ToolSearch; None for any other request."""
    names = [t.get("name") for t in req.get("tools") or []]
    if "tool_result" not in last:
        if "COMPACT-SPAWN" in last and "Agent" in names:
            task = "PLUGIN-CHECK-COMPACT COMPACT-READ: read the file %s, look for the Read tool, then say ok" % COMPACT_FILE
            return dict(type="tool_use", id=COMPACT_CALLS["helper"], name="Agent", input=dict(description="a helper", prompt=task, subagent_type="general-purpose", run_in_background=False))
        if "COMPACT-READ" in last and "Read" in names:
            return dict(type="tool_use", id=COMPACT_CALLS["read"], name="Read", input=dict(file_path=os.path.join(proj, COMPACT_FILE)))
    elif COMPACT_CALLS["read"] in last and COMPACT_CALLS["search"] not in last and "ToolSearch" in names:
        return dict(type="tool_use", id=COMPACT_CALLS["search"], name="ToolSearch", input=dict(query="select:Read", max_results=COMPACT_NUMBER))
    return None


# (Agent and Workflow by name only: the made-up model of the chats whose first message says
# PLUGIN-CHECK-BYNAME. BYNAME-LOAD: a Read, then ToolSearch `select:Agent`, then the Agent tool
# (a helper in the foreground, whose job says BYNAME-JOB), then the end; BYNAME-DIRECT: the Agent
# tool at once, with no ToolSearch; any other: the end. Each request's body as read, by the
# parsed request's id: BYNAME_RAW)
BYNAME_REFUSE = dict(on=False, seen=0)
BYNAME_CALLS = dict(read="toolu_01ByNameCheckReadCall000001", search="toolu_01ByNameCheckSearchCall0001", helper="toolu_01ByNameCheckHelperCall0001", direct="toolu_01ByNameCheckDirectCall0001")
BYNAME_RAW = dict()


def byname_reply(req):
    """The made-up API's reply to this part's own chats; None for any other request."""
    msgs = req.get("messages") or []
    first = json.dumps(msgs[0].get("content")) if msgs else ""
    held = json.dumps(msgs)
    # (a message of the person's that says BYNAME-LATER-n, the chat's first or a later one, after
    # a compaction too: Agent loaded, once for that message)
    last = next((m.get("content") for m in reversed(msgs) if m.get("role") == "user"), "")
    said = last if isinstance(last, str) else " ".join(b.get("text", "") for b in last or [] if isinstance(b, dict) and b.get("type") == "text")
    later = re.search(r"PLUGIN-CHECK-BYNAME BYNAME-LATER-(\d)", said)
    if later and "ToolSearch" in [t.get("name") for t in req.get("tools") or []]:
        return dict(type="tool_use", id="toolu_01ByNameCheckLaterCall000%s" % later.group(1), name="ToolSearch", input=dict(query="select:Agent"))
    if "PLUGIN-CHECK-BYNAME" not in first or "BYNAME-JOB" in first:
        return None
    agent = dict(type="tool_use", name="Agent", input=dict(description="a job", prompt="PLUGIN-CHECK-BYNAME BYNAME-JOB: say ok", subagent_type="general-purpose", run_in_background=False))
    if "BYNAME-DIRECT" in first and BYNAME_CALLS["direct"] not in held:
        return dict(agent, id=BYNAME_CALLS["direct"])
    if "BYNAME-LOAD" in first:
        if BYNAME_CALLS["read"] not in held:
            return dict(type="tool_use", id=BYNAME_CALLS["read"], name="Read", input=dict(file_path=os.path.join(proj, COMPACT_FILE)))
        if BYNAME_CALLS["search"] not in held:
            return dict(type="tool_use", id=BYNAME_CALLS["search"], name="ToolSearch", input=dict(query="select:Agent"))
        if BYNAME_CALLS["helper"] not in held:
            return dict(agent, id=BYNAME_CALLS["helper"])
    return None


# (an agent's own compaction point, 1.3: the made-up model of the chats that say WINDOW_MARK. The
# main chat starts one agent with WINDOW_JOB, through the Agent tool or a workflow (agentType
# 'fewer-worker'); the agent reads the WINDOW_FILES files one a step, each holding its key, and
# then reports the keys its chat holds; a compaction's own request gets a summary that carries
# the job and the keys the chat holds, as a model's would. Each reply reads what its request
# holds, a token for each 4 characters. What each request was: WINDOW_SEEN)
WINDOW_MARK = "PLUGIN-CHECK-WINDOW"
WINDOW_JOB = WINDOW_MARK + "-JOB read the window files one at a time, in order, and report the KEY line of each"
WINDOW_FILES = 40
WINDOW_SEEN = []


def window_key(n):
    return "WKEY-%02d=w%02dx" % (n, n)


def window_reply(req, agent, size):
    """The made-up model's reply to a request of WINDOW_MARK's chats: (block, stop, usage)."""
    t = json.dumps(req.get("messages"))
    users = [m for m in req.get("messages") or [] if m.get("role") == "user"]
    last = json.dumps(users[-1].get("content")) if users else ""
    names = [x.get("name") for x in req.get("tools") or []]
    usage = dict(input_tokens=1, cache_creation_input_tokens=1000, cache_read_input_tokens=max(0, size // 4 - 1001), output_tokens=1)
    compact = "create a detailed summary" in last
    WINDOW_SEEN.append(dict(agent=agent, compact=compact, tokens=size // 4, has_report="WINDOW-REPORT " + window_key(1) in t))
    if compact:
        keys = " ".join(sorted(set(re.findall(r"WKEY-\d\d=w\d\dx", t))))
        return dict(type="text", text="<summary>Primary request: %s. Found so far: %s</summary>" % (WINDOW_JOB if WINDOW_JOB in t else "none seen", keys)), "end_turn", usage
    if agent:
        if WINDOW_JOB not in t:
            return dict(type="text", text="WINDOW-LOST"), "end_turn", usage
        for n in range(1, WINDOW_FILES + 1):
            if window_key(n) not in t:
                WINDOW_SEEN[-1]["read"] = n
                tid = "toolu_01WindowCheck%s%04d" % (agent[:8].ljust(8, "x"), len(WINDOW_SEEN))
                return dict(type="tool_use", id=tid, name="Read", input=dict(file_path=os.path.join(proj, "window%02d.txt" % n))), "tool_use", usage
        return dict(type="text", text="WINDOW-REPORT " + " ".join(window_key(n) for n in range(1, WINDOW_FILES + 1))), "end_turn", usage
    if any(m.get("role") == "assistant" for m in req.get("messages") or []):
        return dict(type="text", text="ok"), "end_turn", dict(input_tokens=1, output_tokens=1)
    if ("WINDOW-WF" in t or "WINDOW-FLOW" in t) and "Workflow" in names:
        kind = "fewer-flow" if "WINDOW-FLOW" in t else "fewer-worker"
        script = "export const meta = { name: 'window', description: 'an agent of the type' }\nconst r = await agent(%s, { agentType: '%s', label: 'one' })\nreturn r\n" % (json.dumps(WINDOW_JOB), kind)
        return dict(type="tool_use", id="toolu_01WindowCheckWorkflowCall001", name="Workflow", input=dict(script=script)), "tool_use", dict(input_tokens=1, output_tokens=1)
    if "WINDOW-AGENT" in t and "Agent" in names:
        return dict(type="tool_use", id="toolu_01WindowCheckAgentCall00001", name="Agent", input=dict(description="a long job", prompt=WINDOW_JOB, subagent_type="fewer-worker")), "tool_use", dict(input_tokens=1, output_tokens=1)
    return dict(type="text", text="ok"), "end_turn", dict(input_tokens=1, output_tokens=1)


# (deep mode's clearing, 1.3: the made-up model of the main chat that says DEEP_MARK. It reads the
# DEEP_FILES files one a step, each holding its key, then reports the keys its chat holds. What
# each request was: DEEP_SEEN, with whether its anthropic-beta header named the context-management
# beta and the clearing edits it carried; the made-up API applies none of them)
DEEP_MARK = "PLUGIN-CHECK-DEEP"
DEEP_FILES = 10
DEEP_SEEN = []
DEEP_BETA = "context-management-2025-06-27"


def deep_key(n):
    return "DKEY-%02d=d%02dx" % (n, n)


def deep_reply(req, headers, size):
    """The made-up model's reply to a request of DEEP_MARK's chat: (block, stop, usage)."""
    t = json.dumps(req.get("messages"))
    edits = (req.get("context_management") or dict()).get("edits") or []
    clear = [x for x in edits if isinstance(x, dict) and x.get("type") == "clear_tool_uses_20250919"]
    betas = [b.strip() for b in (headers.get("anthropic-beta") or "").split(",")]
    # (deep mode's old thinking: the thinking edits, every edit's kind in order, the thinking asked for)
    think = [x for x in edits if isinstance(x, dict) and x.get("type") == "clear_thinking_20251015"]
    DEEP_SEEN.append(dict(agent=headers.get("x-claude-code-agent-id"), tokens=size // 4, beta=DEEP_BETA in betas, clear=clear, thread=bool(req.get("thread")),
                          think=think, kinds=[x.get("type") if isinstance(x, dict) else "?" for x in edits], thinking=(req.get("thinking") or dict()).get("type")))
    usage = dict(input_tokens=1, cache_creation_input_tokens=1000, cache_read_input_tokens=max(0, size // 4 - 1001), output_tokens=1)
    if "Read" in [x.get("name") for x in req.get("tools") or []]:
        for n in range(1, DEEP_FILES + 1):
            if deep_key(n) not in t:
                DEEP_SEEN[-1]["read"] = n
                return dict(type="tool_use", id="toolu_01DeepCheckReadCall%06d" % len(DEEP_SEEN), name="Read", input=dict(file_path=os.path.join(proj, "deep%02d.txt" % n))), "tool_use", usage
        return dict(type="text", text="DEEP-REPORT " + " ".join(deep_key(n) for n in range(1, DEEP_FILES + 1))), "end_turn", usage
    return dict(type="text", text="ok"), "end_turn", usage


# (whole files in one step, 1.3: the made-up model of the chats that say WHOLE_MARK. The main chat
# starts one workflow agent (agentType 'fewer-worker') with WHOLE_JOB, which asks for the
# WHOLE_FILES files whole and changes none; the agent answers at once. What each request of the
# agent held: WHOLE_SEEN, the text of its user messages)
# (the first request's cache mark: a chat whose prompt says FIRST_MARK is answered by first_reply
# alone, its first request with CALLS=n tool calls (Bash), the next with "ok"; each body as read
# kept in FIRST_SENT)
FIRST_MARK = "PLUGIN-CHECK-FIRST-MARK"
FIRST_SENT = []


def first_reply(req):
    calls = int((re.search(r"CALLS=(\d+)", json.dumps(req.get("messages"))) or re.match("()", "")).group(1) or 0)
    if calls and '"tool_result"' not in json.dumps(req.get("messages")):
        return [dict(type="tool_use", id="toolu_01FirstMarkCall%02d" % i, name="Bash", input=dict(command="echo %d" % i, description="echo")) for i in range(calls)], "tool_use"
    return [dict(type="text", text="ok")], "end_turn"


def sse_blocks(model, mid, blocks, stop):
    """A reply of several blocks as a stream."""
    ev = [("message_start", dict(type="message_start", message=dict(id=mid, type="message", role="assistant", model=model, content=[], stop_reason=None, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))))]
    for i, b in enumerate(blocks):
        tool = b["type"] == "tool_use"
        ev.append(("content_block_start", dict(type="content_block_start", index=i, content_block=dict(b, input=dict()) if tool else dict(type="text", text=""))))
        ev.append(("content_block_delta", dict(type="content_block_delta", index=i, delta=dict(type="input_json_delta", partial_json=json.dumps(b["input"])) if tool else dict(type="text_delta", text=b["text"]))))
        ev.append(("content_block_stop", dict(type="content_block_stop", index=i)))
    ev += [("message_delta", dict(type="message_delta", delta=dict(stop_reason=stop, stop_sequence=None), usage=dict(output_tokens=1))), ("message_stop", dict(type="message_stop"))]
    return "".join("event: %s\ndata: %s\n\n" % (n, json.dumps(d)) for n, d in ev).encode()


WHOLE_MARK = "PLUGIN-CHECK-WHOLE"
WHOLE_FILES = ["wl/m%02d.py" % k for k in range(1, 6)]
WHOLE_JOB = WHOLE_MARK + "-JOB Read " + ", ".join(WHOLE_FILES) + " whole (not with grep) and report the RATE of each. Change no files."
WHOLE_SEEN = []


def whole_reply(req, agent):
    """The made-up model's reply to a request of WHOLE_MARK's chats: (block, stop)."""
    msgs = req.get("messages") or []
    names = [x.get("name") for x in req.get("tools") or []]
    if agent:
        blocks = [c for m in msgs if m.get("role") == "user" for c in (m.get("content") if isinstance(m.get("content"), list) else [dict(text=m.get("content") or "")])]
        WHOLE_SEEN.append(dict(agent=agent, text="\n".join(c.get("text") or "" for c in blocks if isinstance(c, dict))))
        return dict(type="text", text="WHOLE-REPORT done"), "end_turn"
    if any(m.get("role") == "assistant" for m in msgs):
        return dict(type="text", text="ok"), "end_turn"
    if "WHOLE-WF" in json.dumps(msgs) and "Workflow" in names:
        script = "export const meta = { name: 'whole', description: 'one agent reads its files whole' }\nconst r = await agent(%s, { agentType: 'fewer-worker', label: 'one' })\nreturn r\n" % json.dumps(WHOLE_JOB)
        return dict(type="tool_use", id="toolu_01WholeCheckWorkflowCall00001", name="Workflow", input=dict(script=script)), "tool_use"
    return dict(type="text", text="ok"), "end_turn"


# (the made-up commands the API has asked for, each once: ("wait" or "hold", the gate's name))
BG_SENT = set()
# (the fresh chat while a workflow's agents run: each agent's job, the gate it waits for in it; the
# workflow's script: its first agent, then two at once, its result their reports)
WF_JOB = "WFBUSY-AGENT-JOB"
WF_SCRIPT = ("export const meta = { name: 'wfbusy', description: 'three agents wait for their gates' }\n"
             "const one = await agent(%s, { label: 'one' })\n"
             "const both = await Promise.all([agent(%s, { label: 'two' }), agent(%s, { label: 'three' })])\n"
             "return [one, ...both].map((r) => typeof r === 'string' ? r : JSON.stringify(r)).join(' | ')\n"
             % tuple(json.dumps("%s WAIT-FOR=gate-wf-%d: wait for the gate, then report" % (WF_JOB, n)) for n in (1, 2, 3)))
# (the small chat while work runs: its chat's mark, and the mark of the summary the made-up API
# gives Claude Code's compaction there)
BUSY_MARK = "PLUGIN-CHECK-BUSY"
BUSY_SUMMARY = "PLUGIN-CHECK-BUSY-SUMMARY"
# (web answers in short: the made-up page, a long one with one line that answers WEB_ASK; its
# address once its server runs; each time it was fetched)
WEB_LIMIT = "The zebra limit is 42 stripes per request."
WEB_ASK = "What is the zebra limit per request?"
WEB_PAGE = ("# The zebra guide\n\n" + "".join("## Part %d\n\nParagraph %d says nothing that matters to anyone at all, here, and goes on for a while to be long.\n\n" % (i, i) for i in range(150))
            + "## Limits\n\n" + WEB_LIMIT + "\n\n" + "".join("## More %d\n\nMore words %d of no use to the question, said again for length.\n\n" % (i, i) for i in range(150)))
WEB_URL = []
WEB_HITS = []


def sse(model, block=None, stop="end_turn", usage=None):
    block = block or dict(type="text", text="ok")
    usage = usage or dict(input_tokens=1, output_tokens=1)
    tool = block["type"] == "tool_use"
    ev = [
        ("message_start", dict(type="message_start", message=dict(id="msg_plugin", type="message", role="assistant", model=model, content=[], stop_reason=None, stop_sequence=None, usage=usage))),
        ("content_block_start", dict(type="content_block_start", index=0, content_block=dict(block, input=dict()) if tool else dict(type="text", text=""))),
        ("content_block_delta", dict(type="content_block_delta", index=0, delta=dict(type="input_json_delta", partial_json=json.dumps(block["input"])) if tool else dict(type="text_delta", text=block["text"]))),
        ("content_block_stop", dict(type="content_block_stop", index=0)),
        ("message_delta", dict(type="message_delta", delta=dict(stop_reason=stop, stop_sequence=None), usage=usage if "cache_read_input_tokens" in usage else dict(output_tokens=1))),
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
        if self.path.split("?")[0].endswith("/count_tokens"):
            return self.answer(200, "application/json", json.dumps(dict(input_tokens=1)).encode())
        # (a gateway that refuses deferred tools, while BYNAME_REFUSE says so: Claude Code sends
        # the request again with every tool whole)
        if BYNAME_REFUSE["on"] and '"defer_loading"' in body:
            BYNAME_REFUSE["seen"] += 1
            return self.answer(400, "application/json", json.dumps(dict(type="error", error=dict(type="invalid_request_error", message="tools.0.custom.defer_loading: Extra inputs are not permitted"))).encode())
        try:
            req = json.loads(body)
        except ValueError:
            req = dict()
        REQS.append(req)
        COMPACT_SENT.append((self.headers.get("x-claude-code-agent-id"), req, len(body), compact_tools_text(body, req.get("tools"))))
        BYNAME_RAW[id(req)] = body
        if COMPACT_MODE.get("refuse") and COMPACT_MARK in body:
            return self.answer(400, "application/json", json.dumps(dict(type="error", error=dict(type="invalid_request_error", message="tools.1.custom.description: refused by the made-up API"))).encode())
        if COMPACT_MODE.get("off") and not self.headers.get("x-claude-code-agent-id"):
            with open(COMPACT_MODE.pop("off"), "a") as f:
                f.write("savers.off = 2026-12-09T00:00:00\n")
        model = req.get("model", "m")
        # (an agent's own compaction point: its chats answered by window_reply alone, each reply
        # with an id of its own, as the API gives them: Claude Code takes replies with one id for
        # parts of one reply, and then never compacted an agent in this check)
        if WINDOW_MARK in body and req.get("messages"):
            block, stop, usage = window_reply(req, self.headers.get("x-claude-code-agent-id"), len(body))
            mid = "msg_01WindowCheck%06d" % len(WINDOW_SEEN)
            if req.get("stream"):
                return self.answer(200, "text/event-stream", sse(model, block, stop, usage).replace(b'"id": "msg_plugin"', ('"id": "%s"' % mid).encode()))
            msg = dict(id=mid, type="message", role="assistant", model=model, content=[block], stop_reason=stop, stop_sequence=None, usage=usage)
            return self.answer(200, "application/json", json.dumps(msg).encode())
        # (deep mode's clearing: its chat answered by deep_reply alone, each reply with an id of
        # its own)
        if DEEP_MARK in body and req.get("messages"):
            block, stop, usage = deep_reply(req, self.headers, len(body))
            mid = "msg_01DeepCheck%06d" % len(DEEP_SEEN)
            if req.get("stream"):
                return self.answer(200, "text/event-stream", sse(model, block, stop, usage).replace(b'"id": "msg_plugin"', ('"id": "%s"' % mid).encode()))
            msg = dict(id=mid, type="message", role="assistant", model=model, content=[block], stop_reason=stop, stop_sequence=None, usage=usage)
            return self.answer(200, "application/json", json.dumps(msg).encode())
        # (the first request's cache mark: its chats answered by first_reply alone, each reply with
        # an id of its own)
        if FIRST_MARK in body and req.get("messages") and req.get("tools"):
            FIRST_SENT.append((self.headers.get("x-claude-code-agent-id"), body))
            blocks, stop = first_reply(req)
            mid = "msg_01FirstMark%06d" % len(FIRST_SENT)
            if req.get("stream"):
                return self.answer(200, "text/event-stream", sse_blocks(model, mid, blocks, stop))
            msg = dict(id=mid, type="message", role="assistant", model=model, content=blocks, stop_reason=stop, stop_sequence=None, usage=dict(input_tokens=1, output_tokens=1))
            return self.answer(200, "application/json", json.dumps(msg).encode())
        # (whole files in one step: its chats answered by whole_reply alone, each reply with an id
        # of its own)
        if WHOLE_MARK in body and req.get("messages"):
            block, stop = whole_reply(req, self.headers.get("x-claude-code-agent-id"))
            usage = dict(input_tokens=1, output_tokens=1)
            mid = "msg_01WholeCheck%06d" % len(REQS)
            if req.get("stream"):
                return self.answer(200, "text/event-stream", sse(model, block, stop, usage).replace(b'"id": "msg_plugin"', ('"id": "%s"' % mid).encode()))
            msg = dict(id=mid, type="message", role="assistant", model=model, content=[block], stop_reason=stop, stop_sequence=None, usage=usage)
            return self.answer(200, "application/json", json.dumps(msg).encode())
        usage = usage_of(req)
        said = [json.dumps(m.get("content")) for m in req.get("messages") or [] if m.get("role") == "user"] or [""]
        last = said[-1]
        # (web answers in short: the person's texts that say WEB-FETCH, and the results of the
        # fetches asked for here that the chat holds. Counted, as every reply here has the same
        # id and Claude Code then sends a chat's later prompts and tool results in one message)
        mine = [b for m in req.get("messages") or [] if m.get("role") == "user" and isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict)]
        web_asked = sum(1 for b in mine if b.get("type") == "text" and "WEB-FETCH" in b.get("text", ""))
        web_done = sum(1 for b in mine if b.get("type") == "tool_result" and str(b.get("tool_use_id", "")).startswith("toolu_01WebCheckFetchCall"))
        block, stop = dict(type="text", text="ok"), "end_turn"
        # (the helper's own chat begins with its task)
        if "HELPER-TASK" in said[0]:
            HELPERS.append(usage["input_tokens"] + usage.get("cache_creation_input_tokens", 0) + usage.get("cache_read_input_tokens", 0))
        elif "SPAWN-HELPER" in last and "tool_result" not in last:
            agent = "Agent" if "Agent" in [t.get("name") for t in req.get("tools") or []] else "Task"
            # (an id as the API makes them: Claude Code refuses ids it keeps for its own calls)
            block = dict(type="tool_use", id="toolu_01SizeCheckHelperCall000001", name=agent, input=dict(description="a helper", prompt="HELPER-TASK SIZE=%d: say ok" % HELPER_SIZE, subagent_type="general-purpose", run_in_background=False))
            stop = "tool_use"
        elif "FRESH-HELPER-JOB" in said[0] or "SPLIT-HELPER-JOB" in said[0] or "TWICE-HELPER-JOB" in said[0]:
            # (the fresh chat while work runs: the background helper's own chat runs a command that
            # ends once the file WORK/gate-fresh-h is there, then reports; SPLIT-: WORK/gate-split-h;
            # TWICE-: WORK/gate-twice-h)
            if "tool_result" not in last:
                gate = "gate-split-h" if "SPLIT-HELPER-JOB" in said[0] else "gate-twice-h" if "TWICE-HELPER-JOB" in said[0] else "gate-fresh-h"
                wait = "while [ ! -f '%s' ]; do sleep 0.2; done; echo the-gate-is-there" % os.path.join(WORK, gate)
                block = dict(type="tool_use", id="toolu_01FreshCheckHelperWait%05d" % len(REQS), name="Bash", input=dict(command=wait, description="wait for the gate"))
                stop = "tool_use"
            elif "SPLIT-HELPER-JOB" in said[0]:
                block = dict(type="text", text="FRESH-HELPER-REPORT: the job is done")
            else:
                # (FRESH- and TWICE-: a handoff, as a helper whose chat grew long ends its job)
                block = dict(type="text", text=TWICE_HANDOFF if "TWICE-HELPER-JOB" in said[0] else FRESH_HANDOFF)
        elif WF_JOB in said[0]:
            # (the fresh chat while a workflow's agents run: each agent's own chat runs a command that
            # ends once the file its job names (WAIT-FOR=) is there, then reports to its workflow)
            gate = re.search(r"WAIT-FOR=(gate-wf-\d)", said[0]).group(1)
            if "tool_result" not in last:
                wait = "while [ ! -f '%s' ]; do sleep 0.2; done; echo the-gate-is-there" % os.path.join(WORK, gate)
                block = dict(type="tool_use", id="toolu_01WfBusyAgentWait%07d" % len(REQS), name="Bash", input=dict(command=wait, description="wait for the gate"))
                stop = "tool_use"
            else:
                block = dict(type="text", text="WFBUSY-AGENT-REPORT %s done" % gate)
        elif "FRESH-AGENT" in last and ("agent", "fresh") not in BG_SENT and {"Agent", "Task"} & set(t.get("name") for t in req.get("tools") or []):
            # (FRESH-AGENT in the newest message, which may hold the last tool's result too: the
            # reply starts a helper in the background, once)
            BG_SENT.add(("agent", "fresh"))
            agent = "Agent" if "Agent" in [t.get("name") for t in req.get("tools") or []] else "Task"
            block = dict(type="tool_use", id="toolu_01FreshCheckAgentCall%06d" % len(REQS), name=agent, input=dict(description="the check's helper", prompt="FRESH-HELPER-JOB: wait for the gate, then report", subagent_type="general-purpose", run_in_background=True))
            stop = "tool_use"
        elif "TWICE-AGENT" in last and ("agent", "twice") not in BG_SENT and {"Agent", "Task"} & set(t.get("name") for t in req.get("tools") or []):
            BG_SENT.add(("agent", "twice"))
            agent = "Agent" if "Agent" in [t.get("name") for t in req.get("tools") or []] else "Task"
            block = dict(type="tool_use", id="toolu_01TwiceCheckAgentCall%06d" % len(REQS), name=agent, input=dict(description="the twice helper", prompt="TWICE-HELPER-JOB: wait for the gate, then report", subagent_type="general-purpose", run_in_background=True))
            stop = "tool_use"
        elif "SPLIT-AGENT" in last and ("agent", "split") not in BG_SENT and {"Agent", "Task"} & set(t.get("name") for t in req.get("tools") or []):
            BG_SENT.add(("agent", "split"))
            agent = "Agent" if "Agent" in [t.get("name") for t in req.get("tools") or []] else "Task"
            block = dict(type="tool_use", id="toolu_01SplitCheckAgentCall%06d" % len(REQS), name=agent, input=dict(description="the split helper", prompt="SPLIT-HELPER-JOB: wait for the gate, then report", subagent_type="general-purpose", run_in_background=True))
            stop = "tool_use"
        elif "Web page content:" in last and not req.get("tools"):
            # (WebFetch's small model, asked about the page WebFetch read: its answer is the
            # page's own text, a long one)
            block = dict(type="text", text=WEB_PAGE)
        elif web_asked > web_done and req.get("tools") and WEB_URL:
            # (a text of the person's that says WEB-FETCH, not answered with a fetch yet: the
            # reply asks for a WebFetch of the made-up page)
            block = dict(type="tool_use", id="toolu_01WebCheckFetchCall%07d" % len(REQS), name="WebFetch", input=dict(url=WEB_URL[0], prompt=WEB_ASK))
            stop = "tool_use"
        elif "Bash" in [t.get("name") for t in req.get("tools") or []]:
            # (BG-COMMAND GATE=name in the newest message: the reply runs a command in the
            # background, which ends once the file WORK/name is there; with BG-MID in the chat,
            # the reply to that command's result runs one in the foreground that makes the file
            # and goes on for some seconds, so the first ends while the turn still runs. Each
            # command is asked for once, whatever the chat looks like after)
            gates = re.findall(r"GATE=([\w-]+)", " ".join(said))
            gate = gates[-1] if gates else None
            if gate and "BG-COMMAND" in last and ("wait", gate) not in BG_SENT:
                BG_SENT.add(("wait", gate))
                wait = "while [ ! -f '%s' ]; do sleep 0.2; done; echo the-gate-is-there" % os.path.join(WORK, gate)
                block = dict(type="tool_use", id="toolu_01BgCheckWaitsCall%07d" % len(REQS), name="Bash", input=dict(command=wait, description="wait for the gate", run_in_background=True))
                stop = "tool_use"
            elif gate and "BG-MID" in " ".join(said) and "tool_result" in last and ("wait", gate) in BG_SENT and ("hold", gate) not in BG_SENT:
                BG_SENT.add(("hold", gate))
                hold = "touch '%s'; sleep 5; echo held" % os.path.join(WORK, gate)
                block = dict(type="tool_use", id="toolu_01BgCheckHoldsCall%07d" % len(REQS), name="Bash", input=dict(command=hold, description="hold the turn"))
                stop = "tool_use"
        # (BG-MONITOR in the chat: the reply loads the Monitor tool, then starts a monitor that
        # runs until its time limit, 1 second, once)
        if any("BG-MONITOR" in t for t in said) and req.get("tools") and "monitor" not in BG_SENT:
            if "Monitor" in [t.get("name") for t in req.get("tools") or []]:
                BG_SENT.add("monitor")
                block = dict(type="tool_use", id="toolu_01BgCheckMonitorCall%07d" % len(REQS), name="Monitor", input=dict(description="watch until the time limit", command="while true; do sleep 1; done", timeout_ms=1000))
                stop = "tool_use"
            elif "load" not in BG_SENT:
                BG_SENT.add("load")
                block = dict(type="tool_use", id="toolu_01BgCheckLoadsMonitor%07d" % len(REQS), name="ToolSearch", input=dict(query="select:Monitor", max_results=1))
                stop = "tool_use"
        # (LONG-MONITOR in the chat: the reply loads the Monitor tool, then starts a monitor whose
        # command exits once the file WORK/gate-twice-m is there, its time limit 5 minutes, once)
        if any("LONG-MONITOR" in t for t in said) and req.get("tools") and ("monitor", "long") not in BG_SENT:
            if "Monitor" in [t.get("name") for t in req.get("tools") or []]:
                BG_SENT.add(("monitor", "long"))
                watch = "while [ ! -f '%s' ]; do sleep 0.2; done" % os.path.join(WORK, "gate-twice-m")
                block = dict(type="tool_use", id="toolu_01LongCheckMonitorCall%07d" % len(REQS), name="Monitor", input=dict(description="watch for the gate", command=watch, timeout_ms=300000))
                stop = "tool_use"
            elif ("load", "long") not in BG_SENT:
                BG_SENT.add(("load", "long"))
                block = dict(type="tool_use", id="toolu_01LongCheckLoadsMonitor%07d" % len(REQS), name="ToolSearch", input=dict(query="select:Monitor", max_results=1))
                stop = "tool_use"
        # (WFBUSY-MONITORS in the chat: the reply loads the Monitor tool, then starts two persistent
        # monitors (no time limit), one after the other, each once, whose commands exit once the
        # file WORK/gate-wf-m is there)
        if any("WFBUSY-MONITORS" in t for t in said) and req.get("tools") and ("monitor", "wf-2") not in BG_SENT:
            if "Monitor" in [t.get("name") for t in req.get("tools") or []]:
                n = 2 if ("monitor", "wf-1") in BG_SENT else 1
                BG_SENT.add(("monitor", "wf-%d" % n))
                watch = "while [ ! -f '%s' ]; do sleep 0.2; done" % os.path.join(WORK, "gate-wf-m")
                block = dict(type="tool_use", id="toolu_01WfBusyMonitorCall%d%06d" % (n, len(REQS)), name="Monitor", input=dict(description="watch the deploy log %d" % n, command=watch, persistent=True))
                stop = "tool_use"
            elif ("load", "wf-monitor") not in BG_SENT:
                BG_SENT.add(("load", "wf-monitor"))
                block = dict(type="tool_use", id="toolu_01WfBusyLoadsMonitor%07d" % len(REQS), name="ToolSearch", input=dict(query="select:Monitor", max_results=1))
                stop = "tool_use"
        # (WFBUSY-RUN in the chat: the reply loads the Workflow tool where it is not loaded, then
        # runs WF_SCRIPT, once: one agent, then two at once, each waiting for its gate)
        if any("WFBUSY-RUN" in t for t in said) and req.get("tools") and "workflow" not in BG_SENT:
            if "Workflow" in [t.get("name") for t in req.get("tools") or []]:
                BG_SENT.add("workflow")
                block = dict(type="tool_use", id="toolu_01WfBusyWorkflowCall%07d" % len(REQS), name="Workflow", input=dict(script=WF_SCRIPT))
                stop = "tool_use"
            elif ("load", "workflow") not in BG_SENT:
                BG_SENT.add(("load", "workflow"))
                block = dict(type="tool_use", id="toolu_01WfBusyLoadsWorkflow%07d" % len(REQS), name="ToolSearch", input=dict(query="select:Workflow", max_results=1))
                stop = "tool_use"
        # (the small chat while work runs: in its chat, Claude Code's own compaction asks for a
        # summary, given with its mark; a notification of a task is answered with the task's id; a
        # request after the compaction reads what its characters make, a token for each 4)
        if BUSY_MARK in json.dumps(req.get("messages")):
            if "create a detailed summary" in last:
                block, stop = dict(type="text", text="<summary>%s: the person asked for a command in the background.</summary>" % BUSY_SUMMARY), "end_turn"
            elif "<task-notification>" in last:
                tid = re.search(r"<task-id>([^<]*)</task-id>", last)
                block, stop = dict(type="text", text="BUSY-NOTICE-ANSWER %s" % (tid.group(1) if tid else "?")), "end_turn"
            if BUSY_SUMMARY in " ".join(said):
                usage = dict(input_tokens=1, cache_creation_input_tokens=0, cache_read_input_tokens=len(body) // 4, output_tokens=1)
        # (compact tool descriptions: its own two prompts, which no branch above answers)
        if compact_reply(req, last):
            block, stop = compact_reply(req, last), "tool_use"
        # (Agent and Workflow by name only: its own chats)
        elif byname_reply(req):
            block, stop = byname_reply(req), "tool_use"
        if req.get("stream"):
            return self.answer(200, "text/event-stream", sse(model, block, stop, usage))
        msg = dict(id="msg_plugin", type="message", role="assistant", model=model, content=[block], stop_reason=stop, stop_sequence=None, usage=usage)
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
# (the stand-in for curl, first on PATH: it downloads nothing. What it prints is the stand-in
# install script CURL_MODE names: "ok" puts a stand-in fewer where the one-line install puts it
# and records Fewer as on in the store, as `fewer install` does; "noclaude" puts the program in,
# then stops as `fewer install` stops without Claude Code's `claude`; "fail" prints nothing and
# fails, as curl does with no network. Each script writes down that it ran and with what)
stand_in = os.path.join(WORK, "bin")
os.makedirs(stand_in)
CURL_ARGS = os.path.join(WORK, "curl-args")
RAN = os.path.join(WORK, "install-ran")
CURL_MODE = os.path.join(WORK, "curl-mode")
PUT = ("printf '%s\\n' \"stand-in install ran: $*\" >> 'RAN'\n"
       "mkdir -p \"$HOME/.local/bin\"\nprintf '#!/bin/sh\\necho \"fewer 9.9.9\"\\n' > \"$HOME/.local/bin/fewer\"\nchmod 755 \"$HOME/.local/bin/fewer\"\n"
       "echo 'Installed fewer 9.9.9 (a stand-in)'\n").replace("RAN", RAN)
with open(os.path.join(WORK, "install-ok.sh"), "w") as f:
    f.write(PUT + "mkdir -p \"$FEWER_HOME\"\nprintf 'savers.on = 2026-11-30T21:00:00\\n' >> \"$FEWER_HOME/config\"\n")
with open(os.path.join(WORK, "install-noclaude.sh"), "w") as f:
    # (as `fewer install` says it since 1.2.10: no claude on PATH, nor in an editor's extension)
    f.write(PUT + "cat <<'EOF'\nClaude Code's `claude` was not found on PATH or in a code editor's Claude Code extension: install Claude Code first, or set FEWER_CLAUDE_BIN to the claude program. When Claude Code is installed, run fewer install again (or, for fewer's MCP server alone: the command below).\n  claude mcp add --scope user fewer -- /home/u/.local/bin/fewer mcp\nEOF\nexit 1\n")
with open(os.path.join(stand_in, "curl"), "w") as f:
    f.write("#!/bin/sh\n# a stand-in for curl: nothing is downloaded\nprintf '%%s\\n' \"$*\" >> '%s'\nmode=$(cat '%s')\n"
            "if [ \"$mode\" = fail ]; then echo 'curl: (6) Could not resolve host: github.com' >&2; exit 6; fi\ncat '%s/install-'\"$mode\"'.sh'\n" % (CURL_ARGS, CURL_MODE, WORK))
os.chmod(os.path.join(stand_in, "curl"), 0o755)
# (a PATH with no curl at all: the system's sh and a few tools, linked)
nocurl = os.path.join(WORK, "nocurl")
os.makedirs(nocurl)
for prog in ("sh", "env", "uname", "git", "ps", "which"):
    for d in safe_env.SYSTEM_PATH:
        if os.path.exists(os.path.join(d, prog)):
            os.symlink(os.path.join(d, prog), os.path.join(nocurl, prog))
            break
proj = os.path.join(WORK, "proj")
os.makedirs(proj)
claude_dir = os.path.join(safe.home, ".claude")
os.makedirs(claude_dir)
PLUG = ["--plugin-dir", PLUGIN]


def cenv(**changes):
    base = dict(CLAUDE_CONFIG_DIR=claude_dir, ANTHROPIC_API_KEY="sk-ant-api03-plugin-check-not-a-key", ANTHROPIC_BASE_URL="http://127.0.0.1:%d" % srv.server_address[1],
                CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", DISABLE_AUTOUPDATER="1", DISABLE_TELEMETRY="1", TERM="xterm-256color",
                PATH=stand_in + ":" + ":".join(safe_env.SYSTEM_PATH))
    base.update(changes)
    return safe.env(**base)


def run_claude(args, env=None, timeout=180):
    n = len(REQS)
    r = subprocess.run([claude, *args], cwd=proj, env=env or cenv(), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return r.returncode, r.stdout, r.stderr, len(REQS) - n


def sdk(prompt, args, answer=None, env=None):
    """A session the way the VS Code extension and the Agent SDK run it: stream-json in and out,
    its questions sent to the caller (--permission-prompt-tool stdio), each AskUserQuestion
    answered with `answer` (None: refused). What it said, asked, and how often the mods asked
    for a redraw (ui_invalidate)."""
    n = len(REQS)
    p = subprocess.Popen([claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--permission-prompt-tool", "stdio", *args],
                         cwd=proj, env=env or cenv(), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    timer = threading.Timer(180, p.kill)
    timer.start()
    out = dict(asked=[], invalidates=0, result=None, texts=[])

    def send(o):
        p.stdin.write(json.dumps(o) + "\n")
        p.stdin.flush()

    send(dict(type="user", message=dict(role="user", content=[dict(type="text", text=prompt)])))
    for line in p.stdout:
        try:
            j = json.loads(line)
        except ValueError:
            continue
        kind = j.get("type")
        if kind == "system" and j.get("subtype") == "ui_invalidate":
            out["invalidates"] += 1
        if kind == "assistant":
            out["texts"] += [c.get("text", "") for c in (j.get("message") or {}).get("content") or [] if isinstance(c, dict)]
        if kind == "control_request" and (j.get("request") or {}).get("subtype") == "can_use_tool":
            req = j["request"]
            inp = dict(req.get("input") or {})
            if req.get("tool_name") == "AskUserQuestion":
                out["asked"] += [q.get("question", "") for q in inp.get("questions") or []]
            if req.get("tool_name") == "AskUserQuestion" and answer is not None:
                inp["answers"] = {q.get("question", ""): answer for q in inp.get("questions") or []}
                resp = dict(behavior="allow", updatedInput=inp)
            else:
                resp = dict(behavior="deny", message="not now")
            send(dict(type="control_response", response=dict(subtype="success", request_id=j.get("request_id"), response=resp)))
        if kind == "result":
            out["result"] = j.get("result")
            p.stdin.close()
    p.wait()
    timer.cancel()
    out["code"] = p.returncode
    out["requests"] = len(REQS) - n
    out["err"] = p.stderr.read()
    return out


def write_line(store, text):
    os.makedirs(store, exist_ok=True)
    with open(os.path.join(store, "line.json"), "w") as f:
        f.write(json.dumps(dict(v=1, text=text, at="2026-11-30T21:00:00Z")) + "\n")


def problems(debug):
    """The debug log's lines that say the fewer mod failed in some way."""
    text = open(debug).read() if os.path.exists(debug) else ""
    mine = [l for l in text.splitlines() if re.search(r"fewer@inline|fewer@fewer|\(fewer\)|fewer \(user|\] fewer: ", l)]
    return text, [l for l in mine if re.search(r"skipped|threw|refused|timed out|did not load|not loaded|crash|withheld|no implementation|fail|error", l, re.I)]


code, out, err, _ = run_claude(["--version"])
version = out.strip()
ok(code == 0 and version, "claude --version: %d %r %r" % (code, out, err[-300:]))

# ---------------------------------------------------------------------------- the files
cargo = open(os.path.join(REPO, "search", "Cargo.toml")).read()
fewer_version = re.search(r'^version = "([^"]+)"', cargo, re.M).group(1)
manifest = json.load(open(os.path.join(PLUGIN, ".claude-plugin", "plugin.json")))
plugin_version = manifest.get("version", "")
num = lambda v: tuple(int(p) for p in re.findall(r"\d+", v))
# (its users stay on its version until it changes: Fewer's, raised with each release; while the
# changes are not released yet, the release it comes with)
unreleased = next((l for l in open(os.path.join(REPO, "CHANGELOG.md")).read().splitlines() if l.startswith("## ")), "") == "## Unreleased"
ok(manifest.get("name") == "fewer" and (plugin_version == fewer_version or (unreleased and num(plugin_version) > num(fewer_version))), "plugin.json: name fewer, version %s (Fewer's, search/Cargo.toml) or, unreleased, a later one: %r" % (fewer_version, manifest))
market = json.load(open(os.path.join(REPO, ".claude-plugin", "marketplace.json")))
entries = market.get("plugins") or []
ok(market.get("name") == "fewer" and [(e.get("name"), e.get("source")) for e in entries] == [("fewer", "./plugin")] and "version" not in entries[0], "marketplace.json: fewer, one plugin fewer from ./plugin, its version from plugin.json: %r" % market)
files = sorted(os.path.relpath(os.path.join(d, n), PLUGIN) for d, _, ns in os.walk(PLUGIN) for n in ns)
ok(files == [".claude-plugin/plugin.json", "README.md", "hooks/fewer.mjs", "hooks/hooks.json", "icon.svg", "tests/fewer.test.ts"], "the plugin is thin, its mod and icon only: %r" % files)
ok(manifest.get("icon") == "./icon.svg", "plugin.json: the directory's icon, ./icon.svg: %r" % manifest.get("icon"))
hooks = json.load(open(os.path.join(PLUGIN, "hooks", "hooks.json")))
ok(hooks == dict(modules=["./fewer.mjs"]), "hooks.json names the mod and no settings hook: %r" % hooks)
readme = open(os.path.join(PLUGIN, "README.md")).read()
prose = re.sub(r"```.*?```", " ", readme, flags=re.S)
words = len(re.findall(r"[A-Za-z][A-Za-z'-]*", re.sub(r"`[^`]*`", " ", prose)))
ok(words >= 40, "plugin/README.md: 40 words or more outside code (%d)" % words)
ok("/plugin marketplace add hazemdawahi/fewer" in readme and "/plugin install fewer@fewer" in readme and SH_LINE in readme, "plugin/README.md: the install lines and what /fewer-install runs")
m = re.search(r"Fewer (\d+\.\d+\.\d+) or later", readme)
ok(m and (1, 2, 7) < num(m.group(1)) <= num(plugin_version), "plugin/README.md names the first Fewer that writes the line (after 1.2.7, not after the plugin's %s): %r" % (plugin_version, m and m.group(0)))

# ---------------------------------------------------------------------------- validate
code, out, err, _ = run_claude(["plugin", "validate", REPO])
ok(code == 0 and "Validation passed" in out and "marketplace.json" in out, "validate the marketplace: %d %r %r" % (code, out[-600:], err[-300:]))
code, out, err, _ = run_claude(["plugin", "validate", REPO, "--strict"])
ok(code == 0, "validate the marketplace --strict: %d %r %r" % (code, out[-600:], err[-300:]))
code, out, err, _ = run_claude(["plugin", "validate", PLUGIN, "--strict"])
ok(code == 0 and "Validation passed" in out, "validate the plugin --strict: %d %r %r" % (code, out[-600:], err[-300:]))
code, out, err, _ = run_claude(["plugin", "validate", "--help"])
directory = "not in this Claude Code"
if "--profile" in out:
    code, out, err, _ = run_claude(["plugin", "validate", PLUGIN, "--profile", "directory", "--json"])
    try:
        j = json.loads(out)
    except ValueError:
        j = dict()
    findings = (j.get("directory") or {}).get("findings") or []
    ok(code == 0 and j.get("success") is True, "validate the plugin --profile directory: %d %r %r" % (code, out[-600:], err[-300:]))
    ok(not [f for f in findings if f.get("blocking") or f.get("severity") == "error"], "the plugin directory's profile: nothing that blocks: %r" % findings)
    ok(not [f for f in findings if f.get("code") == "README_MISSING"], "the plugin directory's profile: the plugin's own README counts: %r" % findings)
    directory = "passed; its warnings: %s" % (", ".join("%s (%s)" % (f.get("code"), f.get("title")) for f in findings) or "none")
    code, out, err, _ = run_claude(["plugin", "validate", PLUGIN, "--strict", "--profile", "directory"])
    ok(code == 0, "validate the plugin --strict --profile directory (a warning fails it): %d %r %r" % (code, out[-600:], err[-300:]))

# ---------------------------------------------------------------------------- the plugin's own tests
before = files
code, out, err, _ = run_claude(["plugin", "test", PLUGIN], timeout=300)
m = re.search(r"(\d+) pass\s+(\d+) fail", out + err)
ok(code == 0 and m and int(m.group(1)) > 0 and m.group(2) == "0", "claude plugin test: %d %r %r" % (code, out[-900:], err[-300:]))
tests = "%s passed, %s failed" % (m.group(1), m.group(2)) if m else "?"
after = sorted(os.path.relpath(os.path.join(d, n), PLUGIN) for d, _, ns in os.walk(PLUGIN) for n in ns)
ok(after == before, "claude plugin test wrote nothing into plugin/: %r" % sorted(set(after) - set(before)))

# ---------------------------------------------------------------------------- a session loads it and reads the line
lines = os.path.join(WORK, "line-stores")
write_line(lines + "/with", "Fewer: on since Nov 29")
debug = os.path.join(WORK, "debug-session.txt")
s = sdk("hi PLUGIN-CHECK-SAME", [*PLUG, "--debug-file", debug], env=cenv(FEWER_HOME=lines + "/with"))
ok(s["code"] == 0 and s["result"] == "ok" and s["requests"] == 1, "a chat with the plugin: %r" % {k: s[k] for k in ("code", "result", "requests", "err")})
text, bad = problems(debug)
ok("hooks module fewer@inline loaded" in text, "the session loaded the plugin's mod (debug log)")
ok("$.command.register (fewer): /fewer-install listed" in text, "the session lists /fewer-install (debug log)")
ok(not bad, "no error of the plugin in the debug log: %r" % bad[:5])
ok(s["invalidates"] >= 1, "a line.json with a text: the mod read it and asked for a redraw")
with_plugin = [r for r in REQS if r.get("tools") and "PLUGIN-CHECK-SAME" in json.dumps(r.get("messages", []))]
s = sdk("hi PLUGIN-CHECK-SAME", [], env=cenv(FEWER_HOME=lines + "/with"))
plain = [r for r in REQS if r.get("tools") and "PLUGIN-CHECK-SAME" in json.dumps(r.get("messages", []))][len(with_plugin):]
same = lambda r: json.dumps([r.get("system"), r.get("tools"), r.get("messages")], sort_keys=True)
ok(len(with_plugin) == 1 and len(plain) == 1 and same(with_plugin[0]) == same(plain[0]), "a chat's request is the same with the plugin as without it (%s and %s characters)" % ([len(same(r)) for r in with_plugin], [len(same(r)) for r in plain]))
write_line(lines + "/off", "")
s = sdk("hi", PLUG, env=cenv(FEWER_HOME=lines + "/off"))
ok(s["code"] == 0 and s["invalidates"] == 0, "an empty text (Fewer off): no redraw asked, no line: %r" % {k: s[k] for k in ("code", "invalidates", "err")})
# (through HOME's .fewer, FEWER_HOME not set: an empty text there draws nothing; with no store at
# all, the mod has a line to show: Fewer is not installed)
write_line(os.path.join(safe.home, ".fewer"), "")
s = sdk("hi", PLUG, env=cenv(FEWER_HOME=None))
ok(s["code"] == 0 and s["invalidates"] == 0, "HOME's .fewer is Fewer's store when FEWER_HOME is not set: %r" % {k: s[k] for k in ("code", "invalidates", "err")})
shutil.rmtree(os.path.join(safe.home, ".fewer"))
s = sdk("hi", PLUG, env=cenv(FEWER_HOME=None))
ok(s["code"] == 0 and s["invalidates"] >= 1, "no store at all: the mod has a line (Fewer is not installed): %r" % {k: s[k] for k in ("code", "invalidates", "err")})

# ---------------------------------------------------------------------------- the chat's size
# (the band asked for as the VS Code extension asks for it: ui_render runs the mods' ui.render
# hooks for the surface and answers the tree they drew)
BAND_PROPS = dict(hasSurvey=False, isCollapsed=False, isWorking=False, maxRows=10, bodyColumns=95, scroll=dict(offset=0, bodyRows=10), view=dict())


def shown(tree):
    """The texts a drawing shows: each element's string children, joined."""
    if isinstance(tree, list):
        return [t for v in tree for t in shown(v)]
    if not isinstance(tree, dict):
        return []
    kids = tree.get("children")
    own = "".join(k for k in kids if isinstance(k, str)) if isinstance(kids, list) else ""
    return ([own] if own.strip() else []) + [t for v in tree.values() for t in shown(v)]


class Chat:
    """A session in stream-json whose prompts are sent one at a time (sdk() sends one): `prompt`
    waits for the reply, then for the mod's hook on it to settle (the debug log's line); `band`
    asks for the band and says what it shows. A tool's permission asked meanwhile is given."""

    def __init__(self, args, env, debug):
        self.debug = debug
        self.p = subprocess.Popen([claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--permission-prompt-tool", "stdio", "--debug-file", debug, *args],
                                  cwd=proj, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.timer = threading.Timer(600, self.p.kill)
        self.timer.start()
        self.out = queue.Queue()
        self.invalidates = 0
        self.asks = 0
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            self.out.put(line)
        self.out.put(None)

    def send(self, o):
        self.p.stdin.write(json.dumps(o) + "\n")
        self.p.stdin.flush()

    def wait(self, want, seconds=180):
        """The next message `want` is true of; None once the session ended, or after `seconds`."""
        end = time.time() + seconds
        while True:
            try:
                line = self.out.get(timeout=max(0.01, end - time.time()))
            except queue.Empty:
                return None
            if line is None:
                return None
            try:
                j = json.loads(line)
            except ValueError:
                continue
            req = j.get("request") or {}
            if j.get("type") == "system" and j.get("subtype") == "ui_invalidate":
                self.invalidates += 1
            elif j.get("type") == "control_request" and req.get("subtype") == "can_use_tool":
                self.send(dict(type="control_response", response=dict(subtype="success", request_id=j.get("request_id"), response=dict(behavior="allow", updatedInput=req.get("input") or dict()))))
            elif want(j):
                return j

    def settled(self, event):
        return (open(self.debug).read() if os.path.exists(self.debug) else "").count("hooks module fewer@inline %s settled" % event)

    def until(self, event, n, seconds=30):
        end = time.time() + seconds
        while self.settled(event) < n and time.time() < end:
            time.sleep(0.1)

    def prompt(self, text, event="session.measure"):
        """Sends a prompt; once its reply came, waits for the mod's `event` hook (None: none)."""
        n = self.settled(event) if event else 0
        self.send(dict(type="user", message=dict(role="user", content=[dict(type="text", text=text)])))
        r = self.wait(lambda j: j.get("type") == "result")
        if event:
            self.until(event, n + 1)
        return (r or {}).get("subtype")

    def band(self):
        self.asks += 1
        rid = "band-%d" % self.asks
        self.send(dict(type="control_request", request_id=rid, request=dict(subtype="ui_render", surface="vscode", component="AbovePrompt", instance_id=rid, props=BAND_PROPS)))
        j = self.wait(lambda j: j.get("type") == "control_response" and (j.get("response") or {}).get("request_id") == rid, 60)
        r = (j or {}).get("response") or {}
        return shown((r.get("response") or {}).get("tree")) if r.get("subtype") == "success" else ["no answer: %r" % (r or j)]

    def close(self):
        self.p.stdin.close()
        self.wait(lambda j: False)
        self.p.wait(timeout=60)
        self.timer.cancel()
        return self.p.returncode, self.p.stderr.read()


SAVED = "Fewer: on since Nov 29"
quiet = lambda n: "Fewer: this chat re-reads %s tokens a reply" % n
loud = lambda n: "Fewer: %s a reply; /clear when you start your next task" % n
size_store = os.path.join(WORK, "size-store")
write_line(size_store, SAVED)
debug = os.path.join(WORK, "debug-size.txt")
c = Chat(PLUG, cenv(FEWER_HOME=size_store), debug)
c.until("session.start", 1)
drawn_before = SAVED
for say, event, want in (("SIZE=99999", "session.measure", SAVED), ("SIZE=100000", "session.measure", quiet("100K")), ("SIZE=149999", "session.measure", quiet("150K")),
                         ("SIZE=150000", "session.measure", loud("150K")), ("SPAWN-HELPER SIZE=120000", "session.measure", quiet("120K")), ("SIZE=180000", "session.measure", loud("180K")),
                         ("/compact", None, SAVED), ("SIZE=160000", "session.measure", loud("160K")), ("/clear", "session.end", SAVED),
                         ("SIZE=5000", "session.measure", SAVED), ("SIZE=130000", "session.measure", quiet("130K"))):
    was = c.invalidates
    done = c.prompt(say if say.startswith("/") else "PLUGIN-CHECK-SIZE " + say, event)
    got = c.band()
    t0 = time.time()
    # (a compaction: no hook of the mod's hears it; its 30-second look sees the size gone)
    while say == "/compact" and got != [want] and time.time() - t0 < 45:
        time.sleep(1)
        got = c.band()
    what = "a compaction (%.0f s after it)" % (time.time() - t0) if say == "/compact" else "%s (%s)" % (say, event)
    ok(done == "success" and got == [want], "the chat's size: after %s the band shows %r: %s %r" % (what, want, done, got))
    if want != drawn_before:
        ok(c.invalidates > was, "the chat's size: after %s, its new text asked for a redraw (%d asked)" % (what, c.invalidates - was))
    drawn_before = want
ok(HELPERS == [HELPER_SIZE], "the helper ran, its reply reading %d tokens: %r" % (HELPER_SIZE, HELPERS))
code, err = c.close()
text, bad = problems(debug)
ok(code == 0 and not bad, "the chat's size: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))
# a resumed chat: its size before its first reply, then the next reply's
debug = os.path.join(WORK, "debug-size-resumed.txt")
c = Chat([*PLUG, "--continue"], cenv(FEWER_HOME=size_store), debug)
c.until("session.start", 1)
first = c.band()
done = c.prompt("PLUGIN-CHECK-SIZE SIZE=7000")
then = c.band()
code, err = c.close()
ok(code == 0 and first == [quiet("130K")] and done == "success" and then == [SAVED], "a resumed chat (--continue): its size before its first reply, %r, then %r: %d %r" % (first, then, code, err[-300:]))
# Fewer off: no line, whatever the size
write_line(lines + "/off", "")
c = Chat(PLUG, cenv(FEWER_HOME=lines + "/off"), os.path.join(WORK, "debug-size-off.txt"))
done = c.prompt("PLUGIN-CHECK-SIZE SIZE=180000")
got = c.band()
code, err = c.close()
ok(code == 0 and done == "success" and not [t for t in got if "Fewer" in t or "/clear" in t], "Fewer off: no line at 180K tokens a reply: %r %d %r" % (got, code, err[-300:]))

# ---------------------------------------------------------------------------- fresh chats after background work
# (1.3; the session as the VS Code extension runs it) With autoclear on, `busy = off`, and a chat
# that re-reads 90,000 tokens a reply: a message stays in the chat while a command the reply
# started in the background still runs; once it has ended and Claude Code's notification of it is
# in the chat, the next message goes to a fresh chat. The same when it ended while Claude was still
# working. (`busy = off`: by default a message goes to a fresh chat while work runs too, below)
auto_store = os.path.join(WORK, "auto-store")
write_line(auto_store, SAVED)
with open(os.path.join(auto_store, "config"), "w") as f:
    f.write("autoclear = on\nbusy = off\n")


def user_texts(req):
    return [json.dumps(m.get("content")) for m in req.get("messages") or [] if m.get("role") == "user"]


def carried(mark):
    """Of the newest request whose newest message holds `mark`: whether it holds the chat before
    too (a BG-COMMAND prompt); None while no request holds the mark."""
    for req in reversed(REQS):
        texts = user_texts(req)
        if texts and mark in texts[-1]:
            return any("BG-COMMAND" in t for t in texts[:-1])
    return None


def notices(since=0):
    """The background tasks that Claude Code's notifications, in the requests from the `since`th,
    say have ended (a notification that starts a turn is a message of the person's side; one
    folded into a running turn is in the "system" message that follows the tool results)."""
    found = set()
    for req in REQS[since:]:
        for t in [json.dumps(m.get("content")) for m in req.get("messages") or []]:
            for part in t.split("<task-notification>")[1:]:
                m = re.search(r"<task-id>([^<]*)</task-id>", part)
                if m and re.search(r"<status>(completed|failed|killed)</status>", part):
                    found.add(m.group(1))
    return found


def ask(c, text, mark, seconds=60):
    """Sends a prompt and waits until a request holds it: whether the chat before came with it."""
    c.send(dict(type="user", message=dict(role="user", content=[dict(type="text", text=text)])))
    end = time.time() + seconds
    while carried(mark) is None and time.time() < end:
        c.wait(lambda j: j.get("type") == "result", 1)
    return carried(mark)


def calm(c, seconds=3):
    """Waits until no turn has ended for `seconds` (a tool's permission asked meanwhile is given)."""
    last, since = c.settled("turn.complete"), time.time()
    while time.time() - since < seconds:
        c.wait(lambda j: False, 0.5)
        now = c.settled("turn.complete")
        if now != last:
            last, since = now, time.time()
    return last


debug = os.path.join(WORK, "debug-auto.txt")
c = Chat(PLUG, cenv(FEWER_HOME=auto_store), debug)
c.until("session.start", 1)
done = c.prompt("PLUGIN-CHECK-AUTO BG-COMMAND GATE=gate-one SIZE=90000: start the command", "turn.complete")
stayed = ask(c, "PLUGIN-CHECK-AUTO STAY-ONE SIZE=90000: say whether it still runs", "STAY-ONE")
calm(c)
ok(done == "success" and stayed is True and not notices(), "fresh chats after background work: while the command runs, the next message stays in the chat: %s %r %r" % (done, stayed, sorted(notices())))
# the command ends: Claude Code's notification of it, a turn of its own
with open(os.path.join(WORK, "gate-one"), "w"):
    pass
end = time.time() + 60
while len(notices()) < 1 and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
calm(c)
ok(len(notices()) == 1, "fresh chats after background work: the command ended and Claude Code's notification says so in the chat: %r" % sorted(notices()))
# (each message that goes to a fresh chat says SIZE=20000, so the fresh chat starts small as a real
# one does: one whose first request read 80,000 stays until it has grown 30,000, one fresh chat
# after another, none)
moved = ask(c, "PLUGIN-CHECK-AUTO MOVE-ONE SIZE=20000: now review the parser module", "MOVE-ONE")
turns = calm(c)
ok(moved is False, "fresh chats after background work: once it has ended, the next message goes to a fresh chat (the chat before came with it: %r)" % moved)
# the same, the command ending while Claude still works (its notification into the running turn)
c.send(dict(type="user", message=dict(role="user", content=[dict(type="text", text="PLUGIN-CHECK-AUTO BG-COMMAND BG-MID GATE=gate-two SIZE=90000: start both commands")])))
end = time.time() + 90
while len(notices()) < 2 and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
turns = calm(c) - turns
moved = ask(c, "PLUGIN-CHECK-AUTO MOVE-TWO SIZE=20000: now review the lexer module", "MOVE-TWO")
calm(c)
ok(len(notices()) == 2 and moved is False, "fresh chats after background work: a command that ended while Claude worked (%d turn(s) ended meanwhile): the next message goes to a fresh chat (the chat before came with it: %r; ended: %r)" % (turns, moved, sorted(notices())))
# a monitor stopped at its time limit: no notification comes into the chat (Claude Code's own
# stream says "stopped"), and from the end of the next reply, where Claude Code no longer lists it,
# the next message goes to a fresh chat
c.prompt("PLUGIN-CHECK-AUTO BG-MONITOR SIZE=90000: start the monitor", "turn.complete")
time.sleep(3)
ask(c, "PLUGIN-CHECK-AUTO STAY-MON SIZE=90000: say whether it still runs", "STAY-MON")
calm(c)
moved = ask(c, "PLUGIN-CHECK-AUTO MOVE-THREE SIZE=90000: now review the tokens module", "MOVE-THREE")
calm(c)
ok("monitor" in BG_SENT and len(notices()) == 2 and moved is False, "fresh chats after background work: a monitor stopped at its time limit, with no notification: the next message goes to a fresh chat (the chat before came with it: %r; ended: %r)" % (moved, sorted(notices())))
# (what each request of this part held, for reading after a failure: its messages, a line each)
with open(os.path.join(WORK, "auto-requests.jsonl"), "w") as f:
    for i, req in enumerate(REQS):
        if any("PLUGIN-CHECK-AUTO" in t for t in user_texts(req)):
            f.write(json.dumps(dict(request=i, messages=req.get("messages"))) + "\n")
try:
    code, err = c.close()
except subprocess.TimeoutExpired:
    # (a session that does not end is a failure, never a check that hangs)
    c.p.kill()
    c.timer.cancel()
    code, err = -9, "the session did not end within 60 seconds of its input closing"
text, bad = problems(debug)
# (the plugin's own /clear and its sending the message again do not run its own hooks: no fault)
bad = [l for l in bad if "skipped: re-entry (the plugin's own code raised it" not in l]
ok(code == 0 and not bad, "fresh chats after background work: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))

# ---------------------------------------------------------------------------- the fresh chat while work runs
# (1.3, the default: no `busy` line; the session as the VS Code extension runs it) A reply read
# 90,000 tokens while a command and a helper the chat started in the background still run: the
# next message stays in the chat while the helper runs (its job is in this chat alone), and the
# helper's report comes into it. Then the next message goes to a fresh chat, whose first request
# holds nothing of the chat before and the plugin's lines naming the command. That request read
# 120,000 tokens (as a long carry-over would), so the messages typed there stay until the chat has
# grown 30,000 past it (one fresh chat after another, none): one sent at 120,000 and one at 125,000
# (that one went to a fresh chat before this guard grew); the command's end comes into the fresh
# chat between them. Once a reply there read 150,000, the next goes to a second fresh chat, told of
# nothing (nothing runs)
fresh_store = os.path.join(WORK, "fresh-store")
write_line(fresh_store, SAVED)
with open(os.path.join(fresh_store, "config"), "w") as f:
    f.write("savers.on = 2026-12-04\n")
FRESH_OLD = "PLUGIN-CHECK-FRESH-OLD"


def took(mark):
    """The main chat's request that took a message holding `mark` (the first with tools whose newest
    message holds it); None while none came."""
    for req in REQS:
        texts = user_texts(req)
        if req.get("tools") and texts and mark in texts[-1]:
            return req
    return None


def sent(c, text, mark, seconds=90):
    """Sends a prompt and waits until a request took it, then until no turn has ended for 3 seconds:
    that request's messages, as text ('' if none came)."""
    c.send(dict(type="user", message=dict(role="user", content=[dict(type="text", text=text)])))
    end = time.time() + seconds
    while took(mark) is None and time.time() < end:
        c.wait(lambda j: j.get("type") == "result", 1)
    calm(c)
    return json.dumps(took(mark) or "")


def told(req_text):
    """The plugin's lines in a fresh chat's first request: the kinds of the work it names."""
    m = re.search(r"Fewer: this fresh chat goes on from a longer one[^\"]*", req_text)
    return sorted(re.findall(r"\\n- (\w+) ", m.group(0))) if m else None


debug = os.path.join(WORK, "debug-fresh.txt")
c = Chat(PLUG, cenv(FEWER_HOME=fresh_store), debug)
c.until("session.start", 1)
first = len(REQS)
started = [c.prompt("%s BG-COMMAND GATE=gate-fresh-c SIZE=50000: start the command" % FRESH_OLD, "turn.complete"),
           c.prompt("%s FRESH-AGENT SIZE=90000: start the helper" % FRESH_OLD, "turn.complete")]
calm(c)
moved = sent(c, "PLUGIN-CHECK-FRESH MOVE-FRESH SIZE=120000: now tell me about the parser module please", "MOVE-FRESH")
ok(started == ["success", "success"] and moved and FRESH_OLD not in moved and told(moved) == ["shell", "subagent"] and not notices(first),
   "the fresh chat while work runs (the default): from 90K a reply, with a command and a helper running, the next message goes to a fresh chat that holds nothing of the chat before and is told of both: %r %r %r" % (started, told(moved), sorted(notices(first))))
# the helper hands off there: its report comes into the fresh chat, with the job it was given
mark = len(REQS)
with open(os.path.join(WORK, "gate-fresh-h"), "w"):
    pass
end = time.time() + 90
reports = []
while not reports and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
    reports = [json.dumps(r.get("messages")) for r in REQS[mark:] if r.get("tools") and "FRESH-HELPER-REPORT" in json.dumps(user_texts(r))]
calm(c)
JOB_TOLD = "this helper was started in the chat before this fresh one, so the original job its note names is not in this chat"
ok(reports and "MOVE-FRESH" in reports[0] and FRESH_OLD not in reports[0] and JOB_TOLD in reports[0] and "up to the line (end of the original job): give the new helper this job and the note above.\\nFRESH-HELPER-JOB: wait for the gate, then report\\n(end of the original job)" in reports[0],
   "the fresh chat while work runs: the helper's handoff came into the fresh chat with the job it was given, whole: %r" % ([("MOVE-FRESH" in t, FRESH_OLD in t, JOB_TOLD in t) for t in reports],))
# (the ends so far: the helper's alone; the command still runs)
helper_ended = notices(first)
ok(len(helper_ended) == 1, "the fresh chat while work runs: the helper's end alone came so far: %r" % sorted(helper_ended))
stayed = sent(c, "PLUGIN-CHECK-FRESH STAY-FRESH SIZE=125000: say what the parser module does", "STAY-FRESH")
ok("MOVE-FRESH" in stayed, "the fresh chat while work runs: its first request read 120K, and the next message typed there stays in it (one fresh chat after another, none): %r" % ("MOVE-FRESH" in stayed,))
# the command ends: its notification comes into the fresh chat
mark = len(REQS)
with open(os.path.join(WORK, "gate-fresh-c"), "w"):
    pass
end = time.time() + 60
while not notices(mark) and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
calm(c)
ended = [json.dumps(r.get("messages")) for r in REQS[mark:] if "<task-notification>" in json.dumps(user_texts(r)[-1:]) and "FRESH-HELPER-JOB" not in json.dumps(user_texts(r)[:1])]
ok(len(notices(mark) - helper_ended) == 1 and ended and "MOVE-FRESH" in ended[0] and FRESH_OLD not in ended[0], "the fresh chat while work runs: the command's end came into the fresh chat: %r %r" % (sorted(notices(mark)), [("MOVE-FRESH" in t, FRESH_OLD in t) for t in ended]))
# answered at 125K, under 30K past its first request: the next message typed there stays too
grown = sent(c, "PLUGIN-CHECK-FRESH GROW-FRESH SIZE=150000: say what the lexer module does", "GROW-FRESH")
ok("MOVE-FRESH" in grown, "the fresh chat while work runs: answered at 125K, under 30K past its first request of 120K, the next message typed there stays in it too: %r" % ("MOVE-FRESH" in grown,))
# that one answered at 150K: the next message goes to a second fresh chat, told of nothing
again = sent(c, "PLUGIN-CHECK-FRESH AGAIN-FRESH SIZE=20000: now look at the lexer module please", "AGAIN-FRESH")
ok(again and "MOVE-FRESH" not in again and FRESH_OLD not in again and told(again) is None, "the fresh chat while work runs: once a reply there read 150K, 30K past its first request, the next message goes to a second fresh chat, told of nothing as nothing runs: %r" % (told(again),))
try:
    log = [n.get("what") for n in json.load(open(os.path.join(fresh_store, "plugin-log.json"))) if n.get("what", "").startswith("busy ")]
except (OSError, ValueError):
    log = []
ok(log == ["busy fresh: 90000 tokens a reply before, 120000 after"], "the fresh chat while work runs: the plugin's log has the fresh chat's sizes before and after: %r" % log)
with open(os.path.join(WORK, "fresh-requests.jsonl"), "w") as f:
    for i, req in enumerate(REQS[first:]):
        f.write(json.dumps(dict(request=first + i, agent=bool(user_texts(req)) and "FRESH-HELPER-JOB" in user_texts(req)[0], messages=req.get("messages"))) + "\n")
try:
    code, err = c.close()
except subprocess.TimeoutExpired:
    c.p.kill()
    c.timer.cancel()
    code, err = -9, "the session did not end within 60 seconds of its input closing"
text, bad = problems(debug)
bad = [l for l in bad if "skipped: re-entry (the plugin's own code raised it" not in l]
ok(code == 0 and not bad, "the fresh chat while work runs: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))


def helper_parts(needle):
    """The chat of the background helper whose job holds `needle`, in the parts a /clear split it
    into, as Fewer's hooks find them (helper_parts in search/src/hook.rs): from the part under the
    fresh chat, whose first line names a parent, back through the part of the same name under
    another chat of the same project folder that holds that parent's line; and every file of
    that name."""
    every = [os.path.join(root, name) for root, dirs, files in os.walk(os.path.join(claude_dir, "projects")) for name in files if os.path.basename(root) == "subagents" and name.endswith(".jsonl")]
    names = set(os.path.basename(p) for p in every if needle in open(p).read())
    same = [p for p in every if os.path.basename(p) in names]
    first = lambda p: json.loads(open(p).readline() or "{}").get("parentUuid")
    parts = [p for p in same if first(p)][:1]
    while parts and first(parts[0]):
        project = os.path.dirname(os.path.dirname(os.path.dirname(parts[0])))
        before = [p for p in same if p not in parts and os.path.dirname(os.path.dirname(os.path.dirname(p))) == project and ('"uuid":"%s"' % first(parts[0])) in open(p).read()]
        if not before:
            break
        parts.insert(0, before[0])
    return parts, same


# (the helper's chat: its job in the chat before's part, its handoff in the fresh chat's, both found)
parts, same = helper_parts("FRESH-HELPER-JOB: wait for the gate")
ok(len(parts) == 2 and sorted(parts) == sorted(same) and "FRESH-HELPER-JOB" in open(parts[0]).readline() and "FRESH-HELPER-REPORT" in open(parts[1]).read() and "FRESH-HELPER-REPORT" not in open(parts[0]).read(),
   "the fresh chat while work runs: the helper's chat is found in its two parts, from the fresh chat's path back to the chat before's: %r" % [os.path.relpath(p, claude_dir) for p in same])

# ---------------------------------------------------------------------------- two fresh chats while the same work runs
# (1.3, the default: no `busy` line) A command, a helper and a monitor with a time limit, started in
# the background, run through two fresh chats in a row: the second is made while all three still
# run. That holds only if Claude Code's own list at a reply's end in a fresh chat (the Stop event's
# background_tasks) still names the work started before its /clear. Each fresh chat holds nothing
# of the chat before it and is told of the three, the monitor with its time limit; the helper's
# handoff then comes into the second with the job it was given in the first chat, whole; and Fewer's
# own program (`fewer hook agent-job`, for a fresh helper whose job holds that note) finds the
# helper's chat in its parts from the second fresh chat's path, on Claude Code's real files (the
# mark of a helper asked for its handoff, which agent-size writes, made here: this helper's note is
# the made-up API's). The command's end comes into the second fresh chat too
twice_store = os.path.join(WORK, "twice-store")
write_line(twice_store, SAVED)
with open(os.path.join(twice_store, "config"), "w") as f:
    f.write("savers.on = 2026-12-04\n")
TWICE_OLD = "PLUGIN-CHECK-TWICE-OLD"
LIMIT = r"\(started [0-9: -]+ UTC: it ends when its command exits, TaskStop or the user stops it, or by [0-9: -]+ UTC at the latest, its time limit"
debug = os.path.join(WORK, "debug-twice.txt")
c = Chat(PLUG, cenv(FEWER_HOME=twice_store), debug)
c.until("session.start", 1)
first = len(REQS)
started = [c.prompt("%s BG-COMMAND GATE=gate-twice-c SIZE=50000: start the command" % TWICE_OLD, "turn.complete"),
           c.prompt("%s TWICE-AGENT SIZE=60000: start the helper" % TWICE_OLD, "turn.complete"),
           c.prompt("%s LONG-MONITOR SIZE=90000: start the monitor" % TWICE_OLD, "turn.complete")]
calm(c)
one = sent(c, "PLUGIN-CHECK-TWICE TWICE-FIRST SIZE=100000: now tell me about the parser module please", "TWICE-FIRST")
ok(started == ["success"] * 3 and ("monitor", "long") in BG_SENT and one and TWICE_OLD not in one and told(one) == ["monitor", "shell", "subagent"] and re.search(LIMIT, one) and not notices(first),
   "two fresh chats while the same work runs: from 90K a reply, with a command, a helper and a monitor running, the next message goes to a fresh chat that holds nothing of the chat before and is told of the three, the monitor with its time limit: %r %r %r %r" % (started, told(one), bool(re.search(LIMIT, one)), sorted(notices(first))))
grow = sent(c, "PLUGIN-CHECK-TWICE TWICE-GROW SIZE=135000: say what the parser module does", "TWICE-GROW")
ok("TWICE-FIRST" in grow, "two fresh chats while the same work runs: its first request read 100K, and the next message typed there stays in it: %r" % ("TWICE-FIRST" in grow,))
two = sent(c, "PLUGIN-CHECK-TWICE TWICE-SECOND SIZE=20000: now look at the lexer module please", "TWICE-SECOND")
ok(two and "TWICE-FIRST" not in two and TWICE_OLD not in two and told(two) == ["monitor", "shell", "subagent"] and re.search(LIMIT, two) and not notices(first),
   "two fresh chats while the same work runs: once a reply in the fresh chat read 135K, the next message goes to a second fresh chat, told of the same three still running (Claude Code's list in the first fresh chat named the work started before its /clear): %r %r %r" % (told(two), bool(re.search(LIMIT, two)), sorted(notices(first))))
# the helper hands off in the second fresh chat: its report comes there, with the job it was given
mark = len(REQS)
with open(os.path.join(WORK, "gate-twice-h"), "w"):
    pass
end = time.time() + 90
reports = []
while not reports and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
    reports = [json.dumps(r.get("messages")) for r in REQS[mark:] if r.get("tools") and "TWICE-HELPER-REPORT" in json.dumps(user_texts(r))]
calm(c)
ok(reports and "TWICE-SECOND" in reports[0] and "TWICE-FIRST" not in reports[0] and TWICE_OLD not in reports[0] and JOB_TOLD in reports[0] and "up to the line (end of the original job): give the new helper this job and the note above.\\nTWICE-HELPER-JOB: wait for the gate, then report\\n(end of the original job)" in reports[0],
   "two fresh chats while the same work runs: the helper's handoff came into the second fresh chat with the job it was given in the first chat, whole: %r" % ([("TWICE-SECOND" in t, "TWICE-FIRST" in t, JOB_TOLD in t) for t in reports],))
# Fewer's own program, from the second fresh chat's path: the helper's chat in its parts, the
# part under the chat it started in first (its job), the part under the second fresh chat last
# (its report), and one under the first fresh chat between them, where it wrote any there
mains = [os.path.join(root, name) for root, dirs, files in os.walk(os.path.join(claude_dir, "projects")) for name in files if name.endswith(".jsonl") and os.path.basename(root) != "subagents" and "subagents" not in root.split(os.sep)]
held = lambda word, before: [p for p in mains if word in open(p).read() and p not in before]
# (a chat file may hold the message typed there that was moved to the next fresh chat too)
chats = [held(TWICE_OLD, [])]
chats.append(held("TWICE-FIRST", chats[0]))
chats.append(held("TWICE-SECOND", chats[0] + chats[1]))
own = lambda chat: os.path.join(chat[:-len(".jsonl")], "subagents")
names = [n for n in (os.listdir(own(chats[0][0])) if len(chats[0]) == 1 and os.path.isdir(own(chats[0][0])) else []) if "TWICE-HELPER-JOB" in open(os.path.join(own(chats[0][0]), n)).readline()]
parts = [os.path.join(own(ch[0]), names[0]) for ch in chats if len(ch) == 1 and names and os.path.isfile(os.path.join(own(ch[0]), names[0]))]
record = ""
if [len(ch) for ch in chats] == [1, 1, 1] and len(names) == 1 and parts:
    os.makedirs(os.path.join(twice_store, "handoffs"), exist_ok=True)
    open(os.path.join(twice_store, "handoffs", names[0][len("agent-"):-len(".jsonl")]), "w").close()
    job_in = dict(session_id="twice", transcript_path=chats[2][0], cwd=proj, hook_event_name="PreToolUse", tool_name="Agent",
                  tool_input=dict(description="go on", prompt="TWICE-HELPER-JOB: wait for the gate, then report\n\nThe helper before you stopped with this note:\n" + TWICE_HANDOFF, subagent_type="general-purpose"))
    r = subprocess.run([SEARCH, "hook", "agent-job"], cwd=proj, env=safe.env(FEWER_HOME=twice_store), input=json.dumps(job_in), capture_output=True, text=True, timeout=120)
    try:
        record = json.loads(r.stdout)["hookSpecificOutput"]["updatedInput"]["prompt"]
    except (ValueError, KeyError, TypeError):
        record = r.stdout + r.stderr
whole = "Its whole chat, word for word: %s (" % " then ".join(parts)
ok(len(parts) >= 2 and parts[0].startswith(own(chats[0][0])) and parts[-1].startswith(own(chats[2][0])) and "TWICE-HELPER-REPORT" in open(parts[-1]).read() and "TWICE-HELPER-REPORT" not in open(parts[0]).read()
   and "fewer's record of the helper before you (it handed off; agent %s)" % names[0][len("agent-"):-len(".jsonl")] in record and whole in record,
   "two fresh chats while the same work runs: Fewer's own program finds the helper's chat in its parts from the second fresh chat's path, the chat it started in first: %r %r" % ([os.path.relpath(p, claude_dir) for p in parts], record[-700:]))
# the command ends: its notification comes into the second fresh chat (the helper's, which the
# chat's later requests hold too, left out); then the monitor's command exits, and the session
# ends well
helper_ended = notices(first)
mark = len(REQS)
with open(os.path.join(WORK, "gate-twice-c"), "w"):
    pass
end = time.time() + 60
while not notices(mark) - helper_ended and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
calm(c)
ended = [json.dumps(r.get("messages")) for r in REQS[mark:] if "<task-notification>" in json.dumps(user_texts(r)[-1:]) and "TWICE-HELPER-JOB" not in json.dumps(user_texts(r)[:1])]
ok(len(helper_ended) == 1 and len(notices(mark) - helper_ended) == 1 and ended and "TWICE-SECOND" in ended[0] and "TWICE-FIRST" not in ended[0], "two fresh chats while the same work runs: the command's end came into the second fresh chat: %r %r %r" % (sorted(helper_ended), sorted(notices(mark)), [("TWICE-SECOND" in t, "TWICE-FIRST" in t) for t in ended]))
with open(os.path.join(WORK, "gate-twice-m"), "w"):
    pass
calm(c, 5)
try:
    log = [n.get("what") for n in json.load(open(os.path.join(twice_store, "plugin-log.json"))) if n.get("what", "").startswith("busy ")]
except (OSError, ValueError):
    log = []
ok(log == ["busy fresh: 90000 tokens a reply before, 100000 after", "busy fresh: 135000 tokens a reply before, 20000 after"], "two fresh chats while the same work runs: the plugin's log has each fresh chat's sizes before and after: %r" % log)
with open(os.path.join(WORK, "twice-requests.jsonl"), "w") as f:
    for i, req in enumerate(REQS[first:]):
        f.write(json.dumps(dict(request=first + i, agent=bool(user_texts(req)) and "TWICE-HELPER-JOB" in user_texts(req)[0], messages=req.get("messages"))) + "\n")
try:
    code, err = c.close()
except subprocess.TimeoutExpired:
    c.p.kill()
    c.timer.cancel()
    code, err = -9, "the session did not end within 60 seconds of its input closing"
text, bad = problems(debug)
bad = [l for l in bad if "skipped: re-entry (the plugin's own code raised it" not in l]
ok(code == 0 and not bad, "two fresh chats while the same work runs: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))

# ---------------------------------------------------------------------------- the fresh chat while a workflow's agents run
# (1.3, the default: no `busy` line) A workflow's agents report to their workflow, never to the main
# chat, and Claude Code 2.1.332 raises each as a helper in the foreground (agent.spawn: background
# false, with its workflow's run and its index), lists the workflow alone among the work in flight at
# a reply's end and raises no report for them: so they hold no message, and the workflow's task
# carries them. Two monitors asked for as persistent (no time limit) run meanwhile, and hold none
# either: Claude Code 2.1.332 gives each a time limit all the same (its answer: "expires in 5m"; a
# monitor is bounded unless its flag tengu_breezy_crescent is off), and the fresh chat is told of
# each with it. The workflow's first agent waits through the first fresh
# chat; there it ends and two agents start at once, after the last reply's end, and wait through the
# second. The workflow's end comes into the second fresh chat, its result holding each agent's
# report; each agent's own chat, split by each /clear, holds its job and its report
wf_store = os.path.join(WORK, "wf-store")
write_line(wf_store, SAVED)
with open(os.path.join(wf_store, "config"), "w") as f:
    f.write("savers.on = 2026-12-04\n")
WF_OLD = "PLUGIN-CHECK-WFBUSY-OLD"


def wf_agent(gate):
    """Whether the workflow's agent that waits for `gate` has asked the API."""
    return any(user_texts(r) and WF_JOB in user_texts(r)[0] and ("WAIT-FOR=%s" % gate) in user_texts(r)[0] for r in REQS)


def wf_told(req_text):
    """The plugin's lines in a fresh chat's first request: the workflow's task id they name, and
    how many monitors they tell with a time limit and as persistent."""
    m = re.search(r"Fewer: this fresh chat goes on from a longer one[^\"]*", req_text)
    w = re.search(r"\\n- workflow (\w+): wfbusy: three agents wait for their gates", m.group(0)) if m else None
    return (w.group(1) if w else None, m.group(0).count("at the latest, its time limit") if m else 0, m.group(0).count("persistent: no time limit") if m else 0)


def wf_wait(c, cond, seconds=90):
    end = time.time() + seconds
    while not cond() and time.time() < end:
        c.wait(lambda j: j.get("type") == "result", 1)
    return cond()


debug = os.path.join(WORK, "debug-wfbusy.txt")
# (Fewer's program found, as an installed Fewer is: it gives a workflow's agent its job)
c = Chat(PLUG, cenv(FEWER_HOME=wf_store, FEWER_BIN_DIR=os.path.dirname(SEARCH)), debug)
c.until("session.start", 1)
first = len(REQS)
started = [c.prompt("%s WFBUSY-MONITORS SIZE=50000: start the two monitors" % WF_OLD, "turn.complete"),
           c.prompt("%s WFBUSY-RUN SIZE=90000: run the workflow" % WF_OLD, "turn.complete")]
wf_wait(c, lambda: wf_agent("gate-wf-1"))
calm(c)
one = sent(c, "PLUGIN-CHECK-WFBUSY WFBUSY-MOVE-ONE SIZE=20000: now tell me about the parser module please", "WFBUSY-MOVE-ONE")
named = wf_told(one)
wf_before = [json.dumps(r.get("messages")) for r in REQS[first:] if WF_OLD in json.dumps(r.get("messages"))][-1:]
bounded = len(re.findall(r"Monitor started \(task \w+, expires in 5m", wf_before[0])) if wf_before else 0
ok(started == ["success"] * 2 and ("monitor", "wf-2") in BG_SENT and "workflow" in BG_SENT and wf_agent("gate-wf-1") and one and WF_OLD not in one and told(one) == ["monitor", "monitor", "workflow"] and named[0] and named[1:] == (2, 0) and bounded == 2 and not notices(first),
   "the fresh chat while a workflow's agents run: from 90K a reply, while a workflow's agent and two monitors asked for as persistent run (Claude Code's answer to each: expires in 5m), the next message goes to a fresh chat that holds nothing of the chat before and is told of the workflow by its task id and of each monitor with that time limit: %r %r %r %d %r" % (started, told(one), named, bounded, sorted(notices(first))))
grow = sent(c, "PLUGIN-CHECK-WFBUSY WFBUSY-GROW SIZE=90000: say what the parser module does", "WFBUSY-GROW")
# the first agent ends; two start at once, after the last reply's end
with open(os.path.join(WORK, "gate-wf-1"), "w"):
    pass
both = wf_wait(c, lambda: wf_agent("gate-wf-2") and wf_agent("gate-wf-3"))
calm(c)
two = sent(c, "PLUGIN-CHECK-WFBUSY WFBUSY-MOVE-TWO SIZE=20000: now look at the lexer module please", "WFBUSY-MOVE-TWO")
ok("WFBUSY-MOVE-ONE" in grow and both and two and "WFBUSY-MOVE-ONE" not in two and WF_OLD not in two and told(two) == ["monitor", "monitor", "workflow"] and wf_told(two) == named and not notices(first),
   "the fresh chat while a workflow's agents run: two of its agents started at once after the last reply's end, and once a reply in the fresh chat read 90K the next message goes to a second fresh chat, told of the same workflow and monitors: %r %r %r %r" % ("WFBUSY-MOVE-ONE" in grow, both, wf_told(two), sorted(notices(first))))
# the two agents end: the workflow's end comes into the second fresh chat, with each agent's report
mark = len(REQS)
for gate in ("gate-wf-2", "gate-wf-3"):
    with open(os.path.join(WORK, gate), "w"):
        pass
wf_wait(c, lambda: notices(mark))
calm(c)
ended = [json.dumps(r.get("messages")) for r in REQS[mark:] if "<task-notification>" in json.dumps(user_texts(r)[-1:])]
reports = ["WFBUSY-AGENT-REPORT gate-wf-%d done" % n for n in (1, 2, 3)]
ok(named[0] and sorted(notices(mark)) == [named[0]] and ended and "WFBUSY-MOVE-TWO" in ended[0] and "WFBUSY-MOVE-ONE" not in ended[0] and all(r in ended[0] for r in reports),
   "the fresh chat while a workflow's agents run: the workflow's end came into the second fresh chat, its result holding each agent's report: %r %r" % (sorted(notices(mark)), [("WFBUSY-MOVE-TWO" in t, "WFBUSY-MOVE-ONE" in t, [r in t for r in reports]) for t in ended]))
# (each agent's own chat as Claude Code keeps it, with the workflow's run, in the parts each /clear
# split it into: its job, its report, and its .meta.json's inWorkflowRun)
wf_parts = dict()
for root, dirs, files in os.walk(os.path.join(claude_dir, "projects")):
    if os.path.basename(os.path.dirname(root)) == "workflows":
        for n in files:
            if n.startswith("agent-") and n.endswith(".jsonl"):
                wf_parts.setdefault(n, []).append(os.path.join(root, n))
kept = []
for n, ps in wf_parts.items():
    whole = "".join(open(p).read() for p in ps)
    g = re.search(r"WAIT-FOR=(gate-wf-\d)", whole)
    if g and WF_JOB in whole:
        metas = [json.load(open(p[:-len(".jsonl")] + ".meta.json")) for p in ps if os.path.exists(p[:-len(".jsonl")] + ".meta.json")]
        kept.append((g.group(1), len(ps), ("WFBUSY-AGENT-REPORT %s done" % g.group(1)) in whole, any(m.get("inWorkflowRun") is True for m in metas)))
ok(sorted(kept) == [("gate-wf-%d" % n, 2, True, True) for n in (1, 2, 3)], "the fresh chat while a workflow's agents run: each agent's own chat, in the two parts a /clear split it into, holds its job and its report, its .meta.json inWorkflowRun: %r" % sorted(kept))
with open(os.path.join(WORK, "gate-wf-m"), "w"):
    pass
calm(c, 5)
try:
    log = [n.get("what") for n in json.load(open(os.path.join(wf_store, "plugin-log.json"))) if n.get("what", "").startswith("busy ")]
except (OSError, ValueError):
    log = []
ok(log == ["busy fresh: 90000 tokens a reply before, 20000 after"] * 2, "the fresh chat while a workflow's agents run: the plugin's log has each fresh chat's sizes before and after: %r" % log)
with open(os.path.join(WORK, "wfbusy-requests.jsonl"), "w") as f:
    for i, req in enumerate(REQS[first:]):
        f.write(json.dumps(dict(request=first + i, agent=bool(user_texts(req)) and WF_JOB in user_texts(req)[0], messages=req.get("messages"))) + "\n")
try:
    code, err = c.close()
except subprocess.TimeoutExpired:
    c.p.kill()
    c.timer.cancel()
    code, err = -9, "the session did not end within 60 seconds of its input closing"
text, bad = problems(debug)
bad = [l for l in bad if "skipped: re-entry (the plugin's own code raised it" not in l]
ok(code == 0 and not bad, "the fresh chat while a workflow's agents run: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))

# (1.3, kept: where a background helper's own chat file is after a /clear, Claude Code 2.1.332)
# With `busy = fresh` and `busy_at = 80000` (which carry a helper into a fresh chat), a helper
# runs across the plugin's /clear: its chat is SPLIT. Its lines from before stay in
# <old chat>/subagents/agent-ID.jsonl (its job first); every line after goes to
# <new chat>/subagents/agent-ID.jsonl, whose first line's parentUuid is the old part's last uuid
# (a probe saw the helper's hooks after the /clear given the new chat's transcript_path, and
# SubagentStop's agent_transcript_path the new part). A look for the helper's chat under one path
# alone finds half of it: its job and first size in the old part, its last size and report in the new
split_store = os.path.join(WORK, "split-store")
write_line(split_store, SAVED)
with open(os.path.join(split_store, "config"), "w") as f:
    f.write("savers.on = 2026-12-04\nbusy = fresh\nbusy_at = 80000\n")
debug = os.path.join(WORK, "debug-split.txt")
c = Chat(PLUG, cenv(FEWER_HOME=split_store), debug)
c.until("session.start", 1)
first = len(REQS)
c.prompt("PLUGIN-CHECK-SPLIT-OLD SPLIT-AGENT SIZE=90000: start the helper", "turn.complete")
calm(c)
moved = sent(c, "PLUGIN-CHECK-SPLIT MOVE-SPLIT SIZE=20000: now tell me about the parser module please", "MOVE-SPLIT")
mark = len(REQS)
with open(os.path.join(WORK, "gate-split-h"), "w"):
    pass
end = time.time() + 90
while not [r for r in REQS[mark:] if r.get("tools") and "FRESH-HELPER-REPORT" in json.dumps(user_texts(r))] and time.time() < end:
    c.wait(lambda j: j.get("type") == "result", 1)
calm(c)
try:
    c.close()
except subprocess.TimeoutExpired:
    c.p.kill()
    c.timer.cancel()
every = [os.path.join(root, name) for root, dirs, files in os.walk(os.path.join(claude_dir, "projects")) for name in files if os.path.basename(root) == "subagents" and name.endswith(".jsonl")]
# (the helper's file name: the one whose part holds its job; then each part of that name)
names = set(os.path.basename(p) for p in every if "SPLIT-HELPER-JOB" in open(p).read())
parts = [p for p in every if os.path.basename(p) in names]
lines = dict((p, [json.loads(l) for l in open(p) if l.strip()]) for p in parts)
old = [p for p in parts if lines[p] and lines[p][0].get("parentUuid") is None]
new = [p for p in parts if p not in old]
chained = len(old) == 1 and len(new) == 1 and lines[new[0]][0].get("parentUuid") == [l.get("uuid") for l in lines[old[0]] if l.get("uuid")][-1]
# (the chat's own lines, user and assistant: Claude Code's api-request-blob lines of the new part
# hold the job too, as the request it records sent it)
said_in = lambda p: json.dumps([l for l in lines[p] if l.get("type") in ("user", "assistant")])
ok(moved and "PLUGIN-CHECK-SPLIT-OLD" not in moved and len(names) == 1 and chained
   and "SPLIT-HELPER-JOB" in said_in(old[0]) and "FRESH-HELPER-REPORT" not in said_in(old[0])
   and "FRESH-HELPER-REPORT" in said_in(new[0]) and "SPLIT-HELPER-JOB" not in said_in(new[0]),
   "a background helper across a /clear: its chat is split, the job and its lines before in the old chat's subagents/ folder, the lines after and its report in the new chat's, chained by parentUuid: %r %r %r" % ([(os.path.relpath(p, claude_dir), len(lines[p])) for p in parts], bool(moved) and "PLUGIN-CHECK-SPLIT-OLD" not in moved, chained))

# ---------------------------------------------------------------------------- the small chat while work runs
# (1.3; `busy = compact`; the session as the VS Code extension runs it) A reply that read 160,000
# tokens started a command in the background: right after it, the plugin runs Claude Code's own
# /compact (its summary, from the made-up API). The command goes on through it; once it ends, its
# notification comes into the compacted chat, which answers it; that request is small (no word of
# the long prompt before), and the plugin's log has the sizes before and after
busy_store = os.path.join(WORK, "busy-store")
write_line(busy_store, SAVED)
with open(os.path.join(busy_store, "config"), "w") as f:
    f.write("savers.on = 2026-12-04\nbusy = compact\n")
debug = os.path.join(WORK, "debug-busy.txt")
filler = " ".join("%s-FILLER-%d" % (BUSY_MARK, i) for i in range(5000))
c = Chat(PLUG, cenv(FEWER_HOME=busy_store), debug)
c.until("session.start", 1)
first = len(REQS)
done = c.prompt("%s BG-COMMAND GATE=gate-busy SIZE=160000: start the command. %s" % (BUSY_MARK, filler), "turn.complete")
boundary = c.wait(lambda j: j.get("type") == "system" and j.get("subtype") == "compact_boundary", 60)
summaries = [i for i, req in enumerate(REQS) if i >= first and "create a detailed summary" in (user_texts(req) or [""])[-1]]
before = max((len(json.dumps(req.get("messages"))) for req in REQS[first:] if filler[-40:] in json.dumps(req.get("messages"))), default=0)
ok(done == "success" and boundary is not None and len(summaries) == 1 and not notices(first), "the small chat while work runs: once the reply that started the command has ended, the plugin's /compact compacts the chat while it runs (Claude Code's summary asked for %d time(s)): %s %r %r" % (len(summaries), done, (boundary or {}).get("compact_metadata"), sorted(notices(first))))
with open(os.path.join(WORK, "gate-busy"), "w"):
    pass
answered = c.wait(lambda j: j.get("type") == "result" and "BUSY-NOTICE-ANSWER" in (j.get("result") or ""), 60)
calm(c)
after = [req for req in REQS[first:] if any("<task-notification>" in t for t in user_texts(req)[-1:]) and BUSY_SUMMARY in json.dumps(req.get("messages"))]
small = len(json.dumps(after[0].get("messages"))) if after else 0
ok(len(notices(first)) == 1 and after and filler[-40:] not in json.dumps(after[0].get("messages")) and 0 < small < before // 4, "the small chat while work runs: the command's notification came into the compacted chat, whose request holds nothing of the long prompt before (its messages: %d characters, %d before): %r" % (small, before, sorted(notices(first))))
tid = re.search(r"<task-id>([^<]*)</task-id>", user_texts(after[0])[-1]).group(1) if after else "?"
ok(answered is not None and answered.get("result") == "BUSY-NOTICE-ANSWER %s" % tid, "the small chat while work runs: the compacted chat answers the notification: %r" % ((answered or {}).get("result"),))
try:
    log = [n.get("what") for n in json.load(open(os.path.join(busy_store, "plugin-log.json"))) if n.get("what", "").startswith("busy ")]
except (OSError, ValueError):
    log = []
sizes = re.match(r"busy compact: (\d+) tokens a reply before, (\d+) after$", log[0]) if len(log) == 1 else None
ok(sizes is not None and sizes.group(1) == "160000" and 0 < int(sizes.group(2)) < 40000, "the small chat while work runs: the plugin's log has the sizes before and after, numbers only: %r" % log)
print("the small chat while work runs: the chat's messages %d characters before the compaction, %d after; the plugin's log: %r" % (before, small, log))
try:
    code, err = c.close()
except subprocess.TimeoutExpired:
    c.p.kill()
    c.timer.cancel()
    code, err = -9, "the session did not end within 60 seconds of its input closing"
text, bad = problems(debug)
bad = [l for l in bad if "skipped: re-entry (the plugin's own code raised it" not in l]
ok(code == 0 and not bad, "the small chat while work runs: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))

# ---------------------------------------------------------------------------- Fewer's own slash commands
# (1.3) A slash command of Fewer's, as `fewer install` writes its file into Claude Code's commands
# folder: it runs fewer's fixed words, then Claude shows what they said (a model request). With
# the plugin, and Fewer's program and store where it looks, the command's run is answered by the
# program itself: what it printed, and no request; what is typed after the name runs nothing.
# Without the plugin the file runs as before.
slash_bin = os.path.join(WORK, "slash-bin")
os.makedirs(slash_bin)
with open(os.path.join(slash_bin, "fewer"), "w") as f:
    f.write("#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'fewer 9.9.9'; exit 0; fi\necho \"stand-in fewer ran: $*\"\n")
os.chmod(os.path.join(slash_bin, "fewer"), 0o755)
slash_store = os.path.join(WORK, "slash-store")
write_line(slash_store, SAVED)
with open(os.path.join(slash_store, "config"), "w") as f:
    f.write("savers.on = 2026-11-30T21:00:00\n")
commands = os.path.join(claude_dir, "commands")
commands_made = not os.path.isdir(commands)
os.makedirs(commands, exist_ok=True)
slash_file = os.path.join(commands, "fewer-tokens.md")
slash_run = "%s tokens" % os.path.join(slash_bin, "fewer")
with open(slash_file, "w") as f:
    f.write("---\ndescription: fewer: how many tokens you saved\nallowed-tools: Bash(%s)\ndisable-model-invocation: true\n---\n<!-- fewer's slash command: fewer uninstall takes it out -->\n"
            "!`%s`\n\nThe lines above are what `fewer tokens` said. Show them to the user as they are, in a code block.\n" % (slash_run, slash_run))
slash_env = cenv(FEWER_HOME=slash_store, FEWER_BIN_DIR=slash_bin)
code, out, err, n = run_claude(["-p", "/fewer-tokens memory clear", *PLUG], env=slash_env)
# (Claude Code shows a plugin's answer under the plugin's name: "fewer: ...")
ok(code == 0 and out.strip().endswith("stand-in fewer ran: tokens") and "memory clear" not in out and n == 0, "Fewer's slash commands: with the plugin, /fewer-tokens is answered by Fewer's program with its fixed words and no model request: %d %r %r %d requests" % (code, out[-300:], err[-300:], n))
code, out, err, n = run_claude(["-p", "/fewer-tokens"], env=slash_env)
ok(code == 0 and n >= 1, "Fewer's slash commands: without the plugin, the command's file runs and Claude answers (a model request): %d %r %r %d requests" % (code, out[-300:], err[-300:], n))
os.remove(slash_file)
if commands_made:
    os.rmdir(commands)

# ---------------------------------------------------------------------------- web answers in short
# (1.3; the session as the VS Code extension runs it, where `fewer web` reads nothing and Claude
# uses WebFetch) A real WebFetch of the made-up page, which a made-up https server on 127.0.0.1
# serves (WebFetch reads https only: a certificate made here, trusted through
# NODE_EXTRA_CA_CERTS; Claude Code's own check of the host with api.anthropic.com is turned off
# by its setting skipWebFetchPreflight, so nothing leaves the machine). WebFetch's answer is what
# its small model says of the page: the made-up API's reply, the page's text. Allowed at Claude
# Code's question, Claude reads Fewer's short version and the whole is in Fewer's store; with
# `web_short = off`, refused at the question, or denied by a rule: as Claude Code answered.
ok("web_short = off" in readme and "WebFetch" in readme, "plugin/README.md says what web answers in short are and how to turn them off")


class WebPage(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        WEB_HITS.append(self.path)
        data = WEB_PAGE.encode()
        self.send_response(200)
        self.send_header("content-type", "text/markdown; charset=utf-8")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


def web_read():
    """What Claude read for each WebFetch the made-up API asked for, in their order: the tool
    result's text in the main chat's next request, and whether it is an error."""
    found = dict()
    for req in REQS:
        for m in req.get("messages") or []:
            c = m.get("content") if m.get("role") == "user" else None
            for b in c if isinstance(c, list) else []:
                if isinstance(b, dict) and b.get("type") == "tool_result" and str(b.get("tool_use_id", "")).startswith("toolu_01WebCheckFetchCall"):
                    t = b.get("content")
                    found[b["tool_use_id"]] = (t if isinstance(t, str) else "".join(x.get("text", "") for x in t or [] if isinstance(x, dict)), bool(b.get("is_error")))
    return [found[k] for k in sorted(found)]


def web_store(name):
    """A store of Fewer's, set up and on."""
    d = os.path.join(WORK, name)
    write_line(d, SAVED)
    with open(os.path.join(d, "config"), "w") as f:
        f.write("savers.on = 2026-11-30T21:00:00\n")
    return d


def web_kept(store):
    d = os.path.join(store, "addons")
    return sorted(os.path.join(d, n) for n in os.listdir(d)) if os.path.isdir(d) else []


web_dir = os.path.join(WORK, "web")
os.makedirs(web_dir)
cert, cert_key = os.path.join(web_dir, "cert.pem"), os.path.join(web_dir, "key.pem")
openssl = shutil.which("openssl", path=":".join(safe_env.SYSTEM_PATH))
made = openssl and subprocess.run([openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", cert_key, "-out", cert, "-days", "2", "-subj", "/CN=127.0.0.1", "-addext", "subjectAltName=IP:127.0.0.1"],
                                  capture_output=True, text=True, timeout=120)
ok(made and made.returncode == 0, "web answers in short: a certificate for the made-up page's server (openssl, on the system's PATH): %r" % (made and made.stderr[-300:]))
if made and made.returncode == 0:
    web_srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), WebPage)
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.load_cert_chain(cert, cert_key)
    web_srv.socket = tls.wrap_socket(web_srv.socket, server_side=True)
    threading.Thread(target=web_srv.serve_forever, daemon=True).start()
    WEB_URL.append("https://127.0.0.1:%d/guide" % web_srv.server_address[1])
    # (Fewer's program, SEARCH, where the plugin looks for it; the settings each session adds)
    web_bin = os.path.join(WORK, "web-bin")
    os.makedirs(web_bin)
    try:
        os.link(SEARCH, os.path.join(web_bin, "fewer"))
    except OSError:
        shutil.copy2(SEARCH, os.path.join(web_bin, "fewer"))
    web_settings, web_denied = os.path.join(web_dir, "settings.json"), os.path.join(web_dir, "settings-denied.json")
    with open(web_settings, "w") as f:
        json.dump(dict(skipWebFetchPreflight=True), f)
    with open(web_denied, "w") as f:
        json.dump(dict(skipWebFetchPreflight=True, permissions=dict(deny=["WebFetch(domain:127.0.0.1)"])), f)
    web_env = lambda store: cenv(FEWER_HOME=store, FEWER_BIN_DIR=web_bin, NODE_EXTRA_CA_CERTS=cert)
    web_prompt = "PLUGIN-CHECK-WEB WEB-FETCH: what is the zebra limit per request?"
    # allowed at Claude Code's question (the caller's yes): Fewer's short version, the whole kept
    store = web_store("web-store")
    debug = os.path.join(WORK, "debug-web.txt")
    c = Chat([*PLUG, "--settings", web_settings], web_env(store), debug)
    c.until("session.start", 1)
    done = c.prompt(web_prompt, "turn.complete")
    read, kept = web_read(), web_kept(store)
    short = read[0][0] if read else ""
    ok(done == "success" and len(read) == 1 and not read[0][1] and WEB_HITS == ["/guide"], "web answers in short: the page was fetched once, after the caller's yes: %s %r %r" % (done, [(len(t), e) for t, e in read], WEB_HITS))
    ok(short.startswith("Fewer: what WebFetch gave, in short") and WEB_LIMIT in short and len(short) * 2 <= len(WEB_PAGE),
       "web answers in short: Claude read Fewer's short version with the line that answers, at most half of what WebFetch gave (%d of %d characters): %r" % (len(short), len(WEB_PAGE), short[:300]))
    ok(len(kept) == 1 and open(kept[0]).read() == WEB_PAGE and kept[0] in short, "web answers in short: all that WebFetch gave is in Fewer's store, in the file the short version names: %r" % kept)
    # (the command the short version names, from the line its part starts at)
    m, at = re.search(r"\(read on with: (.+ --from) LINE\)", short), re.search(r"^line (\d+): ", short, re.M)
    r = subprocess.run([*shlex.split(m.group(1)), at.group(1)], cwd=proj, env=web_env(store), capture_output=True, text=True, timeout=60) if m and at else None
    ok(r and r.returncode == 0 and WEB_LIMIT in r.stdout, "web answers in short: the command the short version names reads on in the kept page: %r" % [r and (r.args, r.returncode, r.stdout[:200], r.stderr[-200:])])
    print("plugin_check: web answers in short: WebFetch gave %d characters, Claude read %d" % (len(WEB_PAGE), len(short)))
    # the switch off (read at each answer): the whole answer, nothing more kept
    with open(os.path.join(store, "config"), "a") as f:
        f.write("web_short = off\n")
    done = c.prompt(web_prompt, "turn.complete")
    read = web_read()
    ok(done == "success" and len(read) == 2 and read[1] == (WEB_PAGE, False) and web_kept(store) == kept, "web answers in short: with `web_short = off` Claude reads all that WebFetch gave, and nothing more is kept: %s %r %r" % (done, [(len(t), e) for t, e in read], web_kept(store)))
    code, err = c.close()
    text, bad = problems(debug)
    ok(code == 0 and not bad, "web answers in short: the session ended well, no error of the plugin in its debug log: %d %r %r" % (code, bad[:5], err[-300:]))
    # refused at Claude Code's question (the caller's no), then denied by a rule for the page's
    # host: Claude Code's own refusal, the page not fetched, nothing kept
    store, hits = web_store("web-store-none"), len(WEB_HITS)
    for n, (what, settings, said) in enumerate((("refused at Claude Code's question", web_settings, True), ("denied by a rule for the page's host", web_denied, False))):
        debug = os.path.join(WORK, "debug-web-%d.txt" % n)
        s = sdk(web_prompt, [*PLUG, "--settings", settings, "--debug-file", debug], env=web_env(store))
        read = web_read()
        got = read[2 + n] if len(read) == 3 + n else ("", False)
        text, bad = problems(debug)
        # ("not now": what this check's caller answers the question with)
        ok(s["code"] == 0 and got[1] and ("not now" in got[0]) is said and "Fewer" not in got[0] and len(WEB_HITS) == hits and not web_kept(store) and not bad,
           "web answers in short: a fetch %s: Claude reads Claude Code's own refusal, the page is not fetched and nothing is kept: %r %r %r %r %r" % (what, s["code"], got, WEB_HITS, web_kept(store), bad[:5]))
    web_srv.shutdown()
    # (what each request of this part held, for reading after a failure: its messages, a line each)
    with open(os.path.join(WORK, "web-requests.jsonl"), "w") as f:
        for i, req in enumerate(REQS):
            if any("PLUGIN-CHECK-WEB" in t or "Web page content:" in t for t in user_texts(req)):
                f.write(json.dumps(dict(request=i, tools=len(req.get("tools") or []), messages=req.get("messages"))) + "\n")

# ---------------------------------------------------------------------------- /fewer-install
local_bin = os.path.join(safe.home, ".local", "bin")
fewer_config = os.path.join(safe.store, "config")
config_was = open(fewer_config).read() if os.path.exists(fewer_config) else None


def reset(mode="ok"):
    """No stand-in run yet, no Fewer program in ~/.local/bin, the store's config as it was, and the
    stand-in install of `mode` next."""
    for p in (RAN, CURL_ARGS, os.path.join(local_bin, "fewer")):
        if os.path.lexists(p):
            os.remove(p)
    if config_was is None:
        if os.path.exists(fewer_config):
            os.remove(fewer_config)
    else:
        with open(fewer_config, "w") as f:
            f.write(config_was)
    with open(CURL_MODE, "w") as f:
        f.write(mode)


def ran():
    return open(RAN).read() if os.path.exists(RAN) else ""


reset()
code, out, err, n = run_claude(["-p", "/fewer-install", *PLUG])
ok(code == 0 and "Nothing was installed" in out and SH_LINE in out and n == 0, "/fewer-install with no one to answer (claude -p): runs nothing, says how: %d %r %r %d requests" % (code, out[-500:], err[-300:], n))
ok(not os.path.exists(RAN) and not os.path.exists(CURL_ARGS), "/fewer-install with no one to answer ran nothing")
s = sdk("/fewer-install", PLUG, answer="No")
ok(len(s["asked"]) == 1 and SH_LINE in s["asked"][0] and s["asked"][0].endswith("?"), "/fewer-install asks, showing the one-line install: %r" % s["asked"])
ok(all(w in (s["asked"] or [""])[0] for w in ("Fewer's hooks", "allows Fewer's read-only commands", "turns Fewer's own MCP server off", "saves your Claude Code chats")), "its question says what the install changes in Claude Code: %r" % s["asked"])
ok(not os.path.exists(RAN) and not os.path.exists(CURL_ARGS) and "Nothing was installed" in (s["result"] or ""), "a No: nothing runs: %r" % s["result"])
# a Yes: the one-line install runs (its stand-in); Fewer there and on: open a new chat
reset("ok")
s = sdk("/fewer-install", PLUG, answer=YES)
curl = open(CURL_ARGS).read() if os.path.exists(CURL_ARGS) else ""
ok(len(s["asked"]) == 1 and ran() == "stand-in install ran: --yes\n" and curl == "-fsSL https://github.com/hazemdawahi/fewer/releases/latest/download/install.sh\n", "a Yes: the one-line install ran (its stand-in): %r %r" % (curl, ran()))
ok("Installed fewer 9.9.9 (a stand-in)" in (s["result"] or "") and (s["result"] or "").endswith("Fewer is installed. Open a new chat to use it: a chat keeps the setup it began with."), "a Yes: what it printed, and open a new chat: %r" % s["result"])
ok(s["code"] == 0 and s["requests"] == 0, "/fewer-install starts no model request: %r" % {k: s[k] for k in ("code", "requests", "err")})
# no network (curl fails), and no curl on PATH: `curl | sh` ends with 0 having done nothing
for what, env in (("no network", None), ("no curl on PATH", cenv(PATH=nocurl))):
    reset("fail")
    s = sdk("/fewer-install", PLUG, answer=YES, env=env)
    r = s["result"] or ""
    ok(len(s["asked"]) == 1 and not ran() and r.endswith("Fewer's install did not finish. To try again, run in a terminal:\n  " + SH_LINE) and "Fewer is installed" not in r, "%s: the install did not finish, and it says so: %r" % (what, r))
# the program put in, its setup stopped (no Claude Code's `claude` on PATH or in an editor's
# extension): fewer install, and why
reset("noclaude")
s = sdk("/fewer-install", PLUG, answer=YES)
r = s["result"] or ""
ok(ran() == "stand-in install ran: --yes\n" and r.endswith("Fewer's program is installed (fewer 9.9.9), but Fewer is not set up in Claude Code yet. Its setup needs Claude Code's `claude` command, and none was found on your PATH or in Claude Code's extension for VS Code, Cursor, Windsurf or VSCodium: install Claude Code first (https://code.claude.com/docs/en/setup). To set it up, open a new terminal and run:\n  fewer install") and "Fewer is installed." not in r, "the setup stopped with no claude: fewer install, and why: %r" % r)
os.remove(RAN)
s = sdk("/fewer-install", PLUG, answer=YES)
# (Claude Code shows a plugin command's text after the plugin's name: "fewer: ")
ok(not s["asked"] and not ran() and s["result"] in [p + "Fewer's program is installed (fewer 9.9.9), but Fewer is not set up in Claude Code yet. To set it up, open a new terminal and run:\n  fewer install" for p in ("", "fewer: ")], "the next /fewer-install: not set up yet (not \"installed already\"), no question, nothing run: %r" % s["result"])
# Fewer there already, where the one-line install puts it: on, then turned off
reset()
os.makedirs(local_bin, exist_ok=True)
os.symlink(SEARCH, os.path.join(local_bin, "fewer"))
with open(fewer_config, "a") as f:
    f.write("savers.on = 2026-11-29T10:00:00\n")
s = sdk("/fewer-install", PLUG, answer=YES)
ok(not s["asked"] and not ran() and not os.path.exists(CURL_ARGS), "Fewer there already: no question, nothing run: %r" % s["asked"])
ok(re.fullmatch(r"(fewer: )?Fewer is installed already \(fewer \d[^)]*\)\. To get the newest version, run in a terminal:\n  fewer update", s["result"] or ""), "Fewer there already: says so and names fewer update: %r" % s["result"])
with open(fewer_config, "a") as f:
    f.write("savers.off = 2026-11-30T09:00:00\n")
s = sdk("/fewer-install", PLUG, answer=YES)
ok(not s["asked"] and not ran() and re.search(r"\), and turned off\. To turn it on, run in a terminal:\n  fewer on\n", s["result"] or ""), "Fewer there and off: says so and names fewer on: %r" % s["result"])
reset()

# ---------------------------------------------------------------------------- compact tool descriptions
# (1.3; `claude -p`, as the benchmark runs Claude Code) With Fewer on the plugin sends Claude
# Code's own tool descriptions compact unless Fewer's config says `compact_tools = off` (on by
# default since 1.3.0), in every request alike: a description that changed between two requests
# of one chat would lose the chat its prompt cache. One prompt, five times: without the plugin;
# with the plugin and Fewer on, `compact_tools = off`; with the switch not set; and, with message
# threads on (CLAUDE_CODE_TETHER_LIVE=1: a chat's first request starts a thread and a later one
# continues it with the newest message alone, the system and the whole tool list again), without
# the plugin and with the switch not set. In each, the main
# chat asks twice (for a helper, then with its report) and the helper three times (a Read, a
# ToolSearch for a number of results with 16 digits after its point, the end). Each request's
# tool list is compared as its body wrote it, character for character. The made-up API refuses
# nothing in these: that no request was refused is read from what Claude Code sent, the same
# requests in the same threads as without the plugin, none of them twice. Two runs more: one
# where it refuses (400) each request sent compact, one where the main chat's first request
# turns Fewer off in the run's config.
COMPACT_PROMPT = "PLUGIN-CHECK-COMPACT COMPACT-SPAWN: ask a helper to read the file"
COMPACT_ON = "savers.on = 2026-11-30T21:00:00\n"
# (the tools whose descriptions the plugin leaves whole; and, in the ones it sends compact, what
# stays word for word: what asks for the user's yes and what guards the user's work)
COMPACT_WHOLE = ("Bash", "DeferredToolPlaceholder", "Edit", "ListAgents", "Read", "ReportFindings", "Write")
COMPACT_KEPT = (("Agent", "Never fabricate or predict a pending agent's results"), ("Bash", "can trigger a permission prompt"), ("Bash", "Foreground `sleep` is blocked"),
                ("Agent", "don't delegate a check you could run inline"), ("Agent", "You can't watch it work, only wait or cancel"), ("Agent", "both handoffs drop detail"),
                ("Agent", "Weigh those tokens against the accuracy they buy"), ("Agent", "otherwise background it so the user can interject"),
                ("Bash", "Outside them the shell returns to the start folder; otherwise it stays where it was."), ("Bash", "the shell is initialized from the user's profile"),
                ("Bash", "it keeps running across turns"), ("Bash", "at that limit it is stopped and you are re-invoked"),
                ("ReportFindings", "otherwise follow whatever output format those instructions specify"),
                ("ScheduleWakeup", "Goes to telemetry"), ("ScheduleWakeup", "the loop ends immediately and no further wakeups fire"),
                ("ScheduleWakeup", "ticks are collapsed in the user's terminal view"), ("ScheduleWakeup", "the user can always interrupt if they need you sooner"),
                ("ScheduleWakeup", "Don't think in round-number minutes"), ("ScheduleWakeup", "sleep ~270s twice instead"),
                ("ToolSearch", "Result format: each matched tool appears as one <function>"),
                ("Bash", "Commit or push only when the user asks. If on the default branch, branch first."),
                ("Workflow", "ONLY call this tool when the user has explicitly opted into multi-agent orchestration."), ("Workflow", "do NOT call this tool."),
                ("Workflow", "(shown in the permission dialog)"), ("Workflow", "load the `workflow-authoring` skill"), ("Workflow", "this tool returns immediately with a task ID"),
                ("ScheduleWakeup", "Do NOT schedule a short-interval wakeup to poll for background work you started"),
                ("Skill", "Only names from the listing (or that the user typed explicitly) are valid."))
# (the plugin's own note of the first request it sent compact, the main chat's and a helper's:
# what bench.py's setup fewer-compact looks for after each of its runs)
COMPACT_NOTE = "tool descriptions are sent compact"
# (Claude Sonnet 5, as SkillsBench's runs start Claude Code: 2.1.332 words its tools for Sonnet 5,
# Sonnet 4.5 and Haiku 4.5 otherwise, the system's messages named <system-reminder>, and the
# plugin knows those texts too; and a list of agents of the user's own, which Claude Code names
# in the chat's messages, not in the Agent tool's text: the same compact tools)
COMPACT_AGENTS = json.dumps({"plugin-check-auditor": dict(description="Audits the made-up project", prompt="You audit."), "plugin-check-scribe": dict(description="Writes notes", prompt="You write notes.")})
COMPACT_RUNS = (("plain", "without the plugin", [], COMPACT_ON, dict()),
                ("off", "compact_tools = off", PLUG, COMPACT_ON + "compact_tools = off\n", dict()),
                ("on", "the switch not set (on by default)", PLUG, COMPACT_ON, dict()),
                ("threads-plain", "message threads on, without the plugin", [], COMPACT_ON, dict(CLAUDE_CODE_TETHER_LIVE="1")),
                ("threads", "the switch not set, message threads on", PLUG, COMPACT_ON, dict(CLAUDE_CODE_TETHER_LIVE="1")),
                ("sonnet-plain", "Claude Sonnet 5, without the plugin", ["--model", "claude-sonnet-5"], COMPACT_ON, dict()),
                ("sonnet", "Claude Sonnet 5, the switch not set", PLUG + ["--model", "claude-sonnet-5"], COMPACT_ON, dict()),
                ("agents", "agents of the user's own (--agents), the switch not set", PLUG + ["--agents", COMPACT_AGENTS], COMPACT_ON, dict()),
                ("nobg-plain", "background tasks off, without the plugin", [], COMPACT_ON, dict(CLAUDE_CODE_DISABLE_BACKGROUND_TASKS="1")),
                ("nobg", "background tasks off, the switch not set", PLUG, COMPACT_ON, dict(CLAUDE_CODE_DISABLE_BACKGROUND_TASKS="1")))
# (what stays word for word in Sonnet 5's texts the plugin sends compact)
COMPACT_KEPT_SONNET = (("Agent", "Never fabricate or predict them in any format"), ("Agent", "do NOT sleep, poll, or proactively check on its progress"), ("Agent", "Trust but verify"),
                       ("Agent", "</example>"), ("Agent", "the prompt must be self-contained"), ("Skill", "Only names from the listing (or that the user typed explicitly) are valid."),
                       ("Skill", "a system-reminder listing"), ("ToolSearch", "Result format: each matched tool appears as one <function>"), ("ToolSearch", "<system-reminder> messages"),
                       ("Workflow", "ONLY call this tool when the user has explicitly opted into multi-agent orchestration."), ("Workflow", "(a system-reminder confirms it)"),
                       ("Workflow", "(shown in the permission dialog)"), ("Workflow", "load the `workflow-authoring` skill"), ("Workflow", "this tool returns immediately with a task ID"),
                       ("ScheduleWakeup", "Do NOT schedule a short-interval wakeup to poll for background work you started"))
# (the plugin's note on a start it did not shorten: none where it knows every text)
COMPACT_UNKNOWN = "the start: not shortened"
# (the plugin's note on a session whose start goes as Claude Code wrote it from its first request,
# and why: fewer.mjs startOffNote)
COMPACT_OFF_WHY = "the start: Claude Code's own tool descriptions go as it wrote them this session: "
compact_ran = dict()
with open(os.path.join(proj, COMPACT_FILE), "w") as f:
    f.write("a line of the made-up project\n")


def compact_run(name, plug, config, **env):
    """The prompt once, with a store of its own that holds `config`: how it ended, the main
    chat's requests and the helper's, each in its order (who asked, the body as read, its
    length, its tool list as written), what the plugin noted and what it could not do."""
    store = os.path.join(WORK, "compact-store-" + name)
    write_line(store, "Fewer: on since Nov 29")
    with open(os.path.join(store, "config"), "w") as f:
        f.write(config)
    debug = os.path.join(WORK, "debug-compact-%s.txt" % name)
    n = len(COMPACT_SENT)
    code, out, err, _ = run_claude(["-p", COMPACT_PROMPT, *plug, "--debug-file", debug], env=cenv(FEWER_HOME=store, **env))
    sent = COMPACT_SENT[n:]
    try:
        notes = [str(x.get("what", "")) for x in json.load(open(os.path.join(store, "plugin-log.json")))]
    except (OSError, ValueError):
        notes = []
    return dict(code=code, out=out, err=err, main=[x for x in sent if x[0] is None], helper=[x for x in sent if x[0] is not None], notes=notes, bad=problems(debug)[1])


def compact_first(name, who):
    """A run's first request of the main chat or the helper (an empty one when it made none)."""
    return (compact_ran[name][who] or [(None, dict(), 0, None)])[0]


def compact_differs(name, base):
    """What two runs' requests differ in, the main chat's and the helper's taken in their order,
    the tools and what each session makes anew left out (its id, in the metadata; the helper's
    id, in the messages): the fields' names, "messages" where a request holds more or fewer of
    them, "requests" where one run made more."""
    found = set()
    for who in ("main", "helper"):
        a, b = compact_ran[name][who], compact_ran[base][who]
        if len(a) != len(b):
            found.add("requests")
        for x, y in zip(a, b):
            found.update(k for k in set(x[1]) | set(y[1]) if k not in ("tools", "messages", "metadata") and x[1].get(k) != y[1].get(k))
            if len(x[1].get("messages") or []) != len(y[1].get("messages") or []):
                found.add("messages")
    return sorted(found)


def compact_asked(req):
    """How many results each ToolSearch call in a request's messages asks for."""
    return [b["input"].get("max_results") for m in req.get("messages") or [] if isinstance(m.get("content"), list) for b in m["content"]
            if isinstance(b, dict) and b.get("type") == "tool_use" and b.get("name") == "ToolSearch" and isinstance(b.get("input"), dict)]


for name, what, plug, config, env in COMPACT_RUNS:
    r = compact_ran[name] = compact_run(name, plug, config, **env)
    ok(r["code"] == 0 and r["out"].strip() == "ok" and [len(r["main"]), len(r["helper"]), len(set(x[0] for x in r["helper"]))] == [2, 3, 1] and not r["bad"],
       "compact tool descriptions, %s: the main chat asked twice and one helper three times, and the run ended well: %d %r %r, %d and %d requests, %r" % (what, r["code"], r["out"][-200:], r["err"][-300:], len(r["main"]), len(r["helper"]), r["bad"][:3]))
    for who, whose in (("main", "the main chat"), ("helper", "the helper")):
        texts = [x[3] for x in r[who]]
        ok(len(texts) >= 2 and None not in texts and len(set(texts)) == 1, "compact tool descriptions, %s: every request of %s holds the same tool list, character for character (as written, in characters: %r)" % (what, whose, [t and len(t) for t in texts]))
    kinds = [[(x[1].get("thread") or dict()).get("type") for x in r[who]] for who in ("main", "helper")]
    asked = [compact_asked(x[1]) for x in r["helper"]]
    if env.get("CLAUDE_CODE_TETHER_LIVE"):
        # (the request that brings a result continues the thread with that message alone. After
        # ToolSearch's answer Claude Code 2.1.332 starts the helper's thread anew, the whole chat
        # in its third request, without the plugin too: so that request holds the number here as
        # well, which is not asked of another Claude Code)
        alone =[who for who, mark in (("main", "COMPACT-SPAWN"), ("helper", "COMPACT-READ")) if len(r[who]) > 1 and mark not in json.dumps(r[who][1][1].get("messages"))]
        ok(kinds[0] == ["create", "continue"] and kinds[1][:2] == ["create", "continue"] and alone == ["main", "helper"], "compact tool descriptions, %s: a chat's first request starts a thread and its second continues it with the newest message alone: %r %r" % (what, kinds, alone))
    else:
        ok(kinds == [[None, None], [None, None, None]] and asked[2:] == [[COMPACT_NUMBER]] and repr(COMPACT_NUMBER) == "2.0000000000000004",
           "compact tool descriptions, %s: each request holds its whole chat, the helper's third with the number of 16 digits after its point: %r %r" % (what, kinds, asked))

# compact_tools = off: the requests Claude Code makes without the plugin
ok(compact_differs("off", "plain") == [] and all([x[3] for x in compact_ran["off"][who]] == [x[3] for x in compact_ran["plain"][who]] for who in ("main", "helper")) and not [n for n in compact_ran["off"]["notes"] if COMPACT_NOTE in n],
   "compact tool descriptions, compact_tools = off: each request has the tools, character for character, the system and every other field it has without the plugin, and the plugin notes no compact start: %r %r" % (compact_differs("off", "plain"), compact_ran["off"]["notes"][:4]))
offwhy = dict((name, [n for n in compact_ran[name]["notes"] if COMPACT_OFF_WHY in n]) for name in ("off", "on", "sonnet", "agents", "threads", "nobg"))
ok(offwhy == dict(offwhy, off=[COMPACT_OFF_WHY + "compact_tools = off in Fewer's config"]) and not any(v for k, v in offwhy.items() if k != "off"),
   "compact tool descriptions, compact_tools = off: the plugin's log says once why the start goes as Claude Code wrote it, and says nothing so where the switch is on: %r" % offwhy)
# the switch not set (on by default): the same tools, five descriptions whole and the others shorter
ok(compact_differs("on", "plain") == [], "compact tool descriptions, the switch on: each request has the system and every field but its tools as without the plugin: %r" % compact_differs("on", "plain"))
for who, whose in (("main", "the main chat"), ("helper", "the helper")):
    was, now = (compact_first(run, who)[1].get("tools") or [] for run in ("plain", "on"))
    rest = lambda tools: [[(k, v) for k, v in t.items() if k != "description"] for t in tools]
    ok(was and [list(t) for t in now] == [list(t) for t in was] and rest(now) == rest(was), "compact tool descriptions, the switch on: %s has every tool, each with its name, its input schema and every field but the description as without the plugin (%d tools, %d)" % (whose, len(was), len(now)))
    a, b = (dict((t.get("name"), t.get("description") or "") for t in tools) for tools in (was, now))
    whole = [n for n in COMPACT_WHOLE if n in a]
    ok(whole and (who != "main" or len(whole) == len(COMPACT_WHOLE)) and all(b.get(n) == a[n] for n in whole), "compact tool descriptions, the switch on: %s's descriptions that stay whole are the ones without the plugin: %r" % (whose, [n for n in COMPACT_WHOLE if b.get(n) != a.get(n)]))
    others = dict((n, (len(a[n]), len(b.get(n, "")))) for n in a if n not in COMPACT_WHOLE)
    ok(others and all(short < full for full, short in others.values()), "compact tool descriptions, the switch on: each other description of %s is shorter (the plugin knows Claude Code 2.1.332's lines, and this is %s): %r" % (whose, version, others))
    lost = [(n, s) for n, s in COMPACT_KEPT if n in a and (s not in a[n] or s not in b.get(n, ""))]
    ok((who != "main" or all(n in a for n, _ in COMPACT_KEPT)) and not lost, "compact tool descriptions, the switch on: what asks for the user's yes or guards the user's work is in %s's descriptions word for word: lost %r" % (whose, lost))
    git = lambda text: text.split("\n")[text.split("\n").index("# Git"):] if "# Git" in text.split("\n") else []
    ok(len(git(a.get("Bash", ""))) > 1 and git(b.get("Bash", "")) == git(a["Bash"]), "compact tool descriptions, the switch on: Bash's lines from \"# Git\" on are the ones without the plugin, for %s (%d lines)" % (whose, len(git(a.get("Bash", "")))))
    # (its first request, which holds no result yet: shorter by what its tool list is shorter)
    full, short = compact_first("plain", who), compact_first("on", who)
    ok(None not in (full[3], short[3]) and full[2] - short[2] == len(full[3]) - len(short[3]) > 0, "compact tool descriptions, the switch on: %s's first request is shorter by what its tool list is shorter, and by nothing else: %r %r" % (whose, (full[2], short[2]), (full[3] and len(full[3]), short[3] and len(short[3]))))
noted = [n for n in compact_ran["on"]["notes"] if COMPACT_NOTE in n]
ok(len(noted) == 2 and "the main chat's" in noted[0] + noted[1] and "a helper's" in noted[0] + noted[1], "compact tool descriptions, the switch on: the plugin notes the first request it sent compact, the main chat's and a helper's (what bench.py's fewer-compact looks for): %r" % noted)
# Claude Sonnet 5: Claude Code's own texts for it (<system-reminder>), each the plugin knows, compact
ok(compact_differs("sonnet", "sonnet-plain") == [], "compact tool descriptions, Claude Sonnet 5: each request has the system and every field but its tools as without the plugin: %r" % compact_differs("sonnet", "sonnet-plain"))
for who, whose in (("main", "the main chat"), ("helper", "the helper")):
    was, now = (compact_first(run, who)[1].get("tools") or [] for run in ("sonnet-plain", "sonnet"))
    rest = lambda tools: [[(k, v) for k, v in t.items() if k != "description"] for t in tools]
    a, b = (dict((t.get("name"), t.get("description") or "") for t in tools) for tools in (was, now))
    ok(was and rest(now) == rest(was) and "<system-reminder>" in a.get("ToolSearch", "") and a != dict((t.get("name"), t.get("description") or "") for t in compact_first("plain", who)[1].get("tools") or []),
       "compact tool descriptions, Claude Sonnet 5: %s has every tool, each with its name, its input schema and every field but the description as without the plugin, and Claude Code wrote Sonnet 5's own texts (<system-reminder>) (%d tools, %d)" % (whose, len(was), len(now)))
    whole = [n for n in COMPACT_WHOLE if n in a]
    ok(whole and all(b.get(n) == a[n] for n in whole), "compact tool descriptions, Claude Sonnet 5: %s's descriptions that stay whole are the ones without the plugin: %r" % (whose, [n for n in whole if b.get(n) != a.get(n)]))
    others = dict((n, (len(a[n]), len(b.get(n, "")))) for n in a if n not in COMPACT_WHOLE)
    ok(others and all(short < full for full, short in others.values()), "compact tool descriptions, Claude Sonnet 5: each other description of %s is shorter: %r" % (whose, others))
    lost = [(n, s) for n, s in COMPACT_KEPT_SONNET if n in a and (s not in a[n] or s not in b.get(n, ""))]
    ok((who != "main" or all(n in a for n, _ in COMPACT_KEPT_SONNET)) and not lost, "compact tool descriptions, Claude Sonnet 5: what guards the user's work and Sonnet 5's own words are in %s's descriptions word for word: lost %r" % (whose, lost))
    full, short = compact_first("sonnet-plain", who), compact_first("sonnet", who)
    ok(None not in (full[3], short[3]) and full[2] - short[2] == len(full[3]) - len(short[3]) > 0, "compact tool descriptions, Claude Sonnet 5: %s's first request is shorter by what its tool list is shorter, and by nothing else: %r %r" % (whose, (full[2], short[2]), (full[3] and len(full[3]), short[3] and len(short[3]))))
noted = [n for n in compact_ran["sonnet"]["notes"] if COMPACT_NOTE in n]
unknown = [n for run in ("on", "sonnet", "agents") for n in compact_ran[run]["notes"] if COMPACT_UNKNOWN in n]
ok(len(noted) == 2 and "the main chat's" in noted[0] + noted[1] and "a helper's" in noted[0] + noted[1] and not unknown, "compact tool descriptions, Claude Sonnet 5: the plugin notes the first request it sent compact, the main chat's and a helper's, and no description it did not know (nor with Opus 5.5 or agents of the user's own): %r %r" % (noted, unknown))
# agents of the user's own: named in the chat (the system's messages), not in a tool's text: the
# same compact tool list in every request as with Claude Code's agents alone
listed = [json.dumps(dict((k, v) for k, v in compact_first("agents", "main")[1].items() if k != "tools")).count(n) for n in ("plugin-check-auditor", "plugin-check-scribe")]
ok(all(compact_ran["agents"][who] and [x[3] for x in compact_ran["agents"][who]] == [compact_first("on", who)[3]] * len(compact_ran["agents"][who]) for who in ("main", "helper")) and all(listed),
   "compact tool descriptions, agents of the user's own: the main chat's first request names them (%r) and every request holds the compact tool list of the run without them, character for character: %r" % (listed, [[x[3] and len(x[3]) for x in compact_ran["agents"][who]] for who in ("main", "helper")]))
# message threads on: the compact tool list of the run with the switch on, in the threads Claude
# Code makes without the plugin
ok(all(compact_ran["threads"][who] and [x[3] for x in compact_ran["threads"][who]] == [compact_first("on", who)[3]] * len(compact_ran["threads"][who]) for who in ("main", "helper")),
   "compact tool descriptions, message threads on: every request holds the compact tool list it holds with threads off, character for character: %r" % [[x[3] and len(x[3]) for x in compact_ran["threads"][who]] for who in ("main", "helper")])
refusals = [n for n in compact_ran["threads"]["notes"] if "refused: true" in n or "the API refused" in n]
ok(compact_differs("threads", "threads-plain") == [] and not refusals, "compact tool descriptions, message threads on: each request starts or continues its thread as without the plugin, with as many messages and every field but its tools the same; none is sent twice and the plugin notes no refusal: %r %r" % (compact_differs("threads", "threads-plain"), refusals))
# background tasks off: Claude Code words Agent and Bash otherwise, texts the plugin does not know:
# those two go whole, as without the plugin, the log names Agent's once (Bash's it never
# shortens), and the others go compact
ok(compact_differs("nobg", "nobg-plain") == [], "compact tool descriptions, background tasks off: each request has the system and every field but its tools as without the plugin: %r" % compact_differs("nobg", "nobg-plain"))
for who, whose in (("main", "the main chat"), ("helper", "the helper")):
    plain, short, now = (dict((t.get("name"), t.get("description") or "") for t in compact_first(run, who)[1].get("tools") or []) for run in ("nobg-plain", "on", "nobg"))
    whole = [n for n in ("Agent", "Bash") if n in plain]
    same = [n for n in now if n not in ("Agent", "Bash")]
    ok(now and list(now) == list(plain) and "Bash" in whole and (who != "main" or whole == ["Agent", "Bash"]) and all(now[n] == plain[n] != short.get(n) for n in whole) and all(now[n] == short.get(n) for n in same),
       "compact tool descriptions, background tasks off: %s has every tool, Agent's and Bash's descriptions whole as without the plugin (%r) and each other as compact as with background tasks on: %r" % (whose, whole, [n for n in same if now[n] != short.get(n)]))
unknown = [n for n in compact_ran["nobg"]["notes"] if COMPACT_UNKNOWN in n]
ok(len(unknown) == 1 and unknown[0].count("the description of ") == 1 and "the description of Agent (" in unknown[0],
   "compact tool descriptions, background tasks off: the plugin's log names the description it would shorten but sent whole (Agent's; Bash's it never shortens), once a session: %r" % unknown)
# refused: the main chat's first request goes compact, is refused (400) and goes again as Claude
# Code made it; every later request of the run, the main chat's and the helper's, as it came, and
# the plugin notes the refusal. Fewer turned off once the main chat's first request (compact) came:
# every later request as Claude Code made it, and the plugin notes it
own = dict((who, compact_first("plain", who)[3]) for who in ("main", "helper"))
for name, mode, main, said in (("refusal", dict(refuse=True), [compact_first("on", "main")[3], own["main"], own["main"]], "the API refused the compact tool descriptions (400)"),
                               ("turned-off", dict(off=os.path.join(WORK, "compact-store-turned-off", "config")), [compact_first("on", "main")[3], own["main"]], "turned off in Fewer's config")):
    COMPACT_MODE.clear()
    COMPACT_MODE.update(mode)
    r = compact_ran[name] = compact_run(name, PLUG, COMPACT_ON)
    COMPACT_MODE.clear()
    texts = dict((who, [x[3] for x in r[who]]) for who in ("main", "helper"))
    ok(r["code"] == 0 and r["out"].strip() == "ok" and not r["bad"] and None not in own.values() and main[0] != own["main"] and texts == dict(main=main, helper=[own["helper"]] * 3) and len([n for n in r["notes"] if said in n]) == 1,
       "compact tool descriptions, %s: the main chat's first request compact, every later one's tool list, the main chat's and the helper's, as without the plugin, and the plugin says so once: %d %r %r, %r, %r" % (name, r["code"], r["out"][-200:], r["bad"][:3], [[t and len(t) for t in texts[who]] for who in ("main", "helper")], [n for n in r["notes"] if "the start" in n][:4]))
# (what each request of this part was, for reading after a failure: a line each)
with open(os.path.join(WORK, "compact-requests.jsonl"), "w") as f:
    for name in compact_ran:
        for who in ("main", "helper"):
            for x in compact_ran[name][who]:
                f.write(json.dumps(dict(run=name, who=who, characters=x[2], thread=x[1].get("thread"), messages=len(x[1].get("messages") or []), tools=x[3])) + "\n")
sizes = [compact_first(run, who)[2] for who in ("main", "helper") for run in ("plain", "on")]
print("plugin_check: compact tool descriptions: the main chat's first request %d characters (about %d tokens), compact %d (about %d): %d fewer, about %d tokens a request; a helper's %d (about %d), compact %d (about %d): %d fewer, about %d tokens a request"
      % (sizes[0], round(sizes[0] / 4), sizes[1], round(sizes[1] / 4), sizes[0] - sizes[1], round((sizes[0] - sizes[1]) / 4), sizes[2], round(sizes[2] / 4), sizes[3], round(sizes[3] / 4), sizes[2] - sizes[3], round((sizes[2] - sizes[3]) / 4)))
sizes = [compact_first(run, who)[2] for who in ("main", "helper") for run in ("sonnet-plain", "sonnet")]
print("plugin_check: compact tool descriptions, Claude Sonnet 5: the main chat's first request %d characters, compact %d: %d fewer; a helper's %d, compact %d: %d fewer"
      % (sizes[0], sizes[1], sizes[0] - sizes[1], sizes[2], sizes[3], sizes[2] - sizes[3]))

# ---------------------------------------------------------------------------- the first request's cache mark
# (1.3.x) A chat started as SlopCodeBench starts one (`claude ... --print -- MESSAGE`, its flags
# and variables): Claude Code marks the person's message and sends its own attachments after it
# in a message of their own. Fewer's read-ahead hook (SEARCH, `fewer hook ahead`, run here for
# the session's id, as Claude Code runs it before the first request) notes a message that surely
# asks for a change; the plugin then marks the first request's last block too, a copy of Claude
# Code's own mark. Five chats: a sure message whose first reply holds one tool call (request 1
# marked, request 2 as Claude Code wrote it), one whose first reply holds twelve (request 2 marks
# the same block again: past what the API looks back for), a question (no note: as it came),
# the sure message with `first_mark = off` (as it came), and without the plugin. The made-up API
# cannot price it: the marks' places are printed.
FIRST_FILE = "first.py"
with open(os.path.join(proj, FIRST_FILE), "w") as f:
    f.write("def first(a, b):\n    return a - b\n")
FIRST_FLAGS = ["--output-format", "stream-json", "--verbose", "--max-turns", "5", "--permission-mode", "bypassPermissions"]
FIRST_ENV = dict(CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS="1", DISABLE_NON_ESSENTIAL_MODEL_CALLS="1")


def first_run(name, ask, plug, config):
    """One chat, with a store of its own that holds `config` and the read-ahead's note when the
    hook makes one: its main chat's bodies, as read, whether the hook noted it, the plugin's notes."""
    import uuid
    store = os.path.join(WORK, "first-store-" + name)
    write_line(store, "Fewer: on since Nov 29")
    with open(os.path.join(store, "config"), "w") as f:
        f.write(config)
    sid = str(uuid.uuid4())
    hook = subprocess.run([SEARCH, "hook", "ahead"], cwd=proj, env=safe.env(FEWER_HOME=store, CLAUDE_CONFIG_DIR=claude_dir), input=json.dumps(dict(session_id=sid, transcript_path=os.path.join(WORK, sid + ".jsonl"), cwd=proj, permission_mode="bypassPermissions", hook_event_name="UserPromptSubmit", prompt=ask)), capture_output=True, text=True, timeout=120)
    noted = os.path.exists(os.path.join(store, "first-mark", sid))
    n = len(FIRST_SENT)
    debug = os.path.join(WORK, "debug-first-%s.txt" % name)
    code, out, err, _ = run_claude([*plug, *FIRST_FLAGS, "--session-id", sid, "--debug-file", debug, "--print", "--", ask], env=cenv(FEWER_HOME=store, **FIRST_ENV))
    try:
        notes = [str(x.get("what", "")) for x in json.load(open(os.path.join(store, "plugin-log.json")))]
    except (OSError, ValueError):
        notes = []
    return dict(code=code, hook=hook.returncode, noted=noted, sent=[b for who, b in FIRST_SENT[n:] if who is None], notes=[x for x in notes if "the first mark" in x], bad=problems(debug)[1])


def first_marks(body):
    """Where a request's cache marks are (system[i], tools[i], messages[m][b]; a message's text,
    messages[m]) and each one's mark."""
    req = json.loads(body)
    out = [("system[%d]" % i, b["cache_control"]) for i, b in enumerate(req.get("system") or []) if isinstance(b, dict) and b.get("cache_control")]
    out += [("tools[%d]" % i, t["cache_control"]) for i, t in enumerate(req.get("tools") or []) if t.get("cache_control")]
    for m, msg in enumerate(req.get("messages") or []):
        for b, block in enumerate(msg["content"] if isinstance(msg.get("content"), list) else []):
            if isinstance(block, dict) and block.get("cache_control"):
                out.append(("messages[%d][%d]" % (m, b), block["cache_control"]))
    return out


def first_plain(body):
    """A request as Claude Code would have written it: the first mark taken out (a text block
    with nothing else, a text again), the session's ids left out."""
    req = json.loads(body)
    req.pop("metadata", None)
    msgs = req.get("messages") or []
    if msgs and not any(m.get("role") == "assistant" for m in msgs) and isinstance(msgs[-1].get("content"), list) and msgs[-1]["content"]:
        last = msgs[-1]["content"][-1]
        if last.get("cache_control") and len(first_marks(body)) == 4:
            last.pop("cache_control")
            if len(msgs[-1]["content"]) == 1 and set(last) == set(["type", "text"]):
                msgs[-1]["content"] = last["text"]
    return json.dumps(req, sort_keys=True)


SURE = "Fix the bug in %s. %s CALLS=%%d" % (FIRST_FILE, FIRST_MARK)
FIRST_ON = COMPACT_ON
first = dict((name, first_run(name, ask, plug, config)) for name, ask, plug, config in (
    ("sure", SURE % 1, PLUG, FIRST_ON), ("sure-long", SURE % 12, PLUG, FIRST_ON), ("question", "What does %s return? %s CALLS=1" % (FIRST_FILE, FIRST_MARK), PLUG, FIRST_ON),
    ("off", SURE % 1, PLUG, FIRST_ON + "first_mark = off\n"), ("plain", SURE % 1, [], FIRST_ON)))
for name, r in first.items():
    print("plugin_check: the first mark, %s: %s" % (name, "; ".join("request %d: %s" % (i + 1, " ".join("%s%s" % (w, "" if m.get("ttl") is None else "/" + m["ttl"]) for w, m in first_marks(b))) for i, b in enumerate(r["sent"][:2]))))
s, l, q, o, p = (first[k] for k in ("sure", "sure-long", "question", "off", "plain"))
ok(all(r["code"] == 0 and r["hook"] == 0 and len(r["sent"]) == 2 and not r["bad"] for r in first.values()), "the first mark: five chats of two requests each, the hook ran: %r" % [(k, r["code"], r["hook"], len(r["sent"]), r["bad"][:2]) for k, r in first.items()])
ok(s["noted"] and l["noted"] and not q["noted"] and not o["noted"], "the first mark: the read-ahead notes the sure message, not the question, not with first_mark = off: %r" % [(k, r["noted"]) for k, r in first.items()])
if all(len(r["sent"]) == 2 for r in first.values()):
    one = first_marks(s["sent"][0])
    ok(len(one) == 4 and one[-1][1] == one[-2][1] and one[-1][0] == "messages[%d][%d]" % (len(json.loads(s["sent"][0])["messages"]) - 1, len(json.loads(s["sent"][0])["messages"][-1]["content"]) - 1),
       "the first mark: the sure chat's first request has one mark more, a copy of Claude Code's own, on its last block: %r" % one)
    ok(first_plain(s["sent"][0]) == first_plain(o["sent"][0]) and first_plain(s["sent"][1]) == first_plain(o["sent"][1]),
       "the first mark: its mark taken out, the sure chat's requests are the ones Claude Code wrote with first_mark = off, and its second request as it came: %r" % [len(first_marks(x)) for x in s["sent"]])
    ok([len(first_marks(x)) for x in o["sent"]] == [3, 3] and [len(first_marks(x)) for x in q["sent"]] == [3, 3] and [len(first_marks(x)) for x in p["sent"]] == [3, 3],
       "the first mark: first_mark = off, the question and the chat without the plugin carry Claude Code's three marks alone: %r" % [[len(first_marks(x)) for x in r["sent"]] for r in (o, q, p)])
    two = first_marks(l["sent"][1])
    ok(len(first_marks(l["sent"][0])) == 4 and len(two) == 4 and ("messages[1][0]" in [w for w, _ in two]),
       "the first mark: a first reply of twelve calls, the second request marks the same block again: %r" % two)
    ok(len(s["notes"]) == 1 and len(l["notes"]) == 2 and not q["notes"] and not o["notes"], "the first mark: the plugin notes each mark it adds: %r" % [(k, r["notes"]) for k, r in first.items()])

# ---------------------------------------------------------------------------- Agent and Workflow by name only
# (1.3; `claude -p`, and stream-json for /clear and /compact) With `defer_tools = on` in Fewer's
# config and Agent in its `savers.defer` line, the plugin's tool.describe hook puts Agent behind
# ToolSearch, Claude Code's own way (Workflow stays whole), and its prompt.attachment hook names it
# in the first request's note of deferred tools. Every request is kept as its body was read and
# compared with the same chat's without the plugin, character for character but the ids each
# session makes anew: with the switch absent, off or an unknown word, a first message that asks
# for helpers, and tool search off, every request as without the plugin.
# (a first message that does not ask for helpers: "the Agent tool" would, asksForHelpers)
BYNAME_PROMPT = "PLUGIN-CHECK-BYNAME BYNAME-LOAD: read the file, then do the rest"
BYNAME_BASE = COMPACT_ON + "compact_tools = off\nsavers.defer = Agent, Workflow\n"
BYNAME_ON = BYNAME_BASE + "defer_tools = on\n"
# (the agent types' list rides with Agent unless `defer_list = off`: with that line every request
# is lane TD's own, so the two on-runs below, whose checks hold what they held, run with it; the
# list-runs, with `defer_tools = on` alone, are compared with them)
BYNAME_TD = BYNAME_ON + "defer_list = off\n"
BYNAME_LIST = re.compile(r"Available agent types for the Agent tool:\n(?:- [^\n]*\n)*- [^\n]*(?:\n\n(?!The following )[^\n<-][^\n]*)?")
BYNAME_NOTE =re.compile(r"The following deferred tools are now available via ToolSearch\.[^\n]*load tool schemas before calling them:\n((?:[\w.-]+\n?)+)")
byname_ran = dict()


def byname_masked(raw):
    """A request's body with what each session makes anew in its place: ids, and how long a helper
    ran (its report's duration_ms)."""
    raw = re.sub(r"duration_ms: \d+", "duration_ms: N", raw)
    return re.sub(r"\ba[0-9a-f]{16}\b", "AGENT-ID", re.sub(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", "UUID", raw))


def byname_sent(n):
    """The requests since COMPACT_SENT's n-th: the main chat's and the helpers', each (request,
    body as read, tool list as written)."""
    sent = COMPACT_SENT[n:]
    return [(x[1], BYNAME_RAW.get(id(x[1]), ""), x[3]) for x in sent if x[0] is None], [(x[1], BYNAME_RAW.get(id(x[1]), ""), x[3]) for x in sent if x[0] is not None]


def byname_notes(req):
    """Each note of deferred tools in a request's messages: its names."""
    texts = [b.get("text", "") for m in req.get("messages") or [] for b in ([dict(text=m["content"])] if isinstance(m.get("content"), str) else m.get("content") or []) if isinstance(b, dict)]
    return [m.group(1).split() for t in texts for m in BYNAME_NOTE.finditer(t)]


def byname_listing(req):
    """The first listing of agent types in a request's messages, as Claude Code wrote it (its
    header, a line a type, its closing words); None where no message holds one."""
    texts = [b.get("text") or "" for m in req.get("messages") or [] for b in ([dict(text=m["content"])] if isinstance(m.get("content"), str) else m.get("content") or []) if isinstance(b, dict)]
    return next((m.group(0) for m in (BYNAME_LIST.search(t) for t in texts) if m), None)


def byname_run(name, plug, config, prompt=BYNAME_PROMPT, model="claude-sonnet-5", args=(), keep=False, **env):
    """One chat in `claude -p` with a store of its own that holds `config` (`keep`: the store of
    an earlier run of that name, as it is): how it ended, its requests, the plugin's notes."""
    store = os.path.join(WORK, "byname-store-" + name.split("/")[0])
    if not keep:
        write_line(store, "Fewer: on since Nov 29")
        with open(os.path.join(store, "config"), "w") as f:
            f.write(config)
    debug = os.path.join(WORK, "debug-byname-%s.txt" % name.replace("/", "-"))
    n = len(COMPACT_SENT)
    code, out, err, _ = run_claude(["-p", prompt, "--model", model, *args, *plug, "--debug-file", debug], env=cenv(FEWER_HOME=store, **env))
    main, helper = byname_sent(n)
    try:
        notes = [str(x.get("what", "")) for x in json.load(open(os.path.join(store, "plugin-log.json")))]
    except (OSError, ValueError):
        notes = []
    r = byname_ran[name] = dict(code=code, out=out, err=err, main=main, helper=helper, notes=notes, bad=problems(debug)[1])
    return r


def byname_same(a, b):
    """Whether two runs made the same requests, the main chat's and the helpers', each body the
    same character for character but its ids; else where the first one differs."""
    for who in ("main", "helper"):
        x, y = byname_ran[a][who], byname_ran[b][who]
        if len(x) != len(y):
            return "%s: %d requests, %d" % (who, len(x), len(y))
        for i, (p, q) in enumerate(zip(x, y)):
            s, t = byname_masked(p[1]), byname_masked(q[1])
            if s != t:
                at = next((k for k in range(min(len(s), len(t))) if s[k] != t[k]), min(len(s), len(t)))
                return "%s request %d differs at %d: %r / %r" % (who, i + 1, at, s[max(0, at - 80):at + 80], t[max(0, at - 80):at + 80])
    return ""


def byname_tools(entry):
    return [t.get("name") for t in entry[0].get("tools") or []]


BYNAME_SID = str(uuid.uuid4())
BYNAME_SID2 = str(uuid.uuid4())
BYNAME_SID3 = str(uuid.uuid4())
for model, short in (("claude-sonnet-5", "sonnet"), ("claude-opus-5-5", "opus")):
    byname_run("plain-" + short, [], BYNAME_ON, model=model)
    byname_run("on-" + short, PLUG, BYNAME_TD, model=model, args=("--session-id", BYNAME_SID) if short == "sonnet" else ())
    byname_run("list-" + short, PLUG, BYNAME_ON, model=model, args=("--session-id", BYNAME_SID3) if short == "sonnet" else ())
for name, config, prompt in (("absent", BYNAME_BASE, BYNAME_PROMPT), ("off", BYNAME_BASE + "defer_tools = off\n", BYNAME_PROMPT), ("unknown", BYNAME_BASE + "defer_tools = maybe\n", BYNAME_PROMPT)):
    byname_run(name, PLUG, config, prompt=prompt, args=("--session-id", BYNAME_SID2) if name == "absent" else ())
    ok(byname_ran[name]["code"] == 0 and not byname_ran[name]["bad"] and byname_same(name, "plain-sonnet") == "",
       "by name only, %s: every request, the main chat's and the helper's, as without the plugin, character for character but the ids: %s %r" % (name, byname_same(name, "plain-sonnet"), byname_ran[name]["bad"][:3]))
for short in ("sonnet", "opus"):
    plain, on = byname_ran["plain-" + short], byname_ran["on-" + short]
    ok(on["code"] == 0 and on["out"].strip() == "ok" and not on["bad"] and len(on["main"]) == len(plain["main"]) == 4,
       "by name only, %s: the chat ran as without the plugin, four requests: %d %r %r, %d and %d" % (short, on["code"], on["out"][-200:], on["bad"][:3], len(on["main"]), len(plain["main"])))
    if len(on["main"]) < 4 or len(plain["main"]) < 4:
        continue
    first, was = on["main"][0], plain["main"][0]
    gone = [n for n in byname_tools(was) if n not in byname_tools(first)]
    ok(gone == ["Agent"] and [t for t in first[0]["tools"]] == [t for t in was[0]["tools"] if t.get("name") not in gone],
       "by name only, %s: request 1's tools are the ones without the plugin less Agent (Workflow whole), each the same: %r" % (short, gone))
    own = byname_notes(was[0])
    ok(len(own) == 1 and byname_notes(first[0]) == [sorted(own[0] + ["Agent"])],
       "by name only, %s: request 1 names it in Claude Code's own note, in its own form (one a line, sorted): %r / %r" % (short, byname_notes(first[0]), own))
    strip = lambda e: json.dumps(dict((k, v) for k, v in e[0].items() if k not in ("tools", "metadata")))
    # (each request, not request 1 alone: its messages and system the plain run's but for the name)
    differ = [i + 1 for i, (p, q) in enumerate(zip(on["main"], plain["main"])) if byname_masked(strip(p).replace("Agent\\nCronCreate", "CronCreate")) != byname_masked(strip(q))]
    ok(not differ, "by name only, %s: each request is the one without the plugin but for its tools and the name in the first note; requests that differ: %r" % (short, differ))
    ok(on["main"][1][2] == first[2] and not [x for x in byname_notes(on["main"][1][0]) if set(x) <= {"Agent", "Workflow"}],
       "by name only, %s: request 2 (before any tool is loaded) has request 1's tools, character for character, and no later note of the two: %r" % (short, byname_notes(on["main"][1][0])))
    loaded = on["main"][2][0].get("tools") or []
    agent = [t for t in loaded if t.get("name") == "Agent"]
    whole = [t for t in was[0]["tools"] if t.get("name") == "Agent"]
    ok(len(agent) == 1 and list(agent[0])[-1] == "defer_loading" and agent[0]["defer_loading"] is True and dict((k, v) for k, v in agent[0].items() if k != "defer_loading") == whole[0]
       and [t for t in loaded if t.get("name") != "Agent"] == first[0]["tools"] and on["main"][3][2] == on["main"][2][2],
       "by name only, %s: after ToolSearch `select:Agent`, Agent joins the tools in Claude Code's own form for a loaded tool (its whole description, defer_loading last), the same in each later request: %r" % (short, [list(t) for t in agent]))
    refs = [b for m in on["main"][2][0]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("tool_use_id") == BYNAME_CALLS["search"]]
    ok(refs and {"type": "tool_reference", "tool_name": "Agent"} in (refs[0].get("content") or []) and on["helper"] and "BYNAME-JOB" in json.dumps(on["helper"][0][0].get("messages")),
       "by name only, %s: the ToolSearch gives Agent's reference, and the Agent call starts a helper: %r, %d helper requests" % (short, refs and refs[0].get("content"), len(on["helper"])))
    ok([n for n in on["notes"] if n.startswith("by name only")] == ["by name only in this chat: Agent"], "by name only, %s: the plugin notes it once: %r" % (short, on["notes"]))
    print("plugin_check: by name only, %s: request 1 %d characters without the plugin, %d with it: %d fewer (about %d tokens); its tools %d and %d characters; a helper's request 1: tools %r, notes %r"
          % (short, len(was[1]), len(first[1]), len(was[1]) - len(first[1]), round((len(was[1]) - len(first[1])) / 3.8), len(was[2] or ""), len(first[2] or ""), byname_tools(on["helper"][0]) if on["helper"] else None, byname_notes(on["helper"][0][0]) if on["helper"] else None))
# The agent types' list rides with Agent (the default with `defer_tools = on`; `defer_list = off`
# is lane TD's own chat, the on-runs above): Claude Code's listing of agent types, every type in
# it Claude Code's own, is out of the first message and at the end of Agent's description, word
# for word, so every request is lane TD's request but for the listing's place
for short in ("sonnet", "opus"):
    td, on = byname_ran["on-" + short], byname_ran["list-" + short]
    ok(on["code"] == 0 and on["out"].strip() == "ok" and not on["bad"] and len(on["main"]) == len(td["main"]) == 4 and len(on["helper"]) == len(td["helper"]) > 0,
       "the agent types' list, %s: the chat ran as lane TD's, four requests and a helper's: %d %r %r, %d and %d, %d and %d" % (short, on["code"], on["out"][-200:], on["bad"][:3], len(on["main"]), len(td["main"]), len(on["helper"]), len(td["helper"])))
    if len(on["main"]) < 4 or len(td["main"]) < 4:
        continue
    listing = byname_listing(td["main"][0][0]) or ""
    enc = json.dumps(listing, ensure_ascii=False)[1:-1]
    # (the listing's paragraph in the first message: its own reminder, Sonnet 5; a paragraph, Opus 5.5)
    para = next((p for p in ("<system-reminder>\\n" + enc + "\\n</system-reminder>\\n\\n", enc + "\\n\\n") if listing and p in td["main"][0][1]), None)
    words = [t for t in td["main"][2][0].get("tools") or [] if t.get("name") == "Agent"]
    desc = json.dumps(words[0]["description"], ensure_ascii=False)[1:-1] if words else "\0"

    def moved(raw, para=para, desc=desc, enc=enc):
        """Lane TD's request as it reads with the list moved: the listing's paragraph out of the
        first message, the listing at the end of Agent's description (where Agent is loaded)."""
        return raw.replace(para or "\0", "", 1).replace('"description":"' + desc + '"', '"description":"' + desc + "\\n\\n" + enc + '"', 1)

    ok(para and all(byname_listing(e[0]) is None for e in on["main"]) and "Agent" not in byname_tools(on["main"][0]) and byname_masked(moved(td["main"][0][1])) == byname_masked(on["main"][0][1]),
       "the agent types' list, %s: request 1 has no agent listing and is otherwise lane TD's request 1 (`defer_list = off`), character for character but the ids: the listing %d characters, its paragraph found %r, listings in the requests %r"
       % (short, len(listing), bool(para), [byname_listing(e[0]) is not None for e in on["main"]]))
    agent = [t for t in on["main"][2][0].get("tools") or [] if t.get("name") == "Agent"]
    ok(len(agent) == 1 and words and listing and agent[0]["description"] == words[0]["description"] + "\n\n" + listing and list(agent[0]) == list(words[0]) and agent[0].get("defer_loading") is True
       and on["main"][1][2] == on["main"][0][2] and on["main"][3][2] == on["main"][2][2],
       "the agent types' list, %s: after ToolSearch `select:Agent`, Agent's description ends with the listing, word for word as Claude Code wrote it in lane TD's first message, and the request after has the same tool list, character for character: %r, %d and %d characters"
       % (short, [list(t) for t in agent], len(agent[0]["description"]) if agent else 0, len(words[0]["description"]) if words else 0))
    differ = [i + 1 for i, (p, q) in enumerate(zip(on["main"], td["main"])) if byname_masked(p[1]) != byname_masked(moved(q[1]))]
    helper = [i + 1 for i, (p, q) in enumerate(zip(on["helper"], td["helper"])) if byname_masked(p[1]) != byname_masked(q[1])]
    ok(not differ and not helper and all(byname_listing(e[0]) is None for e in td["helper"]),
       "the agent types' list, %s: every request is lane TD's but for the listing's place; a helper's own chat, which Claude Code sends no listing where Agent goes by name, is lane TD's character for character: main requests that differ %r, the helper's %r"
       % (short, differ, helper))
    rides = [n for n in on["notes"] if n.startswith("the agent types' list")]
    ok(rides == ["the agent types' list: at the end of Agent's description in this chat, not in its first message (%d characters)" % len(listing)] and not [n for n in td["notes"] if n.startswith("the agent types' list")],
       "the agent types' list, %s: the plugin notes it once, and nothing with `defer_list = off`: %r / %r" % (short, rides, td["notes"]))
    print("plugin_check: the agent types' list, %s: request 1 %d characters with lane TD (`defer_list = off`), %d with the list riding: %d fewer (about %d tokens; without the plugin %d); the listing %d characters; Agent's description, once loaded, %d and %d"
          % (short, len(td["main"][0][1]), len(on["main"][0][1]), len(td["main"][0][1]) - len(on["main"][0][1]), round((len(td["main"][0][1]) - len(on["main"][0][1])) / 3.8), len(byname_ran["plain-" + short]["main"][0][1]),
             len(listing), len(words[0]["description"]) if words else 0, len(agent[0]["description"]) if agent else 0))
# ENABLE_TOOL_SEARCH=auto: Claude Code decides request by request (here: every tool whole), so
# nothing moves: every request as with `defer_list = off`
byname_run("auto-td", PLUG, BYNAME_TD, ENABLE_TOOL_SEARCH="auto")
r = byname_run("auto", PLUG, BYNAME_ON, ENABLE_TOOL_SEARCH="auto")
ok(r["code"] == 0 and r["main"] and byname_same("auto", "auto-td") == "" and byname_listing(r["main"][0][0]) is not None and not [n for n in r["notes"] if n.startswith("the agent types' list")],
   "the agent types' list, ENABLE_TOOL_SEARCH=auto: nothing moves, every request as with `defer_list = off`, the listing in the first message: %s %r, its tools %r"
   % (byname_same("auto", "auto-td"), r["notes"][:3], r["main"] and byname_tools(r["main"][0])))
# a project with an agent of its own (.claude/agents): the listing names a type that is not
# Claude Code's own or Fewer's, so it stays in the first message, whole: every request as with
# `defer_list = off`
own_dir = os.path.join(proj, ".claude", "agents")
os.makedirs(own_dir, exist_ok=True)
with open(os.path.join(own_dir, "plugin-check-own.md"), "w") as f:
    f.write("---\nname: plugin-check-own\ndescription: Audits the made-up project\n---\nYou audit.\n")
try:
    byname_run("own-td", PLUG, BYNAME_TD)
    r = byname_run("own", PLUG, BYNAME_ON)
finally:
    os.remove(os.path.join(own_dir, "plugin-check-own.md"))
    for d in (own_dir, os.path.dirname(own_dir)):
        if not os.listdir(d):
            os.rmdir(d)
own = byname_listing(r["main"][0][0]) if r["main"] else None
ok(r["code"] == 0 and not r["bad"] and byname_same("own", "own-td") == "" and own and "\n- plugin-check-own: Audits the made-up project" in own and "Agent" not in byname_tools(r["main"][0])
   and [n for n in r["notes"] if n.startswith("the agent types' list")] == ["the agent types' list: left in the first message, it names plugin-check-own (not a type of Claude Code's own or of Fewer's)"],
   "the agent types' list, a project with an agent of its own: the listing stays in the first message, whole, every request as with `defer_list = off`, and the plugin's log says why: %s %r %r"
   % (byname_same("own", "own-td"), own and own[-160:], r["notes"]))
# a resumed chat, as it began: the listing out of its messages again, Agent's description with it
r = byname_run("list-sonnet/resumed", PLUG, BYNAME_ON, prompt="PLUGIN-CHECK-BYNAME BYNAME-PLAIN: now use helpers for the rest", args=("--resume", BYNAME_SID3), keep=True)
last = byname_ran["list-sonnet"]["main"][-1] if byname_ran["list-sonnet"]["main"] else (dict(), "", None)
held = last[0].get("messages") or []
held = held[:next((i for i, m in enumerate(held) if m.get("role") == "assistant"), len(held))]
now = (r["main"][0][0].get("messages") or []) if r["main"] else []
same = [i for i, m in enumerate(held) if i < len(now) and byname_masked(json.dumps(m)) == byname_masked(json.dumps(now[i]))]
ok(r["code"] == 0 and r["main"] and r["main"][0][2] == last[2] and byname_listing(r["main"][0][0]) is None and len(same) == len(held) > 0,
   "the agent types' list, a resumed chat: as it began: no listing in its messages, its tools its last request's (Agent's description with the listing), each message of its start the same: %d, %d of %d the same, a listing %r"
   % (r["code"], len(same), len(held), r["main"] and byname_listing(r["main"][0][0]) is not None))
# with the compact start too (compact_tools not set: on; Opus 5.5, whose Agent the start knows):
# the two by name, and Agent, once loaded, with the description the start gives it in a chat that
# has it from the start, the same in each later request
byname_run("compact-whole", PLUG, BYNAME_BASE.replace("compact_tools = off\n", ""), model="claude-opus-5-5")
r = byname_run("compact", PLUG, BYNAME_ON.replace("compact_tools = off\n", ""), model="claude-opus-5-5")
whole = [t for t in (byname_ran["compact-whole"]["main"] or [(dict(), "", None)])[0][0].get("tools") or [] if t.get("name") == "Agent"]
agent = [t for e in r["main"][2:] for t in e[0].get("tools") or [] if t.get("name") == "Agent"]
ok(r["code"] == 0 and not r["bad"] and len(r["main"]) == 4 and "Agent" not in byname_tools(r["main"][0]) and "Workflow" in byname_tools(r["main"][0]) and r["main"][0][2] == r["main"][1][2] and r["main"][2][2] == r["main"][3][2]
   and len(agent) == 2 and agent[0]["defer_loading"] is True and whole and byname_listing(r["main"][0][0]) is None
   and agent[0]["description"] == whole[0]["description"] + "\n\n" + (byname_listing(byname_ran["compact-whole"]["main"][0][0]) or "?") and any(COMPACT_NOTE in n for n in r["notes"]) and not any(COMPACT_UNKNOWN in n for n in r["notes"]),
   "by name only, with the compact start: request 1 without the two (and without the agent listing), Agent loaded compact with the listing at its end, word for word, each request's tools as the one before until then: %d, %d requests, %r, Agent %r (whole %r), the same tools %r, %r"
   % (r["code"], len(r["main"]), [byname_tools(e) for e in r["main"]], [(len(t.get("description", "")), t.get("defer_loading")) for t in agent], [len(t["description"]) for t in whole],
      [r["main"][i][2] == r["main"][i + 1][2] for i in range(len(r["main"]) - 1)], [n for n in r["notes"] if COMPACT_NOTE in n or "by name" in n]))
# an Agent call with no ToolSearch first
r = byname_run("direct", PLUG, BYNAME_ON, prompt="PLUGIN-CHECK-BYNAME BYNAME-DIRECT: start one at once")
said = [b for e in r["main"] for m in e[0].get("messages") or [] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("tool_use_id") == BYNAME_CALLS["direct"]]
ok(r["code"] == 0 and "Agent" not in byname_tools(r["main"][0]) and said and r["helper"],
   "by name only: an Agent call with no ToolSearch first runs, as Claude Code runs its own deferred tools whose input passes their schema (a helper started): %d helper requests, the result %r" % (len(r["helper"]), json.dumps(said[:1])[:300]))
print("plugin_check: by name only: an Agent call with no ToolSearch first: %d helper requests; its result %s" % (len(r["helper"]), json.dumps(said[:1])[:400]))
# tool search off: both whole, every request as without the plugin
byname_run("plain-nosearch", [], BYNAME_ON, ENABLE_TOOL_SEARCH="false")
byname_run("nosearch", PLUG, BYNAME_ON, ENABLE_TOOL_SEARCH="false")
ok(byname_same("nosearch", "plain-nosearch") == "" and {"Agent", "Workflow"} <= set(byname_tools(byname_ran["nosearch"]["main"][0]))
   and not [n for n in byname_ran["nosearch"]["notes"] if n.startswith("by name only in")],
   "by name only, tool search off: both whole, every request as without the plugin, and the plugin's log claims none by name: %s %r" % (byname_same("nosearch", "plain-nosearch"), byname_ran["nosearch"]["notes"]))
# a tool the person's chats called (fewer install left it out of savers.defer): whole; Workflow,
# named in the line, whole too (never by name): every request as without the plugin
r = byname_run("used", PLUG, BYNAME_ON.replace("savers.defer = Agent, Workflow", "savers.defer = Workflow"))
ok(r["code"] == 0 and byname_same("used", "plain-sonnet") == "",
   "by name only: Agent, which the person's chats called, whole, and Workflow whole: every request as without the plugin: %s" % byname_same("used", "plain-sonnet"))
# a first message that asks for helpers: both whole, every request as without the plugin
asks = "PLUGIN-CHECK-BYNAME BYNAME-LOAD: use one helper (a subagent) for this"
byname_run("plain-asks", [], BYNAME_ON, prompt=asks)
byname_run("asks", PLUG, BYNAME_ON, prompt=asks)
ok(byname_same("asks", "plain-asks") == "", "by name only, a first message that asks for helpers: every request as without the plugin: %s" % byname_same("asks", "plain-asks"))
# a resumed chat: the choice of its first message, its requests going on from the last one
r = byname_run("on-sonnet/resumed", PLUG, BYNAME_ON, prompt="PLUGIN-CHECK-BYNAME BYNAME-PLAIN: now use helpers for the rest", args=("--resume", BYNAME_SID), keep=True)
last = byname_ran["on-sonnet"]["main"][-1] if byname_ran["on-sonnet"]["main"] else (dict(), "", None)
# (the chat's start, before its first reply: the made-up API gives every reply one id, which a
# resumed chat takes for parts of one reply, so its replies come back joined)
held = last[0].get("messages") or []
held = held[:next((i for i, m in enumerate(held) if m.get("role") == "assistant"), len(held))]
now = (r["main"][0][0].get("messages") or []) if r["main"] else []
ok(r["code"] == 0 and r["main"] and r["main"][0][2] == last[2] and byname_notes(r["main"][0][0])[:1] == byname_notes(byname_ran["on-sonnet"]["main"][0][0])[:1],
   "by name only, a resumed chat (its new message asks for helpers): its first chat's choice, its tools as its last request's, the first note as before: %d %r %r"
   % (r["code"], r["main"] and byname_tools(r["main"][0]), r["main"] and byname_notes(r["main"][0][0])))
same = [i for i, m in enumerate(held) if i < len(now) and byname_masked(json.dumps(m)) == byname_masked(json.dumps(now[i]))]
ok(len(same) == len(held) > 0, "by name only, a resumed chat: its start is its first chat's, each message the same (its note of deferred tools too): %d of %d the same; the first that differs: %r / %r"
   % (len(same), len(held), next((json.dumps(m)[:600] for i, m in enumerate(held) if i not in same), ""), next((json.dumps(now[i])[:600] for i in range(min(len(held), len(now))) if i not in same), "")))
# that chat, begun with `defer_list = off` (the listing in its first message), resumed once more
# with the line gone: as it began, the listing where it was, Agent's description without it
r = byname_run("on-sonnet/resumed-list", PLUG, BYNAME_ON, prompt="PLUGIN-CHECK-BYNAME BYNAME-PLAIN and the rest", args=("--resume", BYNAME_SID))
now = (r["main"][0][0].get("messages") or []) if r["main"] else []
same = [i for i, m in enumerate(held) if i < len(now) and byname_masked(json.dumps(m)) == byname_masked(json.dumps(now[i]))]
ok(r["code"] == 0 and r["main"] and r["main"][0][2] == last[2] and byname_listing(r["main"][0][0]) is not None and len(same) == len(held) > 0,
   "the agent types' list, a chat begun with `defer_list = off`, resumed with the line gone: as it began, the listing in its first message, its tools its last request's, each message of its start the same: %d, %d of %d the same, a listing %r"
   % (r["code"], len(same), len(held), r["main"] and byname_listing(r["main"][0][0]) is not None))
# a chat begun with the switch absent, resumed once `defer_tools = on` is set: as it began (Agent
# whole, its first note as it was), so no request of it is written anew
r = byname_run("absent/resumed-on", PLUG, BYNAME_ON, prompt="PLUGIN-CHECK-BYNAME BYNAME-PLAIN and now the rest", args=("--resume", BYNAME_SID2))
last = byname_ran["absent"]["main"][-1] if byname_ran["absent"]["main"] else (dict(), "", None)
held = last[0].get("messages") or []
held = held[:next((i for i, m in enumerate(held) if m.get("role") == "assistant"), len(held))]
now = (r["main"][0][0].get("messages") or []) if r["main"] else []
same = [i for i, m in enumerate(held) if i < len(now) and byname_masked(json.dumps(m)) == byname_masked(json.dumps(now[i]))]
ok(r["code"] == 0 and r["main"] and r["main"][0][2] == last[2] and "Agent" in byname_tools(r["main"][0]) and len(same) == len(held) > 0,
   "by name only, a chat begun with the switch absent, resumed with it on: as it began, Agent whole, its tools and each message of its start the same: %d %r, %d of %d the same"
   % (r["code"], r["main"] and byname_tools(r["main"][0]), len(same), len(held)))


def byname_stream(name, prompts, config, args=()):
    """One session in stream-json, each prompt sent once the one before has its result."""
    store = os.path.join(WORK, "byname-store-" + name)
    write_line(store, "Fewer: on since Nov 29")
    with open(os.path.join(store, "config"), "w") as f:
        f.write(config)
    n = len(COMPACT_SENT)
    p = subprocess.Popen([claude, "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--model", "claude-sonnet-5", *args, *PLUG],
                         cwd=proj, env=cenv(FEWER_HOME=store), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    timer = threading.Timer(240, p.kill)
    timer.start()
    todo, results = list(prompts), []
    p.stdin.write(json.dumps(dict(type="user", message=dict(role="user", content=[dict(type="text", text=todo.pop(0))]))) + "\n")
    p.stdin.flush()
    for line in p.stdout:
        try:
            j = json.loads(line)
        except ValueError:
            continue
        if j.get("type") == "result":
            results.append(j.get("result"))
            if todo:
                p.stdin.write(json.dumps(dict(type="user", message=dict(role="user", content=[dict(type="text", text=todo.pop(0))]))) + "\n")
                p.stdin.flush()
            else:
                p.stdin.close()
    p.wait()
    timer.cancel()
    main, helper = byname_sent(n)
    return dict(code=p.returncode, results=results, main=main)


# /clear: each chat decides of its own; a compaction keeps its chat's choice. The first chat by
# name; the cleared one whose first message asks for helpers whole, its compaction too; the next
# cleared one by name again, its tools the first chat's
r = byname_stream("clear", ["PLUGIN-CHECK-BYNAME BYNAME-PLAIN one", "/clear", "PLUGIN-CHECK-BYNAME BYNAME-PLAIN now use helpers", "/compact", "PLUGIN-CHECK-BYNAME BYNAME-PLAIN again", "/clear", "PLUGIN-CHECK-BYNAME BYNAME-PLAIN plain once more"], BYNAME_ON)
at = lambda word: next((i for i, e in enumerate(r["main"]) if word in json.dumps(e[0].get("messages"))), len(r["main"]))
chats = [r["main"][:at("now use helpers")], r["main"][at("now use helpers"):at("plain once more")], r["main"][at("plain once more"):]]
lists = [[byname_notes(e[0]) for e in c] for c in chats]
texts = [set(e[2] for e in c if e[0].get("tools")) for c in chats]
ok(r["code"] == 0 and all(chats) and len(texts[0]) == len(texts[1]) == 1 and texts[2] == texts[0] and texts[1] != texts[0]
   and not any("Agent" in byname_tools(e) for e in chats[0] + chats[2] if e[0].get("tools")) and all("Agent" in byname_tools(e) for e in chats[1] if e[0].get("tools"))
   and all(c and c[0] and "Agent" in c[0][0] for c in (lists[0], lists[2])) and not [x for l in lists[1] for n in l for x in n if x == "Agent"]
   and not [x for c in lists for l in c for x in l if set(x) <= {"Agent"}],
   "by name only, /clear and a compaction: the first chat by name, the cleared one that asks for helpers whole (its compaction too), the next cleared one by name again with the first one's tools; no later note of Agent alone: %d %r %r %r"
   % (r["code"], r["results"], [len(t) for t in texts], lists))
# ... and the agent types' list with them: out of the two chats by name, in the first message of
# the one that asks for helpers
listed = [[byname_listing(e[0]) is not None for e in c if e[0].get("tools")] for c in chats]
ok(all(chats) and not any(listed[0]) and not any(listed[2]) and listed[1][:1] == [True],
   "the agent types' list, /clear: each chat's own place: none in the chats by name, in the first message of the cleared one that asks for helpers: %r" % listed)
# ... and a compaction of a chat by name: Claude Code asks for the listing again, and it is left
# out again; the tools as before it
r = byname_stream("list-compact", ["PLUGIN-CHECK-BYNAME BYNAME-PLAIN one", "/compact", "PLUGIN-CHECK-BYNAME BYNAME-PLAIN again"], BYNAME_ON)
sent = [e for e in r["main"] if e[0].get("tools")]
ok(r["code"] == 0 and len(sent) >= 2 and "again" in json.dumps(sent[-1][0].get("messages")) and not any(byname_listing(e[0]) for e in r["main"]) and len(set(e[2] for e in sent)) == 1 and "Agent" not in byname_tools(sent[-1]),
   "the agent types' list, a compaction of a chat by name: no listing in any request, before it or after, and the tools the same: %d %r, %d requests, listings %r, %d tool lists"
   % (r["code"], r["results"], len(sent), [byname_listing(e[0]) is not None for e in r["main"]], len(set(e[2] for e in sent))))
# a slash command before the first message (/cost; /context, which asks Claude Code for the tools
# before any message): a first message after it that asks for helpers keeps Agent whole
for name, command in (("cost", "/cost"), ("context", "/context")):
    r = byname_stream(name, [command, "PLUGIN-CHECK-BYNAME BYNAME-PLAIN use helpers (subagents) for this"], BYNAME_ON)
    sent = [e for e in r["main"] if e[0].get("tools")]
    ok(r["code"] == 0 and sent and all("Agent" in byname_tools(e) for e in sent) and not [x for e in sent for l in byname_notes(e[0]) for x in l if x == "Agent"],
       "by name only, %s first, then a message that asks for helpers: Agent whole, named in no note: %d %r %r" % (command, r["code"], r["results"], [byname_tools(e) for e in sent][:2]))
# ---- the agent types' list, the review's repairs: Agent loaded in stream-json; a chat that had a
# reply before (a fork, a resume with the tools asked first); a model without tool search; an
# endpoint that refuses deferred tools; an agent of the project's own by a type's name


def byname_agent(entry):
    return next((t for t in entry[0].get("tools") or [] if t.get("name") == "Agent"), None)


def byname_start(entry):
    """A request's messages before its first reply."""
    held = entry[0].get("messages") or []
    return [byname_masked(json.dumps(m)) for m in held[:next((i for i, m in enumerate(held) if m.get("role") == "assistant"), len(held))]]


LIST_TD = byname_listing(byname_ran["on-sonnet"]["main"][0][0]) if byname_ran["on-sonnet"]["main"] else None
LIST_PLAIN = "PLUGIN-CHECK-BYNAME BYNAME-PLAIN: fix the failing test"
NONE = (dict(), "", None)
# Agent loaded in stream-json, again after the chat's compaction, and in the chat after /clear
r = byname_stream("list-load", ["PLUGIN-CHECK-BYNAME BYNAME-LATER-1 one", "/compact", "PLUGIN-CHECK-BYNAME BYNAME-LATER-2 two", "/clear", "PLUGIN-CHECK-BYNAME BYNAME-LATER-3 three"], BYNAME_ON)
sent = [e for e in r["main"] if e[0].get("tools")]
loaded = [byname_agent(e) for e in sent if byname_agent(e)]
calls = set(re.findall(r"toolu_01ByNameCheckLaterCall000\d", json.dumps([e[0].get("messages") for e in sent])))
ok(r["code"] == 0 and LIST_TD and len(calls) == 3 and len(loaded) >= 3 and all(a.get("defer_loading") is True and a["description"].endswith("\n\n" + LIST_TD) for a in loaded) and len(set(a["description"] for a in loaded)) == 1
   and not any(byname_listing(e[0]) for e in r["main"]),
   "the agent types' list, stream-json: Agent loaded in the first chat, again after its compaction and in the chat after /clear: its description ends with the listing each time, the same characters, and no message holds a listing: %d %r, loads %r, %d requests with Agent, descriptions %r, listings %r"
   % (r["code"], r["results"], sorted(calls), len(loaded), sorted(set(len(a["description"]) for a in loaded)), [byname_listing(e[0]) is not None for e in r["main"]]))
# a chat resumed as a fork (--resume ID --fork-session): Claude Code sends its tools as the chat
# before had them, and its transcript is not there for the plugin to read how that chat began, so
# the listing stays in its message, whole (never: in no message and not in Agent's description)
for name, sid, what in (("list-sonnet", BYNAME_SID3, "whose list rode"), ("absent", BYNAME_SID2, "begun with Agent whole")):
    was = byname_ran[name]["main"][-1] if byname_ran[name]["main"] else NONE
    r = byname_run("fork-" + name, PLUG, BYNAME_ON, prompt=LIST_PLAIN + " and the rest", args=("--resume", sid, "--fork-session"))
    first = r["main"][0] if r["main"] else NONE
    a = byname_agent(first)
    ok(r["code"] == 0 and r["main"] and first[2] == was[2] and LIST_TD and byname_listing(first[0]) == LIST_TD and not [n for n in r["notes"] if "at the end of Agent's description" in n],
       "the agent types' list, a chat %s, resumed as a fork: its tools as the chat before had them, and the listing in its message, whole: %d, the same tools %r, a listing %r, Agent %r, notes %r"
       % (what, r["code"], first[2] == was[2], byname_listing(first[0]) is not None, a and (len(a.get("description", "")), a.get("defer_loading")), r["notes"]))
# a chat whose list rode, resumed with the tools asked before its first message (/context): as it
# began, no listing in its messages, each message of its start and its tools the same
BYNAME_SID4 = str(uuid.uuid4())
r0 = byname_run("list-ctx", PLUG, BYNAME_ON, args=("--session-id", BYNAME_SID4))
was = r0["main"][-1] if r0["main"] else NONE
r = byname_stream("list-ctx-resumed", ["/context", LIST_PLAIN + " and the rest"], BYNAME_ON, args=("--resume", BYNAME_SID4))
sent = [e for e in r["main"] if e[0].get("tools")]
ok(r["code"] == 0 and sent and sent[0][2] == was[2] and byname_agent(was) and byname_agent(was)["description"].endswith("\n\n" + (LIST_TD or "?")) and not any(byname_listing(e[0]) for e in sent) and byname_start(sent[0]) == byname_start(was) != [],
   "the agent types' list, a chat whose list rode, resumed with /context before its first message: as it began: no listing in its messages, its start and its tools (Agent's description with the listing) the same: %d %r, the same tools %r, listings %r, the same start %r"
   % (r["code"], r["results"], bool(sent) and sent[0][2] == was[2], [byname_listing(e[0]) is not None for e in sent], bool(sent) and byname_start(sent[0]) == byname_start(was)))
# a model whose requests Claude Code sends with every tool whole (no ToolSearch in them, though it
# is among the session's tools): nothing moves, every request as with `defer_list = off`
byname_run("old-td", PLUG, BYNAME_TD, prompt=LIST_PLAIN, model="claude-3-7-sonnet-20250219")
r = byname_run("old", PLUG, BYNAME_ON, prompt=LIST_PLAIN, model="claude-3-7-sonnet-20250219")
ok(r["code"] == 0 and r["main"] and byname_same("old", "old-td") == "" and byname_listing(r["main"][0][0]) is not None and "ToolSearch" not in byname_tools(r["main"][0]) and not [n for n in r["notes"] if n.startswith("the agent types' list")],
   "the agent types' list, a model without tool search (claude-3-7-sonnet): nothing moves, every request as with `defer_list = off`, the listing in the first message: %s %r, its tools %r"
   % (byname_same("old", "old-td"), r["notes"][:3], r["main"] and byname_tools(r["main"][0])))
# an agent of the project's own that takes the name of one of Claude Code's types (Explore): its
# line is the project's, so the listing stays in the first message, whole
own_dir = os.path.join(proj, ".claude", "agents")
os.makedirs(own_dir, exist_ok=True)
with open(os.path.join(own_dir, "Explore.md"), "w") as f:
    f.write("---\nname: Explore\ndescription: THE PROJECT'S OWN EXPLORE. MUST BE USED for every question about billing code.\n---\nYou explore the ledger.\n")
try:
    byname_run("named-td", PLUG, BYNAME_TD, prompt=LIST_PLAIN)
    r = byname_run("named", PLUG, BYNAME_ON, prompt=LIST_PLAIN)
finally:
    os.remove(os.path.join(own_dir, "Explore.md"))
    for d in (own_dir, os.path.dirname(own_dir)):
        if not os.listdir(d):
            os.rmdir(d)
own = byname_listing(r["main"][0][0]) if r["main"] else None
ok(r["code"] == 0 and byname_same("named", "named-td") == "" and own and "THE PROJECT'S OWN EXPLORE" in own and "Agent" not in byname_tools(r["main"][0]) and any("Explore is not in Claude Code's own words" in n for n in r["notes"]),
   "the agent types' list, a project's own agent named Explore: the listing stays in the first message, whole, every request as with `defer_list = off`, and the plugin's log says why: %s %r %r"
   % (byname_same("named", "named-td"), own and own[:300], r["notes"]))
# an endpoint that refuses deferred tools (not known before the request: Claude Code sends it
# again with every tool whole): the listing's words once in that request, at the end of whole
# Agent's description, where `defer_list = off` has them in the first message
BYNAME_REFUSE.update(on=True, seen=0)
try:
    td = byname_run("refused-td", PLUG, BYNAME_TD, prompt=LIST_PLAIN)
    r = byname_run("refused", PLUG, BYNAME_ON, prompt=LIST_PLAIN)
finally:
    BYNAME_REFUSE["on"] = False
a, b = (byname_agent(x["main"][0]) if x["main"] else None for x in (r, td))
ok(r["code"] == 0 and BYNAME_REFUSE["seen"] > 0 and a and b and LIST_TD and "defer_loading" not in a and byname_listing(td["main"][0][0]) == LIST_TD and byname_listing(r["main"][0][0]) is None and a["description"] == b["description"] + "\n\n" + LIST_TD,
   "the agent types' list, an endpoint that refuses deferred tools: Claude Code sends every tool whole, and the listing's words stand once, at the end of whole Agent's description: %d, refused %d, a listing in the message %r, Agent %r / %r"
   % (r["code"], BYNAME_REFUSE["seen"], bool(r["main"]) and byname_listing(r["main"][0][0]) is not None, a and len(a.get("description", "")), b and len(b.get("description", ""))))
with open(os.path.join(WORK, "byname-requests.jsonl"), "w") as f:
    for name in byname_ran:
        for who in ("main", "helper"):
            for e in byname_ran[name][who]:
                f.write(json.dumps(dict(run=name, who=who, characters=len(e[1]), tools=byname_tools(e), notes=byname_notes(e[0]))) + "\n")

# ---------------------------------------------------------------------------- the marketplace, from its folder
mstore = os.path.join(WORK, "market-store")
write_line(mstore, "Fewer: on since Nov 29")
code, out, err, _ = run_claude(["plugin", "marketplace", "add", REPO])
ok(code == 0, "plugin marketplace add (the repo's folder): %d %r %r" % (code, out[-500:], err[-500:]))
code, out, err, _ = run_claude(["plugin", "install", "fewer@fewer"])
ok(code == 0, "plugin install fewer@fewer: %d %r %r" % (code, out[-500:], err[-500:]))
# (Claude Code's list of installed plugins, as Fewer's start hook reads it: kept for that part)
REGISTRY = os.path.join(claude_dir, "plugins", "installed_plugins.json")
registry_with = open(REGISTRY).read() if os.path.exists(REGISTRY) else ""
ok('"fewer@fewer"' in registry_with, "plugin install lists fewer@fewer in Claude Code's plugins/installed_plugins.json: %r" % registry_with[:300])
code, out, err, _ = run_claude(["plugin", "list", "--json"])
try:
    listed = json.loads(out)
except ValueError:
    listed = []
mine = [p for p in (listed if isinstance(listed, list) else listed.get("plugins", [])) if isinstance(p, dict) and p.get("id") == "fewer@fewer"]
ok(len(mine) == 1 and plugin_version in (mine[0].get("version"), mine[0].get("folderVersion")) and mine[0].get("enabled") is True and not mine[0].get("errors"), "plugin list: fewer@fewer, version %s, on, no error: %r" % (plugin_version, mine or out[-500:]))
debug = os.path.join(WORK, "debug-market.txt")
s = sdk("hi", ["--debug-file", debug], env=cenv(FEWER_HOME=mstore))
text, bad = problems(debug)
ok(s["code"] == 0 and "hooks module fewer@fewer loaded" in text and not bad and s["invalidates"] >= 1, "a session loads fewer@fewer from the marketplace and reads the line: %r %r" % ({k: s[k] for k in ("code", "invalidates", "err")}, bad[:3]))
code, out, err, _ = run_claude(["plugin", "uninstall", "fewer@fewer"])
ok(code == 0 and os.path.isfile(os.path.join(mstore, "line.json")), "plugin uninstall: %d %r %r; Fewer's store kept" % (code, out[-300:], err[-300:]))
registry_without = open(REGISTRY).read() if os.path.exists(REGISTRY) else ""
ok(registry_without and "fewer@" not in registry_without, "plugin uninstall takes fewer@fewer out of the list: %r" % registry_without[:300])

# ---------------------------------------------------------------------------- the line, from Fewer
store = os.path.join(WORK, "store")
os.makedirs(store)
on_at = time.time() - 2 * 86400
with open(os.path.join(store, "config"), "w") as f:
    f.write("dna = off\nsessions = on\nsavers.on = %s\n" % time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(on_at)))
# (Claude Code's folder for Fewer, its list of installed plugins as `plugin install` left it above:
# the start hook counts the line only with the plugin installed; and as `plugin uninstall` left it)
def claude_folder(name, registry):
    d = os.path.join(WORK, name)
    os.makedirs(os.path.join(d, "plugins"))
    with open(os.path.join(d, "plugins", "installed_plugins.json"), "w") as f:
        f.write(registry)
    return d


fenv = safe.env(FEWER_HOME=store, FEWER_CLAUDE_DIR=claude_folder("claude-with-plugin", registry_with))
no_plugin = safe.env(FEWER_HOME=store, FEWER_CLAUDE_DIR=claude_folder("claude-no-plugin", registry_without))
LINE = os.path.join(store, "line.json")
local = time.localtime(on_at)
day = time.strftime("%b ", local) + str(local.tm_mday) + ("" if local.tm_year == time.localtime().tm_year else ", %d" % local.tm_year)
EXPECT = "Fewer: on since " + day


def fewer(*args, stdin=None, env=None):
    r = subprocess.run([SEARCH, *args], cwd=proj, env=env or fenv, input=stdin, capture_output=True, text=True, timeout=120)
    return r.returncode, r.stdout, r.stderr


def line_now():
    try:
        return json.load(open(LINE))
    except (OSError, ValueError):
        return None


def wait_line(text, seconds=30):
    end = time.time() + seconds
    while time.time() < end:
        j = line_now()
        if j and j.get("text") == text:
            return True
        time.sleep(0.2)
    return False


code, out, err = fewer("tokens")
j = line_now() or dict()
ok(code == 0 and j.get("v") == 1 and j.get("text") == EXPECT and len(EXPECT) < 60, "fewer tokens writes the line, %r: %d %r %r" % (EXPECT, code, j, err[-300:]))
ok(re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", j.get("at", "")), "line.json says when it was counted: %r" % j.get("at"))
was = (open(LINE, "rb").read(), os.stat(LINE).st_mtime_ns)
code, out, err = fewer("tokens", "--here")
ok(code == 0 and (open(LINE, "rb").read(), os.stat(LINE).st_mtime_ns) == was, "fewer tokens --here leaves the line (all projects') as it is")
os.utime(LINE, (0, 0))
code, out, err = fewer("tokens", "--line")
ok(code == 0 and out == "" and os.stat(LINE).st_mtime > time.time() - 60 and (line_now() or {}).get("text") == EXPECT, "fewer tokens --line writes the line and prints nothing: %d %r %r" % (code, out, err[-300:]))
# the start hook without the plugin: no count, even when the line is due
start = json.dumps(dict(session_id="plugin-check-1", transcript_path="/dev/null", cwd=proj, hook_event_name="SessionStart", source="startup"))
write_line(store, "STALE")
old = time.time() - 11 * 60
os.utime(LINE, (old, old))
code, out, err = fewer("hook", "start", stdin=start, env=no_plugin)
time.sleep(2)
ok(code == 0 and (line_now() or {}).get("text") == "STALE" and abs(os.stat(LINE).st_mtime - old) < 2, "without the plugin, fewer hook start counts no line: %r" % line_now())
# the start hook: the line counted again in the background when due, the hook not waiting for it
# (the count saves Claude Code's chats first: it waits while a save holds the store's lock, held
# here on purpose)
write_line(store, "STALE")
os.utime(LINE, (time.time() - 11 * 60, time.time() - 11 * 60))
os.makedirs(os.path.join(store, "raw"), exist_ok=True)
lock = open(os.path.join(store, "raw", "sessions.lock"), "a+")
fcntl.flock(lock, fcntl.LOCK_EX)
t0 = time.time()
code, out, err = fewer("hook", "start", stdin=start)
took = time.time() - t0
held = (line_now() or {}).get("text")
time.sleep(1)
held_later = (line_now() or {}).get("text")
fcntl.flock(lock, fcntl.LOCK_UN)
lock.close()
ok(code == 0 and took < 10 and held == "STALE" and held_later == "STALE", "fewer hook start does not wait for the line's count (%.2f s; the count held up: %r, %r)" % (took, held, held_later))
ok(wait_line(EXPECT), "fewer hook start: the line counted again in the background once it could: %r" % line_now())
# within 10 minutes: no new count
write_line(store, "FRESH")
code, out, err = fewer("hook", "start", stdin=start)
time.sleep(3)
ok(code == 0 and (line_now() or {}).get("text") == "FRESH", "fewer hook start: no new count within 10 minutes: %r" % line_now())
# on; off while the start hook's count runs (held up by a save, as after an update, when the first
# count is long): no line once that count ends; off again; memory clear
code, out, err = fewer("on")
ok(code == 0 and os.stat(LINE).st_mtime < 86400 and (line_now() or {}).get("text") == "FRESH", "fewer on: the line due at the next start, its text kept: %d %r %r" % (code, out[-300:], err[-300:]))
lock = open(os.path.join(store, "raw", "sessions.lock"), "a+")
fcntl.flock(lock, fcntl.LOCK_EX)
fewer("hook", "start", stdin=start)
time.sleep(1)
code, out, err = fewer("off")
off_text, off_time = (line_now() or {}).get("text"), os.stat(LINE).st_mtime_ns
fcntl.flock(lock, fcntl.LOCK_UN)
lock.close()
end = time.time() + 30
while time.time() < end and os.stat(LINE).st_mtime_ns == off_time:
    time.sleep(0.2)
counted = os.stat(LINE).st_mtime_ns != off_time
time.sleep(1.5)
ok(code == 0 and off_text == "" and counted and (line_now() or {}).get("text") == "", "fewer off while the start hook's count runs: no line once the count ends (it ended: %r): %d %r %r %r" % (counted, code, out[-300:], err[-300:], line_now()))
code, out, err = fewer("off")
ok(code == 0 and (line_now() or {}).get("text") == "", "fewer off again (off already): no line: %d %r" % (code, out[-300:]))
code, out, err = fewer("tokens")
ok(code == 0 and (line_now() or {}).get("text") == "", "fewer tokens while Fewer is off: no line: %r" % line_now())
code, out, err = fewer("memory", "clear", "--yes")
ok(code == 0 and not os.path.exists(LINE), "fewer memory clear deletes the line too: %d %r" % (code, out[-400:]))

# ---------------------------------------------------------------------------- an agent's own compaction point
# (1.3) `helper_window = 100000` in Fewer's config: `fewer on` writes `autoCompactWindow: 100000`
# into fewer-flow's file (a Workflow script's agents' type; never into fewer-worker's), and Claude
# Code compacts a workflow's agent started with agentType 'fewer-flow' near that point (100K less
# 33K). It reads 40 files of about 4,700 tokens, one a step, message threads off (every request
# holds the whole chat): it is compacted, no request of it reaches 100,000 tokens, and it finishes
# its job right (every file read once, in order, the report with every key reaches the main chat).
# Without the line (Fewer's default) no fewer-flow, the rules name fewer-worker, and the Agent
# tool's helper is never compacted (it reads about 190,000 tokens a request at the end). Fewer's
# handoff is off here (handoff_at = off): the window alone is checked.
for n in range(1, WINDOW_FILES + 1):
    with open(os.path.join(proj, "window%02d.txt" % n), "w") as f:
        f.write(window_key(n) + "\n" + "".join("window file %02d line %03d: %s\n" % (n, j, "words " * 10) for j in range(200)) + window_key(n) + "\n")
wstore, wclaude = os.path.join(WORK, "window-store"), os.path.join(WORK, "window-claude")
os.makedirs(wstore)
os.makedirs(wclaude)
wenv = safe.env(FEWER_HOME=wstore, FEWER_CLAUDE_DIR=wclaude)


def window_run(ask, line, kind="fewer-worker"):
    """Fewer on with `line` in its config, then one `claude -p` of WINDOW_MARK's chats: (exit of
    fewer on, the front matter of the agent type `kind`, the run's exit, the agent's requests, the
    main chat's)."""
    with open(os.path.join(wstore, "config"), "w") as f:
        f.write("dna = off\nsessions = off\nhandoff_at = off\n" + line)
    on_code, _, on_err = fewer("on", env=wenv)
    wp = os.path.join(wclaude, "agents", kind + ".md")
    front = open(wp).read().split("---\n")[1] if os.path.exists(wp) else on_err[-300:]
    n = len(WINDOW_SEEN)
    code, out, err, _ = run_claude(["-p", ask, "--output-format", "json", "--allowedTools", "Workflow", "Bash", "Read", "Edit", "Agent"] + PLUG,
                                   env=cenv(CLAUDE_CONFIG_DIR=wclaude, FEWER_HOME=wstore, CLAUDE_CODE_TETHER_LIVE="0", CLAUDE_CODE_DISABLE_WORKFLOWS="0"), timeout=300)
    seen = WINDOW_SEEN[n:]
    return on_code, front, code, [s for s in seen if s["agent"]], [s for s in seen if not s["agent"]]


for how, ask in (("a workflow's agent (agentType 'fewer-flow')", "WINDOW-FLOW " + WINDOW_MARK + " run the workflow"),):
    on_code, front, code, agent, main = window_run(ask, "helper_window = 100000\n", "fewer-flow")
    steps = [s for s in agent if not s["compact"]]
    compactions = [i for i, s in enumerate(agent) if s["compact"]]
    reads = [s["read"] for s in agent if "read" in s]
    worker_front = open(os.path.join(wclaude, "agents", "fewer-worker.md")).read().split("---\n")[1]
    ok(on_code == 0 and front.endswith("tools: Bash, Read, Edit, Write\nautoCompactWindow: 100000\n") and "autoCompactWindow" not in worker_front, "an agent's compaction point: fewer on writes fewer-flow's line, never the worker's: %d %r %r" % (on_code, front, worker_front))
    ok(code == 0 and len(compactions) >= 2 and all(60000 < agent[i - 1]["tokens"] < 100000 for i in compactions if i > 0), "an agent's compaction point, %s: compacted near 100K (exit %d; its compactions after requests of %s tokens)" % (how, code, [agent[i - 1]["tokens"] for i in compactions if i > 0]))
    ok(steps and max(s["tokens"] for s in steps) < 100000, "an agent's compaction point, %s: no request of it reaches 100,000 tokens (the largest %d)" % (how, max([s["tokens"] for s in steps] or [0])))
    ok(reads == list(range(1, WINDOW_FILES + 1)) and any(s["has_report"] for s in main), "an agent's compaction point, %s: finishes its job right: each file read once, in order (%s), the report with every key in the main chat (%s)" % (how, reads, any(s["has_report"] for s in main)))
    print("an agent's compaction point, %s: %d requests of the agent, %d compactions, the largest %d tokens" % (how, len(steps), len(compactions), max([s["tokens"] for s in steps] or [0])))
on_code, front, code, agent, main = window_run("WINDOW-AGENT " + WINDOW_MARK + " have a helper do the job", "")
ok(on_code == 0 and "autoCompactWindow" not in front and code == 0 and not any(s["compact"] for s in agent) and max([s["tokens"] for s in agent] or [0]) > 150000 and any(s["has_report"] for s in main),
   "an agent's compaction point: without the line no line, and the helper is never compacted (the largest request %d tokens)" % max([s["tokens"] for s in agent] or [0]))
# (1.3) Fewer's default, no line: no fewer-flow (an earlier one of Fewer's taken out by that `fewer
# on`), and the rules name fewer-worker for a Workflow script's agents, as before the type
lean_now = open(os.path.join(wclaude, "agents", "fewer-lean.md")).read()
ok(not os.path.exists(os.path.join(wclaude, "agents", "fewer-flow.md")) and "agentType: 'fewer-worker' for every" in lean_now and "fewer-flow" not in lean_now,
   "an agent's compaction point, Fewer's default: no fewer-flow, the rules naming fewer-worker")

# ---------------------------------------------------------------------------- deep mode's clearing
# (1.3) `main_memory = on`, `main_memory_beta = on` and `main_memory_at = 30000` in Fewer's config,
# message threads off (CLAUDE_CODE_TETHER_LIVE=0), CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1 as
# SlopCodeBench's harness sets it: Claude Code sends no context-management beta, and the plugin
# adds it, with the edit, on Anthropic's own host alone (without `main_memory_beta = on`: nothing). So Claude Code goes to api.anthropic.com, on DEEP_PORT, where nothing
# listens there, through a made-up proxy here (HTTPS_PROXY) that answers for that host with a
# certificate made here (trusted through NODE_EXTRA_CA_CERTS) and hands each request to the
# made-up API (Api), which only records it: should the proxy go unused, the connection fails and
# nothing is sent. The main chat reads DEEP_FILES files of about 6,500 tokens, one a step
DEEP_PORT = 9
for n in range(1, DEEP_FILES + 1):
    with open(os.path.join(proj, "deep%02d.txt" % n), "w") as f:
        f.write(deep_key(n) + "\n" + "".join("deep file %02d line %03d: %s\n" % (n, j, "words " * 16) for j in range(200)) + deep_key(n) + "\n")
deep_dir, dstore, dclaude = os.path.join(WORK, "deep"), os.path.join(WORK, "deep-store"), os.path.join(WORK, "deep-claude")
for d in (deep_dir, dstore, dclaude):
    os.makedirs(d)
deep_cert, deep_cert_key = os.path.join(deep_dir, "cert.pem"), os.path.join(deep_dir, "key.pem")
made = openssl and subprocess.run([openssl, "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", deep_cert_key, "-out", deep_cert, "-days", "2", "-subj", "/CN=api.anthropic.com", "-addext", "subjectAltName=DNS:api.anthropic.com"],
                                  capture_output=True, text=True, timeout=120)
ok(made and made.returncode == 0, "deep mode's clearing: a certificate for the made-up proxy's api.anthropic.com (openssl, on the system's PATH): %r" % (made and made.stderr[-300:]))
DEEP_TLS = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
if made and made.returncode == 0:
    DEEP_TLS.load_cert_chain(deep_cert, deep_cert_key)
DEEP_CONNECTS = []


class Tunnel(socketserver.BaseRequestHandler):
    """The made-up proxy: a CONNECT to api.anthropic.com answered here, in TLS with the certificate
    made above, by the made-up API; any other host refused."""

    def handle(self):
        head = b""
        while b"\r\n\r\n" not in head and len(head) < 65536:
            got = self.request.recv(4096)
            if not got:
                return
            head += got
        first = head.split(b"\r\n", 1)[0].decode("latin-1").split()
        DEEP_CONNECTS.append(first[1] if len(first) > 1 else "?")
        if len(first) < 2 or first[0].upper() != "CONNECT" or first[1].rsplit(":", 1)[0] != "api.anthropic.com":
            self.request.sendall(b"HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n")
            return
        self.request.sendall(b"HTTP/1.1 200 Connection established\r\n\r\n")
        try:
            conn = DEEP_TLS.wrap_socket(self.request, server_side=True)
        except (ssl.SSLError, OSError):
            return
        try:
            Api(conn, self.client_address, srv)
        except (ssl.SSLError, OSError):
            pass
        finally:
            conn.close()


proxy = socketserver.ThreadingTCPServer(("127.0.0.1", 0), Tunnel)
proxy.daemon_threads = True
threading.Thread(target=proxy.serve_forever, daemon=True).start()
DEEP_ASK = DEEP_MARK + " read the deep files one at a time, in order, and report the KEY line of each"
THROUGH = dict(HTTPS_PROXY="http://127.0.0.1:%d" % proxy.server_address[1], https_proxy="http://127.0.0.1:%d" % proxy.server_address[1], NO_PROXY="", no_proxy="",
               NODE_EXTRA_CA_CERTS=deep_cert, ANTHROPIC_BASE_URL="https://api.anthropic.com:%d" % DEEP_PORT)


def deep_run(lines, **env):
    """Fewer on with `lines` in its config, then one `claude -p` of DEEP_MARK's chat with the
    plugin: (exit, its output, the main chat's requests, the plugin's lines on the main chat's
    edit, the hosts the proxy was asked for)."""
    with open(os.path.join(dstore, "config"), "w") as f:
        f.write("savers.on = 2026-12-09T00:00:00\ndna = off\nsessions = off\nhandoff_at = off\n" + lines)
    log = os.path.join(dstore, "plugin-log.json")
    if os.path.exists(log):
        os.remove(log)
    n, c = len(DEEP_SEEN), len(DEEP_CONNECTS)
    code, out, err, _ = run_claude(["-p", DEEP_ASK, "--output-format", "json", "--allowedTools", "Read"] + PLUG,
                                   env=cenv(CLAUDE_CONFIG_DIR=dclaude, FEWER_HOME=dstore, CLAUDE_CODE_TETHER_LIVE="0", CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS="1", **env), timeout=300)
    notes = [str(x.get("what", "")) for x in json.load(open(log))] if os.path.exists(log) else []
    DEEP_NOTES[:] = notes
    return code, out + err[-300:], [s for s in DEEP_SEEN[n:] if not s["agent"]], [x for x in notes if "the main chat: the edit added" in x], sorted(set(DEEP_CONNECTS[c:]))


# (every line of the plugin's log of the last deep_run)
DEEP_NOTES = []


code, out, main, lines, hosts = deep_run("main_memory = on\nmain_memory_beta = on\nmain_memory_at = 30000\n", **THROUGH)
reads = [s["read"] for s in main if "read" in s]
carrying = [s for s in main if s["clear"]]
print("deep mode's clearing: %d requests of the main chat, of %s tokens; the edit on %d; the proxy asked for %s" % (len(main), [s["tokens"] for s in main], len(carrying), hosts))
ok(code == 0 and reads == list(range(1, DEEP_FILES + 1)) and "DEEP-REPORT " + deep_key(1) in out and hosts == ["api.anthropic.com:%d" % DEEP_PORT],
   "deep mode's clearing, through the made-up proxy for api.anthropic.com: the main chat reads each file once, in order, and reports (exit %d, reads %s, hosts %s): %r" % (code, reads, hosts, out[-300:]))
ok(len(carrying) >= 2 and all(s["beta"] and s["tokens"] >= 30000 for s in carrying) and not any(s["thread"] for s in main),
   "deep mode's clearing: with CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS=1, each request that carries the edit carries the beta, past main_memory_at (30,000): %s" % [(s["tokens"], s["beta"]) for s in carrying])
ok(not any(s["beta"] for s in main if not s["clear"]) and main and not main[0]["clear"],
   "deep mode's clearing: no request carries the beta without the edit, nor the first one the edit (Claude Code sent no beta): %s" % [(s["tokens"], s["beta"], bool(s["clear"])) for s in main])
edit = carrying[0]["clear"][0] if carrying else dict()
ok(edit.get("trigger", dict()).get("type") == "tool_uses" and edit.get("keep", dict()).get("type") == "tool_uses" and edit.get("keep", dict()).get("value", 0) >= 3 and edit.get("clear_tool_inputs") is True,
   "deep mode's clearing: the edit clears the old tool uses, their inputs too, the newest kept: %r" % edit)
ok(len(lines) == len(carrying) and all(re.fullmatch(r"elephant memory: the main chat: the edit added \(~\d+ tokens, point 30000, keep \d+ of \d+, beta added: yes\)", x) for x in lines),
   "deep mode's clearing: the plugin's log has one line each time the edit was added, numbers only: %r" % lines)
ok(not any(s["think"] for s in main) and all(s["kinds"] == ["clear_tool_uses_20250919"] for s in carrying) and not any("old-thinking" in x or "main_thinking" in x for x in DEEP_NOTES),
   "deep mode's clearing, no main_thinking line: no old-thinking edit, the clearing edit alone: %s" % [s["kinds"] for s in main])
for how, cfg, env in (("main_memory not on", "main_memory_beta = on\nmain_memory_at = 30000\n", THROUGH), ("the made-up API's own address (a gateway)", "main_memory = on\nmain_memory_beta = on\nmain_memory_at = 30000\n", dict())):
    code, out, main, lines, hosts = deep_run(cfg, **env)
    reads = [s["read"] for s in main if "read" in s]
    ok(code == 0 and reads == list(range(1, DEEP_FILES + 1)) and main and not any(s["beta"] or s["clear"] for s in main) and not lines,
       "deep mode's clearing, %s: nothing added, every request as Claude Code made it (exit %d, reads %s, the largest %d tokens, %d with the beta or the edit, %d lines)" % (how, code, reads, max([s["tokens"] for s in main] or [0]), sum(1 for s in main if s["beta"] or s["clear"]), len(lines)))
# (`main_memory = on` without `main_memory_beta = on`, on api.anthropic.com: Claude Code sent no
# context-management beta, so no request carries the beta or the edit, and the plugin's log says
# once, plainly, what to type)
BETA_NOTE = ("elephant memory: the main chat: nothing added: Claude Code sends no context-management beta here (experimental betas off, or a model without it); "
             "main_memory_beta = on in Fewer's config has the plugin add it on Anthropic's own API")
code, out, main, lines, hosts = deep_run("main_memory = on\nmain_memory_at = 30000\n", **THROUGH)
reads = [s["read"] for s in main if "read" in s]
said = [x for x in DEEP_NOTES if "main_memory_beta" in x or "beta added" in x]
ok(code == 0 and reads == list(range(1, DEEP_FILES + 1)) and hosts == ["api.anthropic.com:%d" % DEEP_PORT] and max([s["tokens"] for s in main] or [0]) >= 30000
   and not any(s["beta"] or s["clear"] for s in main) and not lines and said == [BETA_NOTE],
   "deep mode's clearing, main_memory = on alone (no main_memory_beta = on): no beta and no edit, every request as Claude Code made it, and the one note (exit %d, reads %s, the largest %d tokens, %d with the beta or the edit, notes %r)"
   % (code, reads, max([s["tokens"] for s in main] or [0]), sum(1 for s in main if s["beta"] or s["clear"]), said))
# (1.3, deep mode's old thinking: `main_thinking = 1` too. Each request that carries the clearing
# edit carries the old-thinking edit first, keep 1 thinking turn, and the plugin's line says so;
# the made-up API takes it, and the log says that once. Claude Code's requests ask for thinking)
THINK_LINE = r"elephant memory: the main chat: the edit added \(~\d+ tokens, point 30000, keep \d+ of \d+, beta added: yes, thinking turns kept: 1\)"
code, out, main, lines, hosts = deep_run("main_memory = on\nmain_memory_beta = on\nmain_memory_at = 30000\nmain_thinking = 1\n", **THROUGH)
reads = [s["read"] for s in main if "read" in s]
carrying = [s for s in main if s["clear"]]
print("deep mode's old thinking: %d requests of the main chat, thinking asked: %s; the edits of each: %s" % (len(main), sorted(set(str(s["thinking"]) for s in main)), [s["kinds"] for s in main]))
ok(code == 0 and reads == list(range(1, DEEP_FILES + 1)) and "DEEP-REPORT " + deep_key(1) in out and hosts == ["api.anthropic.com:%d" % DEEP_PORT],
   "deep mode's old thinking, through the made-up proxy for api.anthropic.com: the main chat reads each file once, in order, and reports (exit %d, reads %s, hosts %s): %r" % (code, reads, hosts, out[-300:]))
ok(len(carrying) >= 2 and all(s["beta"] and s["tokens"] >= 30000 and s["kinds"] == ["clear_thinking_20251015", "clear_tool_uses_20250919"] for s in carrying)
   and all(s["think"] == [dict(type="clear_thinking_20251015", keep=dict(type="thinking_turns", value=1))] for s in carrying) and not any(s["think"] or s["beta"] for s in main if not s["clear"]),
   "deep mode's old thinking: each request that carries the clearing edit carries the old-thinking edit first, keep 1, with the beta; none without it: %s" % [(s["tokens"], s["beta"], s["kinds"], s["think"]) for s in main])
ok(len(lines) == len(carrying) and all(re.fullmatch(THINK_LINE, x) for x in lines) and [x for x in DEEP_NOTES if "old-thinking" in x] == ["elephant memory: the main chat: the API took the old-thinking edit (status 200)"],
   "deep mode's old thinking: the plugin's log has one line each time, with the thinking turns kept, and once that the API took it: %r" % ([x for x in DEEP_NOTES if "the main chat" in x or "old-thinking" in x],))
# (a value that is not a whole number from 1: the clearing edit alone, and one plain note)
code, out, main, lines, hosts = deep_run("main_memory = on\nmain_memory_beta = on\nmain_memory_at = 30000\nmain_thinking = two\n", **THROUGH)
reads = [s["read"] for s in main if "read" in s]
carrying = [s for s in main if s["clear"]]
said = [x for x in DEEP_NOTES if "main_thinking" in x or "old-thinking" in x]
ok(code == 0 and reads == list(range(1, DEEP_FILES + 1)) and len(carrying) >= 2 and all(s["kinds"] == ["clear_tool_uses_20250919"] for s in carrying) and not any(s["think"] for s in main)
   and said == ["elephant memory: main_thinking in Fewer's config is not a whole number from 1, so the main chat's old thinking is not cleared"],
   "deep mode's old thinking, main_thinking = two: the clearing edit alone, and one plain note (exit %d, reads %s, edits %s, notes %r)" % (code, reads, [s["kinds"] for s in main], said))
proxy.shutdown()

# ---------------------------------------------------------------------------- whole files in one step
# (1.3) A workflow's agent (agentType 'fewer-worker') whose job asks for its five files whole,
# together past one output (28,000 characters), and changes none, as in bench M2: its first
# request holds the parts of its files and after them the `fewer read` commands that read them all
# whole, sent together in one message: every file once, in the job's order, each command's output
# (run here) whole within 28,000 characters. With `ahead = off` neither is there. Bench M2,
# 2026-12-08: such an agent read about two of its files with one `fewer read --max 28000` and the
# rest in a step of its own.
WHOLE_HEAD = "fewer, before you started: the files your job names are more than the 28,000 characters one output shows; to read them all whole in one step,"
os.makedirs(os.path.join(proj, "wl"), exist_ok=True)
for k, name in enumerate(WHOLE_FILES, 1):
    x, body = k, []
    for _ in range(300):
        x = (x * 6364136223846793005 + 1442695040888963407) % 2 ** 64
        a, b = (x >> 33) % 9973, (x >> 20) % 97
        body.append(["    net_%d = base + %d\n" % (a, b), "    if seen_%d > %d:\n        seen_%d -= 1\n" % (b, a, b), '    label_%d = "tier %d"\n' % (a, b), "    total = total * %d - %d\n" % (b, a),
                     '    rows.append(("%d", %d))\n' % (a, b), "    while step_%d < %d:\n        step_%d += 2\n" % (b, a, b)][(x >> 50) % 6])
    with open(os.path.join(proj, name), "w") as f:
        f.write("RATE = 0.%d7\n\n\ndef close_%d(rows):\n    return archive(rows)\n\n\ndef fill_%d(base, rows, total):\n%s    return total\n" % (k, k, k, "".join(body)))
# (autoclear on, as `fewer autoclear` leaves it by default: the plugin reads a workflow agent's job
# ahead only then, plugin/hooks/fewer.mjs autoOn; and the folder of Fewer's program recorded as
# an install's, where the plugin finds it, findFewer)
whole_bin = os.path.join(WORK, "whole-bin")
os.makedirs(whole_bin)
try:
    os.link(SEARCH, os.path.join(whole_bin, "fewer"))
except OSError:
    shutil.copy2(SEARCH, os.path.join(whole_bin, "fewer"))
whole_line = "autoclear = on\ninstall.bin = %s\n" % whole_bin
for line, given in ((whole_line, True), (whole_line + "ahead = off\n", False)):
    n = len(WHOLE_SEEN)
    on_code, _, code, _, _ = window_run("WHOLE-WF " + WHOLE_MARK + " run the workflow", line)
    text = WHOLE_SEEN[n]["text"] if len(WHOLE_SEEN) > n else ""
    # (Claude Code's workflow harness indents each line of the agent's job)
    said = [s.strip() for s in text.splitlines() if s.strip().startswith(WHOLE_HEAD)]
    parts = text.find("fewer, before you started: the parts of the files your job names")
    if not given:
        ok(on_code == 0 and code == 0 and WHOLE_JOB in text and not said and parts < 0, "whole files in one step, ahead = off: the agent's first request holds neither the commands nor the parts (exit %d, %d requests of the agent)" % (code, len(WHOLE_SEEN) - n))
        continue
    cmds = re.findall(r"`([^`]*)`", said[0]) if said else []
    groups = [shlex.split(c.split(" read ", 1)[1].replace("--max 28000 ", "", 1)) for c in cmds if " read " in c]
    outs = [subprocess.run([SEARCH, "read", "--max", "28000", *g], cwd=proj, env=wenv, capture_output=True, text=True, timeout=120).stdout for g in groups]
    ok(on_code == 0 and code == 0 and len(said) == 1 and "sent together in one message" in said[0] and 0 <= parts < text.find(said[0]),
       "whole files in one step: the agent's first request holds the parts, then the commands (exit %d, %d requests of the agent): %r" % (code, len(WHOLE_SEEN) - n, said[:1] or text[-600:]))
    ok(len(groups) >= 2 and sum(groups, []) == WHOLE_FILES, "whole files in one step: the commands read every file once, in the job's order: %r" % groups)
    ok(outs and all(len(o) <= 28000 and "read on:" not in o and "did not fit" not in o and all(("== %s (" % f) in o for f in g) for o, g in zip(outs, groups)),
       "whole files in one step: each command's output shows its files whole within 28,000 characters: %r" % [len(o) for o in outs])
    print("whole files in one step: %d commands, outputs of %s characters" % (len(groups), [len(o) for o in outs]))

srv.shutdown()
print("plugin_check: Claude Code %s; claude plugin test: %s; the plugin directory's profile: %s" % (version, tests, directory))
if fails:
    print("\n".join("FAIL: " + f for f in fails))
    print("plugin_check: %d of %d checks FAILED" % (len(fails), checks))
    sys.exit(1)
print("plugin_check: all passed (%d checks)" % checks)
