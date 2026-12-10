"""One SkillsBench trial's record, one JSON line, from the job folder Harbor left (run.sh):
    python3 collect.py JOBS KEY=VALUE...     (each KEY=VALUE goes into the record as it is)
The task's score; the dollars from Claude Code's own total (the last `result` event of the run's
transcript, agent/claude-code.txt: it counts helpers); the tokens by kind counted here from every
.jsonl under the Claude Code folder's projects/ (helpers' too) and the transcript, each message
once (by its id), beside Harbor's own count (which gives nothing when a trial leaves two project
folders); the requests (one model call each: the messages of those files, each once by its id,
helpers' too: what the bill follows), the turns (Claude Code's num_turns, added up over every
`result` event: a session that ends, is taken up again and ends again, as after a command that went
to the background, gives one each) and how many times the session ended (`results`); the share of
the first request read from the cache (`start_cached`: 0, its start written cold), the cache-write
tokens with the one-hour life (`cache_write_1h`: a plan's login gives it to the main chat, a paid
key never); the seconds; whether Fewer was installed; the task's skills (`skills`, on or
off, as run.sh gives it: the names Harbor was given, how many of them the main chat's first skill
list names, the calls of the Skill tool and of `fewer skill`, the Fewer side's skills check); and
whether the trial ran clean, and if not, why (`why`). A warm-up's record (run=warmup, run.sh)
keeps the values given and the numbers only, nothing the container wrote: it is uploaded with no
clean step. In a run with arms (run.sh gives `arms=NAMES`, and `arm=NAME` on an arm's side
fewer+NAME), and only then, every record also holds `arm` (its name, or empty), `arm_lines` (the
arm's file's lines), `arm_check` (the check's verdict, agent/arm-check.txt: an arm's trial is clean
only when it starts with "ok") and the sizes stats.py compares: request 1's cache write
(`start_write`), the ToolSearch calls and the tools they loaded (`toolsearch_calls`,
`toolsearch_loaded`), the notes of the plugin's log that say the API refused a request
(`api_refused`) and the final message's output tokens (`final_output`). Without arms the record is
what it was before arms, byte for byte. Python 3.9 and the standard library only."""

import datetime
import json
import os
import re
import sys

KINDS = ("input", "cache_write", "cache_read", "output")
USAGE = dict(input="input_tokens", cache_write="cache_creation_input_tokens", cache_read="cache_read_input_tokens", output="output_tokens")
PHASES = ("environment_setup", "agent_setup", "agent_execution", "verifier")
# Harbor's own rules (src/harbor/models/trial/error_policy.py at the pinned commit): after one of
# these the task's tests still run and the score is valid (should_grade, has_valid_reward): the
# trial ran, and it counts against its side as it scored
SCORED_ENDS = ("NonZeroAgentExitCodeError", "AgentTimeoutError", "ContextWindowExceededError", "OutputTokenExceededError",
               "ContextLengthExceededError", "OutputLengthExceededError", "AgentSafetyRefusalError", "ContentPolicyViolationError")
# the verifier's own errors (the same file); after any other error the verifier may still have
# started (Harbor grades it), but the error was before it
VERIFIER_ERRORS = ("VerifierTimeoutError", "RewardFileNotFoundError", "RewardFileEmptyError", "VerifierOutputParseError", "AddTestsDirError", "DownloadVerifierDirError")
# a Bash call of Fewer's skill command (the command's start)
FEWER_SKILL = re.compile(r"fewer\s+skill(\s|$)")
# the arms' files (run.sh copies the arm's into the Fewer side's tree from here) and an arm's name
ARMS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "arms")
ARM_NAME = re.compile(r"[a-z0-9_-]+")
# a note of the plugin's log (plugin-log.json) that says the API refused a request (a routine
# note says `refused: false`, and is not one)
REFUSED = "the API refused"


def read_json(path):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def first_line(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.readline().strip() or None
    except OSError:
        return None


def events(path):
    """The JSON objects of a JSON-lines file (a line that is not one is skipped)."""
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            for line in f:
                try:
                    j = json.loads(line)
                except ValueError:
                    continue
                if isinstance(j, dict):
                    yield j
    except OSError:
        return


def when(text):
    if not isinstance(text, str):
        return None
    # (Python 3.9 reads a fraction of a second of 3 or 6 digits only: made 6)
    text = re.sub(r"\.(\d{1,6})\d*", lambda m: "." + m.group(1).ljust(6, "0"), text.replace("Z", "+00:00"), count=1)
    try:
        return datetime.datetime.fromisoformat(text)
    except ValueError:
        return None


def seconds(start, end):
    a, b = when(start), when(end)
    return round((b - a).total_seconds(), 1) if a and b else None


def usage_of(event):
    """An assistant message's id and its usage, or (None, None)."""
    m = event.get("message")
    if event.get("type") != "assistant" or not isinstance(m, dict) or not isinstance(m.get("usage"), dict):
        return None, None
    return m.get("id"), m["usage"]


def count(agent):
    """Tokens by kind over the transcript and every .jsonl under sessions/projects, each message
    once (its last usage); the helpers' files; the project folders (Harbor's own count gives
    nothing when there are two). And from the same reading: the requests (each message once), the
    first request's usage (the first message read: the transcript's first, else the chats'), the
    cache-write tokens with the one-hour life (None when no usage says)."""
    tokens, helpers, projects, _, _, _ = read_usage(agent)
    return tokens, helpers, projects


def read_usage(agent):
    """count()'s tokens, helpers and project folders; the requests; the first request's usage;
    the one-hour cache-write tokens."""
    files, helpers, projects = [os.path.join(agent, "claude-code.txt")], 0, set()
    root = os.path.join(agent, "sessions", "projects")
    for folder, _, names in os.walk(root):
        for name in sorted(names):
            if name.endswith(".jsonl"):
                files.append(os.path.join(folder, name))
                if "subagents" in folder.split(os.sep):
                    helpers += 1
                else:
                    projects.add(os.path.relpath(folder, root).split(os.sep)[0])
    seen, unnamed, first = dict(), [], None
    for path in files:
        for e in events(path):
            mid, usage = usage_of(e)
            if usage is None:
                continue
            if first is None:
                first = (mid, usage)
            if mid:
                seen[mid] = usage
            else:
                unnamed.append(usage)
    tokens = dict((k, 0) for k in KINDS)
    hour = None
    for usage in list(seen.values()) + unnamed:
        for k in KINDS:
            v = usage.get(USAGE[k])
            tokens[k] += v if isinstance(v, int) else 0
        made = usage.get("cache_creation")
        if isinstance(made, dict):
            v = made.get("ephemeral_1h_input_tokens")
            hour = (hour or 0) + (v if isinstance(v, int) else 0)
    # (the first message's last usage, as for its tokens)
    start = (seen.get(first[0]) if first[0] else first[1]) if first else None
    return tokens, helpers, len(projects), len(seen) + len(unnamed), start, hour


def start_of(usage):
    """The first request's tokens read from the cache, and their share of its input (rounded to 3
    places; None without a usage)."""
    if not usage:
        return None, None
    got = [usage.get(USAGE[k]) for k in ("input", "cache_write", "cache_read")]
    got = [v if isinstance(v, int) else 0 for v in got]
    return got[2], (round(got[2] / sum(got), 3) if sum(got) else None)


def numbers_only(rec, given):
    """A warm-up's record: the values given and the numbers (the tokens too), nothing the
    container wrote."""
    plain = lambda v: v is None or isinstance(v, (bool, int, float))  # noqa: E731
    return dict((k, v) for k, v in rec.items() if k in given or plain(v) or (k == "tokens" and all(plain(x) for x in v.values())))


def transcript(agent):
    """Claude Code's version (its first `system` event), its last `result` event, and every
    `result` event (one each time the session ended)."""
    version, results = None, []
    for e in events(os.path.join(agent, "claude-code.txt")):
        if e.get("type") == "system" and version is None and e.get("claude_code_version"):
            version = e["claude_code_version"]
        if e.get("type") == "result":
            results.append(e)
    return version, (results[-1] if results else None), results


def skills_given(folder):
    """The skills Harbor was given for the trial (its config.json, agent.skills: each a folder,
    named by its last part), by name."""
    agent = (read_json(os.path.join(folder, "config.json")) or dict()).get("agent")
    given = agent.get("skills") if isinstance(agent, dict) else None
    return sorted(os.path.basename(s.rstrip("/")) for s in given if isinstance(s, str)) if isinstance(given, list) else []


def skill_use(agent):
    """The names in the main chat's first skill list (Claude Code's skill_listing attachment, which
    its first user message carries: the names it holds, else the "- NAME:" lines of its text); the
    calls of the Skill tool and the Bash calls that start with `fewer skill`, the helpers' too,
    each call once (by its id)."""
    root = os.path.join(agent, "sessions", "projects")
    chats = sorted(os.path.join(folder, n) for folder, _, names in os.walk(root) for n in names if n.endswith(".jsonl"))
    listed, calls = None, dict()
    for path in [os.path.join(agent, "claude-code.txt")] + chats:
        main = path in chats and "subagents" not in os.path.dirname(path).split(os.sep)
        for e in events(path):
            a = e.get("attachment")
            if listed is None and main and isinstance(a, dict) and a.get("type") == "skill_listing":
                names = a.get("names")
                listed = [n for n in names if isinstance(n, str)] if isinstance(names, list) else re.findall(r"(?m)^- ([^:\n]+):", str(a.get("content") or ""))
            m = e.get("message")
            if e.get("type") != "assistant" or not isinstance(m, dict) or not isinstance(m.get("content"), list):
                continue
            for b in m["content"]:
                if not isinstance(b, dict) or b.get("type") != "tool_use":
                    continue
                command = b["input"].get("command") if isinstance(b.get("input"), dict) else None
                if b.get("name") == "Skill":
                    kind = "skill"
                elif b.get("name") == "Bash" and isinstance(command, str) and FEWER_SKILL.match(command.lstrip()):
                    kind = "fewer"
                else:
                    continue
                calls[b.get("id") or "%s %d" % (path, len(calls))] = kind
    kinds = list(calls.values())
    return listed or [], kinds.count("skill"), kinds.count("fewer")


def fewer_side(side):
    """Whether SIDE is a Fewer side: fewer, or an arm's (fewer+NAME: Fewer with the arm's lines)."""
    return side == "fewer" or str(side or "").startswith("fewer+")


def arm_file(name):
    """The lines of the arm NAME's file in this checkout (bench/skb/arms/NAME.conf, the file run.sh
    put in the trial's tree); [] for no arm, a bad name or no file."""
    if not ARM_NAME.fullmatch(name or ""):
        return []
    try:
        with open(os.path.join(ARMS, name + ".conf"), encoding="ascii") as f:
            return [line for line in f.read().split("\n") if line]
    except (OSError, ValueError):
        return []


def sizes(agent):
    """From the same files as the tokens: the ToolSearch calls (each once, by its id) and the tools
    their results loaded (their `tool_reference` entries' `tool_name`, by name); the output tokens
    of the main chat's final message (the transcript's last message's last usage, a helper's
    never); and the notes of the plugin's log (agent/fewer/plugin-log.json) that say the API refused
    a request (None without the log)."""
    root = os.path.join(agent, "sessions", "projects")
    chats = sorted(os.path.join(folder, n) for folder, _, names in os.walk(root) for n in names if n.endswith(".jsonl"))
    told = os.path.join(agent, "claude-code.txt")
    # (the final message: the transcript's, else the main chat's file's when the transcript has none;
    # its count as the main chat's file has it last, as read_usage takes it: the transcript's stream
    # events hold the count of a message not yet finished)
    calls, loaded, final, last, by_id = set(), set(), dict(), None, dict()
    for path in [told] + chats:
        main = path == told or "subagents" not in os.path.dirname(path).split(os.sep)
        for e in events(path):
            m = e.get("message")
            if not isinstance(m, dict):
                continue
            if main and e.get("type") == "assistant" and not e.get("parent_tool_use_id") and isinstance(m.get("usage"), dict):
                final[path == told] = m["usage"].get("output_tokens")
                mid = m.get("id") if isinstance(m.get("id"), str) else None
                if path == told:
                    last = mid
                if mid:
                    by_id[mid] = m["usage"].get("output_tokens")
            for b in m.get("content") if isinstance(m.get("content"), list) else []:
                if not isinstance(b, dict):
                    continue
                if b.get("type") == "tool_use" and b.get("name") == "ToolSearch":
                    calls.add(b.get("id") or "%s %d" % (path, len(calls)))
                elif b.get("type") == "tool_result" and b.get("tool_use_id") in calls and isinstance(b.get("content"), list):
                    loaded.update(str(x.get("tool_name")) for x in b["content"] if isinstance(x, dict) and x.get("type") == "tool_reference" and x.get("tool_name"))
    log = read_json(os.path.join(agent, "fewer", "plugin-log.json"))
    refused = sum(1 for n in log if isinstance(n, dict) and REFUSED in str(n.get("what"))) if isinstance(log, list) else None
    final = by_id[last] if last in by_id else final.get(True, final.get(False))
    return dict(toolsearch_calls=len(calls), toolsearch_loaded=sorted(loaded), final_output=final if isinstance(final, int) and not isinstance(final, bool) else None, api_refused=refused)


def arm_fields(rec, agent, start):
    """A run with arms only: the record's arm, its lines, its check's verdict (an arm's side only)
    and the sizes (AGENT None: the trial's folder not found, no sizes)."""
    arm = rec.get("arm") or ""
    rec.update(arm=arm, arm_lines=arm_file(arm), arm_check=first_line(os.path.join(agent, "arm-check.txt")) if arm and agent else None)
    if agent:
        write = start.get(USAGE["cache_write"]) if start else None
        rec.update(sizes(agent), start_write=write if isinstance(write, int) else None)


def trials(jobs):
    """The trials' results where Harbor writes them, JOBS/<job>/<trial>/result.json, and nowhere
    deeper: the container writes below a trial's folder (agent/, verifier/), and a file it leaves
    there is never taken for a trial's result."""
    found = []
    for job in sorted(os.listdir(jobs)) if os.path.isdir(jobs) else []:
        folder = os.path.join(jobs, job)
        for trial in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
            r = read_json(os.path.join(folder, trial, "result.json"))
            if isinstance(r, dict) and "trial_name" in r and "task_name" in r:
                found.append((os.path.join(folder, trial), r))
    return found


def record(jobs, given):
    rec = dict(given)
    found = trials(jobs)
    if len(found) != 1:
        if "arms" in rec:
            arm_fields(rec, None, None)
        rec.update(clean=False, why="the harness left %d trial results, not one" % len(found))
        return rec
    folder, r = found[0]
    agent = os.path.join(folder, "agent")
    rewards = (r.get("verifier_result") or dict()).get("rewards") or dict()
    score = rewards.get("reward", next(iter(rewards.values())) if len(rewards) == 1 else None)
    exc = r.get("exception_info") or dict()
    started = [p for p in PHASES if (r.get(p) or dict()).get("started_at")]
    if exc and started[-1:] == ["verifier"] and exc.get("exception_type") not in VERIFIER_ERRORS:
        started.pop()
    failed = (started[-1] if started else "environment_setup") if exc else None
    timeout = bool(exc) and "Timeout" in str(exc.get("exception_type"))
    scored_end = bool(exc) and exc.get("exception_type") in SCORED_ENDS
    ended = "%s %s (%s)" % (failed.replace("_", " "), "timed out" if timeout else "failed", exc.get("exception_type")) if exc else None
    version, last, results = transcript(agent)
    tokens, helpers, projects, requests, start, hour = read_usage(agent)
    start_read, start_cached = start_of(start)
    turns = [e.get("num_turns") for e in results if isinstance(e.get("num_turns"), int) and not isinstance(e.get("num_turns"), bool)]
    ar = r.get("agent_result") or dict()
    harbor = dict(n_input=ar.get("n_input_tokens"), n_cache=ar.get("n_cache_tokens"), n_output=ar.get("n_output_tokens"), dollars=ar.get("cost_usd"), cost_source=(ar.get("metadata") or dict()).get("cost_source"))
    own_input = tokens["input"] + tokens["cache_read"] + tokens["cache_write"]
    fewer = os.path.isfile(os.path.join(agent, "sessions", "agents", "fewer-lean.md"))
    version_file = os.path.join(agent, "fewer", "version.txt")
    given = skills_given(folder)
    listed, skill_calls, fewer_skill_calls = skill_use(agent)
    rec.update(
        skills_given=given,
        skills_listed=sum(1 for n in given if n in listed),
        skill_calls=skill_calls,
        fewer_skill_calls=fewer_skill_calls,
        skills_check=first_line(os.path.join(agent, "skills-check.txt")),
    )
    rec.update(
        trial=r.get("trial_name"),
        score=score,
        failed=failed,
        timeout=timeout,
        exception=exc.get("exception_type"),
        ended=ended,
        dollars=last.get("total_cost_usd") if last else None,
        turns=sum(turns) if turns else None,
        results=len(results),
        requests=requests,
        start_cached=start_cached,
        start_read=start_read,
        cache_write_1h=hour,
        claude_code_seen=version,
        tokens=tokens,
        harbor=harbor,
        tokens_differ=harbor["n_output"] is not None and (harbor["n_output"], harbor["n_input"]) != (tokens["output"], own_input),
        helpers=helpers,
        project_folders=projects,
        steps=((read_json(os.path.join(agent, "trajectory.json")) or dict()).get("final_metrics") or dict()).get("total_steps"),
        seconds=seconds((r.get("agent_execution") or dict()).get("started_at"), (r.get("agent_execution") or dict()).get("finished_at")),
        total_seconds=seconds(r.get("started_at"), r.get("finished_at")),
        fewer_installed=fewer,
        fewer_version=first_line(version_file),
        fewer_plugin_log=os.path.isfile(os.path.join(agent, "fewer", "plugin-log.json")),
    )
    if "arms" in rec:
        arm_fields(rec, agent, start)
    side = rec.get("side")
    arm_side = str(side or "").startswith("fewer+")
    skills_on = rec.get("skills") == "on"
    # (a trial that ended in one of Harbor's scored ends, with a score, is clean: `ended` names
    # it, and without Claude Code's dollar total only the cost row lacks it; with the tasks'
    # skills, a trial is clean only with them: given, checked on the Fewer side, and every one of
    # them listed, on both sides: a side that lacked one of the task's skills is never counted)
    unlisted = [n for n in given if n not in listed]
    # (an arm's trial counts only with its check's good verdict: without it, it is a trial that did
    # not run, never one of the arm or of Fewer)
    if arm_side and (rec.get("arm") != side[len("fewer+"):] or not str(rec.get("arm_check") or "").startswith("ok ")):
        why = ("the arm check failed: %s" % rec["arm_check"]) if rec.get("arm_check") else "the arm check did not run (side %s, arm %r)" % (side, rec.get("arm"))
    elif exc and (not scored_end or score is None):
        why = ended
    elif score is None:
        why = "no score from the task's tests"
    elif side == "oracle":
        why = None
    elif skills_on and not given:
        why = "skills on, but the harness was given none"
    elif skills_on and fewer_side(side) and not (rec["skills_check"] or "").startswith("ok "):
        why = ("the skills check failed: %s" % rec["skills_check"]) if rec["skills_check"] else "the skills check did not run"
    elif skills_on and unlisted:
        why = "the task's skills not listed" if len(unlisted) == len(given) else "the task's skills not all listed (not listed: %s)" % " ".join(unlisted)
    elif rec["dollars"] is None and not exc:
        why = "no dollar total from Claude Code"
    elif fewer_side(side) and not fewer:
        why = "Fewer was not installed"
    elif side == "plain" and fewer:
        why = "Fewer was installed on the plain side"
    else:
        why = None
    rec.update(clean=why is None, why=why)
    return rec


def main(argv):
    if len(argv) < 1 or any("=" not in a for a in argv[1:]):
        sys.exit("usage: python3 collect.py JOBS KEY=VALUE...")
    given = dict(a.split("=", 1) for a in argv[1:])
    rec = record(argv[0], given)
    if given.get("run") == "warmup":
        rec = numbers_only(rec, given)
    print(json.dumps(rec, sort_keys=True))


if __name__ == "__main__":
    main(sys.argv[1:])
