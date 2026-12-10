#!/usr/bin/env python3
"""Tests of bench/pictures.py on made-up results folders: two rounds, two tasks (T1, T9), the setups
claude and fewer, a tool with no runs (rtk), one wrong answer and one round that ended in an error;
then, each in its own test: a folder without facts.json, rounds of several Fewer commits, the tools'
batch, a folder of --sdk runs, a folder that ran only part of the main page's tasks, the long review's
"up to", the models, the tools' marks, the helper jobs and the controls, and the Fable picture.
Then the one rule that picks the real run shown of a row (bench.median_run): its own tests, the
before-and-after picture's two runs by it, and, on the committed results, that this picture and the race
(bench/race/race.py) show the same two runs, as README.md says under the picture.
Run: python3 bench/pictures_test.py (search/tests/pictures_py.rs runs it with the rest)."""
import contextlib, io, itertools, json, os, re, shutil, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pictures  # noqa: E402
sys.path.insert(0, os.path.join(HERE, "race"))
import race  # noqa: E402  (the race: held to the before-and-after picture's two runs below)

REPO = os.path.dirname(HERE)


def record(tokens, dollars, seconds, text, calls=None, score=None):
    # (input 10, the rest split between cache writes and reads; the output is not in the tokens)
    r = dict(modelUsage={"claude-opus-5-5": dict(inputTokens=10, cacheCreationInputTokens=(tokens - 10) // 3, cacheReadInputTokens=tokens - 10 - (tokens - 10) // 3, outputTokens=77)},
             total_cost_usd=dollars, _seconds=seconds, result=text, _calls=calls, _helpers=[])
    if score is not None:
        r["_score"] = score
    return r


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


def folder(res, name, runs, facts=True, **setup):
    """One made-up work folder: runs = (task, setup) -> (tokens, dollars, seconds, text[, _score]), or a
    list of those (runs 1, 2, ...); setup: setup.json's own fields over the made-up ones."""
    d = os.path.join(res, name)
    os.makedirs(os.path.join(d, "results"))
    json.dump(dict(dict(claude_code="9.9.9", model="claude-opus-5-5", clean=True, system="Linux"), **setup), open(os.path.join(d, "setup.json"), "w", encoding="utf-8", newline="\n"))
    if facts:
        json.dump(dict(T1=[["alpha"]], T9=[["beta"]]), open(os.path.join(d, "facts.json"), "w", encoding="utf-8", newline="\n"))
    for (t, s), v in runs.items():
        for i, x in enumerate(v if isinstance(v, list) else [v]):
            calls = [] if s == "fewer" else [dict(tool="Read", input="x", error=False, read=False)] * 3
            json.dump(record(x[0], x[1], x[2], x[3], calls, x[4] if len(x) > 4 else None), open(os.path.join(d, "results", "%s-%s-%d.json" % (t, s, i + 1)), "w", encoding="utf-8", newline="\n"))
    return d


def make(root, rounds=ROUNDS):
    res = os.path.join(root, "results")
    for name, runs in rounds.items():
        folder(res, name, runs)
    work = os.path.join(root, "tree")
    os.makedirs(os.path.join(work, "assets"))
    for f in ("logo-light.svg", "logo-dark.svg"):
        shutil.copy(os.path.join(REPO, "assets", f), os.path.join(work, "assets", f))
    open(os.path.join(work, "README.md"), "w", encoding="utf-8", newline="\n").write(README)
    return res, work


def run(res, work, *flags):
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = pictures.main(["--results", res, "--root", work] + list(flags))
    return code, out.getvalue()


def scale(runs, k_tokens, k_dollars=1.0):
    return dict((key, (int(v[0] * k_tokens), v[1] * k_dollars) + tuple(v[2:])) for key, v in runs.items())


class Pictures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.saved = pictures.PICTURES
        two = ("T1", "T9")
        both = ("claude", "fewer")
        pictures.PICTURES = [
            dict(file="bench-tasks", title="Each task, before and after", draw="tasks", models=(pictures.OPUS,), tasks=two, setups=both),
            dict(file="bench-models", title="fewer tokens, on every Claude model", draw="models", models=(pictures.OPUS, pictures.SONNET, pictures.FABLE), tasks=two, setups=both,
                 systems=("Linux",)),
            dict(file="bench-tools", title="Other tools", draw="tools", models=(pictures.OPUS,), tasks=two, batch="tools", setups=("claude", "fewer", "rtk")),
            dict(file="bench-agents", title="Long jobs with helpers", draw="tasks", models=(pictures.OPUS,), tasks=("A2", "M1"), more=("W1",), each=True,
                 setups=("claude", "fewer-plugin"), labels=dict(A2="One helper reads", M1="Four helpers review", W1="A long chat")),
            dict(file="bench-fable", title="Dollars", draw="fable", models=(pictures.FABLE, pictures.OPUS), tasks=two, setups=both, systems=("Linux",)),
            dict(file="bench-workday", title="A long workday", draw=None, models=(pictures.OPUS,), tasks=("L3",), setups=both),
            dict(file="headline", title="Fewer in numbers", draw="headline", models=(pictures.OPUS,), tasks=two, setups=both),
            dict(file="before-after", title="One job, before and after", draw="before_after", models=(pictures.OPUS,), tasks=("T9",), need=two, setups=both),
        ]
        self.res, self.work = make(self.tmp)

    def tearDown(self):
        pictures.PICTURES = self.saved
        shutil.rmtree(self.tmp)

    def read(self, rel):
        return pictures.slurp(os.path.join(self.work, rel))

    def readme(self, text):
        with open(os.path.join(self.work, "README.md"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write(text)

    def test_the_numbers_and_the_rounding(self):
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0, said)
        readme = self.read("README.md")
        # T9, each round's own: 1,000 -> 100 (90%) and 2,000 -> 400 (80%): up to the lowest, 80%;
        # dollars $3.00 over $0.10 and $3.20 over $0.10: the lowest, 30, rounded down to a multiple of 5
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", readme)
        self.assertIn("<!--n:t9-sessions-->30<!--/n-->", readme)
        # each round's own total: 1,500 -> 350 (77%) and 2,500 -> 650 (74%); dollars 3.50 -> 0.35 (90%) and 3.70 -> 0.35 (90.5%)
        self.assertIn("<!--n:rounds-tokens-->74–77%<!--/n-->", readme)
        self.assertIn("<!--n:dollars-less-->90–91%<!--/n-->", readme)
        # a number the results do not give (no T6 here) is left as it is
        self.assertIn("<!--n:t6-tokens-->keep me<!--/n-->", readme)
        # the alt text of a picture drawn here is the picture's own words
        self.assertIn('alt="Each task, Claude Code alone then with Fewer (each round\'s saving): ', readme)
        tasks = self.read("assets/bench-tasks-light.svg")
        self.assertIn(">2K<", tasks)
        self.assertIn(">250<", tasks)
        # each task's saving: its rounds' range (T9: 90% and 80%)
        self.assertIn(">80–90%<", tasks)
        self.assertIn("Right answers: 4 of 4 alone, 3 of 4 with Fewer.", tasks)
        self.assertIn("each task run twice (2 rounds)", tasks)
        self.assertIn("Claude Opus 5.5", tasks)
        self.assertEqual(pictures.rng([87.3, 87.46, 93.1, 87.06]), "87–93%")
        self.assertEqual(pictures.rng([88.1, 88.4]), "88.1–88.4%")
        self.assertEqual(pictures.rng([88.0, 88.0]), "88%")
        self.assertEqual((pictures.kilo(1530392), pictures.kilo(208591), pictures.kilo(999999)), ("1.5M", "209K", "1.0M"))

    def test_pictures_not_in_the_results(self):
        code, said = run(self.res, self.work)
        self.assertIn("bench-tools: not in the results: not drawn", said)
        self.assertIn("bench-fable: not in the results: not drawn", said)
        self.assertIn("bench-agents: not in the results: not drawn", said)
        self.assertIn("bench-workday: not in the results: not drawn", said)
        self.assertIn("controls a1: not in the results", said)
        self.assertFalse(os.path.exists(os.path.join(self.work, "assets", "bench-tools-light.svg")))
        # a picture already there is kept as it is
        open(os.path.join(self.work, "assets", "bench-workday-light.svg"), "w", encoding="utf-8", newline="\n").write("by hand")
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
        self.readme(self.read("README.md").replace("-->80%<", "-->84%<"))
        os.remove(os.path.join(self.work, "assets", "headline-dark.svg"))
        code, said = run(self.res, self.work, "--check")
        self.assertEqual(code, 1)
        self.assertIn("differs from the results: README.md", said)
        self.assertIn("differs from the results: assets/headline-dark.svg", said)
        self.assertNotIn("assets/headline-light.svg", said)

    def test_before_after_and_the_headline(self):
        run(self.res, self.work)
        ba = self.read("assets/before-after-light.svg")
        # the median run by tokens of T9 alone: of the two, 1,000 and 2,000, the lower middle one: round a's
        self.assertIn("1,000", ba)
        self.assertIn("a/T9-claude-1", ba)
        self.assertIn("Same answer under both (both right).", ba)
        self.assertIn("Tool calls", ba)
        self.assertIn(">3: Read 3<", ba)
        head = self.read("assets/headline-dark.svg")
        self.assertIn(">80%<", head)
        self.assertIn(">74–77%<", head)
        self.assertIn("Claude Code 9.9.9", head)
        self.assertIn("measured on GitHub", head)
        self.assertIn("7 of 8", head)
        # a wrong answer on either side: no "same answer"
        for name in ("a", "b"):
            p = os.path.join(self.res, name, "results", "T9-fewer-1.json")
            r = json.load(open(p, encoding="utf-8"))
            r["result"] = "gamma"
            json.dump(r, open(p, "w", encoding="utf-8", newline="\n"))
        run(self.res, self.work)
        self.assertIn("Not both answers were right", self.read("assets/before-after-light.svg"))

    def test_a_run_of_100_seconds_or_more_reads_the_same_in_the_picture_and_in_the_race(self):
        # (p) the before-and-after picture writes a run's seconds as the benchmark does (bench.secs), which the race's
        # counters do too: one decimal under 100 s, none from 100 s up. Before, the picture wrote one decimal at any
        # size, so the same run read "123.4 s" in the picture and "123 s" in the race.
        def rounds_of(claude, fewer):
            r = dict((k, v) for k, v in ROUNDS["a"].items() if k[0] == "T1")
            r[("T9", "claude")], r[("T9", "fewer")] = claude, fewer
            return r
        rounds = dict(a=rounds_of((1000, 3.0, 1234.56, "beta"), (100, 0.1, 123.44, "beta")), b=rounds_of((2000, 3.2, 99.94, "beta"), (400, 0.1, 9.96, "beta")))
        res, work = make(os.path.join(self.tmp, "slow"), rounds)
        with open(os.path.join(work, "README.md"), "a", encoding="utf-8", newline="\n") as fh:
            fh.write('<img src="assets/before-after-light.svg" alt="old" width="880">\n')
        files, said = pictures.build(res, work)
        alt = re.search(r'<img src="assets/before-after-light\.svg" alt="([^"]*)"', files[os.path.join(work, "README.md")]).group(1)
        r = race.Race([os.path.join(res, name) for name in ("a", "b")])
        last = "\n".join(race.frame(r, r.end, 160, 40, color=False))
        for head, x, want, never in (("Claude Code alone", r.left, "1,235 s", "1234.6 s"), ("With Fewer", r.right, "123 s", "123.4 s")):
            self.assertEqual((x.folder, pictures.bench.secs(x.seconds)), ("a", want))
            usd = pictures.bench.usd(x.dollars)
            # (the race's line under its counter; the picture's alt text in README.md; the picture's Seconds row and
            # its description)
            self.assertIn("%s  ·  %d tool call" % (want, len(x.calls)), last)
            self.assertIn("%s: %s tokens, %s, %s, %d tool calls" % (head, "{:,}".format(x.tokens), usd, want, len(x.calls)), alt)
            self.assertNotIn(never, alt)
            for th in ("light", "dark"):
                ba = files[os.path.join(work, "assets", "before-after-%s.svg" % th)]
                self.assertIn(">%s/%s<" % (x.folder, x.file), ba)
                self.assertIn(">%s<" % want, ba)
                self.assertIn("%s, %s" % (usd, want), ba)
                self.assertNotIn(never, ba)
        # (under 100 s bench.secs writes what the picture wrote before it, to the letter: no drawn picture moves)
        for s in (0.04, 5.1, 9.96, 24.1, 99.94):
            self.assertEqual(pictures.bench.secs(s), "%.1f s" % s)
        self.assertEqual(pictures.bench.secs(None), "-")

    def test_the_before_and_after_runs_are_the_one_rules(self):
        # (o) the picture's two runs by the one rule (bench.median_run, the race's too), where tokens tie and dollars
        # differ. With Fewer: 100 tokens in all six runs, at $0.01, $0.012, $0.05, $0.059, $0.06 and $0.061: the
        # lower middle one is round a's run 3 ($0.05), not the first by name (round a's run 1, $0.01: the run drawn
        # before this rule). Alone: 1,000, three of 2,000 and two of 3,000 tokens; two of the 2,000 cost $3.10: round
        # a's run 3, then round b's run 1, which is the third of the six (before this rule: round a's run 2)
        def rounds_of(claude, fewer):
            r = dict((k, v) for k, v in ROUNDS["a"].items() if k[0] == "T1")
            r[("T9", "claude")], r[("T9", "fewer")] = claude, fewer
            return r
        rounds = dict(
            a=rounds_of([(1000, 3.0, 40, "beta"), (2000, 3.2, 41, "beta"), (2000, 3.1, 42, "beta")], [(100, 0.01, 5, "beta"), (100, 0.06, 6, "beta"), (100, 0.05, 7, "beta")]),
            b=rounds_of([(2000, 3.1, 43, "beta"), (3000, 3.5, 44, "beta"), (3000, 3.6, 45, "beta")], [(100, 0.012, 5.5, "beta"), (100, 0.061, 6.5, "beta"), (100, 0.059, 7.5, "beta")]))
        res, work = make(os.path.join(self.tmp, "ties"), rounds)
        code, said = run(res, work)
        self.assertIn("before-after: drawn from Opus 5.5 (2 rounds, 12 runs: a, b;", said)
        for th in ("light", "dark"):
            ba = pictures.slurp(os.path.join(work, "assets", "before-after-%s.svg" % th))
            self.assertIn(">b/T9-claude-1<", ba)
            self.assertIn(">a/T9-fewer-3<", ba)
            self.assertIn("One real run of each: the median run by tokens, then by dollars, out of 6 alone and 6 with Fewer.", ba)
            self.assertIn("Claude Code alone: 2,000 tokens, $3.10, 43.0 s; With Fewer: 100 tokens, $0.050, 7.0 s", ba)
        rounds, notes = pictures.scan(res)
        g = pictures.Group(pictures.OPUS, rounds, [])
        for setup, want in (("claude", ("b", "T9-claude-1", 2000, 3.1, 43)), ("fewer", ("a", "T9-fewer-3", 100, 0.05, 7))):
            (rname, name, rec, right), n = pictures.median_record(g, "T9", setup)
            self.assertEqual((rname, name, pictures.bench.tokens(rec), pictures.bench.cost(rec), rec["_seconds"]), want)
            self.assertEqual((right, n), (True, 6))
        # the race, given the same two folders, replays the same two runs (in whatever order they are given)
        for works in (("a", "b"), ("b", "a")):
            r = race.Race([os.path.join(res, w) for w in works])
            self.assertEqual((r.left.folder, r.left.file, r.left.tokens, r.left.dollars, r.left.seconds), ("b", "T9-claude-1", 2000, 3.1, 43))
            self.assertEqual((r.right.folder, r.right.file, r.right.tokens, r.right.dollars, r.right.seconds), ("a", "T9-fewer-3", 100, 0.05, 7))

    def test_a_round_that_ended_in_an_error_is_never_drawn(self):
        r = os.path.join(self.res, "b", "results", "T9-fewer-1.json")
        res = json.load(open(r, encoding="utf-8"))
        res["is_error"] = True
        res["result"] = "You've hit your limit"
        json.dump(res, open(r, "w", encoding="utf-8", newline="\n"))
        code, said = run(self.res, self.work)
        self.assertIn("b: left out, never drawn (Claude Opus 5.5, Claude Code 9.9.9): its run T9-fewer-1 ended in an error: You've hit your limit", said)
        self.assertIn("(1 round,", said)
        self.assertIn("<!--n:rounds-tokens-->77%<!--/n-->", self.read("README.md"))

    def test_a_folder_without_facts_takes_each_runs_own_score(self):
        # (a) GitHub's artifact: no facts.json; bench.py's _score says right or not (here against the text's check)
        d = os.path.join(self.res, "b")
        os.remove(os.path.join(d, "facts.json"))
        for fn in os.listdir(os.path.join(d, "results")):
            p = os.path.join(d, "results", fn)
            r = json.load(open(p, encoding="utf-8"))
            r["_score"] = "2 of 3 facts" if fn == "T9-claude-1.json" else "right"
            json.dump(r, open(p, "w", encoding="utf-8", newline="\n"))
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0, said)
        self.assertIn("Right answers: 3 of 4 alone, 4 of 4 with Fewer.", self.read("assets/bench-tasks-light.svg"))
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)

    def test_one_group_whatever_the_fewer_commit(self):
        # (b) the rounds of one model and Claude Code version are one group; the commits are said, the version drawn
        for name, commit in (("a", "aaaaaaa111"), ("b", "bbbbbbb222")):
            p = os.path.join(self.res, name, "setup.json")
            s = json.load(open(p, encoding="utf-8"))
            s.update(fewer="fewer 1.3.0", commit=commit, tree_clean=True)
            json.dump(s, open(p, "w", encoding="utf-8", newline="\n"))
        folder(self.res, "c", ROUNDS["a"], claude_code="9.9.8")
        code, said = run(self.res, self.work)
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b; Fewer 1.3.0 at aaaaaaa, bbbbbbb)", said)
        self.assertIn("c: Claude Opus 5.5, Claude Code 9.9.8: not added to the runs of Claude Code 9.9.9", said)
        self.assertIn("Fewer 1.3.0", self.read("assets/headline-light.svg"))
        self.assertIn("Claude Opus 5.5, Fewer 1.3.0: each task", self.read("assets/bench-tasks-light.svg"))
        # a folder made before bench.py named it names none: said, and the version is not drawn
        p = os.path.join(self.res, "b", "setup.json")
        s = json.load(open(p, encoding="utf-8"))
        for k in ("fewer", "commit", "tree_clean"):
            s.pop(k)
        json.dump(s, open(p, "w", encoding="utf-8", newline="\n"))
        code, said = run(self.res, self.work)
        self.assertIn("Fewer 1.3.0 at aaaaaaa; b names none)", said)
        self.assertNotIn("Fewer 1.3.0", self.read("assets/headline-light.svg"))

    def test_the_tools_batch_feeds_only_the_tools_picture(self):
        # (c) its claude and fewer runs are never pooled into the main page's numbers; (h) each round its own mark
        tools = dict(scale(ROUNDS["a"], 10))
        tools[("T1", "rtk")], tools[("T9", "rtk")] = (6000, 5.0, 10, "nope"), (9000, 30.0, 40, "beta")
        folder(self.res, "t1", tools)
        tools2 = dict(tools)
        tools2[("T1", "rtk")] = (4000, 5.0, 10, "alpha")
        folder(self.res, "t2", tools2)
        code, said = run(self.res, self.work)
        readme = self.read("README.md")
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", readme)
        self.assertIn("<!--n:rounds-tokens-->74–77%<!--/n-->", readme)
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)
        self.assertIn("bench-tools: drawn from Opus 5.5 (2 rounds, 12 runs: t1, t2;", said)
        tools_svg = self.read("assets/bench-tools-light.svg")
        # rtk: 15,000 then 13,000 against 15,000 alone: 0% and 13% fewer, two marks; 1 of 2 right, then 2 of 2
        self.assertIn("RTK 1.3.0: 0% fewer, 13% fewer", tools_svg)
        self.assertIn(">1 of 2, then 2 of 2 right<", tools_svg)
        self.assertIn(">2 of 2 right each round<", tools_svg)
        self.assertIn("The same 2 jobs, each run once a round: every dot is one round", tools_svg)

    def test_sdk_folders_are_in_no_picture(self):
        # (d) setup.json sdk: true: counted, said, never drawn
        folder(self.res, "s", scale(ROUNDS["a"], 0.1), sdk=True)
        code, said = run(self.res, self.work)
        self.assertIn("sdk: 1 folder, in no picture (s:", said)
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", self.read("README.md"))
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)

    def test_folders_run_with_the_projects_rules_are_in_no_picture(self):
        # setup.json claude_md: true (bench.py's runs with the project's CLAUDE.md loaded): counted,
        # said, never pooled into the main page's numbers (the release review's finding)
        folder(self.res, "r", scale(ROUNDS["a"], 0.1), claude_md=True)
        code, said = run(self.res, self.work)
        self.assertIn("rules: 1 folder, in no picture (r:", said)
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", self.read("README.md"))
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)

    def test_the_main_page_takes_the_folders_with_all_its_tasks(self):
        # (e) a folder that ran T9 alone is not in the main page's numbers, nor in its long review
        folder(self.res, "c", dict(((k, v) for k, v in ROUNDS["a"].items() if k[0] == "T9")))
        code, said = run(self.res, self.work)
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", self.read("README.md"))
        self.assertIn("before-after: drawn from Opus 5.5 (2 rounds, 4 runs: a, b;", said)
        self.assertIn("out of 2 alone and 2 with Fewer", self.read("assets/before-after-light.svg"))

    def test_up_to_is_the_lowest_round(self):
        # (f) the long review: each round's own percent and dollars ratio; the lowest, rounded down (97.4 -> 97; 31.3 -> 30)
        shutil.rmtree(self.res)
        for name, (tok, usd) in (("r1", (15, 3.29)), ("r2", (26, 3.13)), ("r3", (15, 3.76)), ("r4", (15, 19.4))):
            folder(self.res, name, {("T1", "claude"): (500, 0.5, 10, "alpha"), ("T1", "fewer"): (250, 0.25, 5, "alpha"),
                                    ("T9", "claude"): (1000, usd, 40, "beta"), ("T9", "fewer"): (tok, 0.1, 6, "beta")})
        code, said = run(self.res, self.work)
        readme = self.read("README.md")
        self.assertIn("<!--n:t9-tokens-->97%<!--/n-->", readme)
        self.assertIn("<!--n:t9-sessions-->30<!--/n-->", readme)

    def test_the_models_and_fable(self):
        # (g) each model's rounds as a range, one round said; Opus from its Linux rounds only; (j) Fable's dollars against Opus alone
        folder(self.res, "s1", scale(ROUNDS["a"], 1.0, 0.5), model="claude-sonnet-5-5")
        folder(self.res, "s2", scale(ROUNDS["b"], 1.0, 0.5), model="claude-sonnet-5-5")
        fable = {("T1", "claude"): (500, 5.0, 10, "alpha"), ("T1", "fewer"): (100, 0.5, 5, "alpha"), ("T9", "claude"): (1000, 10.0, 40, "beta"), ("T9", "fewer"): (100, 1.0, 6, "beta")}
        folder(self.res, "f1", fable, model="claude-fable-5-2")
        folder(self.res, "w1", scale(ROUNDS["a"], 3.0), system="Windows")
        self.readme(README + "Sonnet <!--n:sonnet-tokens-->x<!--/n-->, Fable <!--n:fable-tokens-->x<!--/n--> in <!--n:fable-rounds-->x<!--/n-->, "
                             "<!--n:sonnet-right-->x<!--/n-->, <!--n:haiku-tokens-->not run<!--/n-->.\n")
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0, said)
        self.assertIn("bench-models: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)
        self.assertIn("bench-models: Fable 5.2 has one round only", said)
        models = self.read("assets/bench-models-light.svg")
        self.assertIn(">1 run a task, one round<", models)
        self.assertIn(">1 run a task, two rounds<", models)
        self.assertIn("Every answer right but: Opus 5.5 with Fewer, 3 of 4; Sonnet 5.5 with Fewer, 3 of 4.", models)
        readme = self.read("README.md")
        self.assertIn("Sonnet <!--n:sonnet-tokens-->74–77%<!--/n-->, Fable <!--n:fable-tokens-->87%<!--/n--> in <!--n:fable-rounds-->one round<!--/n-->", readme)
        self.assertIn("<!--n:sonnet-right-->3 of 4<!--/n-->", readme)
        self.assertIn("<!--n:haiku-tokens-->not run<!--/n-->", readme)
        # Fable with Fewer $1.50 against Opus alone $3.50 and $3.70 (the Linux rounds): 57% and 59% less
        fab = self.read("assets/bench-fable-light.svg")
        self.assertIn("Fable 5.2 with Fewer, one round: 57–59% less than Opus 5.5 alone ($1.50 against $3.50 and $3.70).", fab)
        self.assertIn("Fable 5.2: one round, 1 run a task; Opus 5.5: two rounds, 1 run a task", fab)

    def test_the_helper_jobs_and_the_controls(self):
        # (i) a job's rows from every round that ran it, W1 drawn once its folders are in; the controls' numbers
        helpers = {("A2", "claude"): (900000, 3.0, 60, "", "right"), ("A2", "fewer-plugin"): (90000, 0.3, 30, "", "right"),
                   ("M1", "claude"): (500000, 2.0, 50, "", "right"), ("M1", "fewer-plugin"): (100000, 0.5, 20, "", "right")}
        folder(self.res, "h1", helpers, facts=False, fewer="fewer 1.3.0", commit="ccccccc333")
        folder(self.res, "h2", scale(helpers, 1.1), facts=False, fewer="fewer 1.3.0", commit="ccccccc333")
        self.readme(README + "A1: <!--n:a1-plugin-->x<!--/n--> against <!--n:a1-handoff100-->x<!--/n-->, <!--n:a1-right-->x<!--/n-->.\n"
                             '<img src="assets/bench-agents-light.svg" alt="old" width="880">\n')
        code, said = run(self.res, self.work)
        self.assertIn("bench-agents: drawn from Opus 5.5 (2 rounds, 8 runs: h1, h2; Fewer 1.3.0 at ccccccc)", said)
        agents = self.read("assets/bench-agents-light.svg")
        self.assertIn(">One helper reads<", agents)
        # (too long for one line: the right answers on a line of their own)
        self.assertIn(">Claude Opus 5.5, Fewer 1.3.0: each job run twice (2 rounds), alone and with Fewer's plugin.<", agents)
        self.assertIn(">Every answer was right both ways.<", agents)
        self.assertIn(">with Fewer's plugin<", agents)
        self.assertNotIn("A long chat", agents)
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", self.read("README.md"))
        self.assertIn("<!--n:a1-plugin-->x<!--/n-->", self.read("README.md"))
        folder(self.res, "w1", {("W1", "claude"): (2000000, 6.0, 90, "", "right"), ("W1", "fewer-plugin"): (400000, 1.0, 60, "", "3 of 4 facts")}, facts=False)
        for n, k in (("c1", 1.0), ("c2", 1.2)):
            folder(self.res, n, {("A1", "fewer-plugin"): (300000 * k, 1.0, 60, "", "right"), ("A1", "fewer-handoff100"): (400000 * k, 1.0, 60, "", "right")}, facts=False)
        code, said = run(self.res, self.work)
        agents = self.read("assets/bench-agents-light.svg")
        self.assertIn(">A long chat<", agents)
        # (W1: one folder; A2 and M1: two)
        self.assertIn("each job run 1 to 2 times, alone and with Fewer's plugin.<", agents)
        self.assertIn(">Right answers: 5 of 5 alone, 4 of 5 with Fewer's plugin.<", agents)
        # the alt text: the title once, then the right answers
        self.assertIn('alt="Long jobs with helpers, Claude Code alone then with Fewer\'s plugin (each round\'s saving): a long chat 2,000,000 then 400,000 (80% fewer)', self.read("README.md"))
        self.assertIn("Right answers: 5 of 5 alone, 4 of 5 with Fewer's plugin.\" width", self.read("README.md"))
        self.assertIn("A1: <!--n:a1-plugin-->300K and 360K<!--/n--> against <!--n:a1-handoff100-->400K and 480K<!--/n-->, <!--n:a1-right-->every answer right<!--/n-->.", self.read("README.md"))
        self.assertIn("controls a1: from Opus 5.5 (two rounds, 4 runs: c1, c2;", said)

    def test_control_folders_feed_only_the_controls(self):
        # (k) folders with no claude runs: kind control, the controls' marks only, in no Group of a picture nor the website's
        for n, k, w in (("k1", 1.0, "right"), ("k2", 1.2, "wrong")):
            folder(self.res, n, {("A1", "fewer-plugin"): [(300000 * k, 1.0, 60, "", "right")] * 3,
                                 ("A1", "fewer-handoff100"): [(400000 * k, 1.0, 60, "", "right")] * 2 + [(400000 * k, 1.0, 60, "", w)]}, facts=False)
        for n, tok, usd in (("x1", 1030000, 2.62), ("x2", 1040000, 2.66)):
            folder(self.res, n, {("A2", "fewer-plugin"): (1000000, 2.0, 60, "", "right"), ("A2", "fewer-window"): (tok, usd, 60, "", "right")}, facts=False)
        folder(self.res, "y1", {("M1C", "fewer-plugin"): (50000, 0.2, 30, "", "right"), ("M1C", "fewer-nosplit"): (75000, 0.2, 30, "", "right")}, facts=False)
        self.readme(README + "A1: <!--n:a1-plugin-->x<!--/n--> against <!--n:a1-handoff100-->x<!--/n-->; <!--n:a1-right-->x<!--/n-->. Window: <!--n:window-tokens-->x<!--/n-->, "
                             "<!--n:window-dollars-->x<!--/n-->; together: <!--n:together-plugin-->x<!--/n--> against <!--n:together-nosplit-->x<!--/n-->, <!--n:together-right-->x<!--/n-->.\n")
        code, said = run(self.res, self.work)
        readme = self.read("README.md")
        self.assertIn("A1: <!--n:a1-plugin-->300K and 360K<!--/n--> against <!--n:a1-handoff100-->400K and 480K<!--/n-->; <!--n:a1-right-->6 of 6 answers right against 5 of 6<!--/n-->.", readme)
        self.assertIn("Window: <!--n:window-tokens-->3% and 4% more<!--/n-->, <!--n:window-dollars-->31% and 33% more<!--/n-->; together: "
                      "<!--n:together-plugin-->50K<!--/n--> against <!--n:together-nosplit-->75K<!--/n-->, <!--n:together-right-->every answer right<!--/n-->.", readme)
        self.assertIn("controls a1: from Opus 5.5 (two rounds, 12 runs: k1, k2; Fewer not named in setup.json): the medians, each round: fewer-plugin 300K and 360K, "
                      "fewer-handoff100 400K and 480K; fewer-handoff100 against fewer-plugin, each round: 33% and 33% more in tokens, the same in dollars; "
                      "right: fewer-plugin 6 of 6, fewer-handoff100 5 of 6", said)
        self.assertIn("controls window: from Opus 5.5 (two rounds, 4 runs: x1, x2;", said)
        self.assertIn("controls together: from Opus 5.5 (one round, 2 runs: y1;", said)
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)
        self.assertIn("<!--n:t9-tokens-->80%<!--/n-->", readme)
        rounds, notes = pictures.scan(self.res)
        self.assertEqual(sorted(r.name for r in rounds if r.kind == "control"), ["k1", "k2", "x1", "x2", "y1"])
        self.assertEqual([r.name for r in pictures.Group(pictures.OPUS, rounds, []).rounds], ["a", "b"])

    def test_the_scbench_numbers_from_the_summaries_beside_the_results(self):
        # (n) results-scb beside the results (bench/scb/count.py's summaries): README's n:scb-* numbers only
        marks = "".join("<!--n:%s-->x<!--/n-->\n" % k for k in ("scb-5-tokens", "scb-5-dollars", "scb-8-tokens", "scb-8-dollars", "scb-tests"))
        self.readme(README + marks)
        code, said = run(self.res, self.work)
        self.assertIn(marks, self.read("README.md"))
        self.assertIn("scb: not in the results", said)
        scb = os.path.join(self.tmp, "results-scb")
        os.makedirs(scb)

        def summary(name, alone, fewer):
            side = lambda xs: dict(tokens=[x[0] for x in xs], usd=[x[1] for x in xs], passed=[x[2] for x in xs], total=[100] * len(xs))
            json.dump(dict(run=name, checkpoints=len(alone), alone=side(alone), fewer=side(fewer)), open(os.path.join(scb, "scbench-%s.json" % name), "w"))
        summary("2", [(1000, 1.0, 100)] * 5, [(640, 1.03, 100)] * 5)
        eight = [(350, 0.78, 90)] * 2 + [(350, 0.78, 100)] * 3 + [(600, 0.78, 100)] * 2 + [(730, 0.78, 100)]
        summary("1", [(1000, 1.0, 90)] * 8, eight)
        code, said = run(self.res, self.work)
        text = self.read("README.md")
        self.assertIn("<!--n:scb-5-tokens-->36% and 65%<!--/n-->", text)
        self.assertIn("<!--n:scb-5-dollars-->3% more and 22% less<!--/n-->", text)
        self.assertIn("<!--n:scb-8-tokens-->54%<!--/n-->", text)
        self.assertIn("<!--n:scb-8-dollars-->22%<!--/n-->", text)
        self.assertIn("<!--n:scb-tests-->Fewer's program passed as many tests or more at all 13 checkpoints (more at 6 of them)<!--/n-->", text)
        self.assertIn("scb: from bench/scb/count.py's summaries (run 2, 5 checkpoints; run 1, 8 checkpoints)", said)
        # more dollars said as more; a checkpoint with fewer tests said as plainly
        summary("1", [(1000, 1.0, 90)] * 8, [(350, 3.34, 80)] + eight[1:])
        code, said = run(self.res, self.work)
        text = self.read("README.md")
        self.assertIn("<!--n:scb-8-dollars-->10% more<!--/n-->", text)
        self.assertIn("<!--n:scb-tests-->Fewer's program passed more tests at 6 checkpoints, as many at 6 and fewer at 1<!--/n-->", text)
        self.assertEqual(run(self.res, self.work, "--check")[0], 0)

    def test_the_vs_code_way_table(self):
        # (l) the sdk folders: README's n:vscode table only, each row from the folders of its name; never in a picture
        w1 = lambda tok, usd, s: {("W1", "claude"): (2000000, 2.0, 90, "", "right"), ("W1", s): (tok, usd, 60, "", "right")}
        folder(self.res, "w1-vscode-busy-fresh-linux-1", w1(700000, 1.9, "fewer-busy-fresh"), facts=False, sdk=True)
        folder(self.res, "w1-vscode-busy-fresh-linux-2", w1(720000, 1.8, "fewer-busy-fresh"), facts=False, sdk=True)
        folder(self.res, "w1-vscode-before-linux-1", w1(1160000, 1.9, "fewer-plugin"), facts=False, sdk=True)
        folder(self.res, "web-vscode-linux-1", {("T22", "claude"): [(100000, 0.1, 9, "", "right")] * 3, ("T22", "fewer-plugin"): [(81000, 0.05, 9, "", "right")] * 3,
                                                ("T21", "claude"): [(300000, 0.13, 9, "", "right")] * 3,
                                                ("T21", "fewer-plugin"): [(260000, 0.09, 9, "", "right")] * 2 + [(260000, 0.09, 9, "", "wrong")]}, facts=False, sdk=True)
        self.readme(README + "<!--n:vscode-->x<!--/n-->\n")
        code, said = run(self.res, self.work)
        name = pictures.bench.NAMES
        rows = ["| " + name["W1"] + ", Fewer 1.3 before its new default | 42% | 5% | 1 (one round) | 1 of 1 alone, 1 of 1 with Fewer |",
                "| " + name["T22"] + " | 19% | 50% | 3 (one round) | 3 of 3 alone, 3 of 3 with Fewer |",
                "| " + name["T21"] + " | 13% | 31% | 3 (one round) | 3 of 3 alone, 2 of 3 with Fewer |"]
        head = ("<!--n:vscode-->\n\n| Job, the VS Code way | Fewer tokens, each round | Less in dollars, each round | Runs a round | Answers right |\n|---|---|---|---|---|\n")
        busy = "| " + name["W1"] + ", with the fresh chat while work runs (`busy = fresh`) | 65% and 64% | 5% and 10% | 1 (two rounds) | 2 of 2 alone, 2 of 2 with Fewer |"
        self.assertIn(head + "\n".join([busy] + rows) + "\n\n<!--/n-->", self.read("README.md"))
        self.assertIn("sdk: 4 folders, in no picture (", said)
        self.assertIn("headline: drawn from Opus 5.5 (2 rounds, 8 runs: a, b;", said)
        self.assertIn("vscode: the table from Opus 5.5, Claude Code 9.9.9 (W1 with fewer-busy-fresh: w1-vscode-busy-fresh-linux-1, w1-vscode-busy-fresh-linux-2;", said)
        # the W1 folders of the final tree, once they are in: their row, and the busy = fresh row gone
        folder(self.res, "w1-vscode-linux-1", w1(600000, 1.5, "fewer-plugin"), facts=False, sdk=True)
        code, said = run(self.res, self.work)
        first = "| " + name["W1"] + " | 70% | 25% | 1 (one round) | 1 of 1 alone, 1 of 1 with Fewer |"
        self.assertIn(head + "\n".join([first] + rows) + "\n\n<!--/n-->", self.read("README.md"))
        self.assertNotIn("busy = fresh", self.read("README.md"))

    def test_a_job_from_folders_of_its_own(self):
        # (m) M2 measured again in folders of its own, the helpers' folders holding none: each job from its own
        # rounds, the output says which; the website's helper jobs still measured, from each job's rounds
        pictures.PICTURES = [dict(e, tasks=("A2", "M1", "M2")) if e["file"] == "bench-agents" else e for e in pictures.PICTURES]
        helpers = {("A2", "claude"): (900000, 3.0, 60, "", "right"), ("A2", "fewer-plugin"): (90000, 0.3, 30, "", "right"),
                   ("M1", "claude"): (500000, 2.0, 50, "", "right"), ("M1", "fewer-plugin"): (100000, 0.5, 20, "", "right")}
        folder(self.res, "helpers-1", helpers, facts=False)
        folder(self.res, "helpers-2", scale(helpers, 1.1), facts=False)
        m2 = {("M2", "claude"): (800000, 4.0, 70, "", "right"), ("M2", "fewer-plugin"): (600000, 2.0, 50, "", "right")}
        folder(self.res, "m2-1", m2, facts=False)
        folder(self.res, "m2-2", scale(m2, 1.2), facts=False)
        code, said = run(self.res, self.work)
        self.assertIn("bench-agents: drawn from Opus 5.5 (4 rounds, 12 runs: helpers-1, helpers-2, m2-1, m2-2; Fewer not named in setup.json); "
                      "each job from its own folders: A2, M1: helpers-1, helpers-2; M2: m2-1, m2-2", said)
        self.assertIn("each job run twice (2 rounds), alone and with Fewer's plugin.", self.read("assets/bench-agents-light.svg"))
        import importlib.util
        spec = importlib.util.spec_from_file_location("site_build", os.path.join(REPO, "site", "build.py"))
        site = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(site)
        rounds, notes = pictures.scan(self.res)
        k = site.kind_row(pictures.Group(pictures.OPUS, rounds, []), "helpers", "Helper jobs", "the helper jobs", ("A2", "M1", "M2"), "fewer-plugin")
        self.assertTrue(k["measured"])
        self.assertEqual((k["rounds"], k["runs_each"], k["runs"]), (["helpers-1", "helpers-2", "m2-1", "m2-2"], 2, 12))


# (the main README's sentence that names the model, as a made-up page has it, and the piece a key's page gets)
SENTENCE = "Each job ran in Claude Code <!--n:claude-code-version-->0<!--/n--> with <!--n:model-name-->X<!--/n-->. We checked each answer.\n"
KEY_PIECE = "<!--n:login--> The runs were logged in with an API key, so the dollars are at the API's list prices.<!--/n-->"


class Logins(unittest.TestCase):
    """The login a round was made with, by name (setup.json's login): an API key's rounds and the plan's are
    priced apart (a key's cache writes at the five-minute price, the plan's at the one-hour price), so no
    picture and no number is made from both. (Pictures' own setUp: rounds a and b, which name no login.)"""
    setUp, tearDown, read, readme = Pictures.setUp, Pictures.tearDown, Pictures.read, Pictures.readme

    def test_a_keys_round_and_the_plans_are_never_in_one_picture(self):
        # a folder that names no login is the plan's token, as one that names "token" or "own" is: pooled as ever
        folder(self.res, "c", ROUNDS["a"], login="token")
        folder(self.res, "d", ROUNDS["b"], login="own")
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0)
        self.assertNotIn("refused", said)
        self.assertNotIn("API key", said)
        self.assertIn("bench-tasks: drawn from Opus 5.5 (4 rounds, 16 runs: a, b, c, d; Fewer not named in setup.json)\n", said)
        drawn, readme = self.read("assets/bench-tasks-light.svg"), self.read("README.md")
        # a round made with an API key beside them: refused, nothing rewritten, exit 1 (with --check too)
        folder(self.res, "k", scale(ROUNDS["a"], 0.5), login="key")
        for flags, end in (((), "rewritten"), (("--check",), "checked")):
            code, said = run(self.res, self.work, *flags)
            self.assertEqual(code, 1)
            self.assertIn("refused: bench-tasks: not drawn again: its rounds were made with different logins, an API key (k) and the plan's (a, b, c, d): "
                          "a key's cache writes are priced at the five-minute price and the plan's main chat's at the one-hour price, so the two are never in one picture or number", said)
            self.assertIn("refused: headline: not drawn again", said)
            self.assertNotIn("bench-tasks: drawn from", said)
            self.assertNotIn("green:", said)
            self.assertTrue(said.endswith("refused (an API key's rounds are never in one picture or number with the plan's, and a part of another login than the page says so in its own words): nothing is %s\n" % end), said[-200:])
            self.assertEqual((self.read("assets/bench-tasks-light.svg"), self.read("README.md")), (drawn, readme))
        # the website's numbers come from the same rounds: refused as well
        import importlib.util
        spec = importlib.util.spec_from_file_location("site_build", os.path.join(REPO, "site", "build.py"))
        site = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(site)
        with self.assertRaises(SystemExit) as stop:
            site.build_data(self.res, self.work)
        self.assertIn("refused: the rounds of Opus 5.5 were made with different logins, an API key (k) and the plan's (a, b, c, d)", str(stop.exception))

    def test_a_keys_rounds_alone_are_drawn_and_said(self):
        # (changed on purpose, lane KL3: no --key any more. Rounds all of one login are drawn whichever it
        # is, and README.md says a key's in one marked piece, in the sentence that names the model)
        res = os.path.join(self.tmp, "key-results")
        for n in ("a", "b"):
            folder(res, n, ROUNDS[n], login="key")
        self.readme(README + SENTENCE)
        code, said = run(res, self.work)
        self.assertEqual(code, 0)
        self.assertNotIn("refused", said)
        self.assertIn("bench-tasks: drawn from Opus 5.5 (2 rounds, 8 runs: a, b; Fewer not named in setup.json); made with an API key: "
                      "the dollars are at the key's prices (cache writes at the five-minute price), not the plan's\n", said)
        written = self.read("README.md")
        self.assertIn("in Claude Code <!--n:claude-code-version-->9.9.9<!--/n--> with <!--n:model-name-->Opus 5.5<!--/n-->." + KEY_PIECE + " We checked each answer.\n", written)
        # --check holds the piece: green as written, and not once its words are another's
        self.assertEqual(run(res, self.work, "--check")[0], 0)
        self.readme(written.replace("the API's list prices", "our plan's prices"))
        code, said = run(res, self.work, "--check")
        self.assertEqual(code, 1)
        self.assertIn("differs from the results: README.md\n", said)
        # the same runs in folders that name no login: the same picture, no word of a login, and the
        # piece taken out whole, mark and all: the page a plan's rounds give from the start
        key = self.read("assets/bench-tasks-light.svg")
        code, said = run(self.res, self.work)
        self.assertEqual((code, self.read("assets/bench-tasks-light.svg")), (0, key))
        self.assertNotIn("API key", said)
        self.assertEqual(self.read("README.md"), written.replace(KEY_PIECE, ""))
        self.assertNotIn("login", self.read("README.md"))

    def test_the_controls_the_vs_code_table_and_scbench_are_of_one_login_too(self):
        for n, login in (("k1", dict()), ("k2", dict(login="key"))):
            folder(self.res, n, {("A1", "fewer-plugin"): [(300000, 1.0, 60, "", "right")], ("A1", "fewer-handoff100"): [(400000, 1.0, 60, "", "right")]}, facts=False, **login)
        v = pictures.VSCODE[0][0]
        for n, login in (("1", dict(login="token")), ("2", dict(login="key"))):
            folder(self.res, v["prefix"] + n, {(v["task"], "claude"): (1000, 1.0, 60, "", "right"), (v["task"], v["setup"]): (500, 0.5, 60, "", "right")}, facts=False, sdk=True, **login)
        scb = os.path.join(self.tmp, "results-scb")
        os.makedirs(scb)
        side = dict(tokens=[1000] * 5, usd=[1.0] * 5, passed=[9] * 5, total=[10] * 5)
        for name, login in (("1", dict()), ("2", dict(login="key"))):
            with open(os.path.join(scb, "scbench-%s.json" % name), "w") as fh:
                json.dump(dict(dict(run=name, checkpoints=5, alone=side, fewer=side), **login), fh)
        marks = "A1: <!--n:a1-plugin-->x<!--/n-->; the table: <!--n:vscode-->x<!--/n-->; scb: <!--n:scb-5-tokens-->x<!--/n-->\n"
        self.readme(README + marks)
        code, said = run(self.res, self.work)
        self.assertEqual(code, 1)
        self.assertIn("refused: controls a1: its rounds were made with different logins, an API key (k2) and the plan's (k1): ", said)
        self.assertIn("refused: vscode: the table's rounds were made with different logins, an API key (%s2) and the plan's (%s1): " % (v["prefix"], v["prefix"]), said)
        self.assertIn("refused: scb: the runs' summaries were made with different logins, an API key (run 2) and the plan's (run 1): ", said)
        self.assertIn(marks, self.read("README.md"))
        # each of one login, and that login not the page's (the pictures' own rounds, a and b, are the plan's
        # still): a part the page shows is made only where its own words say its login beside its dollars
        # (changed on purpose, lane KL3: no --key; before, a key's parts were refused unless it asked)
        for d in ("k1", v["prefix"] + "1"):
            shutil.rmtree(os.path.join(self.res, d))
        os.remove(os.path.join(scb, "scbench-1.json"))
        code, said = run(self.res, self.work)
        self.assertEqual(code, 1)
        own = "its rounds were logged in with an API key and the main page's with a plan, and README.md has no words of this part's own to say so beside its dollars"
        self.assertIn("refused: controls a1: %s (no <!--n:a1-dollars--> mark to put them after): keep this part's rounds on the page's login\n" % own, said)
        self.assertIn("refused: scb: %s: keep this part's rounds on the page's login\n" % own, said)
        self.assertNotIn("refused: vscode", said)
        self.assertIn(marks, self.read("README.md"))
        # the control's dollars on the page, and SlopCodeBench's summary the plan's: made, each key's part
        # with its own words at the end of the paragraph that holds its dollars, and --check holds them
        with open(os.path.join(scb, "scbench-2.json"), "w") as fh:
            json.dump(dict(run="2", checkpoints=5, alone=side, fewer=side), fh)
        self.readme(README + "A1: <!--n:a1-plugin-->x<!--/n-->, in dollars <!--n:a1-dollars-->x<!--/n-->, as\nsaid.\n\nThe table: <!--n:vscode-->x<!--/n-->\n\nscb: <!--n:scb-5-tokens-->x<!--/n-->\n")
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0)
        self.assertNotIn("refused", said)
        words = " These runs were logged in with an API key: their dollars are at the API's list prices.<!--/n-->"
        text = self.read("README.md")
        self.assertIn(", as\nsaid.<!--n:login-a1-->" + words + "\n\nThe table: ", text)
        self.assertIn("|\n\n<!--/n--><!--n:login-vscode-->" + words + "\n\nscb: ", text)
        self.assertNotIn("<!--n:login-->", text)
        self.assertEqual(run(self.res, self.work, "--check")[0], 0)
        self.readme(text.replace("<!--n:login-a1-->" + words, ""))
        self.assertEqual(run(self.res, self.work, "--check")[0], 1)
        self.assertIn("scb: from bench/scb/count.py's summaries (run 2, 5 checkpoints)", said)
        self.assertRegex(said, r"controls a1: from Opus 5\.5 \(one round, 2 runs: k2;[^\n]*; made with an API key: the dollars are at the key's prices")
        self.assertRegex(said, r"vscode: the table from [^\n]*; made with an API key: the dollars are at the key's prices")
        self.assertIn("bench-tasks: drawn from Opus 5.5 (2 rounds, 8 runs: a, b; Fewer not named in setup.json)\n", said)

    def test_a_keys_page_with_no_place_for_its_words_is_refused_and_the_site_says_a_keys(self):
        # (changed on purpose, lane KL3: this test held that a key's rounds are refused unless --key asks.
        # Now they are drawn with no flag, but never without the login said: a README.md whose sentence
        # is not there has no place for the piece, and the whole is refused, nothing rewritten)
        self.assertEqual(run(self.res, self.work)[0], 0)
        drawn, readme = self.read("assets/bench-tasks-light.svg"), self.read("README.md")
        res = os.path.join(self.tmp, "key-results")
        for n in ("a", "b"):
            folder(res, n, scale(ROUNDS[n], 0.5), login="key")
        for flags, end in (((), "rewritten"), (("--check",), "checked")):
            code, said = run(res, self.work, *flags)
            self.assertEqual(code, 1)
            self.assertIn("refused: login: the main page's rounds were logged in with an API key, and README.md has no place to say so: "
                          "its sentence that ends \"with <!--n:model-name-->MODEL<!--/n-->.\" is not there\n", said)
            self.assertNotIn("green:", said)
            self.assertNotIn("rewritten:", said)
            self.assertTrue(said.endswith("1 refused (an API key's rounds are never in one picture or number with the plan's, and a part of another login than the page says so in its own words): nothing is %s\n" % end), said[-200:])
            self.assertEqual((self.read("assets/bench-tasks-light.svg"), self.read("README.md")), (drawn, readme))
        # with the sentence: drawn with no flag, the piece written
        self.readme(README + SENTENCE)
        code, said = run(res, self.work)
        self.assertEqual(code, 0)
        self.assertNotIn("refused", said)
        self.assertNotEqual(self.read("assets/bench-tasks-light.svg"), drawn)
        self.assertIn(KEY_PIECE, self.read("README.md"))
        # the website: a key's rounds are its page's with no flag, named in source.login and said in its
        # source line; the plan's add nothing to either (data.json's source as it was)
        site = site_build()
        head = re.search(r'<h3 align="center">.*?</h3>', pictures.slurp(os.path.join(REPO, "README.md")), re.S).group(0)
        self.readme(head + "\n## Install\n```sh\nx\n```\n")
        data = site.build_data(res, self.work)
        self.assertEqual(data["source"]["login"], "key")
        self.assertTrue(site.parts(data, [], self.work)["source"].endswith(" machines. Logged in with an API key: the dollars are at the API's list prices."))
        data = site.build_data(self.res, self.work)
        self.assertNotIn("login", data["source"])
        self.assertTrue(site.parts(data, [], self.work)["source"].endswith(" machines."))

    def test_the_sites_refusal_comes_before_anything_is_written(self):
        # (the review's finding: the helpers' rounds made with a key beside the plan's main rounds. No picture
        # holds both, but the website sums every round of Opus 5.5: it refused only after README.md and the
        # pictures were rewritten, and with --check "green" was printed before its refusal)
        self.assertEqual(run(self.res, self.work)[0], 0)
        kept = ("assets/bench-tasks-light.svg", "README.md")
        before = [self.read(f) for f in kept]
        helpers = {("A2", "claude"): (900000, 3.0, 60, "", "right"), ("A2", "fewer-plugin"): (90000, 0.3, 30, "", "right"),
                   ("M1", "claude"): (500000, 2.0, 50, "", "right"), ("M1", "fewer-plugin"): (100000, 0.5, 20, "", "right")}
        folder(self.res, "helpers-1", helpers, facts=False, login="key")
        folder(self.res, "helpers-2", scale(helpers, 1.1), facts=False, login="key")
        # (and a third round of the plan's, so that the plan's own picture and numbers are stale as well)
        folder(self.res, "c", scale(ROUNDS["a"], 3), login="token")
        # a root with a site: a stand-in for site/build.py that leaves a mark when it is started
        site, started = os.path.join(self.work, "site"), os.path.join(self.work, "site-started")
        os.makedirs(site)
        with open(os.path.join(site, "build.py"), "w", encoding="utf-8") as fh:
            fh.write("open(%r, 'w').close()\n" % started)
        for flags, end in (((), "rewritten"), (("--check",), "checked")):
            code, said = run(self.res, self.work, *flags)
            self.assertEqual(code, 1)
            self.assertIn("refused: site: not built again: the rounds of Opus 5.5 were made with different logins, an API key (helpers-1, helpers-2) and the plan's (a, b, c): ", said)
            self.assertNotIn("green:", said)
            self.assertNotIn("rewritten:", said)
            self.assertTrue(said.endswith("1 refused (an API key's rounds are never in one picture or number with the plan's, and a part of another login than the page says so in its own words): nothing is %s\n" % end), said[-200:])
            self.assertEqual([self.read(f) for f in kept], before)
            self.assertFalse(os.path.exists(os.path.join(self.work, "assets", "bench-agents-light.svg")))
            self.assertFalse(os.path.exists(started))
        # it is site/build.py's own rule and words: what the site itself says of these rounds
        with self.assertRaises(SystemExit) as stop:
            site_build().build_data(self.res, self.work)
        self.assertIn("site/build.py: refused: the rounds of Opus 5.5 were made with different logins, an API key (helpers-1, helpers-2) and the plan's (a, b, c): ", str(stop.exception))
        # a root without a site: each picture is of one login, and this README.md does not show the helpers'
        # picture, so it is drawn, the key's said in its line (changed on purpose, lane KL3: no --key)
        shutil.rmtree(site)
        code, said = run(self.res, self.work)
        self.assertEqual(code, 0)
        self.assertNotIn("refused", said)
        self.assertRegex(said, r"bench-agents: drawn from [^\n]*; made with an API key: the dollars are at the key's prices")
        self.assertNotEqual([self.read(f) for f in kept], before)
        # a README.md that shows that picture beside the plan's page has no words for its login: refused by name
        shown = self.read("README.md")
        self.readme(shown + '<img src="assets/bench-agents-light.svg" alt="x">\n')
        code, said = run(self.res, self.work)
        self.assertEqual(code, 1)
        self.assertIn("refused: bench-agents: its rounds were logged in with an API key and the main page's with a plan, and README.md has no words "
                      "of this part's own to say so beside its dollars: keep this part's rounds on the page's login\n", said)
        self.readme(shown)
        # and a site whose rounds are of one login is started as ever
        for n in ("helpers-1", "helpers-2"):
            shutil.rmtree(os.path.join(self.res, n))
        os.makedirs(site)
        with open(os.path.join(site, "build.py"), "w", encoding="utf-8") as fh:
            fh.write("open(%r, 'w').close()\n" % started)
        self.assertEqual(run(self.res, self.work)[0], 0)
        self.assertTrue(os.path.exists(started))


def site_build():
    """site/build.py of this repository, loaded as a module."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("site_build", os.path.join(REPO, "site", "build.py"))
    site = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(site)
    return site


class TheMedianRun(unittest.TestCase):
    """bench.median_run, the one rule that picks the real run shown of a row's runs: the before-and-after
    picture's (pictures.median_record) and the race's (race.median). Each run: (tokens, dollars, round, name)."""

    def pick(self, runs):
        return pictures.bench.median_run(runs)

    def test_by_tokens_and_of_an_even_count_the_lower_middle_one(self):
        runs = [(300, 0.1, "a", "T9-x-1"), (100, 0.9, "a", "T9-x-2"), (200, 0.5, "a", "T9-x-3")]
        self.assertEqual(self.pick(runs), (200, 0.5, "a", "T9-x-3"))
        # (tokens come before dollars: the run of the fewest tokens is the first, though it cost the most)
        self.assertEqual(self.pick(runs[:2]), (100, 0.9, "a", "T9-x-2"))
        # (four runs: the second by tokens, a run that was made, never the mean of the two in the middle)
        self.assertEqual(self.pick(runs + [(400, 0.0, "a", "T9-x-4")]), (200, 0.5, "a", "T9-x-3"))
        self.assertEqual(self.pick(runs + [(50, 9.9, "a", "T9-x-4")]), (100, 0.9, "a", "T9-x-2"))

    def test_a_tie_in_tokens_goes_by_dollars(self):
        # (as the committed long review with Fewer: the same tokens in every run of a system, the dollars in two heaps:
        # a run whose start was read from the cache, and runs whose start was written)
        runs = [(100, 0.06, "a", "T9-x-1"), (100, 0.01, "a", "T9-x-2"), (100, 0.05, "a", "T9-x-3")]
        self.assertEqual(self.pick(runs), (100, 0.05, "a", "T9-x-3"))
        # (not the first by name, and not the cheapest)
        self.assertNotEqual(self.pick(runs), min(runs, key=lambda r: r[3]))
        self.assertNotEqual(self.pick(runs), min(runs, key=lambda r: r[1]))

    def test_then_by_the_rounds_name_then_by_the_runs_own(self):
        same = [(100, 0.05, "b", "T9-x-1"), (100, 0.05, "a", "T9-x-2"), (100, 0.05, "a", "T9-x-1")]
        self.assertEqual(self.pick(same), (100, 0.05, "a", "T9-x-2"))
        self.assertEqual(self.pick(same + [(100, 0.05, "b", "T9-x-2")]), (100, 0.05, "a", "T9-x-2"))
        self.assertEqual(self.pick(same + [(100, 0.05, "b", "T9-x-2"), (100, 0.05, "a", "T9-x-0")]), (100, 0.05, "a", "T9-x-2"))
        self.assertEqual(self.pick(same[:1] + same[2:]), (100, 0.05, "a", "T9-x-1"))

    def test_whatever_the_order_the_runs_come_in(self):
        runs = [(100, 0.06, "a", "T9-x-1"), (100, 0.01, "b", "T9-x-1"), (100, 0.05, "a", "T9-x-2"), (90, 0.2, "b", "T9-x-2"), (100, 0.05, "b", "T9-x-3")]
        self.assertEqual(set(self.pick(list(p)) for p in itertools.permutations(runs)), set([(100, 0.05, "a", "T9-x-2")]))

    def test_one_run_and_no_runs(self):
        only = (7, 0.5, "a", "T9-x-1")
        self.assertEqual(self.pick([only]), only)
        # (no runs: an error, as before the one rule, when race.py's median raised IndexError and median_record
        # statistics.StatisticsError; neither program gets there: race.py stops first with its own message, and a
        # picture is drawn only when its rows are in the results)
        with self.assertRaises(IndexError):
            self.pick([])

    def test_what_follows_the_four_is_never_compared(self):
        # (what a caller keeps with a run: its record, its Run; two dicts cannot be compared, and are not: runs
        # that tie in all four stay in the order they came)
        runs = [(100, 0.05, "a", "T9-x-1", dict(n=1)), (100, 0.05, "a", "T9-x-1", dict(n=2)), (100, 0.05, "a", "T9-x-1", dict(n=3))]
        self.assertEqual(self.pick(runs)[4], dict(n=2))
        self.assertEqual(self.pick([(2, 0.5, "a", "T9-x-2", dict(n=1)), (1, 0.5, "a", "T9-x-1", dict(n=2))])[4], dict(n=2))


class TheRealReadme(unittest.TestCase):
    def test_the_logins_words_on_the_committed_page(self):
        path = os.path.join(REPO, "README.md")
        text = pictures.slurp(path)
        # today's committed rounds are all the plan's: no piece at all, nothing refused, and the page is
        # what the results give, byte for byte
        self.assertNotIn("<!--n:login", text)
        files, msgs = pictures.build(os.path.join(HERE, "results"), REPO)
        self.assertEqual(files[path], text)
        self.assertEqual([m for m in msgs if m.startswith(pictures.REFUSED)], [])
        # a key's page: the one piece, in the sentence that names the model, and nothing else changed
        key, refused = pictures.login_words(text, "key", [])
        self.assertEqual(refused, [])
        self.assertIn("with <!--n:model-name-->Opus 5.5<!--/n-->." + KEY_PIECE + " We checked each answer.", key)
        self.assertEqual(key.replace(KEY_PIECE, ""), text)
        # beside a key's page, the parts with words of their own say the plan's beside their dollars; the
        # others the page shows are refused by name; a control the page does not show needs none
        parts = [("bench-tools", "plan"), ("vscode", "plan"), ("controls a1", "plan"), ("scb", "plan"), ("bench-agents", "plan"), ("bench-models", "key"), ("controls window", "plan")]
        mixed, refused = pictures.login_words(text, "key", parts)
        plan = " These runs were logged in with a Claude plan, not an API key: their dollars are Claude Code's own count, the main chat's cache writes at the one-hour price.<!--/n-->\n"
        self.assertIn("had a wrong fact in round 1.<!--n:login-tools-->" + plan, mixed)
        self.assertIn("<!--/n--><!--n:login-vscode-->" + plan, mixed)
        self.assertIn("answers right against 5 of 6<!--/n-->.<!--n:login-a1-->" + plan, mixed)
        self.assertEqual([r.split(":")[1].strip() for r in refused], ["scb", "bench-agents"])
        # and back, every part the plan's again: the committed page, byte for byte
        self.assertEqual(pictures.login_words(mixed, "plan", parts[:5]), (text, []))

    def test_the_sentence_under_the_before_and_after_picture(self):
        # (the race at the top and the picture under More show one job: the reader is told they are the same two
        # runs, and the test below holds that they are: the picture's two, race.py's two, and the two that the GIF
        # at the top was recorded from, which bench/race/render.py wrote beside it)
        with open(os.path.join(REPO, "README.md"), encoding="utf-8") as fh:
            text = fh.read()
        race_at = text.index('<img src="assets/race.gif"')
        picture_at = text.index('<img src="assets/before-after-light.svg"')
        self.assertLess(race_at, picture_at)
        under = [x for x in text[text.index("</p>", picture_at) + len("</p>"):].split("\n") if x.strip()][0]
        self.assertEqual(under, "These are the same two runs as the two terminals at the top.")

    def test_the_before_and_after_picture_and_the_race_show_the_same_two_runs(self):
        # (the picture's two runs as pictures.py draws them from the committed results, and the race's when it is
        # given the folders the picture took them from: the same folder, the same run, the same tokens, dollars and
        # seconds; then what a reader sees: the picture's alt text in README.md and the race's last frame; and the
        # race with no folder given, as README.md's GIF is made, takes those folders. A change of either program's
        # rule, or of the folders one of them takes, fails here.)
        results = os.path.join(REPO, "bench", "results")
        files, said = pictures.build(results, REPO)
        took = [m.group(1).split(", ") for m in (re.match(r"before-after: drawn from [^(]*\(\d+ rounds?, \d+ runs: ([^;]*);", x) for x in said) if m]
        self.assertEqual(len(took), 1, said)
        took = took[0]
        r = race.Race([os.path.join(results, name) for name in took])
        sides = (("Claude Code alone", r.left), ("With Fewer", r.right))
        for th in ("light", "dark"):
            drawn = re.findall(r">([^<>/ ]+)/(T9-[a-z-]+-\d+)<", files[os.path.join(REPO, "assets", "before-after-%s.svg" % th)])
            self.assertEqual(drawn, [(x.folder, x.file) for _, x in sides], "the picture draws these two runs, the race replays others")
        # (README.md's GIF is a recording of race.py: the two runs it was recorded from stand beside it, written by
        # bench/race/render.py; bench/race/race_test.py holds that file to the GIF itself and to race.py's two runs
        # of today, to the number. So results that move the picture's runs fail here until the GIF is recorded again.)
        with open(os.path.join(REPO, "assets", "race.gif.json"), encoding="utf-8") as fh:
            told = json.load(fh)
        self.assertEqual([(x["folder"], x["run"]) for x in told["runs"]], [(x.folder, x.file) for _, x in sides],
                         "README.md's GIF was recorded from other runs than its before-and-after picture draws: record it again (python3 bench/race/render.py --mp4 race.mp4)")
        for _, x in sides:
            self.assertIn(x.folder, took)
            rec = pictures.slurp(os.path.join(results, x.folder, "results", x.file + ".json"), True)
            self.assertEqual((x.tokens, x.dollars, x.seconds), (pictures.bench.tokens(rec), pictures.bench.cost(rec), rec["_seconds"]))
        with open(os.path.join(REPO, "README.md"), encoding="utf-8") as fh:
            alt = re.search(r'<img src="assets/before-after-light\.svg" alt="([^"]*)"', fh.read()).group(1)
        last = "\n".join(race.frame(r, r.end, 160, 40, color=False))
        for head, x in sides:
            # (bench.secs: the picture and the race both write a run's seconds with it, at any size: the test of a run
            # of 100 seconds or more, above)
            tokens, usd, secs = "{:,}".format(x.tokens), pictures.bench.usd(x.dollars), pictures.bench.secs(x.seconds)
            self.assertIn("%s: %s tokens, %s, %s, %d tool calls" % (head, tokens, usd, secs, len(x.calls)), alt)
            for line in race.big(tokens):
                self.assertIn(line, last)
            self.assertIn("tokens  ·  " + usd, last)
            self.assertIn("%s  ·  %d tool call%s" % (secs, len(x.calls), "" if len(x.calls) == 1 else "s"), last)
        self.assertEqual([os.path.basename(d) for d in race.default()], took, "race.py with no folder given (as README.md's GIF is recorded: bench/race/render.py) "
                         "does not take the folders the before-and-after picture is drawn from: record the GIF from those folders, named")

    def test_the_rule_is_one_function_that_both_programs_call(self):
        # (the test above holds that the picture and the race show the same two runs; this one that they take them
        # by ONE function, not by two that agree today. With bench.median_run changed for another rule (the last run
        # by its order: never the lower middle one of two runs or more), both programs show that rule's two runs. A
        # program that kept a sort of its own, were it a word-for-word copy, would still show the median run, and
        # fail here. And both ask it of as many runs a side: the same runs.)
        from unittest import mock
        self.assertIs(race.bench, pictures.bench, "the two programs import two benchmarks")
        results = os.path.join(REPO, "bench", "results")
        asked = []

        def last(runs):
            runs = list(runs)
            asked.append(len(runs))
            return sorted(runs, key=lambda r: tuple(r[:4]))[-1]

        def shown():
            del asked[:]
            files, _ = pictures.build(results, REPO)
            by_picture = list(asked)
            r = race.Race(race.default())
            drawn = [re.findall(r">([^<>/ ]+)/(T9-[a-z-]+-\d+)<", files[os.path.join(REPO, "assets", "before-after-%s.svg" % th)]) for th in ("light", "dark")]
            return drawn, [(x.folder, x.file) for x in (r.left, r.right)], by_picture, asked[len(by_picture):]

        drawn, raced, _, _ = shown()
        self.assertEqual(drawn, [raced, raced])
        with mock.patch.object(pictures.bench, "median_run", last):
            drawn, other, by_picture, by_race = shown()
        self.assertEqual(drawn, [other, other], "with another rule in bench.median_run the picture and the race show different runs: one of them picks by a rule of its own")
        for mine, medians in zip(other, raced):
            self.assertNotEqual(mine, medians, "with another rule in bench.median_run the same run is shown: neither program asks bench.median_run")
        # (each program asked it once a side, Claude Code alone and then with Fewer, of as many runs)
        self.assertEqual(len(by_race), 2)
        self.assertEqual(by_picture, by_race)
        self.assertTrue(all(n >= 2 for n in by_race), by_race)

    def test_no_sentence_line_begins_with_a_number_mark(self):
        # (GitHub ends a paragraph at a line that begins with an HTML comment: on 2026-12-09 a
        # picture of the README as GitHub renders it showed five sentences split in two. A mark
        # alone on its line, around a table, is a block of its own and stays.)
        import re
        with open(os.path.join(REPO, "README.md"), encoding="utf-8") as fh:
            lines = fh.read().split("\n")
        bad = [i + 1 for i, line in enumerate(lines) if line.startswith("<!--n:") and not re.match(r"<!--n:[a-z0-9-]+-->\s*$", line)]
        self.assertEqual(bad, [], "README.md: these lines begin with a number mark inside a sentence, and GitHub splits the paragraph there")


if __name__ == "__main__":
    unittest.main()
