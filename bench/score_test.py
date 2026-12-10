#!/usr/bin/env python3
"""Tests of bench.py's scorer of M1 and M2's answers (score_multi, reached through score): each
of (a), (b) and (c) is checked in its own answer, labels named in a row or as a range start no
answer. The answer is one a run gave (bench M2, run 48399341523, Fewer's plugin, 2026-12-08): all
seven facts in it, scored "6 of 7" before a range ("(a) to (c)") started no answer. The scorer
reads the answer alone, so Claude Code alone is scored the same way for the same words.
Run: python3 bench/score_test.py (search/tests/bench_score_py.rs runs it with the rest)."""
import os, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bench  # noqa: E402

BUGGY = ("l03", "l09", "l14", "l18")
# (M2's facts as make_project wrote them for that run: its facts.json)
FACTS = dict(M2=[["share_" + t] for t in BUGGY] + [["618"], ["Eli Novak"], ["l07"]],
             M2_not=["share_l%02d" % i for i in range(1, 21) if "l%02d" % i not in BUGGY])
# (the run's answer, as its result holds it)
ANSWER = (
    "The four agents ran at the same time and each read its five modules whole. Together they found four functions that divide without first checking for zero:\n\n"
    "| Module | Function | Line |\n|---|---|---|\n"
    "| ledger/l03.py | `share_l03` | 9: `return total / parts` |\n"
    "| ledger/l09.py | `share_l09` | 9: `return total / parts` |\n"
    "| ledger/l14.py | `share_l14` | 9: `return total / parts` |\n"
    "| ledger/l18.py | `share_l18` | 9: `return total / parts` |\n\n"
    "The other 16 `share_lNN` functions return early when `parts == 0`. Nothing else in the 20 modules divides; the other `/` characters are inside `\"/\".join(...)` strings.\n\n"
    "**(a)** The RATE of ledger/l04.py is `618`.\n"
    "**(b)** The OWNER of ledger/l12.py is `'Eli Novak'`.\n"
    "**(c)** Only ledger/l07.py defines `settle_batch()`, at line 14.\n\n"
    "The answers to (a) to (c) also match the file overview I had before the workflow started.")
LAST = "The answers to (a) to (c) also match the file overview I had before the workflow started."
RANGES = ("(a) to (c)", "(a) through (c)", "(a) thru (c)", "(a)-(c)", "(a) - (c)", "(a) – (c)", "(a)—(c)")


def score(text):
    return bench.score("M2", dict(result=text, _replies=[]), FACTS)


class WorkflowAgentType(unittest.TestCase):
    # (A2W and M2: the type Claude Code ran each workflow agent as, from the .meta.json beside its
    # chat, and the runs whose agent was not of the type the setup's rules name)
    def test_the_type_of_each_workflow_agent_and_the_runs_of_another(self):
        import json, shutil, tempfile
        config = tempfile.mkdtemp()
        try:
            sid = "s1"
            chat = os.path.join(config, "projects", "p")
            wf = os.path.join(chat, sid, "subagents", "workflows", "wf_1")
            os.makedirs(wf)
            open(os.path.join(chat, sid + ".jsonl"), "w").close()
            for name, kind in (("agent-a", "workflow-subagent"), ("agent-b", "fewer-flow"), ("agent-c", None)):
                open(os.path.join(wf, name + ".jsonl"), "w").close()
                if kind:
                    with open(os.path.join(wf, name + ".meta.json"), "w") as f:
                        json.dump(dict(agentType=kind, inWorkflowRun=True), f)
            got = bench.agents_of(dict(session_id=sid), config)
            self.assertEqual(got["flow_types"], ["fewer-flow", "none", "workflow-subagent"])
        finally:
            shutil.rmtree(config)
        # (1.3: fewer-flow only where the setup gives helper_window a number, fewer-window; Fewer's
        # default and every other setup name fewer-worker)
        self.assertEqual([bench.flow_type_of(s) for s in ("claude", "fewer-plugin", "fewer-window", "fewer-cli")], [None, "fewer-worker", "fewer-flow", "fewer-worker"])
        self.assertEqual((bench.HELPER_WINDOW, "fewer-nowindow" in bench.ALL_SETUPS), (dict([("fewer-window", 200000)]), False))
        ags = [dict(flow_types=["fewer-flow"]), dict(flow_types=["workflow-subagent"]), dict(flow_types=[]), dict(flow_types=["fewer-worker"])]
        self.assertEqual([bench.runs_off_type(s, ags) for s in ("fewer-plugin", "fewer-window", "claude")], [2, 2, 0])


class Score(unittest.TestCase):
    def test_the_runs_answer_is_right(self):
        self.assertTrue(ANSWER.endswith(LAST))
        self.assertEqual(score(ANSWER), "right")
        self.assertEqual(score(ANSWER[: -len(LAST)]), "right")

    def test_a_range_of_labels_starts_no_answer(self):
        # (to, through, thru and a dash between two labels, in that last line)
        for said in RANGES:
            self.assertEqual(score(ANSWER.replace("(a) to (c)", said)), "right", said)
        # (and labels named in a row, as before)
        for said in ("(a), (b) and (c)", "(a), (b), or (c)", "(a) & (c)"):
            self.assertEqual(score(ANSWER.replace("(a) to (c)", said)), "right", said)

    def test_the_labels_that_begin_answers_still_split_them(self):
        # ((c) wrong, l07 only in (a)'s answer: the fact of (c) is missing, with the range after
        # it or not; a value in another label's answer does not count)
        wrong = ANSWER.replace("**(a)** The RATE of ledger/l04.py is `618`.", "**(a)** The RATE of ledger/l04.py is `618` (as in ledger/l07.py).")
        wrong = wrong.replace("**(c)** Only ledger/l07.py defines `settle_batch()`, at line 14.", "**(c)** No module defines `settle_batch()`.")
        for said in RANGES:
            self.assertEqual(score(wrong.replace("(a) to (c)", said)), "6 of 7 facts", said)
        self.assertEqual(score(wrong[: -len(LAST)]), "6 of 7 facts")
        # ((a) and (b) swapped: each checked in its own answer)
        swapped = ANSWER.replace("`618`", "@@").replace("`'Eli Novak'`", "`618`").replace("@@", "`'Eli Novak'`")
        self.assertEqual(score(swapped), "5 of 7 facts")
        # (a range in its own words still checks the facts after it: a label written as a range
        # with no labelled answers is checked anywhere, as an answer without labels)
        self.assertEqual(score("share_l03 share_l09 share_l14 share_l18. Answers (a) to (c): 618, Eli Novak, l07."), "right")
        self.assertEqual(score("share_l03 share_l09 share_l14 share_l18. Answers (a) to (c): 618, Eli Novak."), "6 of 7 facts")
        # (a function named that is not one: counted against the answer)
        self.assertEqual(score(ANSWER + " Also share_l01."), "7 of 7 facts, 1 wrong")


if __name__ == "__main__":
    unittest.main()
