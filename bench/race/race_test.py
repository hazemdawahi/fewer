#!/usr/bin/env python3
"""Tests of bench/race/race.py on a made-up results folder: the median run by tokens, the sums
(bench.tokens and bench.cost), the ratios rounded down, --fast showing both totals, "same answer"
only when both runs were checked right, the same frames for the same input, and a tape
(bench/race/race.tape) that runs nothing but race.py."""

import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import race  # noqa: E402

SCRIPT = os.path.join(HERE, "race.py")
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")


def usage(i, cr, cc, out=0):
    return dict(inputTokens=i, cacheReadInputTokens=cr, cacheCreationInputTokens=cc, outputTokens=out)


def reads(n):
    return [dict(tool="Read", input="/home/runner/work/_temp/bench/runs/T9-x-1/calc/n%02d.py" % i, error=False) for i in range(1, n + 1)]


# (claude: 3,000, 9,000 and 6,000 tokens, the median its run 3; fewer: 70, 70 and 500, the median
# its run 2, the tie gone by run number; even: 2 runs, the lower middle one)
RUNS = {
    "T9-claude-1": dict(modelUsage=dict(m=usage(100, 2000, 900)), total_cost_usd=1.5, _seconds=25.0, _calls=reads(5), _score="right", result="one"),
    "T9-claude-2": dict(modelUsage=dict(m=usage(1000, 7000, 1000)), total_cost_usd=3.0, _seconds=40.0, _calls=reads(9), _score="right", result="two"),
    "T9-claude-3": dict(modelUsage=dict(a=usage(1000, 3000, 1000), b=usage(500, 400, 100, out=99999)), total_cost_usd=1.99, _seconds=31.0,
                        _calls=reads(5), _score="right", result="## Five functions\n\n**calc/n02.py** `share_n02` divides\n|---|---|\nthe rest check"),
    "T9-fewer-1": dict(modelUsage=dict(m=usage(10, 50, 10)), total_cost_usd=0.01, _seconds=5.0, _calls=[], _score="right", result="f1"),
    "T9-fewer-2": dict(modelUsage=dict(m=usage(10, 40, 10)), _helpers=[dict(tokens=10, cost_usd=0.01)], total_cost_usd=0.04, _seconds=6.0,
                       _calls=[], _score="right", result="I read all 20 modules in order"),
    "T9-fewer-3": dict(modelUsage=dict(m=usage(100, 300, 100)), total_cost_usd=0.2, _seconds=9.0, _calls=[], _score="right", result="f3"),
    "T9-even-1": dict(modelUsage=dict(m=usage(20, 0, 0)), total_cost_usd=0.2, _seconds=2.0, _calls=[], _score="right", result="e1"),
    "T9-even-2": dict(modelUsage=dict(m=usage(10, 0, 0)), total_cost_usd=0.1, _seconds=2.0, _calls=[], _score="right", result="e2"),
    "T1-claude-1": dict(modelUsage=dict(m=usage(1, 1, 1)), total_cost_usd=0.1, _seconds=1.0, _calls=[], _score="right", result="other task"),
}


def folder(wrong=None):
    """A made-up work folder; WRONG names a run whose _score is 'wrong'."""
    d = tempfile.mkdtemp(prefix="race-test-")
    os.makedirs(os.path.join(d, "results"))
    for name, res in RUNS.items():
        res = dict(res, _score="wrong") if name == wrong else res
        with open(os.path.join(d, "results", name + ".json"), "w", encoding="utf-8") as f:
            json.dump(res, f)
    return d


def fast(work, *more):
    p = subprocess.run([sys.executable, SCRIPT, work, "--fast", "--size", "80x22"] + list(more), capture_output=True, text=True, encoding="utf-8")
    return p.returncode, ANSI.sub("", p.stdout), p.stderr


class RaceTest(unittest.TestCase):
    def setUp(self):
        self.work = folder()

    def test_median_run_by_tokens(self):
        r = race.Race(self.work)
        self.assertEqual((r.left.name, r.right.name), ("claude-3", "fewer-2"))
        self.assertEqual(race.median(race.runs(self.work, "T9", "even")).name, "even-2")

    def test_sums_are_bench_tokens_and_cost(self):
        r = race.Race(self.work)
        # (input, cache read and cache creation of every model, output not; helpers added)
        self.assertEqual((r.left.tokens, r.right.tokens), (6000, 70))
        self.assertAlmostEqual(r.left.dollars, 1.99)
        self.assertAlmostEqual(r.right.dollars, 0.05)

    def test_ratios_rounded_down(self):
        self.assertEqual(race.times(1116089, 15948), "69x")
        self.assertEqual(race.times(99, 10), "9.9x")
        self.assertEqual(race.times(2, 1), "2x")
        self.assertIsNone(race.times(1, 0))
        self.assertEqual(race.less(3, 6, "tokens"), "2x more tokens")
        self.assertEqual(race.Race(self.work).ratio(), "Claude Code + Fewer: 85x fewer tokens, 39x fewer dollars")

    def test_one_clock(self):
        r = race.Race(self.work)
        # (31 s / 20 s = 1.55: x1.6, so the slower run takes 19.4 s on screen)
        self.assertEqual(r.speed, 1.6)
        self.assertAlmostEqual(r.end, 31.0 / 1.6)

    def test_fast_shows_both_totals_and_the_end(self):
        code, out, err = fast(self.work)
        self.assertEqual(code, 0, err)
        for line in race.big("6,000") + race.big("70"):
            self.assertIn(line, out)
        for said in ("$1.99", "$0.050", "31.0 s", "6.0 s", "5 tool calls", "0 tool calls", "x1.6 speed", "same answer",
                     "85x fewer tokens, 39x fewer dollars", race.SMALL[:60], "Five functions", "calc/n02.py share_n02 divides"):
            self.assertIn(said, out)
        self.assertNotIn("**", out)
        self.assertEqual(len(out.splitlines()), 22)

    def test_no_same_answer_when_a_score_is_wrong(self):
        code, out, err = fast(folder(wrong="T9-fewer-2"))
        self.assertEqual(code, 0, err)
        self.assertNotIn("same answer", out)
        self.assertIn("answer, not right", out)
        self.assertIn("85x fewer tokens", out)

    def test_same_input_same_frames(self):
        a, b = race.Race(self.work), race.Race(self.work)
        for v in (0.0, 3.7, 9.69, a.end):
            self.assertEqual(race.frame(a, v, 80, 22), race.frame(b, v, 80, 22))
        mid = "\n".join(race.frame(a, a.end / 2, 80, 22, color=False))
        # (half the clock: half of each run's total, and 3 of claude-3's 5 calls, as 6 steps)
        for line in race.big("3,000"):
            self.assertIn(line, mid)
        self.assertIn("3 tool calls", mid)
        self.assertIn("Read calc/n03.py", mid)
        self.assertNotIn("same answer", mid)
        self.assertEqual("\n".join(race.frame(a, a.end, 80, 22, color=False)), fast(self.work)[1].rstrip("\n"))

    def test_utf8_whatever_the_systems_default(self):
        # (Windows opens a standard output that is no terminal as cp1252, which has no box-drawing
        # characters: race.py writes UTF-8 all the same, the same frame as everywhere)
        env = dict(os.environ, PYTHONIOENCODING="cp1252")
        p = subprocess.run([sys.executable, SCRIPT, self.work, "--fast", "--size", "80x22"], capture_output=True, text=True, encoding="utf-8", env=env)
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertIn("│", p.stdout)
        self.assertEqual(ANSI.sub("", p.stdout), fast(self.work)[1])

    def test_tape_runs_nothing_but_race(self):
        with open(os.path.join(HERE, "race.tape"), encoding="utf-8") as f:
            typed = [x.strip() for x in f if x.strip().startswith("Type")]
        self.assertTrue(typed)
        for x in typed:
            self.assertRegex(x, r'^Type(@\w+)? "python3 bench/race/race\.py [^;&|`]*"$')

    def test_the_default_folder_draws(self):
        if not os.path.isdir(race.DEFAULT):
            self.skipTest("no " + race.DEFAULT)
        p = subprocess.run([sys.executable, SCRIPT, "--fast", "--size", "80x22"], capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(p.returncode, 0, p.stderr)


if __name__ == "__main__":
    unittest.main()
