#!/usr/bin/env python3
"""Tests of bench.py's --sdk (Claude Code started as a program starts it): the arguments and the
input it builds, the result read from the stream, the option's parsing, and the runs named apart
(setup.json says sdk: true; a folder and a report never mix the two kinds). No Claude Code runs.
Run: python3 bench/sdk_test.py (search/tests/bench_sdk_py.rs runs it with the rest)."""
import contextlib, io, json, os, stat, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bench  # noqa: E402


def made(root, name, setup):
    d = os.path.join(root, name)
    os.makedirs(os.path.join(d, "results"))
    with open(os.path.join(d, "setup.json"), "w") as f:
        json.dump(setup, f)
    return d


class Sdk(unittest.TestCase):
    def test_arguments_and_input(self):
        a = ["claude", "-p", "the task", "--output-format", "json", "--max-turns", "30", "--model", "m"]
        self.assertEqual(bench.sdk_argv(a), ["claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--max-turns", "30", "--model", "m"])
        line = bench.sdk_input("the task\nsecond line")
        self.assertTrue(line.endswith("\n") and line.count("\n") == 1)
        self.assertEqual(json.loads(line), {"type": "user", "message": {"role": "user", "content": [{"type": "text", "text": "the task\nsecond line"}]}})

    def test_result_from_the_stream(self):
        out = "\n".join([json.dumps({"type": "system"}), "not json", json.dumps({"type": "assistant"}), json.dumps({"type": "result", "result": "416 and 421", "num_turns": 2, "total_cost_usd": 0.5, "usage": {"input_tokens": 3}}), ""])
        r = subprocess.CompletedProcess([], 0, out, "")
        got = bench.sdk_json(r)
        self.assertEqual((got["result"], got["num_turns"], got["total_cost_usd"]), ("416 and 421", 2, 0.5))
        with self.assertRaises(ValueError):
            bench.sdk_json(subprocess.CompletedProcess([], 1, json.dumps({"type": "assistant"}) + "\n", ""))

    def test_measured_sends_the_input(self):
        r, _, _ = bench.measured([sys.executable, "-c", "import sys; print(sys.stdin.read().upper())"], ".", dict(os.environ), 60, "hello\n")
        self.assertEqual(r.stdout.strip(), "HELLO")

    def test_option_parsing(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit) as e:
                bench.run(d, ["--sdk", "--tasks", "A3", "--setups", "claude"])
            self.assertIn("--sdk is not for A3", str(e.exception))
            with self.assertRaises(SystemExit) as e:
                bench.run(d, ["--sdk", "--tasks", "T21", "--setups", "claude,fewer-old"])
            self.assertIn("--sdk is not for headroom", str(e.exception))
            with self.assertRaises(SystemExit) as e:
                bench.run(d, ["--sdkk"])
            self.assertIn("unknown argument --sdkk", str(e.exception))

    def test_runs_named_apart(self):
        with tempfile.TemporaryDirectory() as d:
            # (on Windows a claude.cmd, as bench.py's stub() makes: a script with a #! line does not run there)
            fake = os.path.join(d, "claude.cmd" if os.name == "nt" else "claude")
            with open(fake, "w") as f:
                f.write("@echo 2.1.332\n" if os.name == "nt" else "#!/bin/sh\necho 2.1.332\n")
            os.chmod(fake, 0o755)
            plain, sdk = os.path.join(d, "plain"), os.path.join(d, "sdk")
            os.makedirs(plain)
            os.makedirs(sdk)
            with contextlib.redirect_stdout(io.StringIO()):
                bench.setup_of(plain, fake, "m")
                bench.setup_of(sdk, fake, "m", sdk=True)
                bench.setup_of(sdk, fake, "m", sdk=True)
            self.assertNotIn("sdk", json.load(open(os.path.join(plain, "setup.json"))))
            self.assertIs(json.load(open(os.path.join(sdk, "setup.json")))["sdk"], True)
            with self.assertRaises(SystemExit) as e:
                bench.setup_of(sdk, fake, "m")
            self.assertIn("never mixed", str(e.exception))
            with self.assertRaises(SystemExit) as e:
                bench.setup_of(plain, fake, "m", sdk=True)
            self.assertIn("without --sdk", str(e.exception))

    def test_report_says_sdk_first_and_never_mixes(self):
        with tempfile.TemporaryDirectory() as d:
            base = dict(claude_code="2.1.332", model="m", clean=False, system="Linux", claude_md=False)
            a, b = made(d, "a", dict(base, sdk=True)), made(d, "b", dict(base))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                try:
                    bench.report(a)
                except Exception:
                    pass
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("--sdk runs:") and " a." in first + ".", first)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                try:
                    bench.report(b)
                except Exception:
                    pass
            self.assertNotIn("--sdk", out.getvalue())
            with self.assertRaises(SystemExit) as e:
                bench.report(a, b)
            self.assertIn("never in one row", str(e.exception))


if __name__ == "__main__":
    unittest.main()
