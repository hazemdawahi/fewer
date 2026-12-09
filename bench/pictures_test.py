#!/usr/bin/env python3
"""Tests of bench/pictures.py on a made-up results folder: two rounds, two tasks (T1, T9), the setups
claude and fewer, a tool with no runs (rtk), one wrong answer and one round that ended in an error.
Run: python3 bench/pictures_test.py (search/tests/pictures_py.rs runs it with the rest)."""
import contextlib, io, json, os, shutil, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pictures  # noqa: E402

REPO = os.path.dirname(HERE)


def record(tokens, dollars, seconds, text, calls=None):
    # (input 10, the rest split between cache writes and reads; the output is not in the tokens)
    return dict(modelUsage={"claude-opus-5-5": dict(inputTokens=10, cacheCreationInputTokens=(tokens - 10) // 3, cacheReadInputTokens=tokens - 10 - (tokens - 10) // 3, outputTokens=77)},
                total_cost_usd=dollars, _seconds=seconds, result=text, _calls=calls, _helpers=[])


# round a, round b: (task, setup) -> (tokens, dollars, seconds, text)
ROUNDS = dict(
    a={("T1", "claude"): (500, 0.5, 10, "alpha here"), ("T1", "fewer"): (250, 0.25, 5, "alpha"), ("T9", "claude"): (1000, 3.0, 40, "beta\nline two\nline three"), ("T9", "fewer"): (100, 0.1, 6, "beta")},
    b={("T1", "claude"): (500, 0.5, 12, "alpha too"), ("T1", "fewer"): (250, 0.25, 5, "nothing right"), ("T9", "claude"): (2000, 3.2, 44, "beta again"), ("T9", "fewer"): (400, 0.1, 7, "beta")})

README = """<h3>up to <!--n:t9-tokens-->0%<!--/n--> fewer, <!--n:t9-sessions-->0<!--/n--> sessions</h3>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-tasks-dark.svg">
  <img src="assets/bench-tasks-light.svg" alt="old" width="880">
</picture>
Each round: <!--n:rounds-tokens-->0%<!--/n--> and <!--n:dollars-less-->0%<!--/n--> and <!--n:t6-tokens-->keep me<!--/n-->.
"""


def make(root, rounds=ROUNDS, extra=None):
    res = os.path.join(root, "results")
    for name, runs in rounds.items():
        d = os.path.join(res, name)
        os.makedirs(os.path.join(d, "results"))
        json.dump(dict(claude_code="9.9.9", model="claude-opus-5-5", clean=True, system="Linux"), open(os.path.join(d, "setup.json"), "w"))
        json.dump(dict(T1=[["alpha"]], T9=[["beta"]]), open(os.path.join(d, "facts.json"), "w"))
        for (t, s), (tok, usd, sec, text) in runs.items():
            json.dump(record(tok, usd, sec, text, [] if s == "fewer" else [dict(tool="Read", input="x", error=False, read=False)] * 3), open(os.path.join(d, "results", "%s-%s-1.json" % (t, s)), "w"))
    work = os.path.join(root, "tree")
    os.makedirs(os.path.join(work, "assets"))
    for f in ("logo-light.svg", "logo-dark.svg"):
        shutil.copy(os.path.join(REPO, "assets", f), os.path.join(work, "assets", f))
    open(os.path.join(work, "README.md"), "w").write(README)
    return res, work


def run(res, work, *flags):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = pictures.main(["--results", res, "--root", work] + list(flags))
    return code, out.getvalue()


class Pictures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.saved = pictures.PICTURES
        two = ("T1", "T9")
        both = ("claude", "fewer")
        pictures.PICTURES = [
            dict(file="bench-tasks", title="Each task, before and after", draw="tasks", models=(pictures.OPUS,), tasks=two, setups=both),
            dict(file="bench-models", title="fewer tokens, on every Claude model", draw="models", models=(pictures.OPUS,), tasks=two, setups=both),
            dict(file="bench-tools", title="Other tools", draw="tools", models=(pictures.OPUS,), tasks=two, setups=("claude", "fewer", "rtk")),
            dict(file="bench-fable", title="Dollars", draw="fable", models=(pictures.FABLE, pictures.OPUS), tasks=two, setups=both),
            dict(file="bench-workday", title="A long workday", draw=None, models=(pictures.OPUS,), tasks=("L3",), setups=both),
            dict(file="headline", title="Fewer in numbers", draw="headline", models=(pictures.OPUS,), tasks=two, setups=both),
            dict(file="before-after", title="One job, before and after", draw="before_after", models=(pictures.OPUS,), tasks=("T9",), setups=both),
        ]
        self.res, self.work = make(self.tmp)

    def tearDown(self):
        pictures.PICTURES = self.saved
        shutil.rmtree(self.tmp)

    def read(self, rel):
        return pictures.slurp(os.path.join(self.work, rel))

    def test_the_numbers_and_the_rounding(self):
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0, said)
        readme = self.read("README.md")
        # T9 pooled medians: 1,500 alone and 250 with Fewer: 83%; dollars $3.10 and $0.10: 31 times, rounded down to a multiple of 5
        self.assertIn("<!--n:t9-tokens-->83%<!--/n-->", readme)
        self.assertIn("<!--n:t9-sessions-->30<!--/n-->", readme)
        # each round's own total: 1,500 -> 350 (77%) and 2,500 -> 650 (74%); pooled dollars: 3.60 -> 0.35
        self.assertIn("<!--n:rounds-tokens-->74–77%<!--/n-->", readme)
        self.assertIn("<!--n:dollars-less-->90%<!--/n-->", readme)
        # a number the results do not give (no T6 here) is left as it is
        self.assertIn("<!--n:t6-tokens-->keep me<!--/n-->", readme)
        # the alt text of a picture drawn here is the picture's own words
        self.assertIn('alt="Each task, Claude Code alone then with Fewer: ', readme)
        tasks = self.read("assets/bench-tasks-light.svg")
        self.assertIn(">2K<", tasks)
        self.assertIn(">250<", tasks)
        self.assertIn("Right answers: 4 of 4 alone, 3 of 4 with Fewer.", tasks)
        self.assertIn("Claude Opus 5.5", tasks)
        self.assertEqual(pictures.rng([87.3, 87.46, 93.1, 87.06]), "87–93%")
        self.assertEqual(pictures.rng([88.1, 88.4]), "88.1–88.4%")
        self.assertEqual(pictures.rng([88.0, 88.0]), "88%")
        self.assertEqual((pictures.kilo(1530392), pictures.kilo(208591), pictures.kilo(999999)), ("1.5M", "209K", "1.0M"))

    def test_pictures_not_in_the_results(self):
        code, said = run(self.res, self.work)
        self.assertIn("bench-tools: not in the results: not drawn", said)
        self.assertIn("bench-fable: not in the results: not drawn", said)
        self.assertIn("bench-workday: not in the results: not drawn", said)
        self.assertFalse(os.path.exists(os.path.join(self.work, "assets", "bench-tools-light.svg")))
        # a picture already there is kept as it is
        open(os.path.join(self.work, "assets", "bench-workday-light.svg"), "w").write("by hand")
        code, said = run(self.res, self.work)
        self.assertIn("bench-workday: not in the results: kept", said)
        self.assertEqual(self.read("assets/bench-workday-light.svg"), "by hand")

    def test_check_and_a_second_run(self):
        code, said = run(self.res, self.work, "--check")
        self.assertEqual(code, 1)
        self.assertIn("differs from the results: README.md", said)
        self.assertIn("differs from the results: assets/headline-light.svg", said)
        self.assertEqual(self.read("README.md"), README)
        run(self.res, self.work)
        files = sorted(os.listdir(os.path.join(self.work, "assets")))
        before = dict((f, self.read(f if f == "README.md" else "assets/" + f)) for f in files + ["README.md"])
        stamps = dict((f, os.stat(os.path.join(self.work, "assets", f)).st_mtime_ns) for f in files)
        code, said = run(self.res, self.work, "--check")
        self.assertEqual(code, 0, said)
        code, said = run(self.res, self.work)
        self.assertIn("rewritten: nothing", said)
        self.assertEqual(before, dict((f, self.read(f if f == "README.md" else "assets/" + f)) for f in files + ["README.md"]))
        self.assertEqual(stamps, dict((f, os.stat(os.path.join(self.work, "assets", f)).st_mtime_ns) for f in files))
        # a number that is not what the results give, and a picture that is gone, are each named
        text = self.read("README.md").replace("83%", "84%")
        with open(os.path.join(self.work, "README.md"), "w") as fh:
            fh.write(text)
        os.remove(os.path.join(self.work, "assets", "headline-dark.svg"))
        code, said = run(self.res, self.work, "--check")
        self.assertEqual(code, 1)
        self.assertIn("differs from the results: README.md", said)
        self.assertIn("differs from the results: assets/headline-dark.svg", said)
        self.assertNotIn("assets/headline-light.svg", said)

    def test_before_after_and_the_headline(self):
        run(self.res, self.work)
        ba = self.read("assets/before-after-light.svg")
        # the median run by tokens of T9 alone: 1,000 and 2,000 are equally near 1,500: the first by name, round a
        self.assertIn("1,000", ba)
        self.assertIn("a/T9-claude-1", ba)
        self.assertIn("Same answer under both (both right).", ba)
        self.assertIn("Tool calls", ba)
        self.assertIn(">3: Read 3<", ba)
        head = self.read("assets/headline-dark.svg")
        self.assertIn("83%", head)
        self.assertIn("Claude Code 9.9.9", head)
        self.assertIn("measured on GitHub", head)
        self.assertIn("7 of 8", head)
        # a wrong answer on either side: no "same answer"
        d = os.path.join(self.res, "a", "results", "T9-fewer-1.json")
        r = json.load(open(d))
        r["result"] = "gamma"
        json.dump(r, open(d, "w"))
        r = json.load(open(os.path.join(self.res, "b", "results", "T9-fewer-1.json")))
        r["result"] = "gamma"
        json.dump(r, open(os.path.join(self.res, "b", "results", "T9-fewer-1.json"), "w"))
        run(self.res, self.work)
        self.assertIn("Not both answers were right", self.read("assets/before-after-light.svg"))

    def test_a_round_that_ended_in_an_error_is_never_drawn(self):
        bad = dict(ROUNDS["b"])
        r = os.path.join(self.res, "b", "results", "T9-fewer-1.json")
        res = json.load(open(r))
        res["is_error"] = True
        json.dump(res, open(r, "w"))
        code, said = run(self.res, self.work)
        self.assertIn("left out, never drawn", said)
        self.assertIn("(1 round,", said)
        self.assertIn("<!--n:rounds-tokens-->77%<!--/n-->", self.read("README.md"))


if __name__ == "__main__":
    unittest.main()
