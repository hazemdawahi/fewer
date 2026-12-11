#!/usr/bin/env python3
"""Tests of bench/race/race.py on a made-up results folder: the median run (bench.median_run, the
before-and-after picture's rule too: by tokens, then by dollars, then by folder, then by run name),
one folder alone and several pooled (two folders' runs of one name kept apart), the sums
(bench.tokens and bench.cost), the ratios rounded down, --fast showing both totals, "same answer"
only when both runs were checked right, the same frames for the same input, the job's rule under
its name (T9's, none for a task without one) with the rest of the frames as before, an answer shown
from its first finding (only for a job in RULES; another job's answer from its start), and a tape
(bench/race/race.tape) that runs nothing but race.py."""

import contextlib
import glob
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import race  # noqa: E402
import render  # noqa: E402

SCRIPT = os.path.join(HERE, "race.py")
RENDER = os.path.join(render.ROOT, "bench/race/render.py")
ANSI = re.compile(r"\x1b\[[0-9;?]*[A-Za-z]")


def usage(i, cr, cc, out=0):
    return dict(inputTokens=i, cacheReadInputTokens=cr, cacheCreationInputTokens=cc, outputTokens=out)


def reads(n):
    return [dict(tool="Read", input="/home/runner/work/_temp/bench/runs/T9-x-1/calc/n%02d.py" % i, error=False) for i in range(1, n + 1)]


# (claude: 3,000, 9,000 and 6,000 tokens, the median its run 3; fewer: 70, 70 and 500, the median
# its run 2, the tie gone by dollars: run 1's $0.01 comes before run 2's $0.05; even: 2 runs, the
# lower middle one)
RUNS = {
    "T9-claude-1": dict(modelUsage=dict(m=usage(100, 2000, 900)), total_cost_usd=1.5, _seconds=25.0, _calls=reads(5), _score="right", result="one"),
    "T9-claude-2": dict(modelUsage=dict(m=usage(1000, 7000, 1000)), total_cost_usd=3.0, _seconds=40.0, _calls=reads(9), _score="right", result="two"),
    "T9-claude-3": dict(modelUsage=dict(a=usage(1000, 3000, 1000), b=usage(500, 400, 100, out=99999)), total_cost_usd=1.99, _seconds=31.0,
                        _calls=reads(5), _score="right", result="## Five functions\n\n**calc/n02.py** `share_n02` divides\n|---|---|\nthe rest check"),
    "T9-fewer-1": dict(modelUsage=dict(m=usage(10, 50, 10)), total_cost_usd=0.01, _seconds=5.0, _calls=[], _score="right", result="f1"),
    "T9-fewer-2": dict(modelUsage=dict(m=usage(10, 40, 10)), _helpers=[dict(tokens=10, cost_usd=0.01)], total_cost_usd=0.04, _seconds=6.0,
                       _calls=[], _score="right", result="I read all 20 modules in order, without grep.\n**Two functions** divide by `parts`:\n- `share_n02` in calc/n02.py"),
    "T9-fewer-3": dict(modelUsage=dict(m=usage(100, 300, 100)), total_cost_usd=0.2, _seconds=9.0, _calls=[], _score="right", result="f3"),
    "T9-even-1": dict(modelUsage=dict(m=usage(20, 0, 0)), total_cost_usd=0.2, _seconds=2.0, _calls=[], _score="right", result="e1"),
    "T9-even-2": dict(modelUsage=dict(m=usage(10, 0, 0)), total_cost_usd=0.1, _seconds=2.0, _calls=[], _score="right", result="e2"),
    "T1-claude-1": dict(modelUsage=dict(m=usage(1, 1, 1)), total_cost_usd=0.1, _seconds=1.0, _calls=[], _score="right", result="other task"),
    # (a job with no rule, whose opening paragraph is the answer itself, as the recorded T3 runs')
    "T3-claude-1": dict(modelUsage=dict(m=usage(100, 900, 0)), total_cost_usd=0.5, _seconds=8.0, _calls=[], _score="right",
                        result="Out of 20,000 requests in logs/app.log, 1,592 returned a 5xx status.\n\n**By status:**\n- 500: 800"),
    "T3-fewer-1": dict(modelUsage=dict(m=usage(10, 90, 0)), total_cost_usd=0.05, _seconds=4.0, _calls=[], _score="right",
                       result="1,592 requests returned a 5xx status.\n- 500: 800"),
}


# (a second work folder with the same run names and other numbers. Alone: claude's median its run 3
# (2,000 tokens), fewer's its run 2. Pooled with RUNS, claude: 1,000 2,000 3,000 5,000 6,000 9,000,
# the median RUNS's run 1 (3,000), which is no folder's own median; fewer: 60, 70 at $0.01, 70 at
# $0.05 twice, 80, 500: the median one of the two T9-fewer-2, which tie in tokens and in dollars:
# the one whose folder's name comes first)
OTHER = {
    "T9-claude-1": dict(modelUsage=dict(m=usage(100, 800, 100)), total_cost_usd=0.9, _seconds=12.0, _calls=reads(2), _score="right", result="o1"),
    "T9-claude-2": dict(modelUsage=dict(m=usage(1000, 3000, 1000)), total_cost_usd=1.9, _seconds=28.0, _calls=reads(4), _score="right", result="o2"),
    "T9-claude-3": dict(modelUsage=dict(m=usage(500, 1000, 500)), total_cost_usd=1.2, _seconds=15.0, _calls=reads(3), _score="right", result="o3"),
    "T9-fewer-1": dict(modelUsage=dict(m=usage(10, 60, 10)), total_cost_usd=0.03, _seconds=5.5, _calls=[], _score="right", result="p1"),
    "T9-fewer-2": dict(RUNS["T9-fewer-2"], _seconds=4.0, result="p2"),
    "T9-fewer-3": dict(modelUsage=dict(m=usage(10, 40, 10)), total_cost_usd=0.09, _seconds=7.0, _calls=[], _score="right", result="p3"),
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


def named(parent, name, runs):
    """A made-up work folder called NAME under PARENT, holding RUNS."""
    d = os.path.join(parent, name)
    os.makedirs(os.path.join(d, "results"))
    for run, res in runs.items():
        with open(os.path.join(d, "results", run + ".json"), "w", encoding="utf-8") as f:
            json.dump(res, f)
    return d


def fast(work, *more):
    """race.py's last frame of WORK (one work folder, or a list of them), without its colours."""
    works = [work] if isinstance(work, str) else list(work)
    p = subprocess.run([sys.executable, SCRIPT] + works + ["--fast", "--size", "80x22"] + list(more), capture_output=True, text=True, encoding="utf-8")
    return p.returncode, ANSI.sub("", p.stdout), p.stderr


class RaceTest(unittest.TestCase):
    def setUp(self):
        self.work = folder()

    def test_median_run_by_tokens(self):
        r = race.Race(self.work)
        self.assertEqual((r.left.name, r.right.name), ("claude-3", "fewer-2"))
        self.assertEqual(race.median(race.runs(self.work, "T9", "even")).name, "even-2")

    def pair(self, first="one", second="two"):
        """Two made-up work folders under one new folder: RUNS called FIRST, OTHER called SECOND."""
        d = tempfile.mkdtemp(prefix="race-test-")
        self.addCleanup(shutil.rmtree, d, True)
        return named(d, first, RUNS), named(d, second, OTHER)

    def test_a_tie_in_tokens_goes_by_dollars_not_by_run_number(self):
        # (the before-and-after picture's rule too, bench.median_run: three runs of the same tokens
        # at $0.06, $0.01 and $0.05. By run number, as it was before the one rule, the median would
        # be run 2, the cheapest; by dollars it is run 3, the middle one)
        d = tempfile.mkdtemp(prefix="race-test-")
        self.addCleanup(shutil.rmtree, d, True)
        tie = dict((k, v) for k, v in RUNS.items() if "-fewer-" not in k)
        for n, usd in ((1, 0.06), (2, 0.01), (3, 0.05)):
            tie["T9-fewer-%d" % n] = dict(modelUsage=dict(m=usage(10, 50, 10)), total_cost_usd=usd, _seconds=float(n), _calls=[], _score="right", result="f%d" % n)
        r = race.Race(named(d, "tie", tie))
        self.assertEqual((r.right.folder, r.right.file, r.right.name, r.right.tokens, r.right.dollars, r.right.seconds), ("tie", "T9-fewer-3", "fewer-3", 70, 0.05, 3.0))
        # (race.median is bench.median_run over the runs' tokens, dollars, folder and file name)
        rs = race.runs(os.path.join(d, "tie"), "T9", "fewer")
        picked = race.bench.median_run([(x.tokens, x.dollars, x.folder, x.file) for x in rs])
        self.assertEqual(picked, (70, 0.05, "tie", "T9-fewer-3"))
        self.assertIs(race.median(rs), rs[2])

    def test_one_folder_is_that_folder_alone(self):
        one, two = self.pair()
        alone, listed = race.Race(one), race.Race([one])
        self.assertEqual((alone.left.name, alone.right.name), ("claude-3", "fewer-2"))
        self.assertEqual((alone.left.folder, alone.left.file, alone.right.folder, alone.right.file), ("one", "T9-claude-3", "one", "T9-fewer-2"))
        for v in (0.0, 3.7, alone.end):
            self.assertEqual(race.frame(alone, v, 80, 22), race.frame(listed, v, 80, 22))
        # (a folder beside it changes nothing: the frame of setUp's folder, which holds the same runs)
        code, out, err = fast(one)
        self.assertEqual(code, 0, err)
        self.assertEqual(out, fast(self.work)[1])
        self.assertEqual(out, fast([one])[1])
        other = race.Race(two)
        self.assertEqual((other.left.file, other.left.tokens, other.right.file, other.right.seconds), ("T9-claude-3", 2000, "T9-fewer-2", 4.0))

    def test_several_folders_are_pooled(self):
        one, two = self.pair()
        r = race.Race([one, two])
        # (claude: the third of the six by tokens is the first folder's run 1, no folder's own median)
        self.assertEqual((r.left.folder, r.left.file, r.left.tokens, r.left.seconds), ("one", "T9-claude-1", 3000, 25.0))
        self.assertAlmostEqual(r.left.dollars, 1.5)
        self.assertEqual(r.works, [one, two])
        # (the order the folders are given in changes nothing)
        b = race.Race([two, one])
        for v in (0.0, 3.7, r.end):
            self.assertEqual(race.frame(r, v, 80, 22), race.frame(b, v, 80, 22))
        code, out, err = fast([one, two])
        self.assertEqual(code, 0, err)
        for line in race.big("3,000") + race.big("70"):
            self.assertIn(line, out)
        # (25 s / 20 s: x1.3; 3,000 / 70 tokens)
        for said in ("25.0 s", "6.0 s", "5 tool calls", "x1.3 speed", "same answer", "42x fewer tokens"):
            self.assertIn(said, out)
        self.assertNotIn("$", out)
        self.assertNotIn("dollar", out)
        self.assertEqual(out, fast([two, one])[1])
        self.assertEqual(out.rstrip("\n"), "\n".join(race.frame(r, r.end, 80, 22, color=False)))
        self.assertNotEqual(out, fast(one)[1])
        self.assertNotEqual(out, fast(two)[1])

    def test_two_folders_runs_of_one_name_are_two_runs(self):
        one, two = self.pair()
        self.assertEqual([(x.folder, x.file) for w in (one, two) for x in race.runs(w, "T9", "fewer")],
                         [("one", "T9-fewer-1"), ("one", "T9-fewer-2"), ("one", "T9-fewer-3"), ("two", "T9-fewer-1"), ("two", "T9-fewer-2"), ("two", "T9-fewer-3")])
        # (both folders' T9-fewer-2 have 70 tokens and $0.05: the third and the fourth of the six,
        # told apart by their folder's name alone: "one" comes before "two")
        r = race.Race([one, two])
        self.assertEqual((r.right.folder, r.right.file, r.right.seconds, r.right.answer[:6]), ("one", "T9-fewer-2", 6.0, "I read"))
        # (the same runs in folders of other names: now OTHER's folder comes first, and its
        # T9-fewer-2 is the one; claude's median is still RUNS's run 1)
        z, a = self.pair("z", "a")
        r = race.Race([z, a])
        self.assertEqual((r.right.folder, r.right.file, r.right.seconds, r.right.answer), ("a", "T9-fewer-2", 4.0, "p2"))
        self.assertEqual((r.left.folder, r.left.file), ("z", "T9-claude-1"))

    def test_refuses_folders_it_cannot_tell_apart_or_replay(self):
        one, two = self.pair()
        # (one folder given twice, or two folders of one name: their runs could not be told apart)
        code, out, err = fast([one, one])
        self.assertEqual((code, out), (2, ""))
        self.assertIn("race.py: two work folders are named one", err)
        d = tempfile.mkdtemp(prefix="race-test-")
        self.addCleanup(shutil.rmtree, d, True)
        code, out, err = fast([one, named(d, "one", OTHER)])
        self.assertEqual((code, out), (2, ""))
        self.assertIn("race.py: two work folders are named one", err)
        # (every folder is held to what one folder is held to: its results, runs of both sides)
        code, out, err = fast([one, os.path.join(d, "nothing")])
        self.assertEqual((code, out), (2, ""))
        self.assertIn("race.py: no results folder in " + os.path.join(d, "nothing"), err)
        for fn in os.listdir(os.path.join(two, "results")):
            if "-fewer-" in fn:
                os.remove(os.path.join(two, "results", fn))
        code, out, err = fast([one, two])
        self.assertEqual((code, out), (2, ""))
        self.assertIn("race.py: no runs of T9 with fewer in " + two, err)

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
        self.assertEqual(race.Race(self.work).ratio(), "Claude Code + Fewer: 85x fewer tokens")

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
        for said in ("31.0 s", "6.0 s", "5 tool calls", "0 tool calls", "x1.6 speed", "same answer",
                     "85x fewer tokens", race.SMALL[:60], "Five functions", "calc/n02.py share_n02 divides",
                     "each file read whole", "Two functions divide by parts:", "- share_n02 in calc/n02.py"):
            self.assertIn(said, out)
        self.assertNotIn("**", out)
        # (the fewer side's opening sentence, which only says how the job was done, is not shown)
        self.assertNotIn("I read all", out)
        self.assertNotIn("grep", out)
        self.assertEqual(len(out.splitlines()), 22)

    def test_the_jobs_rule_under_its_name(self):
        r = race.Race(self.work)
        for v in (0.0, r.end / 2, r.end):
            self.assertEqual(race.frame(r, v, 80, 22, color=False)[1], " " * 14 + "each file read whole" + " " * 46)
        # (it fits the narrowest frame race.py draws, 60 columns)
        self.assertLessEqual(len("the same job: " + race.RULES["T9"]), 60)
        # (a task with no entry: no such line, its row blank as before)
        self.assertNotIn("T1", race.RULES)
        t1 = race.Race(self.work, task="T1", left="claude", right="claude")
        for v in (0.0, t1.end):
            self.assertEqual(race.frame(t1, v, 80, 22, color=False)[1], " " * 80)

    def test_answer_begins_at_its_first_finding(self):
        said = "I read all 20 modules in full, in order, without grep.\n\n## Functions that divide\n\n| Module | Function |\n|---|---|\n| `calc/n02.py` | `share_n02` |"
        self.assertEqual(race.answer_lines(said, 38, 8, True), ["Functions that divide", "| Module | Function |", "| calc/n02.py | share_n02 |"])
        said = "I read all 20 modules whole. Each one is a helper.\n**Functions that divide** (each returns `total / parts`):\n- `share_n02` in calc/n02.py"
        self.assertEqual(race.answer_lines(said, 80, 8, True), ["Functions that divide (each returns total / parts):", "- share_n02 in calc/n02.py"])
        for first in ("- `share_n02` in calc/n02.py", "* share_n02", "1. share_n02", "| n02 | share_n02 |"):
            self.assertEqual(race.answer_lines("I read them all.\n" + first, 80, 8, True)[0], first.replace("`", ""))

    def test_answer_with_no_heading_or_list_from_its_start(self):
        said = "I read all 20 modules in order. share_n02 divides by parts.\nThe other 19 check parts first."
        self.assertEqual(race.answer_lines(said, 80, 8, True), said.splitlines())
        # (an opening that leads into what follows, ending in ':', is kept; so is an answer that
        # begins with a heading; only one opening paragraph is ever left out)
        self.assertEqual(race.answer_lines("These divide without a check:\n- share_n02", 80, 8, True), ["These divide without a check:", "- share_n02"])
        self.assertEqual(race.answer_lines("## Five functions\nI read them all.\n- share_n02", 80, 8, True), ["Five functions", "I read them all.", "- share_n02"])
        self.assertEqual(race.answer_lines("One.\nTwo.\n- three", 80, 8, True), ["One.", "Two.", "- three"])
        self.assertEqual(race.answer_lines("only one line", 80, 8, True), ["only one line"])

    def test_an_opening_that_warns_is_never_left_out(self):
        # (two recorded runs of the long review open with 'One caveat: ...' before their list: a
        # run that says something stood between it and the files is seen saying so)
        rest = "\n**Functions that divide without a zero check:**\n- share_n02"
        for warns in ("I went through all 20 modules in order. One caveat: a layer in my tools changed what I saw.",
                      "I went through all 20 modules, but I didn't read each one whole.",
                      "I could not read n07 whole. The rest I read in order.",
                      "I can’t be sure of n13: it was cut."):
            self.assertEqual(race.answer_lines(warns + rest, 200, 8, True)[0], warns)
        # (an opening that only says how the job was done still goes, its words about grep too)
        for plain in ("I read all 20 modules in full, in order, and did not use grep.",
                      "I read all 20 modules whole. Each one is a helper that never divides."):
            self.assertEqual(race.answer_lines(plain + rest, 200, 8, True)[0], "Functions that divide without a zero check:")

    def test_a_job_without_a_rule_shows_its_answer_from_its_start(self):
        # (the review's finding: the opening is left out only for a job in RULES; on another job
        # it is often the answer itself, as the recorded T1, T3 and T6 runs' openings are)
        self.assertNotIn("T3", race.RULES)
        for said in ("163 tests ran: 161 passed, 1 failed and 1 errored.\n- test_total failed",
                     "Out of 20,000 requests in logs/app.log, 1,592 returned a 5xx status.\n\n**By status:**\n- 500: 800",
                     "I fixed calc/pricing.py; test_discount_rounding now passes.\n## The fix\n- round half up"):
            whole = [re.sub(r"^#+\s*", "", x).replace("**", "") for x in said.splitlines() if x]
            self.assertEqual(race.answer_lines(said, 80, 8), whole)
        code, out, err = fast(self.work, "--task", "T3")
        self.assertEqual(code, 0, err)
        for said in ("Out of 20,000 requests in", "logs/app.log, 1,592 returned a 5xx", "1,592 requests returned a 5xx status.",
                     "By status:", "- 500: 800"):
            self.assertIn(said, out)
        self.assertEqual(out.splitlines()[1], " " * 80)

    def test_middle_frames_as_before_but_the_new_line(self):
        r = race.Race(self.work)
        rules = race.RULES
        for v in (0.0, 3.7, r.end / 2, 9.69, r.end - 0.1):
            now = race.frame(r, v, 80, 22)
            try:
                # (T9 still in RULES, so its answers are left from their first finding as now:
                # only the rule's line is taken away)
                race.RULES = dict(T9="")
                before = race.frame(r, v, 80, 22)
            finally:
                race.RULES = rules
            self.assertEqual(before[1], " " * 80)
            self.assertNotEqual(now[1], before[1])
            self.assertEqual(now[:1] + now[2:], before[:1] + before[2:])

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

    def test_the_default_folders_draw(self):
        # (with no folder: the main page's work folders that are there, by name, their runs pooled)
        works = race.default()
        if not works:
            self.skipTest("no " + race.MAIN)
        self.assertEqual(works, sorted(works))
        for w in works:
            self.assertTrue(os.path.basename(w).startswith("main-") and os.path.isdir(os.path.join(w, "results")), w)
        p = subprocess.run([sys.executable, SCRIPT, "--fast", "--size", "80x22"], capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(ANSI.sub("", p.stdout), fast(works)[1])

    def test_no_folder_given_and_no_main_folder_there(self):
        saved = race.MAIN
        d = tempfile.mkdtemp(prefix="race-test-")
        self.addCleanup(shutil.rmtree, d, True)
        try:
            race.MAIN = os.path.join(glob.escape(d), "main-*")
            self.assertEqual(race.default(), [])
            err = io.StringIO()
            with self.assertRaises(SystemExit) as stop, contextlib.redirect_stderr(err):
                race.main(["--fast", "--size", "80x22"])
            self.assertEqual(stop.exception.code, 2)
            self.assertIn("race.py: no work folder given, and no bench/results/main-* here", err.getvalue())
            # (a folder of that name with no results in it is no work folder; one with results is)
            os.makedirs(os.path.join(d, "main-b"))
            named(d, "main-a", RUNS)
            self.assertEqual(race.default(), [os.path.join(d, "main-a")])
        finally:
            race.MAIN = saved


def raw(ffmpeg, path, vf, w, h):
    """The frames of PATH after the filters VF, each W x H pixels of RGB."""
    b = subprocess.run([ffmpeg, "-v", "error", "-i", path, "-vf", vf + ",format=rgb24", "-f", "rawvideo", "-"], capture_output=True, check=True).stdout
    n = w * h * 3
    return [b[i:i + n] for i in range(0, len(b), n)]


class RenderTest(unittest.TestCase):
    """bench/race/render.py: the race's video and GIF with the cast laid in a band above the
    recording, never on it."""

    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="race-render-test-")
        self.addCleanup(shutil.rmtree, self.d, True)
        with open(render.HERO) as f:
            self.hero = f.read()

    def render(self, *works):
        out = [os.path.join(self.d, "x.mp4"), os.path.join(self.d, "x.gif")]
        p = subprocess.run([sys.executable, RENDER] + list(works) + ["--mp4", out[0], "--gif", out[1]], capture_output=True, text=True)
        self.assertFalse([x for x in out + [render.runs_file(out[1])] if os.path.exists(x)], "it wrote before refusing")
        return p

    def refused(self, works):
        """What render.folders says when it refuses WORKS."""
        err = io.StringIO()
        with self.assertRaises(SystemExit) as stop, contextlib.redirect_stderr(err):
            render.folders(works)
        self.assertEqual(stop.exception.code, 2)
        return err.getvalue()

    def posix(self):
        # (the tape's shell is bash and render.py hands it no path a shell would read: on Windows
        # every whole path holds a ':' and a '\', so there no folder gets as far as a second one)
        if os.name == "nt":
            self.skipTest("on Windows render.py refuses every path: none is handed to the tape's bash")

    def test_every_folder_given_is_checked(self):
        self.posix()
        good = named(self.d, "good", RUNS)
        # (a second folder is held to what the first is: no character a shell would read, a space too)
        bad = os.path.join(self.d, "a b; rm -rf x")
        os.makedirs(os.path.join(bad, "results"))
        p = self.render(good, bad)
        self.assertEqual(p.returncode, 2)
        self.assertIn("render.py: the tape types the work folder into a shell", p.stderr)
        self.assertIn("rm -rf x", p.stderr)
        for name in ("a b", "a*", "a?", "$HOME", "`id`", "a;b", "a|b", "a&b", "a>b", "a'b", 'a"b', "a\\b", "a\nb", "~a", "a(b)", "a{b,c}", "a!b", "a#b", "[ab]"):
            said = self.refused([good, os.path.join(self.d, name)])
            self.assertIn("render.py: the tape types the work folder into a shell", said, name)
            self.assertIn(repr(os.path.join(self.d, name)), said)
        self.assertIn("render.py: no work folder given, and no bench/results/main-* here", self.refused([]))
        # (and to what race.py holds each folder to: its results, runs of both sides)
        p = self.render(good, os.path.join(self.d, "nothing"))
        self.assertEqual(p.returncode, 2)
        self.assertIn("race.py: no results folder in " + os.path.join(self.d, "nothing"), p.stderr)
        p = self.render(good, good)
        self.assertEqual(p.returncode, 2)
        self.assertIn("race.py: two work folders are named good", p.stderr)

    def test_the_tape_gets_the_checked_folders_one_word_each(self):
        self.posix()
        one, two = named(self.d, "one", RUNS), named(self.d, "two", OTHER)
        self.assertEqual(render.folders([one, two]), [one, two])
        self.assertEqual(render.results_env([one, two]), one + " " + two)
        self.assertEqual(render.results_env([one]), one)
        # (a path as it is typed, made whole: the tape's shell starts at the repository's root)
        here = os.getcwd()
        try:
            os.chdir(self.d)
            self.assertEqual(render.folders(["one", os.path.join(".", "two", "")]), [os.path.realpath(one), os.path.realpath(two)])
        finally:
            os.chdir(here)
        # (the tape's own line read by the tape's own shell, from the repository's root, with the
        # last frame at once: each folder reaches race.py as one argument, and nothing else does)
        bash = shutil.which("bash")
        if not bash:
            self.skipTest("no bash, the tape's shell")
        with open(render.TAPE, encoding="utf-8") as f:
            typed = re.search(r'^Type(?:@\w+)? "(.*)"$', f.read(), re.M).group(1)
        self.assertEqual(typed, "python3 bench/race/race.py $RACE_RESULTS")

        def shell(env):
            p = subprocess.run([bash, "-c", typed + " --fast --size 80x22"], cwd=render.ROOT, env=env, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(p.returncode, 0, p.stderr)
            return ANSI.sub("", p.stdout)
        self.assertEqual(shell(dict(os.environ, RACE_RESULTS=render.results_env([one, two]))), fast([one, two])[1])
        self.assertEqual(shell(dict(os.environ, RACE_RESULTS=render.results_env([two]))), fast(two)[1])
        # (not set: race.py's own default, the main page's folders)
        if race.default():
            env = dict(os.environ)
            env.pop("RACE_RESULTS", None)
            self.assertEqual(shell(env), fast(race.default())[1])

    def test_refuses_a_work_path_a_shell_would_read(self):
        work = os.path.join(self.d, "a b; rm -rf x")
        os.makedirs(os.path.join(work, "results"))
        p = self.render(work)
        self.assertEqual(p.returncode, 2)
        self.assertIn("render.py: the tape types the work folder into a shell", p.stderr)

    def test_refuses_what_race_py_cannot_replay(self):
        if os.name == "nt":
            # (a Windows temp folder's own path, C:\Users\RUNNER~1\..., holds \ : and ~, so render.py
            # refuses it as a path a shell would read before race.py is asked: the test above holds
            # that refusal there; the tape and VHS are for macOS and Linux)
            self.skipTest("render.py refuses every Windows temp path before race.py is asked")
        p = self.render(os.path.join(self.d, "nothing"))
        self.assertEqual(p.returncode, 2)
        self.assertIn("race.py: no results folder in", p.stderr)
        work = folder()
        self.addCleanup(shutil.rmtree, work, True)
        for fn in os.listdir(os.path.join(work, "results")):
            if "-fewer-" in fn:
                os.remove(os.path.join(work, "results", fn))
        p = self.render(work)
        self.assertEqual(p.returncode, 2)
        self.assertIn("race.py: no runs of T9 with fewer in", p.stderr)

    def test_parts_stand_in_the_band_only(self):
        places = render.layout(dict(claude=(204, 176), tag=(185, 52), fewer=(220, 176)), 1280)
        self.assertEqual(sorted(places), ["claude", "fewer", "tag"])
        for x, y, w, h in places.values():
            self.assertTrue(0 <= x and x + w <= 1280 and 0 <= y and y + h <= render.BAND)
        self.assertLess(places["claude"][0], 640 - 3)
        self.assertGreaterEqual(places["fewer"][0], 640)
        with self.assertRaises(SystemExit):
            render.layout(dict(claude=(204, render.BAND + 2), tag=(185, 52), fewer=(220, 176)), 1280)
        with self.assertRaises(SystemExit):
            render.fits(dict(a=(0, 0, 50, 50), b=(49, 49, 10, 10)), 1280, render.BAND)

    def test_the_name_tag_is_the_hero_s_as_it_stands(self):
        parts = render.parts(self.hero)
        tag = render.element(self.hero, "name-tag")
        self.assertEqual(parts["tag"][1], tag)
        self.assertEqual(self.hero.count(tag), 1)
        self.assertEqual(tag.count('<g id="anthropic-mark"'), 1)
        self.assertIn('fill="#D97757"/></g>', tag)
        self.assertTrue(tag.endswith("Claude Code</text>\n  </g>"))
        for name in ("claude", "fewer"):
            self.assertNotIn("anthropic-mark", parts[name][1])
            self.assertNotIn("#D97757", parts[name][1].upper())
        self.assertIn('<g id="terminal"', parts["claude"][1])
        self.assertIn('<g id="goldfish"', parts["claude"][1])
        self.assertIn('<g id="elephant"', parts["fewer"][1])
        self.assertIn("#D97757", render.band_colors(tag))

    def test_the_replay_stands_untouched_under_a_still_band(self):
        ffmpeg = shutil.which("ffmpeg")
        if not ffmpeg:
            self.skipTest("no ffmpeg")
        rec = os.path.join(self.d, "rec.mkv")
        subprocess.run([ffmpeg, "-v", "error", "-f", "lavfi", "-i", "testsrc2=size=320x180:rate=10:duration=1",
                        "-c:v", "ffv1", "-pix_fmt", "bgr0", rec], check=True)
        a, b = os.path.join(self.d, "a.png"), os.path.join(self.d, "b.png")
        render.strip_png(["#D97757"] * 64, a)
        render.strip_png(["#2DD4BF"] * 64, b)
        places = dict(a=(10, 10, 16, 4), b=(200, 20, 16, 4))
        out = os.path.join(self.d, "out.mkv")
        subprocess.run(render.composition(ffmpeg, rec, dict(a=a, b=b), places, 320, 180, 40, "format=gbrp", ["-c:v", "ffv1", out]), check=True)
        before = raw(ffmpeg, rec, "null", 320, 180)
        self.assertEqual(len(before), 10)
        self.assertEqual(raw(ffmpeg, out, "crop=320:180:0:40", 320, 180), before)
        band = raw(ffmpeg, out, "crop=320:40:0:0", 320, 40)
        self.assertEqual(len(set(band)), 1)
        i = (11 * 320 + 12) * 3
        self.assertEqual(band[0][i:i + 3], bytes([0xD9, 0x77, 0x57]))
        strip = os.path.join(self.d, "colors.png")
        rows = render.strip_png(render.band_colors("#0d1117 #D97757 #2DD4BF"), strip)
        gif = os.path.join(self.d, "out.gif")
        subprocess.run(render.composition(ffmpeg, rec, dict(a=a, b=b), places, 320, 180, 40, render.gif(3, rows), [gif], [strip]), check=True)
        frames = raw(ffmpeg, gif, "null", 800, 550)
        self.assertEqual(len(frames), 10)
        # (the band but its last rows: scaling to 800 px mixes into them the made-up recording's
        # first rows, which move; the real recording's first rows are the terminal's still margin)
        self.assertEqual(len(set(f[:800 * 90 * 3] for f in frames)), 1)
        i = (int(11.5 * 2.5) * 800 + int(18 * 2.5)) * 3
        self.assertEqual(frames[-1][i:i + 3], bytes([0xD9, 0x77, 0x57]))

    def test_the_tape_and_the_bench_readme_name_the_command(self):
        for path in (os.path.join(HERE, "race.tape"), os.path.join(render.ROOT, "bench", "race", "README.md")):
            with open(path) as f:
                text = f.read()
            self.assertIn("python3 bench/race/render.py bench/results/NAME --mp4 race.mp4", text, path)
            # (the command that makes README.md's GIF: no folder, the main page's; and several folders)
            self.assertIn("python3 bench/race/render.py --mp4 race.mp4", text, path)
            self.assertIn("python3 bench/race/render.py bench/results/NAME bench/results/OTHER --mp4 race.mp4", text, path)
            self.assertIn("bench/results/main-*", text, path)
            # (and the rule, said where the command is)
            self.assertIn("median_run", text, path)
            self.assertRegex(" ".join(text.replace("#", " ").split()), r"by tokens, then by (dollars|the next number), then by (their work )?folder(['’]s name)?, then by (their own|run) name", path)

    def pooled(self):
        """Two made-up work folders, main-a (RUNS) and main-b (OTHER). Pooled, Claude Code alone's median run
        is main-a's run 1, which is no folder's own median; with Fewer the two T9-fewer-2 tie in tokens and in
        dollars: main-a's, whose folder's name comes first."""
        parent = os.path.join(self.d, "works")
        return [named(parent, "main-a", RUNS), named(parent, "main-b", OTHER)]

    def test_the_file_beside_a_gif_tells_the_gif_and_its_two_runs(self):
        # (what render.py writes beside a GIF: the GIF's own bytes, counted and hashed, so that the file tells of
        # this recording and of no other, and the two runs the replay shows, each named as the before-and-after
        # picture names its runs: its work folder's name and its own; with the run's numbers as race.py shows them)
        works = self.pooled()
        gif = os.path.join(self.d, "made-up.gif")
        with open(gif, "wb") as f:
            f.write(b"GIF89a, made up")
        self.assertEqual(render.runs_file(gif), gif + ".json")
        r = race.Race(works)
        told = render.recorded(r, gif)
        self.assertEqual(sorted(told), ["gif", "runs", "task"])
        self.assertEqual(told["gif"], dict(bytes=15, sha256=hashlib.sha256(b"GIF89a, made up").hexdigest()))
        self.assertEqual(told["task"], "T9")
        self.assertEqual(told["runs"], [
            dict(setup="claude", folder="main-a", run="T9-claude-1", tokens=3000, dollars=1.5, seconds=25.0, tool_calls=5, right=True),
            dict(setup="fewer", folder="main-a", run="T9-fewer-2", tokens=70, dollars=r.right.dollars, seconds=6.0, tool_calls=0, right=True)])
        self.assertAlmostEqual(told["runs"][1]["dollars"], 0.05)
        # (one folder alone: that folder's own two median runs; a run that was not checked right is told so)
        alone = render.recorded(race.Race(works[1]), gif)
        self.assertEqual([(x["folder"], x["run"]) for x in alone["runs"]], [("main-b", "T9-claude-3"), ("main-b", "T9-fewer-2")])
        wrong = folder(wrong="T9-fewer-2")
        self.addCleanup(shutil.rmtree, wrong, True)
        self.assertEqual([x["right"] for x in render.recorded(race.Race(wrong), gif)["runs"]], [True, False])
        # (another GIF, were it one byte more: another file)
        with open(gif, "ab") as f:
            f.write(b"!")
        self.assertNotEqual(render.recorded(r, gif)["gif"], told["gif"])
        self.assertEqual(render.recorded(r, gif)["runs"], told["runs"])
        # (and all of it is plain JSON)
        self.assertEqual(json.loads(json.dumps(told)), told)

    def test_render_writes_the_file_after_the_gif_and_none_with_no_runs(self):
        # (render.py's own main with its tools made up: no VHS, no Chrome and no ffmpeg runs here. The made-up
        # ffmpeg writes a few bytes as the GIF; the file beside it tells of those bytes and of the two runs race.py
        # takes of the folders the tape got)
        self.posix()
        works = self.pooled()
        ran, env = [], dict()

        def run(argv, what, **kw):
            ran.append(what)
            env.update(kw.get("env") or dict())
            if what == "ffprobe":
                return "%d,%d\n" % render.tape_size()
            if what.startswith("ffmpeg"):
                self.assertFalse(os.path.exists(render.runs_file(argv[-1])), "the file was written before its GIF")
                with open(argv[-1], "wb") as f:
                    f.write(("made up: " + what).encode())
            return ""

        def main(*more):
            out = io.StringIO()
            with contextlib.ExitStack() as st:
                st.enter_context(mock.patch.object(render, "tool", lambda *a, **k: "made-up"))
                st.enter_context(mock.patch.object(render, "draw", lambda chrome, tmp, svg: dict((n, (os.path.join(tmp, n + ".png"), 10, 10)) for n, _, _, _ in render.PARTS)))
                st.enter_context(mock.patch.object(render, "run", run))
                st.enter_context(contextlib.redirect_stdout(out))
                code = render.main(works + list(more))
            return code, out.getvalue()

        mp4, gif = os.path.join(self.d, "y.mp4"), os.path.join(self.d, "y.gif")
        code, said = main("--mp4", mp4, "--gif", gif)
        self.assertEqual(code, 0)
        self.assertEqual(ran, ["vhs", "ffprobe", "ffmpeg (the mp4)", "ffmpeg (the GIF)"])
        self.assertEqual(env["RACE_RESULTS"], " ".join(works))
        with open(gif, "rb") as f:
            self.assertEqual(f.read(), b"made up: ffmpeg (the GIF)")
        with open(gif + ".json", encoding="utf-8", newline="") as f:
            text = f.read()
        told = json.loads(text)
        self.assertEqual(told, render.recorded(race.Race(works), gif))
        self.assertEqual(told["gif"], dict(bytes=25, sha256=hashlib.sha256(b"made up: ffmpeg (the GIF)").hexdigest()))
        self.assertEqual([(x["folder"], x["run"]) for x in told["runs"]], [("main-a", "T9-claude-1"), ("main-a", "T9-fewer-2")])
        self.assertTrue(text.endswith("}\n") and "\r" not in text, repr(text[-20:]))
        self.assertIn("%s: main-a/T9-claude-1 and main-a/T9-fewer-2\n" % (gif + ".json"), said)
        # (--no-runs: the video and the GIF as ever, and no file beside the GIF)
        mp4, gif = os.path.join(self.d, "z.mp4"), os.path.join(self.d, "z.gif")
        code, said = main("--mp4", mp4, "--gif", gif, "--no-runs")
        self.assertEqual(code, 0)
        self.assertTrue(os.path.isfile(mp4) and os.path.isfile(gif))
        self.assertFalse(os.path.exists(gif + ".json"))
        self.assertNotIn(".json", said)

    def test_readme_s_gif_is_the_recording_of_the_runs_race_py_takes_today(self):
        # (README.md says its before-and-after picture shows the same two runs as the GIF at its top. The picture is
        # drawn again whenever the results change (pictures.py --check says so), but the GIF is a recording: no test
        # reads two runs out of its pixels, so render.py writes them beside it (assets/race.gif.json, with the GIF's
        # own SHA-256). Held here: the GIF is the recording that file tells of, and its two runs are the ones race.py
        # takes of the main page's folders today, to the number. bench/pictures_test.py holds those to the
        # picture's. So results that move the median run fail here until the race is recorded again.)
        gif = os.path.join(render.ROOT, "assets", "race.gif")
        again = ": record it again (python3 bench/race/render.py --mp4 race.mp4)"
        self.assertEqual(render.runs_file(gif), os.path.join(render.ROOT, "assets", "race.gif.json"))
        with open(render.runs_file(gif), encoding="utf-8") as f:
            told = json.load(f)
        with open(gif, "rb") as f:
            data = f.read()
        self.assertEqual(told["gif"], dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest()),
                         "assets/race.gif is not the recording that assets/race.gif.json tells of" + again)
        works = race.default()
        self.assertTrue(works, "no %s here: nothing to hold assets/race.gif to" % race.MAIN)
        now = render.recorded(race.Race(works), gif)
        self.assertEqual(told["runs"], now["runs"], "assets/race.gif replays other runs than race.py takes of bench/results/main-* today" + again)
        self.assertEqual(told, now)
        # (and it is said where the command is)
        with open(os.path.join(render.ROOT, "bench", "race", "README.md"), encoding="utf-8") as f:
            text = " ".join(f.read().split())
        for word in ("`assets/race.gif.json`", "`--no-runs`"):
            self.assertIn(word, text, "bench/race/README.md")


if __name__ == "__main__":
    unittest.main()
