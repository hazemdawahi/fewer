#!/usr/bin/env python3
"""Tests of bench/scb/count.py on a made-up SlopCodeBench run: two checkpoints a side, the second of the
alone side "continued" (its checkpoint_results.jsonl line counts less than the chat's records hold)."""
import contextlib, io, json, os, shutil, sys, tempfile, unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import count  # noqa: E402


def usage(inp, write, read, out):
    return dict(input_tokens=inp, cache_creation_input_tokens=write, cache_read_input_tokens=read, output_tokens=out)


def side(run, sub, checkpoints):
    """checkpoints: a list of (harness line fields, chat records (file name -> list of record dicts))."""
    base = os.path.join(run, sub, "outputs", "opus-5.5", "claude_code-9.9.9_just-solve_none_1")
    os.makedirs(base)
    with open(os.path.join(base, "checkpoint_results.jsonl"), "w") as fh:
        for i, (line, chats) in enumerate(checkpoints):
            name = "checkpoint_%d" % (i + 1)
            fh.write(json.dumps(dict(dict(problem="toy", checkpoint=name, idx=i + 1), **line)) + "\n")
            d = os.path.join(base, "toy", name, "agent", "workspace", "projects", "-workspace")
            os.makedirs(d)
            for f, records in chats.items():
                with open(os.path.join(d, f), "w") as out:
                    out.write("".join(json.dumps(r) + "\n" for r in records))


def reply(mid, u):
    return dict(type="assistant", message=dict(id=mid, role="assistant", usage=u))


class Count(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.run = os.path.join(self.tmp, "dl-1")
        harness = lambda inp, read, write, out, cost, passed, total: dict(input=inp, cache_read=read, cache_write=write, output=out, cost=cost,
                                                                         passed_tests=passed, total_tests=total)
        # alone: checkpoint 1 as the harness counts it; checkpoint 2 continued: the harness saw only its last reply
        side(self.run, "scb-alone", [
            (harness(10, 800, 190, 50, 0.5, 9, 10), {"a.jsonl": [dict(type="user"), reply("m1", usage(5, 95, 400, 20)),
                                                                   reply("m1", usage(5, 95, 400, 20)), reply("m2", usage(5, 95, 400, 30))]}),
            (harness(10, 900, 90, 10, 2.0, 15, 20), {"b.jsonl": [reply("m3", usage(100, 900, 4000, 40)), reply("m4", usage(10, 90, 900, 10))]}),
        ])
        # fewer: as the harness counts; Fewer's own log beside the chat is not a chat
        side(self.run, "scb-fewer", [
            (harness(5, 300, 95, 20, 0.25, 10, 10), {"c.jsonl": [reply("n1", usage(5, 95, 300, 20))],
                                                     "fewer-plugin-log.jsonl": [reply("x", usage(99999, 0, 0, 1))]}),
            (harness(5, 600, 95, 30, 0.5, 20, 20), {"d.jsonl": [reply("n2", usage(5, 95, 600, 30)), dict(type="assistant", message=dict(id="n3"))]}),
        ])

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def test_the_chat_records_count_and_the_undercount_is_said(self):
        c = count.count(self.run, "42")
        a, f = c["alone"], c["fewer"]
        self.assertEqual((c["run"], c["checkpoints"], c["problem"], c["model"]), ("42", 2, "toy", "opus-5.5"))
        # each message id once: m1 twice in the records, counted once
        self.assertEqual(a["tokens"], [1000, 6000])
        self.assertEqual(a["harness_tokens"], [1000, 1000])
        self.assertEqual((a["output"], a["replies"]), ([50, 50], [2, 2]))
        self.assertEqual((a["usd"], a["passed"], a["total"]), ([0.5, 2.0], [9, 15], [10, 20]))
        self.assertEqual(f["tokens"], [400, 700])
        self.assertEqual(f["harness_tokens"], [400, 700])
        self.assertEqual(f["replies"], [1, 1])
        self.assertEqual(a["totals"], dict(tokens=7000, harness_tokens=2000, output=100, usd=2.5, replies=4, passed_last=15, total_last=20))
        self.assertEqual((c["tokens_less"], c["usd_less"]), (84.3, 70.0))
        self.assertEqual(len(c["notes"]), 1)
        self.assertIn("Alone, checkpoint 2: 6,000 tokens in the chat's records, 1,000 in checkpoint_results.jsonl", c["notes"][0])

    def test_the_table_and_the_summary(self):
        dump = os.path.join(self.tmp, "s.json")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(count.main([self.run, "--run", "42", "--first", "1", "--json", dump]), 0)
        said = out.getvalue()
        self.assertIn("| 1 | 1,000 | $0.50 | 9 of 10 | 400 | $0.25 | 10 of 10 |", said)
        self.assertIn("| 2 | 6,000 | $2.00 | 15 of 20 | 700 | $0.50 | 20 of 20 |", said)
        self.assertIn("| **1 to 1** | 1,000 | $0.50 | 9 of 10 | 400 | $0.25 | 10 of 10 |", said)
        self.assertIn("| **All 2** | 7,000 | $2.50 | 15 of 20 | 1,100 | $0.75 | 20 of 20 |", said)
        self.assertIn("Checkpoints 1 to 1: 60.0% fewer tokens, 50.0% less in dollars;", said)
        self.assertIn("Checkpoints 1 to 2: 84.3% fewer tokens, 70.0% less in dollars; output tokens apart: 100 alone, 50 with Fewer;", said)
        self.assertIn("Note: Alone, checkpoint 2: 6,000 tokens", said)
        s = json.load(open(dump))
        self.assertEqual((s["run"], s["checkpoints"], s["alone"]["tokens"], s["fewer"]["totals"]["tokens"]), ("42", 2, [1000, 6000], 1100))
        self.assertEqual(s["alone"]["harness_tokens"], [1000, 1000])

    def test_the_login_by_name_from_each_sides_run_txt(self):
        def say(sub, text):
            with open(os.path.join(self.run, sub, "run.txt"), "w") as fh:
                fh.write(text)
        # none named (a run from before run.sh named it): the plan's token, and nothing is said, as before
        c = count.count(self.run, "42")
        self.assertNotIn("login", c)
        self.assertIn("dollars and tests from the harness.\n\n|", count.table(c))
        self.assertNotIn("Login", count.table(c))
        for sub in ("scb-alone", "scb-fewer"):
            say(sub, "side: x\ncheckpoints: 2\nlogin: key\n")
        c = count.count(self.run, "42")
        self.assertEqual(c["login"], "key")
        self.assertIn("from the harness. Login: an API key (ANTHROPIC_API_KEY): real dollars on the key's account, cache writes at the five-minute price.\n\n|", count.table(c))
        # the two sides of different logins: no table at all
        say("scb-fewer", "login: token\n")
        with self.assertRaises(SystemExit) as stop:
            count.count(self.run, "42")
        self.assertIn("the two sides were logged in differently (alone: key, with Fewer: token)", str(stop.exception))
        # a side that names none counts as the plan's token
        say("scb-alone", "side: alone\n")
        c = count.count(self.run, "42")
        self.assertEqual(c["login"], "token")
        self.assertIn("from the harness. Login: the plan's token (CLAUDE_CODE_OAUTH_TOKEN).\n\n|", count.table(c))
        # anything but one of the two names is no name, and is not said back
        for text in ("login: sk-ant-made-up-not-a-name\n", "login: key\nlogin: key\n"):
            say("scb-alone", text)
            with self.assertRaises(SystemExit) as stop:
                count.count(self.run, "42")
            self.assertIn("its login line must name key or token, once", str(stop.exception))
            self.assertNotIn("sk-ant", str(stop.exception))

    def test_more_dollars_is_said_as_more(self):
        self.assertEqual(count.less_say(count.less(2.26, 2.32), "dollars"), "2.7% MORE in dollars")
        self.assertEqual(count.less_say(count.less(100, 120), "tokens"), "20.0% MORE tokens")


if __name__ == "__main__":
    unittest.main()
