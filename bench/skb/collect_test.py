"""collect.py on made-up job folders laid out as Harbor v0.28.0 leaves them.
    python3 bench/skb/collect_test.py      (or python3 -m unittest bench.skb.collect_test)"""

import json
import os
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
        arms = dict(arms="defer sure", arm="sure")
        r = self.trial(side="fewer+sure", more=arms, extra=files)
        self.assertEqual((r["clean"], r["why"], r["arm"], r["arms"], r["arm_lines"]), (True, None, "sure", "defer sure", ["defer_tools = on", "shared_start = on"]))
        self.assertTrue(r["arm_check"].startswith("ok 2 lines"))
        # the sizes: msg_1's cache write; two ToolSearch calls, the tools they loaded; one refusal;
        # the final message (the transcript's last, msg_2) 50 output tokens
        self.assertEqual((r["start_write"], r["toolsearch_calls"], r["toolsearch_loaded"], r["api_refused"], r["final_output"]), (200, 2, ["Agent", "Workflow"], 1, 50))
        json.dumps(r)
        # the check failed, or did not run, or names another arm: never clean
        files["arm-check.txt"] = "FAIL the line \"shared_start = on\" is in /h/.fewer/config 0 times, not once\n"
        r = self.trial(side="fewer+sure", more=arms, extra=files)
        self.assertEqual((r["clean"], r["why"]), (False, "the arm check failed: FAIL the line \"shared_start = on\" is in /h/.fewer/config 0 times, not once"))
        os.remove(os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234", "agent", "arm-check.txt"))
        del files["arm-check.txt"]
        r = self.trial(side="fewer+sure", more=arms, extra=files)
        self.assertEqual((r["clean"], r["arm_check"]), (False, None))
        self.assertTrue(r["why"].startswith("the arm check did not run"))
        files["arm-check.txt"] = "ok 1 lines\n"
        r = self.trial(side="fewer+defer", more=arms, extra=files)
        self.assertEqual(r["clean"], False)
        # an arm's side without arms given (no check in its record): not clean
        r = self.trial(side="fewer+sure", extra=files)
        self.assertEqual((r["clean"], "arm_check" in r), (False, False))
        # plain and Fewer in a run with arms: no arm, no lines, no check; the sizes (plain: no log)
        shutil.rmtree(os.path.join(self.base, "jobs"))
        r = self.trial(side="plain", fewer=False, more=dict(arms="defer sure"), extra={"sessions/projects/-app/t.jsonl": chat})
        self.assertEqual((r["clean"], r["arm"], r["arm_lines"], r["arm_check"], r["api_refused"], r["toolsearch_calls"]), (True, "", [], None, None, 2))
        r = self.trial(side="fewer", more=dict(arms="defer sure"))
        self.assertEqual((r["clean"], r["arm"], r["arm_check"]), (True, "", None))
        # no trial found: the arms' fields still said
        shutil.rmtree(os.path.join(self.base, "jobs"))
        r = collect.record(os.path.join(self.base, "jobs"), dict(side="fewer+sure", task="t", run="1", **arms))
        self.assertEqual((r["clean"], r["arm"], r["arm_check"], r["arm_lines"]), (False, "sure", None, ["defer_tools = on", "shared_start = on"]))

    def test_the_final_messages_count_is_the_chat_files(self):
        # the transcript's stream events hold the count of a message not yet finished (1 token);
        # the main chat's file holds it finished (371), as read_usage takes it: the file's count.
        # A helper's message of the same id changes nothing
        arms = dict(arms="defer sure", arm="sure")
        done = lambda mid, n: dict(type="assistant", message=dict(id=mid, content=[], usage=dict(input_tokens=1, output_tokens=n)))  # noqa: E731
        told = lines(dict(type="assistant", message=dict(id="msg_1", content=[], usage=dict(input_tokens=1, output_tokens=7))),
                     dict(type="assistant", message=dict(id="msg_9", content=[], usage=dict(input_tokens=1, output_tokens=1))),
                     dict(type="result", total_cost_usd=0.5, num_turns=2))
        files = {"claude-code.txt": told, "sessions/projects/-app/t.jsonl": lines(done("msg_1", 90), done("msg_9", 371)),
                 "sessions/projects/-app/t/subagents/h.jsonl": lines(done("msg_9", 5)), "arm-check.txt": "ok 2 lines\n"}
        self.assertEqual(self.trial(side="fewer+sure", more=arms, extra=files)["final_output"], 371)
        # the chat's file without that message: the transcript's count, as before
        files["sessions/projects/-app/t.jsonl"] = lines(done("msg_1", 90))
        self.assertEqual(self.trial(side="fewer+sure", more=arms, extra=files)["final_output"], 1)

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


if __name__ == "__main__":
    unittest.main()
