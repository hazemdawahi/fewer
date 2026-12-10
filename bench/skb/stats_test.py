"""stats.py checked against worked examples with known answers, and ten.txt against its draw.
    python3 bench/skb/stats_test.py      (or python3 -m unittest bench.skb.stats_test)"""

import itertools
import json
import math
import os
import random
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import plan  # noqa: E402
import stats  # noqa: E402


def names(file):
    with open(os.path.join(HERE, file), encoding="utf-8") as f:
        return [line.strip() for line in f if line.strip() and not line.startswith("#")]


def rec(task, side, dollars, score=1.0, run=1, clean=True, why=None, output=100):
    return dict(task=task, side=side, run=run, model="claude-sonnet-5", effort="low", claude_code="2.1.332", clean=clean, why=why,
                score=score, dollars=dollars, turns=10, seconds=60.0, tokens=dict(input=10, cache_write=20, cache_read=1000, output=output))


class SignTest(unittest.TestCase):
    def test_worked_examples(self):
        # JetBrains' Caveman test: 8 better, 10 worse; by hand, 2 * (C(18,0) + ... + C(18,8)) / 2^18
        # = 2 * 106762 / 262144 = 0.8145 (they wrote 0.82)
        self.assertEqual(sum(math.comb(18, i) for i in range(9)), 106762)
        self.assertAlmostEqual(stats.sign_test(8, 10), 2 * 106762 / 262144, places=15)
        self.assertEqual(stats.sign_test(10, 8), stats.sign_test(8, 10))
        # 0 better, 5 worse: 2 * 1/32; nothing to compare, and a tie of 9 and 9, give 1
        self.assertEqual(stats.sign_test(0, 5), 0.0625)
        self.assertEqual((stats.sign_test(0, 0), stats.sign_test(9, 9)), (1.0, 1.0))


class Wilcoxon(unittest.TestCase):
    def test_all_one_way(self):
        # ten differences, all up: W+ = 55, and of the 2^10 sign choices only one gives 55
        w = stats.wilcoxon(list(range(1, 11)))
        self.assertEqual((w["n"], w["w_plus"], w["w"], w["method"]), (10, 55, 0, "exact"))
        self.assertEqual(w["p"], 2 / 1024)

    def test_darwin(self):
        # Fisher's worked example of Darwin's plants (scipy.stats.wilcoxon's own example): the
        # two negative ones rank 10 and 14, W- = 24, two-sided p = 0.041259765625
        d = [6, 8, 14, 16, 23, 24, 28, 29, 41, -48, 49, 56, 60, -67, 75]
        w = stats.wilcoxon(d)
        self.assertEqual((w["n"], w["w_minus"], w["w"], w["method"]), (15, 24, 24, "exact"))
        self.assertEqual(w["p"], 0.041259765625)
        # the same by counting every one of the 2^15 sign choices
        low = sum(1 for signs in itertools.product((0, 1), repeat=15) if sum(k + 1 for k, s in enumerate(signs) if s) <= 24)
        self.assertEqual(w["p"], 2 * low / 2 ** 15)

    def test_normal_with_ties_by_hand(self):
        # 30 differences: fifteen of size 1 (ten up, five down) rank 1..15, 8 each; fifteen of 2,
        # all up, rank 16..30, 23 each. W+ = 10*8 + 15*23 = 425; mean 30*31/4 = 232.5; variance
        # 30*31*61/24 - 2*(15^3 - 15)/48 = 2363.75 - 140 = 2223.75
        w = stats.wilcoxon([1] * 10 + [-1] * 5 + [2] * 15)
        self.assertEqual((w["n"], w["w_plus"], w["method"], w["mean"], w["var"]), (30, 425, "normal", 232.5, 2223.75))
        z = (425 - 232.5) / math.sqrt(2223.75)
        self.assertAlmostEqual(w["z"], 4.08217, places=4)
        self.assertAlmostEqual(w["p"], math.erfc(z / math.sqrt(2)), places=15)

    def test_zeros_dropped_and_none_left(self):
        self.assertEqual(stats.wilcoxon([0, 1, 0, 2, 3])["p"], stats.wilcoxon([1, 2, 3])["p"])
        self.assertEqual(stats.wilcoxon([0, 0])["p"], 1.0)


class Report(unittest.TestCase):
    def test_pairs_left_out_and_the_table(self):
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 2.2, score=0.0),
                rec("c", "plain", 0.5), rec("c", "fewer", 0.4, score=0.5, output=50),
                rec("d", "plain", 0.5), rec("d", "fewer", 9.0, clean=False, why="agent execution timed out (AgentTimeoutError)"),
                rec("e", "fewer", 0.3), rec("f", "oracle", None)]
        kept, dropped = stats.pairs(recs)
        self.assertEqual([k[:2] for k in kept], [("a", 1), ("b", 1), ("c", 1)])
        self.assertEqual(dropped, [("d", 1, "fewer: agent execution timed out (AgentTimeoutError)"), ("e", 1, "plain: not run")])
        text = stats.report(recs)
        self.assertIn("Model claude-sonnet-5, effort low, Claude Code 2.1.332; 3 clean pairs, 2 left out.", text)
        self.assertIn("| Measure | Pairs | Plain, median | Fewer, median | Change per task, median | Wilcoxon p (how) | Reading |", text)
        # cost: plain 1.0 2.0 0.5, Fewer 0.8 2.2 0.4: medians 1.000 and 0.800; changes -20% +10%
        # -20%; the differences -0.2 +0.2 -0.1 rank 2.5, 2.5, 1 (a tie): W+ = 2.5, the normal
        # method: mean 3, variance 3.5 - (2^3 - 2)/48 = 3.375, p = erfc(0.5 / sqrt(3.375) / sqrt(2))
        # = 0.785. What would show: the changes' standard deviation sqrt(300) = 17.32, times 2.8,
        # over sqrt(3): 28.0%
        self.assertEqual(stats.p_text(math.erfc(0.5 / math.sqrt(3.375) / math.sqrt(2))), "0.785")
        self.assertIn("| Cost ($) | 3 | 1.000 | 0.800 | -20.0% | 0.785 (normal, 3 nonzero of 3) | no difference shows (a change of about 28.0% or more would likely show) |", text)
        # output: two zero differences dropped, one left: exact, p = 1; the changes 0, 0, -50%:
        # standard deviation sqrt(833.3) = 28.87, times 2.8, over sqrt(3): 46.7%
        self.assertIn("| Output tokens | 3 | 100 | 100 | +0.0% | 1.000 (exact, 1 nonzero of 3) | no difference shows (a change of about 46.7% or more would likely show) |", text)
        self.assertIn("| Turns | 3 | 10 | 10 | +0.0% | 1.000 (all 3 differences zero) | no difference shows |", text)
        self.assertIn("no difference shows means this test cannot tell, not that the two sides are the same", text)
        self.assertIn("zero differences dropped (Wilcoxon's own way), tied sizes given their average rank; exact with 25 or fewer nonzero differences and no ties, else the normal approximation with the tie correction and no continuity correction", text)
        self.assertIn("with Fewer 0 better, 2 worse, 1 tied (sign test p = 0.500)", text)
        self.assertIn("plain $3.50, Fewer $3.40 (-2.9%)", text)
        # (1.0 + 0.8 + 2.0 + 2.2 + 0.5 + 0.4 + 0.5 + 9.0 + 0.3; the oracle's trial is no side's)
        self.assertIn("$16.70 over 9 trials", text)
        self.assertIn("- d (run 1): fewer: agent execution timed out (AgentTimeoutError)\n- e (run 1): plain: not run\n", text)

    def test_equal_changes_in_dollars_tie(self):
        # 0.8 - 1.0 and 2.2 - 2.0 are -0.2 and +0.2, but not in binary floating point: rounded,
        # they tie (rank 2.5 each): W+ = 2.5, and the normal method for the tie
        w = stats.wilcoxon([0.8 - 1.0, 2.2 - 2.0, 0.4 - 0.5])
        self.assertEqual((w["n"], w["w_plus"], w["method"], w["var"]), (3, 2.5, "normal", 3.375))
        self.assertAlmostEqual(w["p"], math.erfc(0.5 / math.sqrt(3.375) / math.sqrt(2)), places=15)

    def test_a_side_that_ended_early_but_scored_counts(self):
        # Harbor scores a trial its time limit stopped: the pair stays and its score counts against
        # Fewer; Claude Code gave no dollar total, so the cost row (and the totals) leave that pair
        # out, and the report says so
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", None, score=0.0)]
        recs[3].update(ended="agent execution timed out (AgentTimeoutError)", turns=None)
        text = stats.report(recs)
        self.assertIn("2 clean pairs, 0 left out.", text)
        self.assertIn("| Cost ($) | 1 | 1.000 | 0.800 | -20.0% | 1.000 (exact, 1 nonzero of 1) | no difference shows |", text)
        self.assertIn("| Turns | 1 | 10 | 10 |", text)
        self.assertIn("| Output tokens | 2 | 100 | 100 |", text)
        self.assertIn("with Fewer 0 better, 1 worse, 1 tied", text)
        self.assertIn("over the 1 clean pairs with a dollar total on both sides", text)
        self.assertIn("- b (run 1): fewer: agent execution timed out (AgentTimeoutError); no dollar total from Claude Code, so out of the cost row and the totals only\n", text)

    def test_with_or_without_the_tasks_skills(self):
        # the first line says which; a record from before the skills (no `skills`) had none
        old = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8)]
        self.assertTrue(stats.report(old).startswith("# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, without the tasks' skills\n"))
        self.assertIn("Skills used, plain: not counted in these records.\nSkills used, Fewer: not counted in these records.\n", stats.report(old))
        on = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 2.2), rec("c", "plain", 1.0), rec("c", "fewer", 9.0, clean=False, why="x")]
        for r, calls in zip(on, [(2, 0), (0, 3), (0, 0), (1, 1), (5, 0), (0, 7)]):
            r.update(skills="on", skill_calls=calls[0], fewer_skill_calls=calls[1])
        text = stats.report(on)
        self.assertTrue(text.startswith("# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, with the tasks' skills\n"))
        # said beside the result with the skills (the review of rel13-j2): Fewer's listing by name
        # only is not measured; without them the report is as before
        self.assertIn("\n\nNot measured: Fewer's listing of skills by name only. `fewer install` lists by name only the skills already in Claude Code's folder; in these trials it ran before Harbor copied the task's skills in", text)
        self.assertNotIn("Not measured", stats.report(old))
        # a line a side, over the clean pairs' trials (c is left out)
        self.assertIn("Skills used, plain: the Skill tool 2 times, `fewer skill` 0 times, in 2 of the 2 clean pairs' trials counted (a skill used in 1).\n"
                      "Skills used, Fewer: the Skill tool 1 times, `fewer skill` 4 times, in 2 of the 2 clean pairs' trials counted (a skill used in 2).\n", text)
        # with and without in one report: refused, plainly
        with self.assertRaises(ValueError) as e:
            stats.report(on + [rec("d", "plain", 1.0)])
        self.assertEqual(str(e.exception), "these records mix trials with the tasks' skills and trials without them (skills off and on): compare one kind at a time")
        # the oracle's trials have no side: they mix with nothing
        self.assertTrue(stats.report(on + [dict(rec("f", "oracle", None), skills="off")]).startswith("# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, with the tasks' skills\n"))
        base = tempfile.mkdtemp()
        try:
            path = os.path.join(base, "r.json")
            with open(path, "w", encoding="utf-8") as f:
                f.write("".join(json.dumps(r) + "\n" for r in on + [rec("d", "plain", 1.0)]))
            with self.assertRaises(SystemExit) as e:
                stats.main([path])
            self.assertEqual(str(e.exception.code), "stats.py: these records mix trials with the tasks' skills and trials without them (skills off and on): compare one kind at a time")
        finally:
            shutil.rmtree(base)

    def test_only_the_runs_records_are_read(self):
        # a folder: its own record.json and its subfolders' (the workflow's download, run.sh's
        # out/), never deeper: jobs/ below them is the container's, and a file left there, a
        # record or not even JSON, is not read
        base = tempfile.mkdtemp()
        try:
            for path, text in [(("skb-a-plain-1", "record.json"), json.dumps(rec("a", "plain", 1.0)) + "\n"),
                               (("skb-a-fewer-1", "record.json"), json.dumps(rec("a", "fewer", 0.8)) + "\n"),
                               (("skb-a-fewer-1", "jobs", "a-fewer-1", "a__x", "agent", "record.json"), json.dumps(rec("z", "plain", 1.0)) + "\n" + json.dumps(rec("z", "fewer", 0.1)) + "\n"),
                               (("skb-a-fewer-1", "jobs", "a-fewer-1", "a__x", "verifier", "record.json"), "not json\n")]:
                os.makedirs(os.path.join(base, *path[:-1]), exist_ok=True)
                with open(os.path.join(base, *path), "w", encoding="utf-8") as f:
                    f.write(text)
            recs = stats.load([base])
            self.assertEqual(sorted((r["task"], r["side"]) for r in recs), [("a", "fewer"), ("a", "plain")])
            self.assertIn("1 clean pairs, 0 left out.", stats.report(recs))
            self.assertEqual(len(stats.load([os.path.join(base, "skb-a-plain-1")])), 1)
        finally:
            shutil.rmtree(base)


class Lists(unittest.TestCase):
    def test_ten_is_its_draw(self):
        out = set(["bike-rebalance", "fix-druid-loophole-cve", "earthquake-phase-association", "fix-erlang-ssh-cve", "gravitational-wave-detection",
                   "parallel-tfidf-search", "setup-fuzzing-py", "latex-formula-extraction", "organize-messy-files", "syzkaller-ppdev-syzlang"])
        tasks = names("tasks.txt")
        self.assertEqual((len(tasks), len(set(tasks)), tasks == sorted(tasks)), (87, 87, True))
        pool = [t for t in tasks if t not in out]
        self.assertEqual(len(pool), 77)
        self.assertEqual(names("ten.txt"), sorted(random.Random(20261209).sample(pool, 10)))

    def test_the_plan(self):
        env = dict(SKB_STEP="ten", SKB_EFFORT="low", SKB_MODEL="claude-sonnet-5", SKB_TASKS="", SKB_LOGIN="key")
        ten = names("ten.txt")
        got = plan.plan(env)["include"]
        self.assertEqual(got[:2], [dict(task=ten[0], side="plain", run=1), dict(task=ten[0], side="fewer", run=1)])
        self.assertEqual(len(got), 20)
        self.assertEqual(len(plan.plan(dict(env, SKB_STEP="ten3"))["include"]), 60)
        self.assertEqual(len(plan.plan(dict(env, SKB_STEP="pass"))["include"]), 174)
        self.assertEqual(plan.plan(dict(env, SKB_STEP="oracle", SKB_TASKS=" lean4-proof  edit-pdf "))["include"],
                         [dict(task="lean4-proof", side="oracle", run=1), dict(task="edit-pdf", side="oracle", run=1)])
        for k, v, said in [("SKB_STEP", "wiring", "step"), ("SKB_EFFORT", "max", "effort"), ("SKB_MODEL", "claude sonnet", "model"), ("SKB_MODEL", "gpt-5", "model"),
                           ("SKB_LOGIN", "both", "login"), ("SKB_TASKS", "edit-pdf nosuch", "nosuch"), ("SKB_TASKS", "edit-pdf edit-pdf", "twice"),
                           ("SKB_TASKS", "$(id)", "$(id)")]:
            with self.assertRaises(ValueError) as e:
                plan.plan(dict(env, **dict([(k, v)])))
            self.assertIn(said, str(e.exception))

    def test_the_oracle_report(self):
        recs = [rec("a", "oracle", None), rec("b", "oracle", None, score=0.0, clean=False, why="no score"), rec("c", "oracle", None, score=None, clean=False, why="environment setup failed (DockerError)")]
        text = stats.report(recs)
        self.assertIn("The oracle (each task's own solution, no model): 1 of 3 tasks passed (score 1).", text)
        self.assertIn("- b: score 0.0\n- c: environment setup failed (DockerError)\n", text)


if __name__ == "__main__":
    unittest.main()
