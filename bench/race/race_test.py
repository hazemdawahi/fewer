#!/usr/bin/env python3
"""Tests of bench/race/race.py on a made-up results folder: the median run by tokens, the sums
(bench.tokens and bench.cost), the ratios rounded down, --fast showing both totals, "same answer"
only when both runs were checked right, the same frames for the same input, and a tape
(bench/race/race.tape) that runs nothing but race.py."""

import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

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
        with open(os.path.join(d, "results", name + ".json"), "w") as f:
            json.dump(res, f)
    return d


def fast(work, *more):
    p = subprocess.run([sys.executable, SCRIPT, work, "--fast", "--size", "80x22"] + list(more), capture_output=True, text=True)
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

    def test_tape_runs_nothing_but_race(self):
        with open(os.path.join(HERE, "race.tape")) as f:
            typed = [x.strip() for x in f if x.strip().startswith("Type")]
        self.assertTrue(typed)
        for x in typed:
            self.assertRegex(x, r'^Type(@\w+)? "python3 bench/race/race\.py [^;&|`]*"$')

    def test_the_default_folder_draws(self):
        if not os.path.isdir(race.DEFAULT):
            self.skipTest("no " + race.DEFAULT)
        p = subprocess.run([sys.executable, SCRIPT, "--fast", "--size", "80x22"], capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stderr)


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

    def render(self, work):
        out = [os.path.join(self.d, "x.mp4"), os.path.join(self.d, "x.gif")]
        p = subprocess.run([sys.executable, RENDER, work, "--mp4", out[0], "--gif", out[1]], capture_output=True, text=True)
        self.assertFalse([x for x in out if os.path.exists(x)], "it wrote before refusing")
        return p

    def test_refuses_a_work_path_a_shell_would_read(self):
        work = os.path.join(self.d, "a b; rm -rf x")
        os.makedirs(os.path.join(work, "results"))
        p = self.render(work)
        self.assertEqual(p.returncode, 2)
        self.assertIn("render.py: the tape types the work folder into a shell", p.stderr)

    def test_refuses_what_race_py_cannot_replay(self):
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
        for path in (os.path.join(HERE, "race.tape"), os.path.join(render.ROOT, "bench", "README.md")):
            with open(path) as f:
                self.assertIn("python3 bench/race/render.py bench/results/NAME --mp4 race.mp4", f.read(), path)


if __name__ == "__main__":
    unittest.main()
