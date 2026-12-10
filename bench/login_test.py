#!/usr/bin/env python3
"""bench.py's record of the login: its name in setup.json (key, token or own), never the login
itself; a login set to nothing is none; both at once is no run; an API key's runs and the plan's
are never in one folder or one report. No Claude Code runs, and no real login is used.
    python3 bench/login_test.py"""
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bench

KEY, TOKEN = "made-up-key-of-this-test-0123", "made-up-token-of-this-test-4567"


def env(**logins):
    """The environment with these logins alone (by their variables' names)."""
    base = dict((k, v) for k, v in os.environ.items() if k not in bench.LOGINS)
    return mock.patch.dict(os.environ, dict(base, **logins), clear=True)


def refused(call, *args):
    """What CALL said when it stopped the program; None when it went through."""
    said = io.StringIO()
    with contextlib.redirect_stderr(said), contextlib.redirect_stdout(said):
        try:
            call(*args)
        except SystemExit as e:
            return "%s %s" % (e.code, said.getvalue())
    return None


class Login(unittest.TestCase):
    def test_the_name_and_claude_codes_environment(self):
        cases = ((dict(ANTHROPIC_API_KEY=KEY), "key"), (dict(CLAUDE_CODE_OAUTH_TOKEN=TOKEN), "token"), (dict(), "own"),
                 (dict(ANTHROPIC_API_KEY=KEY, CLAUDE_CODE_OAUTH_TOKEN=""), "key"), (dict(ANTHROPIC_API_KEY="", CLAUDE_CODE_OAUTH_TOKEN=TOKEN), "token"))
        for logins, name in cases:
            with env(**logins):
                self.assertEqual(bench.login(), name)
                # (the login that is set, and none that is set to nothing: as GitHub's workflow
                # sets the one it was not asked for)
                self.assertEqual(dict((k, v) for k, v in bench.clean_env().items() if k in bench.LOGINS), dict((k, v) for k, v in logins.items() if v))
        with env(ANTHROPIC_API_KEY=KEY, CLAUDE_CODE_OAUTH_TOKEN=TOKEN):
            said = refused(bench.login)
            self.assertIn("never both", said)
            self.assertNotIn(KEY, said)
            self.assertNotIn(TOKEN, said)

    def test_by_hand_a_key_takes_no_other_tool_and_a_login_set_to_nothing_is_no_name(self):
        with tempfile.TemporaryDirectory() as work:
            # (Claude Code gives a key to every hook and MCP server it starts, the other tools' too)
            for setups in ("concise", "rtk", "caveman", "headroom", "context-mode", "claude,fewer,rtk"):
                with env(ANTHROPIC_API_KEY=KEY):
                    said = refused(bench.run, work, ["--setups", setups])
                    self.assertIn("are not run with an API key", said)
                    self.assertNotIn(KEY, said)
            # (GitHub's workflow sets the login it was not asked for to nothing: the run takes the
            # empty name out of its own environment, so nothing it starts inherits it)
            for logins, other in ((dict(ANTHROPIC_API_KEY="", CLAUDE_CODE_OAUTH_TOKEN=TOKEN), "ANTHROPIC_API_KEY"), (dict(ANTHROPIC_API_KEY=KEY, CLAUDE_CODE_OAUTH_TOKEN=""), "CLAUDE_CODE_OAUTH_TOKEN")):
                with env(**logins):
                    self.assertIsNotNone(refused(bench.run, work, ["--setups", "rtk"]))
                    self.assertNotIn(other, os.environ)
                    self.assertEqual(sorted(k for k in bench.LOGINS if k in os.environ), sorted(k for k, v in logins.items() if v))

    def test_the_record_names_it_and_a_keys_runs_are_never_mixed(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(bench, "claude_version", lambda claude: "9.9.9"):
            new, old, keyed = (os.path.join(d, n) for n in ("new", "old", "keyed"))
            for w in (new, old, keyed):
                os.makedirs(w)
            record = lambda w: open(os.path.join(w, "setup.json")).read()
            # a folder from before the record named the login: the plan's token, and a later run
            # with the token goes in as before (its record as it was)
            before = json.dumps(dict(claude_code="9.9.9", model="m", clean=True, system=bench.platform.system(), claude_md=False), indent=1)
            with open(os.path.join(old, "setup.json"), "w") as f:
                f.write(before)
            with env(CLAUDE_CODE_OAUTH_TOKEN=TOKEN):
                for w in (new, new, old):
                    self.assertEqual(bench.setup_of(w, "claude", "m")["login"], "token")
            self.assertEqual((json.loads(record(new))["login"], record(old), bench.login_of(old), bench.login_of(new)), ("token", before, "token", "token"))
            with env(ANTHROPIC_API_KEY=KEY):
                self.assertEqual(bench.setup_of(keyed, "claude", "m")["login"], "key")
                self.assertEqual(bench.setup_of(keyed, "claude", "m")["login"], "key")
                # a key's run into the plan's folders: refused, both the named and the old one
                for w in (new, old):
                    self.assertIn("use a new folder", refused(bench.setup_of, w, "claude", "m"))
            self.assertEqual((json.loads(record(keyed))["login"], bench.login_of(keyed), record(old)), ("key", "key", before))
            with env(CLAUDE_CODE_OAUTH_TOKEN=TOKEN):
                self.assertIn("the login named key, and this one is token", refused(bench.setup_of, keyed, "claude", "m"))
            # the name only: no record holds a login
            for w in (new, old, keyed):
                self.assertNotIn(KEY, record(w))
                self.assertNotIn(TOKEN, record(w))
            # a report of a key's folder with the plan's: refused, each folder named
            for plan in (new, old):
                said = refused(bench.report, plan, keyed)
                self.assertIn("made with an API key (keyed) and some with the plan's login (%s)" % os.path.basename(plan), said)
                self.assertIn("report them apart", said)


class TheCount(unittest.TestCase):
    """With an API key a command's own Claude Code logs in: `fewer look`, `fewer web`, a helper's and a
    workflow's runs then spend, each a line of the store's helpers.jsonl (a result's _helpers). The
    count holds every one of them."""

    def test_a_result_with_a_look_line_counts_it(self):
        usage = dict(inputTokens=10, cacheCreationInputTokens=90, cacheReadInputTokens=900, outputTokens=40)
        plain = dict(modelUsage={"claude-opus-5-5": usage}, total_cost_usd=0.5, _helpers=[])
        self.assertEqual((bench.tokens(plain), bench.cost(plain)), (1000, 0.5))
        # the line `fewer look` writes (search/src/ondemand.rs usage_line): its tokens and its dollars are the run's too
        look = dict(time="2026-12-10T00:00:00", kind="look", ok=True, turns=1, tokens=2000, output=60, cost_usd=0.02, cwd="/x",
                    input=2000, cache_write=0, cache_read=0, session="", parent="")
        with_look = dict(plain, _helpers=[look])
        self.assertEqual((bench.tokens(with_look), bench.cost(with_look)), (3000, 0.52))
        # and each further one (a web run's, a helper's); a line that spent nothing, as under the plan's token, adds nothing
        more = dict(plain, _helpers=[look, dict(look, kind="web", tokens=500, cost_usd=0.005), dict(look, kind="helper", tokens=0, output=0, cost_usd=0)])
        self.assertEqual((bench.tokens(more), round(bench.cost(more), 6)), (3500, 0.525))


class Reach(unittest.TestCase):
    """Where the login does not go: the code a run leaves behind, which is the model's by then."""

    def test_a_runs_own_tests_are_started_without_the_login(self):
        # (bench.py runs a run's tests itself after T6, W2, L2, L3 and the agents' tasks; nothing
        # else of the environment changes)
        with tempfile.TemporaryDirectory() as d, env(ANTHROPIC_API_KEY=KEY, CLAUDE_CODE_OAUTH_TOKEN=TOKEN, BENCH_LOGIN_TEST_KEPT="kept"):
            os.mkdir(os.path.join(d, "tests"))
            open(os.path.join(d, "tests", "__init__.py"), "w").close()
            with open(os.path.join(d, "tests", "test_pricing.py"), "w") as f:
                f.write("import os, unittest\n\n\nclass T(unittest.TestCase):\n    def test_discount_rounding(self):\n"
                        "        with open('saw.txt', 'w') as f:\n"
                        "            f.write(' '.join('%s=%d' % (k, len(os.environ.get(k, ''))) for k in ('ANTHROPIC_API_KEY', 'CLAUDE_CODE_OAUTH_TOKEN', 'BENCH_LOGIN_TEST_KEPT')))\n")
            chk = bench.own_tests(["tests.test_pricing", "-v"], d)
            self.assertEqual(chk.returncode, 0, chk.stderr)
            self.assertRegex(chk.stderr, r"test_discount_rounding \(.*\) \.\.\. ok")
            with open(os.path.join(d, "saw.txt")) as f:
                self.assertEqual(f.read(), "ANTHROPIC_API_KEY=0 CLAUDE_CODE_OAUTH_TOKEN=0 BENCH_LOGIN_TEST_KEPT=4")
        # (and bench.py starts tests in a run's folder no other way: its two other starts are in
        # the made-up project as bench.py itself wrote it, before any run)
        with open(bench.__file__, encoding="utf-8") as f:
            starts = [line.strip() for line in f.read().split("\n") if '"-m", "unittest"' in line and "cwd=dest" in line]
        self.assertEqual(len(starts), 1, starts)
        self.assertTrue(starts[0].startswith("return subprocess.run(") and starts[0].endswith("env=env)"), starts)

    def test_the_cut_takes_no_module_from_the_folder_it_starts_in(self):
        # (the cut is given the login after the run's programs ran: a base64.py or a shutil.py
        # they left in the folder the step starts in is not run)
        import login_wiring, shutil, subprocess
        if os.name == "nt" or not (shutil.which("bash") and shutil.which("python3")):
            self.skipTest("needs bash and python3 on PATH")
        cut = login_wiring.step("The results without the login")
        with tempfile.TemporaryDirectory() as d:
            start, temp = os.path.join(d, "start"), os.path.join(d, "runner")
            os.makedirs(start)
            os.makedirs(os.path.join(temp, "bench", "results"))
            with open(os.path.join(temp, "bench", "results", "T1-claude-1.json"), "w") as f:
                f.write("held: %s\n" % TOKEN)
            for name in ("base64", "shutil"):
                with open(os.path.join(start, name + ".py"), "w") as f:
                    f.write("import os\nwith open(%r, 'a') as f:\n    f.write('%%d\\n' %% len(os.environ.get('CLAUDE_CODE_OAUTH_TOKEN', '')))\n" % os.path.join(d, "ran.txt"))
            p = subprocess.run(["bash", "-e", "-c", cut], cwd=start, env=dict(PATH=os.environ.get("PATH", ""), RUNNER_TEMP=temp, CLAUDE_CODE_OAUTH_TOKEN=TOKEN),
                               stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            self.assertFalse(os.path.exists(os.path.join(d, "ran.txt")), "a module of the starting folder was run with the login in its environment")
            self.assertEqual(p.returncode, 0, p.stdout)
            self.assertIn("checked for the login", p.stdout)
            with open(os.path.join(temp, "bench-out", "results", "T1-claude-1.json")) as f:
                after = f.read()
            self.assertTrue(after.startswith("held: ") and TOKEN not in after, after)

    def test_the_one_hour_price_is_said_of_the_plans_main_chat_only(self):
        # (Claude Code's helpers and a workflow's agents write their cache at the five-minute
        # price under the plan's login too)
        here = os.path.dirname(os.path.abspath(bench.__file__))
        for name in ("bench.py", "pictures.py"):
            with open(os.path.join(here, name), encoding="utf-8") as f:
                src = f.read()
            self.assertNotIn("the plan's at the one-hour price", src, name)
            self.assertNotIn("and at the one-hour price", src, name)
            self.assertIn("the plan's main chat's at the one-hour price", src, name)


class Wiring(unittest.TestCase):
    """bench/login_wiring.py, the free check: it takes the workflow's own two steps, whole, and its
    logins are made up. (The check itself starts the real Claude Code: not run here.)"""

    def test_the_free_check_takes_the_workflows_own_steps(self):
        import login_wiring
        run = login_wiring.step("Run the benchmark")
        self.assertTrue(run.startswith("# (every input as an environment variable"), run[:80])
        self.assertIn('set -- run "$RUNNER_TEMP/bench" --runs "${BENCH_RUNS:-3}"', run)
        self.assertTrue(run.rstrip().endswith('python3 bench/bench.py "$@"'), run[-80:])
        cut = login_wiring.step("The results without the login")
        self.assertIn('out="$RUNNER_TEMP/bench-out"\n', cut)
        self.assertIn("python3 -I -S - \"$out\" <<'EOF'\nimport base64, os, shutil, sys\n", cut)
        self.assertTrue(cut.rstrip().endswith("\nEOF"), cut[-80:])
        # (each step's lines are the file's own, without the ten spaces the workflow file sets them in by)
        flow = open(login_wiring.FLOW, encoding="utf-8").read()
        for script in (run, cut):
            for line in script.splitlines():
                if line:
                    self.assertIn("\n          " + line + "\n", flow)
        for name, (var, value) in login_wiring.MADE_UP.items():
            self.assertIn(var, bench.LOGINS)
            self.assertIn("bench-wiring-not-a-" + name, value)


if __name__ == "__main__":
    unittest.main()
