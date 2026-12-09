#!/usr/bin/env python3
"""Tests of bench.py's allowed tools (a `-p` run cannot ask): on Mac and Linux every run's rules
are byte for byte what they were before the PowerShell twins (the Fewer setups' settings file
and the other setups' --allowedTools); on Windows each Bash rule has its PowerShell twin, on both
sides, `fewer` on Fewer's side, `rtk` on RTK's. No Claude Code runs.
Run: python3 bench/allow_test.py (search/tests/bench_allow_py.rs runs it with the rest)."""
import json, os, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bench  # noqa: E402

# (the list as it was, written out: a change to ALLOWED shows here)
WAS = ["Read", "Grep", "Glob", "Edit", "Write", "Bash(python3:*)", "Bash(python:*)", "Bash(git:*)", "Bash(cat:*)", "Bash(head:*)", "Bash(tail:*)",
       "Bash(grep:*)", "Bash(wc:*)", "Bash(sort:*)", "Bash(uniq:*)", "Bash(awk:*)", "Bash(cut:*)", "Bash(ls:*)", "Bash(find:*)", "Bash(jq:*)", "Bash(sed:*)",
       "Bash(echo:*)"]
COMMANDS = ["python3", "python", "git", "cat", "head", "tail", "grep", "wc", "sort", "uniq", "awk", "cut", "ls", "find", "jq", "sed", "echo"]


class Allowed(unittest.TestCase):
    def test_mac_and_linux_as_before(self):
        self.assertEqual(bench.ALLOWED, WAS)
        self.assertEqual(bench.allowed(windows=False), WAS)
        # (the settings file of a Fewer setup's run, as json.dump wrote it before)
        for allow, window in (([], None), (["Workflow"], None), (["Monitor", "WebFetch", "WebSearch"], None), ([], 200000), (["WebFetch", "WebSearch"], 160000)):
            was = {"permissions": {"allow": WAS + ["Bash(fewer:*)"] + list(allow)}}
            if window:
                was["autoCompactWindow"] = window
            self.assertEqual(json.dumps(bench.fewer_settings(allow, window, windows=False)), json.dumps(was))
        # (the other setups' --allowedTools, every task)
        for t in sorted(set(bench.TASKS) | set(bench.LONG) | set(bench.WEB_TOOLS) | set(bench.ALLOW_MORE)):
            was = [a for a in WAS if a not in ("Grep", "Glob")] + (["WebFetch", "WebSearch"] if t in bench.WEB_TOOLS else []) + bench.ALLOW_MORE.get(t, [])
            self.assertEqual(bench.alone_allow(t, windows=False), was, t)

    def test_this_system(self):
        nt = os.name == "nt"
        self.assertEqual(bench.allowed(), bench.allowed(windows=nt))
        self.assertEqual(bench.fewer_settings(), bench.fewer_settings(windows=nt))
        self.assertEqual(bench.alone_allow("T6"), bench.alone_allow("T6", windows=nt))

    def test_windows_twins_on_both_sides(self):
        twins = ["PowerShell(%s:*)" % c for c in COMMANDS]
        self.assertEqual(bench.allowed(windows=True), WAS + twins)
        self.assertEqual(bench.fewer_settings(["Workflow"], windows=True), {"permissions": {"allow": WAS + ["Bash(fewer:*)"] + twins + ["PowerShell(fewer:*)", "Workflow"]}})
        self.assertEqual(bench.fewer_settings(windows=True, window=200000)["autoCompactWindow"], 200000)
        self.assertEqual(bench.alone_allow("T6", windows=True), [a for a in WAS if a not in ("Grep", "Glob")] + twins)
        self.assertEqual(bench.alone_allow("W2", windows=True), [a for a in WAS if a not in ("Grep", "Glob")] + twins + ["WebFetch", "WebSearch", "Monitor", "WebFetch", "WebSearch"])
        # (every Bash rule has its twin, and no other tool is named twice; fewer only on Fewer's side)
        for rules in (bench.fewer_settings(windows=True)["permissions"]["allow"], bench.alone_allow("T1", windows=True)):
            bash = [r[len("Bash("):] for r in rules if r.startswith("Bash(")]
            self.assertEqual([r[len("PowerShell("):] for r in rules if r.startswith("PowerShell(")], bash)
            self.assertEqual(len(rules), len(set(rules)))
        self.assertNotIn("PowerShell(fewer:*)", bench.alone_allow("T6", windows=True))

    def test_rtk_rule_and_its_twin(self):
        # (RTK's own rule, added after alone_allow's: as before on Mac and Linux; on Windows its
        # PowerShell twin too, as Fewer's has, since RTK's rules tell Claude to run `rtk ...`)
        with tempfile.TemporaryDirectory() as work:
            md = bench.tool_paths(work)["rtk_md"]
            os.makedirs(os.path.dirname(md))
            with open(md, "w") as f:
                f.write("rtk's rules\n")
            store = os.path.join(work, "store")
            for windows, want in ((False, ["Bash(rtk:*)"]), (True, ["Bash(rtk:*)", "PowerShell(rtk:*)"])):
                self.assertEqual(bench.other_setup("rtk", work, store, [], dict(PATH=""), windows=windows), want)
            self.assertEqual(bench.other_setup("rtk", work, store, [], dict(PATH="")), want if os.name == "nt" else ["Bash(rtk:*)"])
            # (the other tools' own rules are not Bash rules: no twin, on Windows either)
            self.assertEqual(bench.other_setup("concise", work, store, [], dict(PATH=""), windows=True), [])


if __name__ == "__main__":
    unittest.main()
