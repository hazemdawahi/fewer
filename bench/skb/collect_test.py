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

    def trial(self, exception=None, reward=1.0, fewer=True, result=True):
        trial = os.path.join(self.base, "jobs", "t-fewer-1", "t__abc1234")
        agent = os.path.join(trial, "agent")
        r = dict(task_name="t", trial_name="t__abc1234", started_at="2026-12-09T10:00:00Z", finished_at="2026-12-09T10:05:30.5Z",
                 environment_setup=phase("2026-12-09T10:00:00Z", "2026-12-09T10:01:00Z"), agent_setup=phase("2026-12-09T10:01:00Z", "2026-12-09T10:02:00Z"),
                 agent_execution=phase("2026-12-09T10:02:00Z", "2026-12-09T10:04:00.25Z"), verifier_result=dict(rewards=dict(reward=reward)),
                 agent_result=dict(n_input_tokens=1315, n_cache_tokens=1000, n_output_tokens=125, cost_usd=0.5, metadata=dict(cost_source="claude-code")))
        if exception:
            r.update(exception_info=dict(exception_type=exception, exception_message="m"), verifier_result=None, verifier=None)
        put(os.path.join(trial, "result.json"), json.dumps(r))
        # the transcript: msg_1 in two parts (the same usage), its last result's total; the
        # session file the same messages again, and a helper's own message in its file
        put(os.path.join(agent, "claude-code.txt"), "not json\n" + lines(
            dict(type="system", subtype="init", claude_code_version="2.1.332"), said("msg_1", 10, 200, 0, 20), said("msg_1", 10, 200, 0, 20),
            dict(type="result", total_cost_usd=0.25, num_turns=2), said("msg_2", 5, 0, 700, 50)) + (lines(dict(type="result", total_cost_usd=0.75, num_turns=3)) if result else ""))
        put(os.path.join(agent, "sessions", "projects", "-app", "s.jsonl"), lines(said("msg_1", 10, 200, 0, 20), said("msg_2", 5, 0, 700, 50), dict(type="user")))
        put(os.path.join(agent, "sessions", "projects", "-app", "s", "subagents", "agent-1.jsonl"), lines(said("msg_h", 100, 0, 300, 55)))
        put(os.path.join(agent, "trajectory.json"), json.dumps(dict(final_metrics=dict(total_steps=7))))
        if fewer:
            put(os.path.join(agent, "sessions", "agents", "fewer-lean.md"), "x")
            put(os.path.join(agent, "fewer", "version.txt"), "fewer 1.3.0\n")
        return collect.record(os.path.join(self.base, "jobs"), dict(side="fewer", task="t", run="1"))

    def test_a_clean_trial(self):
        r = self.trial()
        # tokens: msg_1 + msg_2 + the helper's, each once: input 115, cache writes 200, re-reads
        # 1000, output 125; Harbor's input (with the cache) 1315 and output 125 agree
        self.assertEqual(r["tokens"], dict(input=115, cache_write=200, cache_read=1000, output=125))
        self.assertEqual((r["tokens_differ"], r["helpers"], r["project_folders"], r["steps"]), (False, 1, 1, 7))
        self.assertEqual((r["dollars"], r["turns"], r["score"], r["claude_code_seen"]), (0.75, 3, 1.0, "2.1.332"))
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


if __name__ == "__main__":
    unittest.main()
