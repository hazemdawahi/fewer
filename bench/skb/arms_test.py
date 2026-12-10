"""The arms of the SkillsBench runner: plan.py's sides and dollars with and without arms, the arm's
file refused before anything else, arm-check.sh on made-up Fewer configs, and fewer_agent.py's
command that puts an arm's lines in Fewer's config and checks them.
    python3 bench/skb/arms_test.py      (or, in bench/skb: python3 -m unittest arms_test)"""

import ast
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
import plan  # noqa: E402

ENV = dict(SKB_STEP="ten3", SKB_EFFORT="low", SKB_MODEL="claude-sonnet-5", SKB_TASKS="edit-pdf citation-check", SKB_LOGIN="key")


# a made-up plugin that reads tonight's arms' keys, as the switches' own work will (this checkout's
# plugin reads neither yet, so plan.py refuses those arms on it)
READS = "const a = setting(cfg, 'defer_tools')\nconst b = setting(cfg, 'shared_start')\n"


def reads(test, text=READS):
    """plan.py reads a made-up plugin's hooks file (TEXT) for the rest of TEST."""
    tmp = tempfile.mkdtemp()
    test.addCleanup(shutil.rmtree, tmp)
    path = os.path.join(tmp, "fewer.mjs")
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    old = plan.PLUGIN
    plan.PLUGIN = path
    test.addCleanup(setattr, plan, "PLUGIN", old)


def tree(test, text=READS):
    """A checkout of the runner's plan.py, its lists and arms, with a made-up plugin (TEXT) where
    the plugin is: the folder of its plan.py."""
    tmp = tempfile.mkdtemp()
    test.addCleanup(shutil.rmtree, tmp)
    here = os.path.join(tmp, "bench", "skb")
    shutil.copytree(os.path.join(HERE, "arms"), os.path.join(here, "arms"))
    for name in ["plan.py", "tasks.txt", "ten.txt"]:
        shutil.copy(os.path.join(HERE, name), here)
    os.makedirs(os.path.join(tmp, "plugin", "hooks"))
    with open(os.path.join(tmp, "plugin", "hooks", "fewer.mjs"), "w", encoding="utf-8") as f:
        f.write(text)
    return here


def run_plan(env, here=HERE):
    """plan.py as the workflow runs it: its standard output, its standard error, its exit code."""
    o = subprocess.run([sys.executable, "-I", os.path.join(here, "plan.py")], env=dict(env, PATH="/usr/bin:/bin"), capture_output=True, text=True)
    return o.stdout, o.stderr, o.returncode


def plan_arm(here, name):
    """run.sh's `plan.py arm NAME`: its exit code and standard output."""
    o = subprocess.run([sys.executable, "-I", os.path.join(here, "plan.py"), "arm", name], capture_output=True, text=True)
    return o.returncode, o.stdout


class Plan(unittest.TestCase):
    def test_an_arm_of_a_key_the_plugin_under_test_does_not_read_is_refused(self):
        # this checkout's plugin: its keys are read (setting(cfg, 'KEY')); each of tonight's arms
        # is taken only once it reads every key of it, else refused
        got = plan.plugin_keys()
        self.assertTrue(set(["compact_tools", "trim", "web_short", "autoclear"]) <= got, got)
        for name, keys in [("defer", ["defer_tools"]), ("shared", ["shared_start"]), ("sure", ["defer_tools", "shared_start"])]:
            missing = [k for k in keys if k not in got]
            if missing:
                with self.assertRaisesRegex(ValueError, "the plugin under test reads no %s \\(" % missing[0]):
                    plan.arm_lines(name)
            else:
                self.assertEqual(plan.arm_lines(name), ["%s = on" % k for k in keys])
        # a plugin that reads defer_tools only (shared_start in a note is not a read): a made-up
        # key and shared_start refused, as the workflow's plan and run.sh's `plan.py arm` run it
        here = tree(self, "const a = setting(cfg, 'defer_tools')\n// shared_start, said in a note\nsetting(cfg, key)\n")
        with open(os.path.join(here, "arms", "made-up.conf"), "w") as f:
            f.write("no_such_key = on\n")
        out, err, code = run_plan(dict(ENV, SKB_ARMS="defer sure"), here)
        self.assertEqual((code, out, err), (1, "::error::arm sure, line 2: the plugin under test reads no shared_start (no setting(cfg, 'shared_start') in plugin/hooks/fewer.mjs): the arm would be Fewer as shipped\n", ""))
        self.assertEqual(plan_arm(here, "made-up"), (1, "::error::arm made-up, line 1: the plugin under test reads no no_such_key (no setting(cfg, 'no_such_key') in plugin/hooks/fewer.mjs): the arm would be Fewer as shipped\n"))
        self.assertEqual(plan_arm(here, "defer"), (0, "defer_tools = on\n"))
        # no plugin at all: every key refused
        os.remove(os.path.join(os.path.dirname(os.path.dirname(here)), "plugin", "hooks", "fewer.mjs"))
        self.assertEqual(plan_arm(here, "defer")[0], 1)

    def test_a_key_fewer_install_reads_is_refused(self):
        # the switches savers.rs gives install to write the agents' files (helper_model,
        # helper_window, tools, claude_md...), sessions, and every key the plugin reads that
        # install.rs names (autoclear) are keys of INSTALL_KEYS, refused even where the plugin reads them
        src = os.path.join(HERE, "..", "..", "search", "src")
        with open(os.path.join(src, "savers.rs"), encoding="utf-8") as f:
            switches = set(re.findall(r'pub const \w+_SWITCH: &str = "([a-z0-9_]+)";', f.read()))
        with open(os.path.join(src, "install.rs"), encoding="utf-8") as f:
            install = f.read().split("#[cfg(test)]")[0]
        named = set(k for k in plan.plugin_keys() if '"%s"' % k in install)
        self.assertTrue(set(["helper_model", "helper_window", "tools", "claude_md", "subagents_claude_md"]) <= switches and "autoclear" in named, (switches, named))
        # (defer_tools is the one key install.rs names that an arm may set after the install:
        # plan.AFTER_INSTALL says why; a key is in one list or the other, never in both)
        self.assertLessEqual(switches | named | set(["sessions"]), set(plan.INSTALL_KEYS) | set(plan.AFTER_INSTALL))
        self.assertEqual((set(plan.INSTALL_KEYS) & set(plan.AFTER_INSTALL), plan.AFTER_INSTALL), (set(), ("defer_tools",)))
        reads(self, READS + "".join("setting(cfg, '%s')\n" % k for k in plan.INSTALL_KEYS))
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp)
        old = plan.ARMS
        plan.ARMS = tmp
        self.addCleanup(setattr, plan, "ARMS", old)
        for key in ["helper_model", "helper_window", "tools", "autoclear"]:
            with open(os.path.join(tmp, "a.conf"), "w") as f:
                f.write("defer_tools = on\n%s = haiku\n" % key)
            with self.assertRaisesRegex(ValueError, "arm a, line 2: %s is a key `fewer install` writes or reads" % key):
                plan.arm_lines("a")

    def test_arms_split_as_run_sh_splits_them(self):
        # a tab, a line break or another space between names: refused, as run.sh refuses them
        # (before, the plan said trials and dollars for a run whose every trial exits 2)
        here = tree(self)
        for arms in ["sure\tdefer", "sure\ndefer", "sure\rdefer", "sure defer", "sure\x0bdefer"]:
            out, err, code = run_plan(dict(ENV, SKB_ARMS=arms), here)
            self.assertEqual((code, out, err), (1, "::error::arms (SKB_ARMS): names split by spaces only (no tab or line break), as run.sh splits them\n", ""), repr(arms))
        _, err, code = run_plan(dict(ENV, SKB_ARMS="  sure  defer "), here)
        self.assertEqual(code, 0, err)
        self.assertIn("(plain 6, fewer 6, fewer+sure 6, fewer+defer 6)", err)

    def test_the_arms_files_of_tonight(self):
        reads(self)
        self.assertEqual(plan.arm_lines("defer"), ["defer_tools = on"])
        self.assertEqual(plan.arm_lines("shared"), ["shared_start = on"])
        self.assertEqual(plan.arm_lines("sure"), ["defer_tools = on", "shared_start = on"])

    def test_no_arm_is_the_plan_as_before(self):
        out, err, code = run_plan(ENV)
        self.assertEqual(code, 0, err)
        sides = [t["side"] for t in json.loads(out.splitlines()[0][len("matrix="):])["include"]]
        self.assertEqual(sides, ["plain", "fewer"] * 6)
        self.assertEqual(out.splitlines()[1], "warmup=edit-pdf")
        self.assertEqual(len(out.splitlines()), 2)
        blank, _, _ = run_plan(dict(ENV, SKB_ARMS=" "))
        self.assertEqual(blank, out)
        self.assertEqual(err, "plan: 12 trials of step ten3 (plain 6, fewer 6); at $0.44 a trial (JetBrains' bills at low effort on claude-sonnet-5; our runs of 2026-12-10 paid $0.40 and $0.35): about $5.28 (plain $2.64, fewer $2.64)\n")

    def test_arms_are_sides_next_to_plain_and_fewer(self):
        reads(self)
        here = tree(self)
        m = plan.plan(dict(ENV, SKB_ARMS="sure defer"))
        self.assertEqual([(t["task"], t["run"], t["side"]) for t in m["include"][:5]], [
            ("edit-pdf", 1, "plain"), ("edit-pdf", 1, "fewer"), ("edit-pdf", 1, "fewer+sure"), ("edit-pdf", 1, "fewer+defer"), ("edit-pdf", 2, "plain")])
        self.assertEqual(len(m["include"]), 24)
        self.assertEqual(plan.warmup(m), "edit-pdf")
        out, err, code = run_plan(dict(ENV, SKB_ARMS="sure"), here)
        self.assertEqual(code, 0, err)
        self.assertIn("about $7.92 (plain $2.64, fewer $2.64, fewer+sure $2.64)", err)
        # the ten three times with plain, fewer and sure: the lead's paid run
        _, err, _ = run_plan(dict(ENV, SKB_TASKS="", SKB_ARMS="sure"), here)
        self.assertIn("plan: 90 trials of step ten3 (plain 30, fewer 30, fewer+sure 30); at $0.44 a trial (JetBrains' bills at low effort on claude-sonnet-5; our runs of 2026-12-10 paid $0.40 and $0.35): about $39.60", err)
        _, err, _ = run_plan(dict(ENV, SKB_EFFORT="high"))
        self.assertIn("dollars known at low effort on claude-sonnet-5 only: not said for effort high", err)

    def test_a_bad_arm_is_refused_before_anything_else(self):
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp)
        bad = {"crlf": b"defer_tools = on\r\n", "comment": b"# a note\ndefer_tools = on\n", "blank": b"defer_tools = on\n\nshared_start = on\n", "empty": b"",
               "upper": b"Defer = on\n", "dot": b"savers.on = 1\n", "quote": b"defer_tools = 'on'\n", "dollar": b"defer_tools = $(id)\n", "spaces": b"defer_tools=on\n",
               "trailing": b"defer_tools = on \n", "twice": b"defer_tools = on\ndefer_tools = off\n", "install": b"sessions = off\n", "bom": b"\xef\xbb\xbfdefer_tools = on\n",
               "notread": b"defer_tools = on\nno_such_key = on\n", "tools": b"tools = Agent\n", "helper": b"helper_model = haiku\n"}
        reads(self, READS + "setting(cfg, 'tools'), setting(cfg, 'helper_model')\n")
        for name, data in bad.items():
            with open(os.path.join(tmp, name + ".conf"), "wb") as f:
                f.write(data)
        with open(os.path.join(tmp, "ok.conf"), "wb") as f:
            f.write(b"defer_tools = on\nshared_start = Agent, Workflow")
        old = plan.ARMS
        plan.ARMS = tmp
        self.addCleanup(setattr, plan, "ARMS", old)
        self.assertEqual(plan.arm_lines("ok"), ["defer_tools = on", "shared_start = Agent, Workflow"])
        for name in bad:
            with self.assertRaises(ValueError, msg=name):
                plan.arm_lines(name)
            # (the arm is checked first: a wrong step besides is not what is said)
            with self.assertRaises(ValueError, msg=name) as e:
                plan.plan(dict(ENV, SKB_ARMS=name, SKB_STEP="nine"))
            self.assertIn("arm %s" % name, str(e.exception))
        for arms, said in [("Sure", "an arm's name is small letters"), ("../sure", "an arm's name"), ("nosuch", "arm nosuch: no file bench/skb/arms/nosuch.conf"), ("ok ok", "an arm is named twice")]:
            with self.assertRaises(ValueError) as e:
                plan.plan(dict(ENV, SKB_ARMS=arms))
            self.assertIn(said, str(e.exception))
        with self.assertRaises(ValueError) as e:
            plan.plan(dict(ENV, SKB_ARMS="ok", SKB_STEP="oracle"))
        self.assertIn("the oracle step has no arms", str(e.exception))
        # as the workflow runs it: `::error::` on its output, exit 1, no matrix
        out, _, code = run_plan(dict(ENV, SKB_ARMS="nosuch"))
        self.assertEqual((code, out), (1, "::error::arm nosuch: no file bench/skb/arms/nosuch.conf\n"))

    def test_the_arm_command(self):
        self.assertEqual(plan_arm(tree(self), "sure"), (0, "defer_tools = on\nshared_start = on\n"))
        o = subprocess.run([sys.executable, "-I", os.path.join(HERE, "plan.py"), "arm", "a b"], capture_output=True, text=True)
        self.assertEqual(o.returncode, 1)
        self.assertTrue(o.stdout.startswith("::error::an arm's name"), o.stdout)


class ArmCheck(unittest.TestCase):
    def check(self, config, arm="defer_tools = on\nshared_start = on\n", home_config=True):
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp)
        store = os.path.join(tmp, "home", ".fewer")
        os.makedirs(store)
        if home_config:
            with open(os.path.join(store, "config"), "w") as f:
                f.write(config)
        with open(os.path.join(tmp, "arm.conf"), "w") as f:
            f.write(arm)
        out = os.path.join(tmp, "arm-check.txt")
        o = subprocess.run(["/bin/sh", os.path.join(HERE, "arm-check.sh"), os.path.join(tmp, "arm.conf"), out],
                           env=dict(PATH="/usr/bin:/bin", HOME=os.path.join(tmp, "home")), capture_output=True, text=True)
        with open(out) as f:
            verdict = f.read()
        return o.returncode, verdict.replace(store, "STORE")

    def test_every_line_once_and_nothing_else(self):
        installed = "savers.on = 1\nsessions = on\n"
        code, verdict = self.check(installed + "\ndefer_tools = on\nshared_start = on\n")
        self.assertEqual((code, verdict), (0, "ok 2 lines of the arm in STORE/config, each once, its keys set nowhere else: defer_tools = on; shared_start = on\n"))
        # (an arm's file with no line end at its end)
        code, _ = self.check(installed + "defer_tools = on\nshared_start = on\n", arm="defer_tools = on\nshared_start = on")
        self.assertEqual(code, 0)
        for config, said in [
            (installed + "defer_tools = on\n", "the line \"shared_start = on\" is in STORE/config 0 times, not once"),
            (installed + "defer_tools = on\nshared_start = on\nshared_start = on\n", "the line \"shared_start = on\" is in STORE/config 2 times, not once"),
            (installed + "defer_tools = off\ndefer_tools = on\nshared_start = on\n", "defer_tools is set 2 times in STORE/config, not once"),
            (installed + "  defer_tools=off\ndefer_tools = on\nshared_start = on\n", "defer_tools is set 2 times"),
        ]:
            code, verdict = self.check(config)
            self.assertTrue(code != 0 and verdict.startswith("FAIL ") and said in verdict, verdict)
        code, verdict = self.check("", home_config=False)
        self.assertTrue(code != 0 and verdict.startswith("FAIL no Fewer config at STORE/config"), verdict)
        for arm in ["", "defer_tools = $(id)\n", "Defer = on\n"]:
            code, verdict = self.check("defer_tools = on\n", arm=arm)
            self.assertTrue(code != 0 and verdict.startswith("FAIL "), (arm, verdict))


def agent_command(name):
    """fewer_agent.py's command NAME (a string the module builds from literals), read from its
    file: the module itself needs Harbor."""
    with open(os.path.join(HERE, "fewer_agent.py"), encoding="utf-8") as f:
        tree = ast.parse(f.read())
    return next(ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign) and [t.id for t in n.targets if isinstance(t, ast.Name)] == [name])


class Put(unittest.TestCase):
    """The arm's lines added after `fewer install --yes` (a made-up config as the install leaves
    it), then their check: as fewer_agent.py runs it in the container, with /bin/sh."""

    def put(self, config, home_config=True, fewer_home=False):
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp)
        tree = os.path.join(tmp, "tree")
        os.makedirs(tree)
        shutil.copy(os.path.join(HERE, "arm-check.sh"), tree)
        reads(self)
        with open(os.path.join(tree, "arm.conf"), "w") as f:
            f.write("\n".join(plan.arm_lines("sure")) + "\n")
        store = os.path.join(tmp, "store" if fewer_home else "home/.fewer")
        if home_config:
            os.makedirs(store)
            with open(os.path.join(store, "config"), "w") as f:
                f.write(config)
        env = dict(PATH="/usr/bin:/bin", HOME=os.path.join(tmp, "home"))
        if fewer_home:
            env.update(FEWER_HOME=store)
        out = os.path.join(tmp, "arm-check.txt")
        o = subprocess.run(["/bin/sh", "-c", agent_command("ARM").format(tree=tree, out=out)], env=env, capture_output=True, text=True)
        with open(os.path.join(store, "config")) as f:
            after = f.read()
        with open(out) as f:
            return o.returncode, after, f.read()

    def test_the_lines_go_in_after_the_install_and_are_checked(self):
        lines = "defer_tools = on\nshared_start = on\n"
        # the install's config, its last line ended or not; none at all; FEWER_HOME's
        for config, after in [("savers.on = 1\n", "savers.on = 1\n" + lines), ("savers.on = 1", "savers.on = 1\n" + lines), ("", lines)]:
            code, got, verdict = self.put(config)
            self.assertEqual((code, got), (0, after))
            self.assertTrue(verdict.startswith("ok 2 lines of the arm in "), verdict)
        code, got, verdict = self.put("", home_config=False)
        self.assertEqual((code, got), (0, lines))
        code, got, verdict = self.put("x = 1\n", fewer_home=True)
        self.assertEqual((code, got), (0, "x = 1\n" + lines))
        # a config that already sets one of the arm's keys: the check fails (so the setup does)
        code, got, verdict = self.put("defer_tools = off\n")
        self.assertTrue(code != 0 and verdict.startswith("FAIL defer_tools is set 2 times"), verdict)


if __name__ == "__main__":
    unittest.main()
