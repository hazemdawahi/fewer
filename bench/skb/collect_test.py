"""collect.py on made-up job folders laid out as Harbor v0.28.0 leaves them.
    python3 bench/skb/collect_test.py      (or python3 -m unittest bench.skb.collect_test)"""

import json
import os
import re
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import collect  # noqa: E402


def put(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def lines(*objs):
    return "".join(json.dumps(o) + "\n" for o in objs)


def said(mid, i, w, r, o):
    return dict(type="assistant", message=dict(id=mid, usage=dict(input_tokens=i, cache_creation_input_tokens=w, cache_read_input_tokens=r, output_tokens=o)))


def phase(start, end):
    return dict(started_at=start, finished_at=end)


def ran(kind, dollars, i, w, r, o, session="", ok=True, **other):
    """A line of the store's helpers.jsonl as Fewer writes it (search/src/ondemand.rs usage_line):
    one run of `fewer look`, `fewer web`, `fewer helper` or `fewer workflow`."""
    line = dict(time="2026-12-10T07:19:58", kind=kind, ok=ok, turns=1, tokens=i + w + r, output=o, cost_usd=dollars, cwd="/app", input=i, cache_write=w, cache_read=r, session=session, parent="s")
    line.update(other)
    return line


RUNS = "fewer/helpers.jsonl"


class Collect(unittest.TestCase):
    def setUp(self):
        self.base = tempfile.mkdtemp()

    def tearDown(self):
        shutil.rmtree(self.base)

    def trial(self, exception=None, reward=1.0, fewer=True, result=True, graded=False, total=True, side="fewer", skills=None, given=(), listed=None, check=None, more=None, extra=None):
        trial = os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234")
        agent = os.path.join(trial, "agent")
        r = dict(task_name="t", trial_name="t__abc1234", started_at="2026-12-09T10:00:00Z", finished_at="2026-12-09T10:05:30.5Z",
                 environment_setup=phase("2026-12-09T10:00:00Z", "2026-12-09T10:01:00Z"), agent_setup=phase("2026-12-09T10:01:00Z", "2026-12-09T10:02:00Z"),
                 agent_execution=phase("2026-12-09T10:02:00Z", "2026-12-09T10:04:00.25Z"), verifier_result=dict(rewards=dict(reward=reward)),
                 agent_result=dict(n_input_tokens=1315, n_cache_tokens=1000, n_output_tokens=125, cost_usd=0.5, metadata=dict(cost_source="claude-code")))
        if exception:
            r.update(exception_info=dict(exception_type=exception, exception_message="m"))
            # (Harbor still runs the task's tests after an error whose score it holds valid, its
            # time limit among them: the verifier's phase and result are there; else they are not)
            if graded:
                r.update(verifier=phase("2026-12-09T10:04:01Z", "2026-12-09T10:05:00Z"))
            else:
                r.update(verifier_result=None, verifier=None)
        put(os.path.join(trial, "result.json"), json.dumps(r))
        # the transcript: msg_1 in two parts (the same usage), its last result's total; the
        # session file the same messages again, and a helper's own message in its file (with
        # total=False no result at all: a run its time limit stopped gives none)
        told = [dict(type="system", subtype="init", claude_code_version="2.1.332"), said("msg_1", 10, 200, 0, 20), said("msg_1", 10, 200, 0, 20),
                dict(type="result", total_cost_usd=0.25, num_turns=2), said("msg_2", 5, 0, 700, 50)] + ([dict(type="result", total_cost_usd=0.75, num_turns=3)] if result else [])
        put(os.path.join(agent, "claude-code.txt"), "not json\n" + lines(*[e for e in told if total or e["type"] != "result"]))
        put(os.path.join(agent, "sessions", "projects", "-app", "s.jsonl"), lines(said("msg_1", 10, 200, 0, 20), said("msg_2", 5, 0, 700, 50), dict(type="user")))
        put(os.path.join(agent, "sessions", "projects", "-app", "s", "subagents", "agent-1.jsonl"), lines(said("msg_h", 100, 0, 300, 55)))
        put(os.path.join(agent, "trajectory.json"), json.dumps(dict(final_metrics=dict(total_steps=7))))
        if fewer:
            put(os.path.join(agent, "sessions", "agents", "fewer-lean.md"), "x")
            put(os.path.join(agent, "fewer", "version.txt"), "fewer 1.3.0\n")
        # the skills Harbor was given (the trial's config.json, as Harbor writes it), the main
        # chat's skill lists (its first, then a later one), the helper's own list (never the
        # main chat's), and the calls: the Skill tool once (in the transcript and the session
        # file: one call), `fewer skill` twice (one a helper's), and a Bash call that only names it
        put(os.path.join(trial, "config.json"), json.dumps(dict(agent=dict(name="x", skills=list(given)))))
        if listed is not None:
            first = dict(type="skill_listing", isInitial=True, names=listed, content="".join("- %s: d\n" % n for n in listed))
            if listed == "text":
                first = dict(type="skill_listing", content="- dataviz: charts\n- pdf: PDF files: read, fill\n")
            put(os.path.join(agent, "sessions", "projects", "-app", "s.jsonl"), lines(
                dict(type="attachment", attachment=first), dict(type="attachment", attachment=dict(type="skill_listing", names=["pdf", "academic-pdf-redaction"])),
                said("msg_1", 10, 200, 0, 20), said("msg_2", 5, 0, 700, 50), dict(type="user"),
                dict(type="assistant", message=dict(id="msg_t1", content=[dict(type="tool_use", id="tu_1", name="Skill", input=dict(skill="pdf"))])),
                dict(type="assistant", message=dict(id="msg_t2", content=[dict(type="text", text="x"), dict(type="tool_use", id="tu_2", name="Bash", input=dict(command='fewer skill pdf "fill the form"'))])),
                dict(type="assistant", message=dict(id="msg_t3", content=[dict(type="tool_use", id="tu_3", name="Bash", input=dict(command="echo fewer skill pdf"))]))))
            put(os.path.join(agent, "sessions", "projects", "-app", "s", "subagents", "agent-1.jsonl"), lines(
                dict(type="attachment", attachment=dict(type="skill_listing", names=["pdf", "academic-pdf-redaction"])), said("msg_h", 100, 0, 300, 55),
                dict(type="assistant", message=dict(id="msg_t4", content=[dict(type="tool_use", id="tu_4", name="Bash", input=dict(command="  fewer skill academic-pdf-redaction"))]))))
            with open(os.path.join(agent, "claude-code.txt"), "a", encoding="utf-8") as f:
                f.write(lines(dict(type="assistant", message=dict(id="msg_t1", content=[dict(type="tool_use", id="tu_1", name="Skill", input=dict(skill="pdf"))]))))
        if check is not None:
            put(os.path.join(agent, "skills-check.txt"), check + "\n")
        # (more files under agent/, by their path there; more values given)
        for rel, content in (extra or dict()).items():
            put(os.path.join(agent, rel), content)
        given = dict(side=side, task="t", run="1")
        if skills:
            given.update(skills=skills)
        given.update(more or dict())
        return collect.record(os.path.join(self.base, "jobs"), given)

    def test_a_run_with_arms(self):
        new = set(["arm", "arm_lines", "arm_check", "start_write", "toolsearch_calls", "toolsearch_loaded", "api_refused", "final_output"])
        # no arms given: none of the arms' fields, the record as before arms
        self.assertFalse(new & set(self.trial()))
        # the plugin's log: a routine note (refused: false) and one refusal; a chat that calls
        # ToolSearch twice (Agent loaded, then Agent and Workflow), and a tool_result of another call
        log = json.dumps([dict(at=1, what="elephant memory: Claude Code's requests are seen (on: true, guarded: true, refused: false)"),
                          dict(at=2, what="the start: the API refused the compact tool descriptions (400), none sent compact again this session: x")])
        ref = lambda *names: [dict(type="tool_reference", tool_name=n) for n in names]  # noqa: E731
        chat = lines(dict(type="assistant", message=dict(id="msg_s1", content=[dict(type="tool_use", id="ts_1", name="ToolSearch", input=dict(query="select:Agent"))])),
                     dict(type="user", message=dict(content=[dict(type="tool_result", tool_use_id="ts_1", content=ref("Agent"))])),
                     dict(type="assistant", message=dict(id="msg_s2", content=[dict(type="tool_use", id="ts_2", name="ToolSearch", input=dict(query="agent"))])),
                     dict(type="user", message=dict(content=[dict(type="tool_result", tool_use_id="ts_2", content=ref("Agent", "Workflow"))])),
                     dict(type="user", message=dict(content=[dict(type="tool_result", tool_use_id="tu_9", content=ref("Read"))])))
        files = {"fewer/plugin-log.json": log, "sessions/projects/-app/t.jsonl": chat, "arm-check.txt": "ok 2 lines of the arm in /h/.fewer/config, each once\n"}
        arms = dict(arms="defer defer-nolist", arm="defer-nolist")
        r = self.trial(side="fewer+defer-nolist", more=arms, extra=files)
        self.assertEqual((r["clean"], r["why"], r["arm"], r["arms"], r["arm_lines"]), (True, None, "defer-nolist", "defer defer-nolist", ["defer_tools = on", "defer_list = off"]))
        self.assertTrue(r["arm_check"].startswith("ok 2 lines"))
        # the sizes: msg_1's cache write; two ToolSearch calls, the tools they loaded; one refusal;
        # the final message (the transcript's last, msg_2) 50 output tokens
        self.assertEqual((r["start_write"], r["toolsearch_calls"], r["toolsearch_loaded"], r["api_refused"], r["final_output"]), (200, 2, ["Agent", "Workflow"], 1, 50))
        json.dumps(r)
        # the check failed, or did not run, or names another arm: never clean
        files["arm-check.txt"] = "FAIL the line \"defer_list = off\" is in /h/.fewer/config 0 times, not once\n"
        r = self.trial(side="fewer+defer-nolist", more=arms, extra=files)
        self.assertEqual((r["clean"], r["why"]), (False, "the arm check failed: FAIL the line \"defer_list = off\" is in /h/.fewer/config 0 times, not once"))
        os.remove(os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "agent", "arm-check.txt"))
        del files["arm-check.txt"]
        r = self.trial(side="fewer+defer-nolist", more=arms, extra=files)
        self.assertEqual((r["clean"], r["arm_check"]), (False, None))
        self.assertTrue(r["why"].startswith("the arm check did not run"))
        files["arm-check.txt"] = "ok 1 lines\n"
        r = self.trial(side="fewer+defer", more=arms, extra=files)
        self.assertEqual(r["clean"], False)
        # an arm's side without arms given (no check in its record): not clean
        r = self.trial(side="fewer+defer-nolist", extra=files)
        self.assertEqual((r["clean"], "arm_check" in r), (False, False))
        # plain and Fewer in a run with arms: no arm, no lines, no check; the sizes (plain: no log)
        shutil.rmtree(os.path.join(self.base, "jobs"))
        r = self.trial(side="plain", fewer=False, more=dict(arms="defer defer-nolist"), extra={"sessions/projects/-app/t.jsonl": chat})
        self.assertEqual((r["clean"], r["arm"], r["arm_lines"], r["arm_check"], r["api_refused"], r["toolsearch_calls"]), (True, "", [], None, None, 2))
        r = self.trial(side="fewer", more=dict(arms="defer defer-nolist"))
        self.assertEqual((r["clean"], r["arm"], r["arm_check"]), (True, "", None))
        # no trial found: the arms' fields still said
        shutil.rmtree(os.path.join(self.base, "jobs"))
        r = collect.record(os.path.join(self.base, "jobs"), dict(side="fewer+defer-nolist", task="t", run="1", **arms))
        self.assertEqual((r["clean"], r["arm"], r["arm_check"], r["arm_lines"]), (False, "defer-nolist", None, ["defer_tools = on", "defer_list = off"]))

    def test_the_final_messages_count_is_the_chat_files(self):
        # the transcript's stream events hold the count of a message not yet finished (1 token);
        # the main chat's file holds it finished (371), as read_usage takes it: the file's count.
        # A helper's message of the same id changes nothing
        arms = dict(arms="defer defer-nolist", arm="defer-nolist")
        done = lambda mid, n: dict(type="assistant", message=dict(id=mid, content=[], usage=dict(input_tokens=1, output_tokens=n)))  # noqa: E731
        told = lines(dict(type="assistant", message=dict(id="msg_1", content=[], usage=dict(input_tokens=1, output_tokens=7))),
                     dict(type="assistant", message=dict(id="msg_9", content=[], usage=dict(input_tokens=1, output_tokens=1))),
                     dict(type="result", total_cost_usd=0.5, num_turns=2))
        files = {"claude-code.txt": told, "sessions/projects/-app/t.jsonl": lines(done("msg_1", 90), done("msg_9", 371)),
                 "sessions/projects/-app/t/subagents/h.jsonl": lines(done("msg_9", 5)), "arm-check.txt": "ok 2 lines\n"}
        self.assertEqual(self.trial(side="fewer+defer-nolist", more=arms, extra=files)["final_output"], 371)
        # the chat's file without that message: the transcript's count, as before
        files["sessions/projects/-app/t.jsonl"] = lines(done("msg_1", 90))
        self.assertEqual(self.trial(side="fewer+defer-nolist", more=arms, extra=files)["final_output"], 1)

    def test_a_clean_trial(self):
        r = self.trial()
        # tokens: msg_1 + msg_2 + the helper's, each once: input 115, cache writes 200, re-reads
        # 1000, output 125; Harbor's input (with the cache) 1315 and output 125 agree
        self.assertEqual(r["tokens"], dict(input=115, cache_write=200, cache_read=1000, output=125))
        self.assertEqual((r["tokens_differ"], r["helpers"], r["project_folders"], r["steps"]), (False, 1, 1, 7))
        # (the made-up session ended twice: 2 turns, then 3: added up; the dollars are the last
        # total, Claude Code's own for the whole session; the requests msg_1, msg_2 and the
        # helper's, each once though msg_1 is written four times)
        self.assertEqual((r["dollars"], r["turns"], r["results"], r["requests"], r["score"], r["claude_code_seen"]), (0.75, 5, 2, 3, 1.0, "2.1.332"))
        # the first request (msg_1) read nothing from the cache: written cold; no usage said how
        # long its writes live
        self.assertEqual((r["start_read"], r["start_cached"], r["cache_write_1h"]), (0, 0.0, None))
        self.assertEqual((r["seconds"], r["total_seconds"], r["harbor"]["dollars"], r["harbor"]["cost_source"]), (120.2, 330.5, 0.5, "claude-code"))
        self.assertEqual((r["fewer_installed"], r["fewer_version"], r["fewer_plugin_log"]), (True, "fewer 1.3.0", False))
        self.assertEqual((r["clean"], r["why"], r["failed"], r["side"], r["run"]), (True, None, None, "fewer", "1"))
        json.dumps(r)

    def test_why_a_trial_is_not_clean(self):
        r = self.trial(exception="AgentTimeoutError")
        self.assertEqual((r["failed"], r["timeout"], r["score"]), ("agent_execution", True, None))
        self.assertEqual((r["clean"], r["why"]), (False, "agent execution timed out (AgentTimeoutError)"))
        shutil.rmtree(self.base)
        self.assertEqual(self.trial(fewer=False)["why"], "Fewer was not installed")
        shutil.rmtree(self.base)
        r = self.trial(result=False)
        self.assertEqual((r["dollars"], r["why"]), (0.25, None))
        shutil.rmtree(self.base)
        os.makedirs(self.base)
        r = collect.record(os.path.join(self.base, "jobs"), dict(side="plain"))
        self.assertEqual((r["clean"], r["why"]), (False, "the harness left 0 trial results, not one"))

    def test_a_trial_that_ended_early_counts_as_harbor_scores_it(self):
        # Harbor (error_policy.py at the pinned commit) runs the task's tests after its time limit
        # stopped the agent and holds the score valid: the trial counts against its side, named;
        # Claude Code gave no dollar total, so its dollars are none (and only the cost row lacks it)
        r = self.trial(exception="AgentTimeoutError", graded=True, reward=0.0, total=False)
        self.assertEqual((r["clean"], r["why"], r["score"], r["dollars"], r["turns"]), (True, None, 0.0, None, None))
        self.assertEqual((r["ended"], r["timeout"], r["failed"]), ("agent execution timed out (AgentTimeoutError)", True, "agent_execution"))
        self.assertEqual(r["tokens"], dict(input=115, cache_write=200, cache_read=1000, output=125))
        shutil.rmtree(self.base)
        r = self.trial(exception="NonZeroAgentExitCodeError", graded=True)
        self.assertEqual((r["clean"], r["dollars"], r["ended"]), (True, 0.75, "agent execution failed (NonZeroAgentExitCodeError)"))
        # an error whose score Harbor does not hold valid (the API's), a timeout with no score, and
        # Fewer missing on its side are not clean; with no error, no dollar total is not clean
        shutil.rmtree(self.base)
        r = self.trial(exception="ApiError", graded=True)
        self.assertEqual((r["clean"], r["why"]), (False, "agent execution failed (ApiError)"))
        shutil.rmtree(self.base)
        self.assertEqual(self.trial(exception="AgentTimeoutError")["why"], "agent execution timed out (AgentTimeoutError)")
        shutil.rmtree(self.base)
        self.assertEqual(self.trial(exception="AgentTimeoutError", graded=True, fewer=False)["why"], "Fewer was not installed")
        shutil.rmtree(self.base)
        self.assertEqual((self.trial(total=False)["why"], self.trial()["ended"]), ("no dollar total from Claude Code", None))

    def test_the_tasks_skills(self):
        task = ["/w/skillsbench/tasks/t/environment/skills/pdf", "/w/skillsbench/tasks/t/environment/skills/academic-pdf-redaction/"]
        ok = "ok 2 skills in /logs/agent/sessions/skills as Harbor gave them, none in skillOverrides: academic-pdf-redaction pdf"
        r = self.trial(skills="on", given=task, listed=["dataviz", "pdf", "academic-pdf-redaction"], check=ok)
        self.assertEqual((r["skills"], r["skills_given"], r["skills_listed"], r["skill_calls"], r["fewer_skill_calls"]), ("on", ["academic-pdf-redaction", "pdf"], 2, 1, 2))
        self.assertEqual((r["skills_check"], r["clean"], r["why"]), (ok, True, None))
        # the tokens are as before: a tool call without usage counts nothing
        self.assertEqual(r["tokens"], dict(input=115, cache_write=200, cache_read=1000, output=125))
        # Claude Code's list as text only: its "- NAME:" lines
        shutil.rmtree(self.base)
        r = self.trial(skills="on", given=task, listed="text", check=ok)
        self.assertEqual((r["skills_listed"], r["clean"], r["why"]), (1, False, "the task's skills not all listed (not listed: academic-pdf-redaction)"))
        # with the skills on, a trial is clean only with them: every one listed (the first list of
        # the main chat: a later list and a helper's do not count), given, and checked on the
        # Fewer side; one of two listed is not clean (the review of rel13-j2: it was)
        shutil.rmtree(self.base)
        r = self.trial(skills="on", given=task, listed=["pdf"], check=ok)
        self.assertEqual((r["skills_listed"], r["clean"], r["why"]), (1, False, "the task's skills not all listed (not listed: academic-pdf-redaction)"))
        shutil.rmtree(self.base)
        r = self.trial(skills="on", given=task, listed=["dataviz"], check=ok)
        self.assertEqual((r["skills_listed"], r["clean"], r["why"]), (0, False, "the task's skills not listed"))
        shutil.rmtree(self.base)
        self.assertEqual(self.trial(skills="on", given=task, check=ok)["why"], "the task's skills not listed")
        shutil.rmtree(self.base)
        self.assertEqual(self.trial(skills="on", listed=["pdf"], check=ok)["why"], "skills on, but the harness was given none")
        shutil.rmtree(self.base)
        self.assertEqual(self.trial(skills="on", given=task, listed=["pdf"])["why"], "the skills check did not run")
        shutil.rmtree(self.base)
        r = self.trial(skills="on", given=task, listed=["pdf"], check="FAIL the skill pdf is not in /c/skills", exception="NonZeroAgentExitCodeError", graded=True, reward=0.0)
        self.assertEqual((r["clean"], r["why"]), (False, "the skills check failed: FAIL the skill pdf is not in /c/skills"))
        # the plain side has no check of its own (and Harbor's copy hides its errors): every one of
        # its skills listed, it is clean; one missing from the list, it is not
        shutil.rmtree(self.base)
        r = self.trial(skills="on", given=task, listed=["pdf", "academic-pdf-redaction"], side="plain", fewer=False)
        self.assertEqual((r["skills_listed"], r["skills_check"], r["clean"]), (2, None, True))
        shutil.rmtree(self.base)
        r = self.trial(skills="on", given=task, listed=["pdf"], side="plain", fewer=False)
        self.assertEqual((r["skills_listed"], r["skills_check"], r["clean"], r["why"]), (1, None, False, "the task's skills not all listed (not listed: academic-pdf-redaction)"))
        # skills off (and a record from before the skills): none given, none listed, clean
        shutil.rmtree(self.base)
        r = self.trial(skills="off")
        self.assertEqual((r["skills"], r["skills_given"], r["skills_listed"], r["skill_calls"], r["fewer_skill_calls"], r["clean"]), ("off", [], 0, 0, 0, True))
        shutil.rmtree(self.base)
        self.assertEqual((self.trial()["clean"], "skills" in self.trial()), (True, False))

    def test_a_session_that_ended_three_times(self):
        # glm-lake-mendota, Fewer, run 2 of 2026-12-10, made up after its record: a command went
        # to the background, so the session ended three times (num_turns 21, 6 and 5, each
        # result's total the session's so far): the turns are 32, not the last end's 5; the
        # dollars the last total. Each request once by its id though the transcript and the chat
        # file write it in several lines (one a content block); the first request read its start
        # from the cache (25,387 of 29,730: 0.854); the writes say their life (one hour)
        self.trial()
        agent = os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "agent")
        hour = lambda w: dict(ephemeral_5m_input_tokens=0, ephemeral_1h_input_tokens=w)  # noqa: E731
        first = dict(type="assistant", message=dict(id="msg_a", usage=dict(input_tokens=2, cache_creation_input_tokens=4341, cache_read_input_tokens=25387, output_tokens=9, cache_creation=hour(4341))))
        later = dict(type="assistant", message=dict(id="msg_b", usage=dict(input_tokens=1, cache_creation_input_tokens=100, cache_read_input_tokens=29728, output_tokens=40, cache_creation=hour(100))))
        told = [dict(type="system", subtype="init", claude_code_version="2.1.332"), first, first, dict(type="result", num_turns=21, total_cost_usd=0.2),
                dict(type="system", subtype="init"), later, dict(type="result", num_turns=6, total_cost_usd=0.3),
                dict(type="system", subtype="init"), later, later, dict(type="result", num_turns=5, total_cost_usd=0.3786108)]
        put(os.path.join(agent, "claude-code.txt"), lines(*told))
        put(os.path.join(agent, "sessions", "projects", "-app", "s.jsonl"), lines(first, later, later))
        r = collect.record(os.path.join(self.base, "jobs"), dict(side="fewer", task="t", run="1"))
        self.assertEqual((r["turns"], r["results"], r["dollars"]), (32, 3, 0.3786108))
        # msg_a, msg_b and the helper's msg_h
        self.assertEqual(r["requests"], 3)
        self.assertEqual((r["start_read"], r["start_cached"], r["cache_write_1h"]), (25387, 0.854, 4441))
        self.assertEqual(r["tokens"], dict(input=103, cache_write=4441, cache_read=55415, output=104))

    def test_a_warmups_record_keeps_nothing_the_container_wrote(self):
        # run=warmup (run.sh): the values given and the numbers only; no text of the trial's
        # files (its version line, Claude Code's version, Harbor's names), so that it needs no
        # clean step before its upload
        self.trial()
        out = os.path.join(self.base, "out.json")
        argv = [sys.executable, "-I", os.path.join(HERE, "collect.py"), os.path.join(self.base, "jobs"), "side=fewer", "task=t", "run=warmup", "model=claude-sonnet-5"]
        import subprocess
        with open(out, "w", encoding="utf-8") as f:
            subprocess.run(argv, stdout=f, check=True)
        with open(out, encoding="utf-8") as f:
            r = json.load(f)
        self.assertEqual((r["side"], r["task"], r["run"], r["model"], r["dollars"], r["requests"], r["start_cached"]), ("fewer", "t", "warmup", "claude-sonnet-5", 0.75, 3, 0.0))
        self.assertEqual(r["tokens"], dict(input=115, cache_write=200, cache_read=1000, output=125))
        for gone in ("claude_code_seen", "fewer_version", "trial", "harbor", "skills_given"):
            self.assertNotIn(gone, r)
        texts = [k for k, v in r.items() if isinstance(v, str)]
        self.assertEqual(sorted(texts), ["model", "run", "side", "task"])
        # a trial's own run keeps its whole record
        argv[6] = "run=1"
        with open(out, "w", encoding="utf-8") as f:
            subprocess.run(argv, stdout=f, check=True)
        with open(out, encoding="utf-8") as f:
            self.assertEqual(json.load(f)["fewer_version"], "fewer 1.3.0")

    def test_a_file_the_container_writes_is_never_a_trial(self):
        # the container writes below the trial's folder (agent/, verifier/): a result.json it
        # leaves there, with a trial's keys, is not taken for a second trial
        planted = json.dumps(dict(trial_name="x", task_name="t"))
        put(os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "agent", "result.json"), planted)
        put(os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "verifier", "x", "result.json"), planted)
        r = self.trial()
        self.assertEqual((r["clean"], r["why"], r["trial"]), (True, None, "t__abc1234"))

    def again(self, **how):
        """The made-up trial once more, from nothing."""
        shutil.rmtree(self.base)
        return self.trial(**how)

    def test_fewers_own_model_runs_count(self):
        # A Fewer side's trial ran `fewer look` twice: each a Claude Code of its own, one step, with
        # no chat file (--no-session-persistence), its dollars in no total of the main session's.
        # Their lines in the store's helpers.jsonl (the tokens of the first two of the paid probe of
        # 2026-12-10) add their dollars, their tokens by kind and one request each, and
        # `fewer_runs` says them apart. The made-up trial alone: $0.75, 3 requests, tokens 115,
        # 200, 1,000 and 125
        looks = lines(ran("look", 0.25, 2, 8825, 0, 316, session="x1"), ran("look", 0.125, 2, 11044, 0, 577, session="x2"))
        base = self.trial()
        r = self.again(extra={RUNS: looks})
        none = dict(input=0, cache_write=0, cache_read=0, output=0)
        self.assertEqual(r["fewer_runs"], dict(runs=2, kinds=dict(look=2), dollars=0.375, in_chats=0, requests=2, tokens=dict(input=4, cache_write=19869, cache_read=0, output=893),
                                               other=dict(runs=0, dollars=0.0, tokens=none), not_counted=0, spent_nothing=0))
        self.assertEqual((r["dollars"], r["requests"], r["tokens"]), (1.125, 5, dict(input=119, cache_write=20069, cache_read=1000, output=1018)))
        self.assertEqual((r["clean"], r["why"]), (True, None))
        # nothing else of the record moved: the turns and the helpers are the main session's, and
        # `tokens_differ` still compares the chat files' count with Harbor's
        rest = lambda rec: dict((k, v) for k, v in rec.items() if k not in ("fewer_runs", "dollars", "requests", "tokens"))  # noqa: E731
        self.assertEqual(rest(r), rest(base))
        self.assertEqual((r["turns"], r["helpers"], r["tokens_differ"]), (5, 1, False))
        json.dumps(r)
        # a third line that is not one Fewer writes: not counted, and the trial is not clean, with
        # the reason (its line's number and what is wrong, never a piece of the line); the two
        # good ones count as they did
        bad = self.again(extra={RUNS: looks + '{"kind": "look", "cost_usd": 5, "cwd": "SECRET"}\n'})
        self.assertEqual((bad["clean"], bad["why"]), (False, "Fewer's helpers.jsonl: 1 of its 3 lines is not as Fewer writes them, and not counted (line 3: not an object of the keys Fewer writes)"))
        self.assertEqual((bad["dollars"], bad["requests"], bad["tokens"]), (r["dollars"], r["requests"], r["tokens"]))
        self.assertEqual(bad["fewer_runs"], dict(r["fewer_runs"], not_counted=1))
        # an arm's side counts them too; a trial that is not clean for another reason keeps that
        # reason
        arm = self.again(side="fewer+defer", more=dict(arms="defer", arm="defer"), extra={RUNS: looks, "arm-check.txt": "ok 1 lines\n"})
        self.assertEqual((arm["clean"], arm["dollars"], arm["requests"], arm["fewer_runs"]), (True, 1.125, 5, r["fewer_runs"]))
        self.assertEqual(self.again(fewer=False, extra={RUNS: looks + "x\n"})["why"], "Fewer was not installed")
        # a trial its time limit stopped has no dollar total: none is made up from the runs'
        # dollars, which `fewer_runs` still says, and the tokens and requests count
        late = self.again(exception="AgentTimeoutError", graded=True, reward=0.0, total=False, extra={RUNS: looks})
        self.assertEqual((late["clean"], late["dollars"], late["fewer_runs"]["dollars"], late["requests"]), (True, None, 0.375, 5))
        # a warm-up's record keeps the numbers only: the runs are in them
        warm = collect.numbers_only(r, dict(side="fewer"))
        self.assertEqual((warm["dollars"], warm["requests"], warm["tokens"], "fewer_runs" in warm), (1.125, 5, r["tokens"], False))

    def test_a_line_fewer_did_not_write_is_never_counted(self):
        # the numbers of a line are the container's: only a finite number of zero or more is
        # taken (the tokens whole), the kind a word of letters, the keys the ones Fewer writes and
        # no other; any other line is not counted, and the trial is not clean
        good = ran("look", 0.25, 2, 8825, 0, 316)
        number, whole, shape = "its cost_usd is not a finite number of zero or more", "its %s is not a whole number of zero or more", "not an object of the keys Fewer writes"
        text = "its ok is not true or false, or its time, cwd, session or parent is not a text"
        for wrong, why in [
            ("not json", "not JSON"), ("[1]", shape), ("7", shape), ("{}", shape), ("[" * 100000, "not JSON"),
            (dict(good, cost_usd=float("nan")), number), (dict(good, cost_usd=float("inf")), number), (dict(good, cost_usd=-0.5), number), (dict(good, cost_usd="0.5"), number),
            (dict(good, cost_usd=True), number), (dict(good, cost_usd=None), number), (dict(good, cost_usd=10 ** 400), number),
            (dict(good, output=-1), whole % "output"), (dict(good, output=1.5), whole % "output"), (dict(good, cache_write=10 ** 400), whole % "cache_write"),
            (dict(good, input=float("inf")), whole % "input"), (dict(good, cache_read=False), whole % "cache_read"), (dict(good, turns=None), whole % "turns"), (dict(good, tokens="8827"), whole % "tokens"),
            (dict(good, kind="look 2"), "its kind is not a word of letters"), (dict(good, kind=""), "its kind is not a word of letters"), (dict(good, kind=["look"]), "its kind is not a word of letters"),
            (dict(good, kind="l" * 33), "its kind is not a word of letters"), (dict(good, ok="yes"), text), (dict(good, session=5), text),
            (dict(good, tokens=1), "its tokens are not its input, cache_write and cache_read added up"),
            (dict(good, model="claude-haiku-5"), shape), (dict((k, v) for k, v in good.items() if k != "parent"), shape),
        ]:
            line = wrong if isinstance(wrong, str) else json.dumps(wrong)
            r = self.again(extra={RUNS: lines(good) + line + "\n"})
            self.assertEqual((r["clean"], r["why"]), (False, "Fewer's helpers.jsonl: 1 of its 2 lines is not as Fewer writes them, and not counted (line 2: %s)" % why), line[:80])
            self.assertEqual((r["dollars"], r["requests"], r["fewer_runs"]["runs"], r["fewer_runs"]["not_counted"]), (1.0, 4, 1, 1), line[:80])
        # many: the first three named; and a file that is none Fewer's side keeps (a link, or
        # bigger than the 1 MB its copy stops at): nothing of it counted, the trial not clean
        r = self.again(extra={RUNS: "a\nb\n\nc\nd\n"})
        self.assertEqual(r["why"], "Fewer's helpers.jsonl: 4 of its 4 lines are not as Fewer writes them, and not counted (line 1: not JSON; line 2: not JSON; line 4: not JSON; and more)")
        self.assertEqual((r["dollars"], r["requests"], r["fewer_runs"]["runs"], r["fewer_runs"]["not_counted"]), (0.75, 3, 0, 4))
        r = self.again(extra={RUNS: lines(good) * 5000})
        self.assertEqual((r["clean"], r["why"], r["dollars"], "fewer_runs" in r), (False, "Fewer's helpers.jsonl is bigger than the 1048576 bytes the Fewer side keeps: its runs not counted", 0.75, False))
        shutil.rmtree(self.base)
        store = os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "agent", "fewer")
        put(os.path.join(self.base, "elsewhere.jsonl"), lines(good))
        os.makedirs(store)
        os.symlink(os.path.join(self.base, "elsewhere.jsonl"), os.path.join(store, "helpers.jsonl"))
        r = self.trial()
        self.assertEqual((r["clean"], r["why"], r["dollars"], "fewer_runs" in r), (False, "Fewer's helpers.jsonl is not a plain file: its runs not counted", 0.75, False))

    def test_what_is_added_once_and_what_never(self):
        said_once = lambda r: json.dumps(r, sort_keys=True)  # noqa: E731
        base = said_once(self.trial())
        # a helper's run (`fewer helper`, `fewer workflow`: `claude -p` with no
        # --no-session-persistence) leaves its chat file in the Claude Code folder, named by its
        # session: its message is among the chat files' (7, 0, 50 and 9 tokens, one request), so
        # its line adds its dollars and nothing twice
        chat = lines(said("msg_x", 7, 0, 50, 9))
        r = self.again(extra={RUNS: lines(ran("helper", 0.5, 7, 0, 50, 9, session="h1")), "sessions/projects/-app/h1.jsonl": chat})
        none = dict(input=0, cache_write=0, cache_read=0, output=0)
        self.assertEqual((r["dollars"], r["requests"], r["tokens"]), (1.25, 4, dict(input=122, cache_write=200, cache_read=1050, output=134)))
        self.assertEqual(r["fewer_runs"], dict(runs=1, kinds=dict(helper=1), dollars=0.5, in_chats=1, requests=0, tokens=none, other=dict(runs=0, dollars=0.0, tokens=none), not_counted=0, spent_nothing=0))
        # a `web` run (no chat file) and a helper whose chat file is not there count from their
        # lines; neither is one step on the chat's model alone, so `other` keeps them apart for
        # the price a paid key pays (stats.py); a `look` beside them is not in it
        r = self.again(extra={RUNS: lines(ran("web", 0.125, 3, 100, 0, 20, session="w1"), ran("helper", 0.5, 7, 0, 50, 9, session="h1"), ran("look", 0.25, 2, 8825, 0, 316, session="x1"))})
        self.assertEqual((r["dollars"], r["requests"], r["tokens"], r["clean"]), (1.625, 6, dict(input=127, cache_write=9125, cache_read=1050, output=470), True))
        self.assertEqual(r["fewer_runs"], dict(runs=3, kinds=dict(web=1, helper=1, look=1), dollars=0.875, in_chats=0, requests=3, tokens=dict(input=12, cache_write=8925, cache_read=50, output=345),
                                               other=dict(runs=2, dollars=0.625, tokens=dict(input=10, cache_write=100, cache_read=50, output=29)), not_counted=0, spent_nothing=0))
        # a run that spent nothing is no model run (with a plan's token `fewer look` cannot log in,
        # and writes its line all the same: financial-modeling-qa's Fewer trial of 2026-12-10): the
        # record is the trial's without the file, byte for byte; so is it with an empty file
        idle = ran("look", 0, 0, 0, 0, 0, session="x0", ok=False)
        for text in (lines(idle), lines(idle, idle), "", "\n \n"):
            self.assertEqual(said_once(self.again(extra={RUNS: text})), base, text)
        r = self.again(extra={RUNS: lines(idle, ran("look", 0.25, 2, 8825, 0, 316))})
        self.assertEqual((r["fewer_runs"]["runs"], r["fewer_runs"]["spent_nothing"], r["requests"], r["clean"]), (1, 1, 4, True))
        # plain has no store of Fewer's: a helpers.jsonl planted in its folder (the container
        # writes there) is never read, whatever it holds: the record is plain's, byte for byte
        plain = said_once(self.again(side="plain", fewer=False))
        for text in (lines(ran("look", 0.25, 2, 8825, 0, 316)), "not json\n", lines(ran("look", 99.0, 0, 0, 0, 0)) * 5000):
            self.assertEqual(said_once(self.again(side="plain", fewer=False, extra={RUNS: text})), plain, text[:40])
        self.assertNotIn("fewer_runs", plain)
        # (and the oracle's, which runs no model)
        self.assertEqual(said_once(self.again(side="oracle", fewer=False, extra={RUNS: "not json\n"})), said_once(self.again(side="oracle", fewer=False)))

    def test_a_number_past_what_one_run_can_be_and_a_kind_fewer_does_not_write(self):
        # a line with Fewer's keys and well-formed numbers is still the container's: a number past
        # what one run's can be, or a kind Fewer does not write, is not counted, and the trial is
        # not clean (tokens of 10**300 that add up gave a clean record, on which stats.py ended
        # with no report; a kind of other letters reached the record and the report)
        good = ran("look", 0.25, 2, 8825, 0, 316)
        whole, cost = "its %s is more than the 1000000000000 one run is taken to have at the most", "its cost_usd is more than the 1000000 dollars one run is taken to spend at the most"
        for wrong, why in [
            (dict(good, cost_usd=1e308), cost), (dict(good, cost_usd=10 ** 6 + 1), cost), (dict(good, cost_usd=1000000.5), cost),
            (dict(good, input=10 ** 300, tokens=10 ** 300 + 8825), whole % "tokens"), (dict(good, output=10 ** 12 + 1), whole % "output"), (dict(good, turns=10 ** 300), whole % "turns"),
            (dict(good, kind="zzz"), "its kind is none Fewer writes (look, web, helper, workflow)"), (dict(good, kind="Look"), "its kind is none Fewer writes (look, web, helper, workflow)"),
        ]:
            r = self.again(extra={RUNS: lines(good, wrong)})
            self.assertEqual((r["clean"], r["why"]), (False, "Fewer's helpers.jsonl: 1 of its 2 lines is not as Fewer writes them, and not counted (line 2: %s)" % why), str(wrong)[:80])
            self.assertEqual((r["dollars"], r["requests"], r["fewer_runs"]["kinds"], r["fewer_runs"]["not_counted"]), (1.0, 4, dict(look=1), 1), str(wrong)[:80])
        # two lines whose dollars are each finite and add past a float's most (math.fsum raised
        # OverflowError: collect.py ended with no record at all)
        r = self.again(extra={RUNS: lines(dict(good, cost_usd=1e308), dict(good, cost_usd=1e308))})
        self.assertEqual((r["clean"], r["dollars"], r["fewer_runs"]["runs"], r["fewer_runs"]["not_counted"]), (False, 0.75, 0, 2))
        # the most itself is a run's: counted (the made-up trial alone: $0.75, 125 output tokens)
        r = self.again(extra={RUNS: lines(dict(good, cost_usd=10 ** 6, output=10 ** 12))})
        self.assertEqual((r["clean"], r["dollars"], r["tokens"]["output"]), (True, 1000000.75, 10 ** 12 + 125))
        # 3,500 lines, each of a kind of its own (under the 1 MB kept): no kind of the container's
        # is in the record, which stays small
        letters = lambda i: "".join(chr(97 + int(d)) for d in str(i))  # noqa: E731
        r = self.again(extra={RUNS: lines(*[dict(good, kind="k" + letters(i)) for i in range(3500)])})
        self.assertEqual((r["clean"], r["dollars"], r["fewer_runs"]["kinds"], r["fewer_runs"]["not_counted"]), (False, 0.75, dict(), 3500))
        self.assertLess(len(json.dumps(r)), 3000)
        # every kind Fewer writes is one
        r = self.again(extra={RUNS: lines(*[ran(k, 0.25, 1, 0, 0, 1) for k in collect.RUN_KINDS])})
        self.assertEqual((r["clean"], r["fewer_runs"]["kinds"]), (True, dict(look=1, web=1, helper=1, workflow=1)))

    def test_a_link_on_the_way_to_the_store_is_never_followed(self):
        # the container writes agent/: with the store's folder itself a link, the helpers.jsonl of
        # a folder outside the trial was read and counted ($99 more, the trial clean)
        outside = os.path.join(self.base, "outside")
        put(os.path.join(outside, "helpers.jsonl"), lines(ran("look", 99.0, 2, 8825, 0, 316)))
        agent = os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "agent")
        os.makedirs(agent)
        os.symlink(outside, os.path.join(agent, "fewer"))
        r = self.trial()
        self.assertEqual((r["clean"], r["why"], r["dollars"], r["requests"], "fewer_runs" in r), (
            False, "Fewer's store folder is reached through a link, not kept in the trial's own folder: its helpers.jsonl not read, its runs not counted", 0.75, 3, False))
        # (a link to a folder without the file: nothing there to read, the record as it was)
        os.remove(os.path.join(outside, "helpers.jsonl"))
        self.assertEqual((self.trial()["clean"], "fewer_runs" in self.trial()), (True, False))

    def test_a_call_that_left_no_line_is_said(self):
        # a run that ended without a result (stopped at its time limit, or from outside) writes
        # no line: "no line" was taken for "no run". The chats' Bash calls of `fewer look`, `fewer
        # helper` and `fewer workflow` are compared with the lines of that kind, and `no_line`
        # says the calls that left none; the trial stays clean (a call that started no run, as
        # with a file it refused, writes none either), and nothing is counted for them
        def bash(i, command, tid=None):
            return dict(type="assistant", message=dict(id="msg_b%d" % i, content=[dict(type="tool_use", id=tid or "tu_b%d" % i, name="Bash", input=dict(command=command))]))
        chat, look = "sessions/projects/-app/s2.jsonl", ran("look", 0.25, 2, 8825, 0, 316)
        # two calls of look (one after `cd`), and what is no call of one: its help, a text that
        # names it, `fewer web` (it can answer with no model), another command of Fewer's
        calls = lines(bash(1, 'fewer look a.png "what is on it"'), bash(2, 'cd img && fewer look b.png "and here"'), bash(3, "fewer look --help"), bash(4, "echo fewer look c.png"),
                      bash(5, 'fewer web "a question"'), bash(6, "fewer read notes.txt"), bash(7, "fewer helper -h"), bash(8, "fewer look"))
        r = self.again(extra={chat: calls, RUNS: lines(look, look)})
        self.assertEqual((r["clean"], r["dollars"], "no_line" in r["fewer_runs"]), (True, 1.25, False))
        self.assertEqual(json.dumps(r, sort_keys=True), json.dumps(self.again(extra={chat: calls.replace("fewer look", "fewer read"), RUNS: lines(look, look)}), sort_keys=True))
        r = self.again(extra={chat: calls, RUNS: lines(look)})
        self.assertEqual((r["clean"], r["why"], r["dollars"], r["requests"], r["fewer_runs"]["runs"], r["fewer_runs"]["no_line"]), (True, None, 1.0, 4, 1, dict(look=1)))
        # no store file at all, a helper's call with two jobs and a workflow's beside them; the
        # same call in a second chat file is one call; an id that is no text does not end it
        more = calls + lines(bash(9, 'fewer helper "one job" "another"'), bash(10, 'x=$(fewer workflow "a job"); fewer look d.png "q"', tid=["no", "text"]))
        base = self.again()
        r = self.again(extra={chat: more, "sessions/projects/-app/s3.jsonl": more})
        none = dict(input=0, cache_write=0, cache_read=0, output=0)
        self.assertEqual(r["fewer_runs"], dict(runs=0, kinds=dict(), dollars=0.0, in_chats=0, requests=0, tokens=none, other=dict(runs=0, dollars=0.0, tokens=none), not_counted=0, spent_nothing=0,
                                               no_line=dict(look=4, helper=1, workflow=2)))
        self.assertEqual(dict(r, fewer_runs=None), dict(base, fewer_runs=None))
        # a run that could not log in wrote its line (it spent nothing): a line all the same, and
        # the record is the one without the store's file, byte for byte; with a line that is not
        # Fewer's the kinds are not known: only that is said
        idle = self.again(extra={chat: lines(bash(1, 'fewer look a.png "q"')), RUNS: lines(ran("look", 0, 0, 0, 0, 0, ok=False))})
        self.assertEqual(json.dumps(idle, sort_keys=True), json.dumps(base, sort_keys=True))
        bad = self.again(extra={chat: calls, RUNS: "x\n"})
        self.assertEqual((bad["clean"], "no_line" in bad["fewer_runs"]), (False, False))
        # plain's chats are never read for it
        self.assertNotIn("fewer_runs", self.again(side="plain", fewer=False, extra={chat: more}))

    def test_the_lines_keys_are_the_ones_fewer_writes(self):
        # collect.py's RUN_KEYS against the line `fewer` writes (usage_line's own keys, in order):
        # a key added there without one here would make every trial with such a run not clean
        def source(name):
            with open(os.path.join(HERE, "..", "..", "search", "src", name), encoding="utf-8") as f:
                return f.read()
        texts = dict((n, source(n)) for n in ("look.rs", "web.rs", "ondemand.rs"))
        body = texts["ondemand.rs"][texts["ondemand.rs"].index("pub fn usage_line("):]
        body = body[body.index("Json::o(vec!["):body.index("\n}\n")]
        self.assertEqual(tuple(re.findall(r'\("([a-z_]+)", ', body)), collect.RUN_KEYS)
        # and the commands that write one: look.rs and web.rs one step with
        # --no-session-persistence (no chat file), a helper's and a workflow's session without it
        self.assertIn('usage_line("look", ', texts["look.rs"])
        self.assertIn('kind: "web",', texts["web.rs"])
        self.assertEqual((texts["look.rs"].count('"--no-session-persistence"'), texts["web.rs"].count('"--no-session-persistence"')), (1, 1))
        self.assertIn('"--max-turns", "1", "--setting-sources", "", "--no-session-persistence"]', texts["look.rs"])
        self.assertIn('one_step: true,', texts["web.rs"])
        self.assertNotIn('"--no-session-persistence"', texts["ondemand.rs"])
        self.assertEqual(collect.ONE_MODEL, ("look",))
        # the kinds: every file of Fewer's that writes a line is one of those three, and the kinds
        # they give are collect.py's RUN_KINDS (a kind added there without one here would make
        # every trial with such a run not clean); a helper's and a workflow's line comes from
        # run_one, one a job, and look's after its result only (a run without one writes none)
        src = os.path.join(HERE, "..", "..", "search", "src")
        writers = []
        for n in sorted(os.listdir(src)):
            if n.endswith(".rs"):
                with open(os.path.join(src, n), encoding="utf-8") as f:
                    if "log_usage(&" in f.read():
                        writers.append(n)
        self.assertEqual(writers, ["look.rs", "ondemand.rs", "web.rs"])
        self.assertEqual(collect.RUN_KINDS, ("look", "web", "helper", "workflow"))
        for call in ('run("helper", ', 'run("workflow", ', "log_usage(&usage_line(kind, &r, !failed, &parent_session()));"):
            self.assertIn(call, texts["ondemand.rs"])
        self.assertLess(texts["look.rs"].index('return Err(format!("Claude Code gave no answer within {} seconds"'), texts["look.rs"].index('usage_line("look", '))


if __name__ == "__main__":
    unittest.main()
