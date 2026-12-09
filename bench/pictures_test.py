#!/usr/bin/env python3
"""Tests of bench/pictures.py on made-up results folders: two rounds, two tasks (T1, T9), the setups
claude and fewer, a tool with no runs (rtk), one wrong answer and one round that ended in an error;
then, each in its own test: a folder without facts.json, rounds of several Fewer commits, the tools'
batch, a folder of --sdk runs, a folder that ran only part of the main page's tasks, the long review's
"up to", the models, the tools' marks, the helper jobs and the controls, and the Fable picture.
Run: python3 bench/pictures_test.py (search/tests/pictures_py.rs runs it with the rest)."""
import contextlib, io, json, os, shutil, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import pictures  # noqa: E402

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
        # the median run by tokens of T9 alone: 1,000 and 2,000 are equally near 1,500: the first by name, round a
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


if __name__ == "__main__":
    unittest.main()
