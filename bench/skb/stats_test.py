"""stats.py checked against worked examples with known answers, and ten.txt against its draw.
    python3 bench/skb/stats_test.py      (or python3 -m unittest bench.skb.stats_test)"""

import itertools
import json
import math
import os
import random
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import plan  # noqa: E402
import stats  # noqa: E402


def names(file):
    with open(os.path.join(HERE, file), encoding="utf-8") as f:
        return [line.strip() for line in f if line.strip() and not line.startswith("#")]


def rec(task, side, dollars, score=1.0, run=1, clean=True, why=None, output=100):
    return dict(task=task, side=side, run=run, model="claude-sonnet-5", effort="low", claude_code="2.1.332", clean=clean, why=why,
                score=score, dollars=dollars, turns=10, seconds=60.0, tokens=dict(input=10, cache_write=20, cache_read=1000, output=output))


class SignTest(unittest.TestCase):
    def test_worked_examples(self):
        # JetBrains' Caveman test: 8 better, 10 worse; by hand, 2 * (C(18,0) + ... + C(18,8)) / 2^18
        # = 2 * 106762 / 262144 = 0.8145 (they wrote 0.82)
        self.assertEqual(sum(math.comb(18, i) for i in range(9)), 106762)
        self.assertAlmostEqual(stats.sign_test(8, 10), 2 * 106762 / 262144, places=15)
        self.assertEqual(stats.sign_test(10, 8), stats.sign_test(8, 10))
        # 0 better, 5 worse: 2 * 1/32; nothing to compare, and a tie of 9 and 9, give 1
        self.assertEqual(stats.sign_test(0, 5), 0.0625)
        self.assertEqual((stats.sign_test(0, 0), stats.sign_test(9, 9)), (1.0, 1.0))


class Wilcoxon(unittest.TestCase):
    def test_all_one_way(self):
        # ten differences, all up: W+ = 55, and of the 2^10 sign choices only one gives 55
        w = stats.wilcoxon(list(range(1, 11)))
        self.assertEqual((w["n"], w["w_plus"], w["w"], w["method"]), (10, 55, 0, "exact"))
        self.assertEqual(w["p"], 2 / 1024)

    def test_darwin(self):
        # Fisher's worked example of Darwin's plants (scipy.stats.wilcoxon's own example): the
        # two negative ones rank 10 and 14, W- = 24, two-sided p = 0.041259765625
        d = [6, 8, 14, 16, 23, 24, 28, 29, 41, -48, 49, 56, 60, -67, 75]
        w = stats.wilcoxon(d)
        self.assertEqual((w["n"], w["w_minus"], w["w"], w["method"]), (15, 24, 24, "exact"))
        self.assertEqual(w["p"], 0.041259765625)
        # the same by counting every one of the 2^15 sign choices
        low = sum(1 for signs in itertools.product((0, 1), repeat=15) if sum(k + 1 for k, s in enumerate(signs) if s) <= 24)
        self.assertEqual(w["p"], 2 * low / 2 ** 15)

    def test_normal_with_ties_by_hand(self):
        # 30 differences: fifteen of size 1 (ten up, five down) rank 1..15, 8 each; fifteen of 2,
        # all up, rank 16..30, 23 each. W+ = 10*8 + 15*23 = 425; mean 30*31/4 = 232.5; variance
        # 30*31*61/24 - 2*(15^3 - 15)/48 = 2363.75 - 140 = 2223.75
        w = stats.wilcoxon([1] * 10 + [-1] * 5 + [2] * 15)
        self.assertEqual((w["n"], w["w_plus"], w["method"], w["mean"], w["var"]), (30, 425, "normal", 232.5, 2223.75))
        z = (425 - 232.5) / math.sqrt(2223.75)
        self.assertAlmostEqual(w["z"], 4.08217, places=4)
        self.assertAlmostEqual(w["p"], math.erfc(z / math.sqrt(2)), places=15)

    def test_zeros_dropped_and_none_left(self):
        self.assertEqual(stats.wilcoxon([0, 1, 0, 2, 3])["p"], stats.wilcoxon([1, 2, 3])["p"])
        self.assertEqual(stats.wilcoxon([0, 0])["p"], 1.0)


class Report(unittest.TestCase):
    def test_pairs_left_out_and_the_table(self):
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 2.2, score=0.0),
                rec("c", "plain", 0.5), rec("c", "fewer", 0.4, score=0.5, output=50),
                rec("d", "plain", 0.5), rec("d", "fewer", 9.0, clean=False, why="agent execution timed out (AgentTimeoutError)"),
                rec("e", "fewer", 0.3), rec("f", "oracle", None)]
        kept, dropped = stats.pairs(recs)
        self.assertEqual([k[:2] for k in kept], [("a", 1), ("b", 1), ("c", 1)])
        self.assertEqual(dropped, [("d", 1, "fewer: agent execution timed out (AgentTimeoutError)"), ("e", 1, "plain: not run")])
        text = stats.report(recs)
        self.assertIn("Model claude-sonnet-5, effort low, Claude Code 2.1.332; 3 clean pairs, 2 left out.", text)
        self.assertIn("| Measure | Pairs | Plain, median | Fewer, median | Change per task, median | Wilcoxon p (how) | Reading |", text)
        # cost: plain 1.0 2.0 0.5, Fewer 0.8 2.2 0.4: medians 1.000 and 0.800; changes -20% +10%
        # -20%; the differences -0.2 +0.2 -0.1 rank 2.5, 2.5, 1 (a tie): W+ = 2.5, the normal
        # method: mean 3, variance 3.5 - (2^3 - 2)/48 = 3.375, p = erfc(0.5 / sqrt(3.375) / sqrt(2))
        # = 0.785. What would show: the changes' standard deviation sqrt(300) = 17.32, times 2.8,
        # over sqrt(3): 28.0%
        self.assertEqual(stats.p_text(math.erfc(0.5 / math.sqrt(3.375) / math.sqrt(2))), "0.785")
        self.assertIn("| Cost ($) | 3 | 1.000 | 0.800 | -20.0% | 0.785 (normal, 3 nonzero of 3) | no difference shows (a change of about 28.0% or more would likely show) |", text)
        # output: two zero differences dropped, one left: exact, p = 1; the changes 0, 0, -50%:
        # standard deviation sqrt(833.3) = 28.87, times 2.8, over sqrt(3): 46.7%
        self.assertIn("| Output tokens | 3 | 100 | 100 | +0.0% | 1.000 (exact, 1 nonzero of 3) | no difference shows (a change of about 46.7% or more would likely show) |", text)
        self.assertIn("| Turns | 3 | 10 | 10 | +0.0% | 1.000 (all 3 differences zero) | no difference shows |", text)
        self.assertIn("no difference shows means this test cannot tell, not that the two sides are the same", text)
        self.assertIn("zero differences dropped (Wilcoxon's own way), tied sizes given their average rank; exact with 25 or fewer nonzero differences and no ties, else the normal approximation with the tie correction and no continuity correction", text)
        self.assertIn("with Fewer 0 better, 2 worse, 1 tied (sign test p = 0.500)", text)
        self.assertIn("plain $3.50, Fewer $3.40 (-2.9%)", text)
        # (1.0 + 0.8 + 2.0 + 2.2 + 0.5 + 0.4 + 0.5 + 9.0 + 0.3; the oracle's trial is no side's)
        self.assertIn("$16.70 over 9 trials", text)
        self.assertIn("- d (run 1): fewer: agent execution timed out (AgentTimeoutError)\n- e (run 1): plain: not run\n", text)

    def test_requests_ends_starts_and_the_warmup(self):
        # the requests above the turns; a session that ended three times named under the table;
        # the starts a side (Fewer's a written cold, plain's b read less than plain's most); the
        # warm-up's two records in no pair and out of the bill, their dollars apart
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 1.5), rec("c", "plain", 0.5), rec("c", "fewer", 0.4)]
        for r, n, got in zip(recs, (20, 16, 12, 9, 6, 6), ((25387, 0.854), (0, 0.0), (20183, 0.68), (14893, 0.75), (25387, 0.86), (14893, 0.709))):
            r.update(requests=n, results=1, start_read=got[0], start_cached=got[1])
        recs[3].update(results=3, turns=32)
        warm = [dict(rec("a", s, d), run="warmup", requests=1) for s, d in (("plain", 0.11), ("fewer", 0.09))]
        text = stats.report(recs + warm)
        self.assertIn("3 clean pairs, 0 left out.", text)
        # (requests: plain 20, 12, 6, Fewer 16, 9, 6: the changes -20%, -25%, 0)
        self.assertLess(text.index("| Re-read (cache) tokens |"), text.index("| Requests | 3 | 12 | 9 | -20.0% |"))
        self.assertLess(text.index("| Requests | 3 | 12 | 9 | -20.0% |"), text.index("| Turns | 3 | 10 | 10 |"))
        self.assertIn("\nSessions that ended more than once (Claude Code took the session up again, as when a command it had sent to the background ended): "
                      "Turns adds up the turns of every end, Requests counts each model call once: b (Fewer, run 1: 3 ends).\n", text)
        self.assertIn("Starts, plain: the first request's share read from the cache, median 0.854; started cold (read nothing: its start written at the cache-write price) 0 of 3; "
                      "partly (read less than the side's most, 25,387 tokens) 1 (b).", text)
        self.assertIn("Starts, Fewer: the first request's share read from the cache, median 0.709; started cold (read nothing: its start written at the cache-write price) 1 of 3 (a); "
                      "partly (read less than the side's most, 14,893 tokens) 0.", text)
        self.assertIn("Warm-up, in no pair (one request a side before the trials, in the first trial's task: it warms Fewer's start for every task, plain's only for the tasks "
                      "in that task's working folder, so the starts above may still name plain trials partly cold): plain $0.110 (1 requests), Fewer $0.090 (1 requests).", text)
        # (the six trials only: 1.0 + 0.8 + 2.0 + 1.5 + 0.5 + 0.4)
        self.assertIn("$6.20 over 6 trials", text)
        self.assertEqual(stats.pairs(recs + warm), stats.pairs(recs))
        # records from before these counts: the rows and lines say so
        text = stats.report([rec("a", "plain", 1.0), rec("a", "fewer", 0.8)])
        self.assertIn("| Requests | 0 | - | - | - | - | - |", text)
        self.assertNotIn("Sessions that ended more than once", text)
        self.assertIn("Starts, plain: not counted in these records.\nStarts, Fewer: not counted in these records.\n", text)
        self.assertIn("Warm-up: none in these records (a side's first trial may have started cold: the starts above say).", text)

    def test_both_prices_on_a_real_record(self):
        # glm-lake-mendota's two trials in the run of 2026-12-10 with the tasks' skills (their
        # record.json: tokens by kind, Claude Code's own total): the list prices give those totals
        # exactly with every write at the one-hour price ($4 a million), the plan's login's; as a
        # paid key pays ($2.50 a write) they are $0.2007538 and $0.3361248
        plain = dict(rec("glm-lake-mendota", "plain", 0.2279968), tokens=dict(input=30, cache_write=18162, cache_read=549694, output=4535), cache_write_1h=18162)
        fewer = dict(rec("glm-lake-mendota", "fewer", 0.3786108000000001), tokens=dict(input=54, cache_write=28324, cache_read=919784, output=8125), cache_write_1h=28324)
        for r in (plain, fewer):
            self.assertAlmostEqual(stats.priced(r, "write_1h"), r["dollars"], places=12)
        self.assertAlmostEqual(stats.priced(plain, "write_5m"), 0.2007538, places=12)
        self.assertAlmostEqual(stats.priced(fewer, "write_5m"), 0.3361248, places=12)
        text = stats.report([plain, fewer])
        self.assertIn("plain $0.23, Fewer $0.38 (+66.1%).\n\nThis run used a plan's login (CLAUDE_CODE_OAUTH_TOKEN): its records do not name it, but 46,486 of their cache-write tokens "
                      "had the one-hour life, which only a plan's login gets. With it Claude Code wrote the main chat's cache with the one-hour life, at 2 times the input price, "
                      "and the dollars above are that; a paid key (ANTHROPIC_API_KEY, as JetBrains ran) pays the five-minute price, 1.25 times the input price, for every write: the line below.\n\n"
                      "As a paid key pays (every cache write at the five-minute price; re-priced from each trial's tokens by kind at claude-sonnet-5's list prices, a million tokens: "
                      "$2.00 input, $2.50 a cache write, $0.20 a re-read, $10.00 output), over the same 1 pairs: cost per task, median plain $0.201, Fewer $0.336, "
                      "change per task, median +67.4% (Wilcoxon p = 1.000, exact, 1 nonzero of 1); totals plain $0.20, Fewer $0.34 (+67.4%).\n", text)
        # the login named by run.sh; a paid key's run; a model without prices here
        self.assertIn("This run used a plan's login (CLAUDE_CODE_OAUTH_TOKEN). With it", stats.report([dict(plain, login="token"), dict(fewer, login="token")]))
        keyed = [dict(plain, login="key", cache_write_1h=0), dict(fewer, login="key", cache_write_1h=0)]
        self.assertIn("This run used a paid key (ANTHROPIC_API_KEY, as JetBrains ran): every cache write had the five-minute price already", stats.report(keyed))
        self.assertIn("Which login this run used is not in its records", stats.report([rec("a", "plain", 1.0), rec("a", "fewer", 0.8)]))
        other = [dict(plain, model="claude-other-1"), dict(fewer, model="claude-other-1")]
        self.assertIn("As a paid key pays: not re-priced (no list prices or tokens here for claude-other-1).", stats.report(other))

    def test_equal_changes_in_dollars_tie(self):
        # 0.8 - 1.0 and 2.2 - 2.0 are -0.2 and +0.2, but not in binary floating point: rounded,
        # they tie (rank 2.5 each): W+ = 2.5, and the normal method for the tie
        w = stats.wilcoxon([0.8 - 1.0, 2.2 - 2.0, 0.4 - 0.5])
        self.assertEqual((w["n"], w["w_plus"], w["method"], w["var"]), (3, 2.5, "normal", 3.375))
        self.assertAlmostEqual(w["p"], math.erfc(0.5 / math.sqrt(3.375) / math.sqrt(2)), places=15)

    def test_a_side_that_ended_early_but_scored_counts(self):
        # Harbor scores a trial its time limit stopped: the pair stays and its score counts against
        # Fewer; Claude Code gave no dollar total, so the cost row (and the totals) leave that pair
        # out, and the report says so
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", None, score=0.0)]
        recs[3].update(ended="agent execution timed out (AgentTimeoutError)", turns=None)
        text = stats.report(recs)
        self.assertIn("2 clean pairs, 0 left out.", text)
        self.assertIn("| Cost ($) | 1 | 1.000 | 0.800 | -20.0% | 1.000 (exact, 1 nonzero of 1) | no difference shows |", text)
        self.assertIn("| Turns | 1 | 10 | 10 |", text)
        self.assertIn("| Output tokens | 2 | 100 | 100 |", text)
        self.assertIn("with Fewer 0 better, 1 worse, 1 tied", text)
        self.assertIn("over the 1 clean pairs with a dollar total on both sides", text)
        self.assertIn("- b (run 1): fewer: agent execution timed out (AgentTimeoutError); no dollar total from Claude Code, so out of the cost row and the totals only\n", text)

    def test_with_or_without_the_tasks_skills(self):
        # the first line says which; a record from before the skills (no `skills`) had none
        old = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8)]
        self.assertTrue(stats.report(old).startswith("# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, without the tasks' skills\n"))
        self.assertIn("Skills used, plain: not counted in these records.\nSkills used, Fewer: not counted in these records.\n", stats.report(old))
        on = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 2.2), rec("c", "plain", 1.0), rec("c", "fewer", 9.0, clean=False, why="x")]
        for r, calls in zip(on, [(2, 0), (0, 3), (0, 0), (1, 1), (5, 0), (0, 7)]):
            r.update(skills="on", skill_calls=calls[0], fewer_skill_calls=calls[1])
        text = stats.report(on)
        self.assertTrue(text.startswith("# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, with the tasks' skills\n"))
        # said beside the result with the skills (the review of rel13-j2): Fewer's listing by name
        # only is not measured; without them the report is as before
        self.assertIn("\n\nNot measured: Fewer's listing of skills by name only. `fewer install` lists by name only the skills already in Claude Code's folder; in these trials it ran before Harbor copied the task's skills in", text)
        self.assertNotIn("Not measured", stats.report(old))
        # a line a side, over the clean pairs' trials (c is left out)
        self.assertIn("Skills used, plain: the Skill tool 2 times, `fewer skill` 0 times, in 2 of the 2 clean pairs' trials counted (a skill used in 1).\n"
                      "Skills used, Fewer: the Skill tool 1 times, `fewer skill` 4 times, in 2 of the 2 clean pairs' trials counted (a skill used in 2).\n", text)
        # with and without in one report: refused, plainly
        with self.assertRaises(ValueError) as e:
            stats.report(on + [rec("d", "plain", 1.0)])
        self.assertEqual(str(e.exception), "these records mix trials with the tasks' skills and trials without them (skills off and on): compare one kind at a time")
        # the oracle's trials have no side: they mix with nothing
        self.assertTrue(stats.report(on + [dict(rec("f", "oracle", None), skills="off")]).startswith("# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, with the tasks' skills\n"))
        base = tempfile.mkdtemp()
        try:
            path = os.path.join(base, "r.json")
            with open(path, "w", encoding="utf-8") as f:
                f.write("".join(json.dumps(r) + "\n" for r in on + [rec("d", "plain", 1.0)]))
            with self.assertRaises(SystemExit) as e:
                stats.main([path])
            self.assertEqual(str(e.exception.code), "stats.py: these records mix trials with the tasks' skills and trials without them (skills off and on): compare one kind at a time")
        finally:
            shutil.rmtree(base)

    def test_only_the_runs_records_are_read(self):
        # a folder: its own record.json and its subfolders' (the workflow's download, run.sh's
        # out/), never deeper: jobs/ below them is the container's, and a file left there, a
        # record or not even JSON, is not read
        base = tempfile.mkdtemp()
        try:
            for path, text in [(("skb-a-plain-1", "record.json"), json.dumps(rec("a", "plain", 1.0)) + "\n"),
                               (("skb-a-fewer-1", "record.json"), json.dumps(rec("a", "fewer", 0.8)) + "\n"),
                               (("skb-a-fewer-1", "jobs", "a-fewer-1", "a__x", "agent", "record.json"), json.dumps(rec("z", "plain", 1.0)) + "\n" + json.dumps(rec("z", "fewer", 0.1)) + "\n"),
                               (("skb-a-fewer-1", "jobs", "a-fewer-1", "a__x", "verifier", "record.json"), "not json\n")]:
                os.makedirs(os.path.join(base, *path[:-1]), exist_ok=True)
                with open(os.path.join(base, *path), "w", encoding="utf-8") as f:
                    f.write(text)
            recs = stats.load([base])
            self.assertEqual(sorted((r["task"], r["side"]) for r in recs), [("a", "fewer"), ("a", "plain")])
            self.assertIn("1 clean pairs, 0 left out.", stats.report(recs))
            self.assertEqual(len(stats.load([os.path.join(base, "skb-a-plain-1")])), 1)
        finally:
            shutil.rmtree(base)


NONE = dict(input=0, cache_write=0, cache_read=0, output=0)
# collect.py's `fewer_runs` of the paid probe's trial of 2026-12-10 (jpg-ocr-stat, fewer+defer):
# `fewer look` four times, each a Claude Code of its own, with no chat file
OWN = dict(runs=4, kinds=dict(look=4), dollars=0.1170935, in_chats=0, requests=4, tokens=dict(input=8, cache_write=39787, cache_read=0, output=1761),
           other=dict(runs=0, dollars=0.0, tokens=NONE), not_counted=0, spent_nothing=0)
OWN_HEAD = "Fewer's own model runs, %s (`fewer look`, `fewer web`, a helper or workflow command: each starts a Claude Code of its own, as a paid key's login lets it): "
OWN_PRICE = " As a paid key pays (below), a run's tokens are priced with the trial's, at its model's list prices, where the run is one step on the chat's model (`look`) or left a chat file"


class OwnRuns(unittest.TestCase):
    def test_a_line_a_side_under_the_totals_and_none_without_them(self):
        # a Fewer trial whose record counts such runs in its dollars, tokens and requests: the
        # report says so in a line under the totals, and is otherwise the report without them,
        # byte for byte; with no such run in the records it has no such line
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 2.2)]
        before = stats.report(recs)
        self.assertNotIn("Fewer's own model runs", before)
        recs[1]["fewer_runs"] = OWN
        head = OWN_HEAD % "Fewer"
        line = head + "4 runs (look 4) in 1 of the 2 clean pairs' trials, $0.117, counted in the dollars, tokens and requests above: each run's own dollars, its tokens by kind and one request." + OWN_PRICE + "."
        totals = "plain $3.00, Fewer $3.00 (+0.0%).\n"
        self.assertEqual(before.count(totals), 1)
        self.assertEqual(stats.report(recs), before.replace(totals, totals + "\n" + line + "\n"))
        # a run that left a chat file (a helper's: the chat files' count holds its tokens), and a
        # `web` run and a workflow's without one, which keep their own dollars as a paid key pays
        recs[1]["fewer_runs"] = dict(OWN, runs=6, kinds=dict(look=4, helper=1, web=1), in_chats=1, other=dict(runs=1, dollars=0.5, tokens=dict(input=100, cache_write=200, cache_read=0, output=50)))
        recs[3]["fewer_runs"] = dict(OWN, runs=1, kinds=dict(workflow=1), dollars=0.25, other=dict(runs=1, dollars=0.25, tokens=NONE))
        self.assertIn(head + "7 runs (helper 1, look 4, web 1, workflow 1) in 2 of the 2 clean pairs' trials, $0.367, counted in the dollars, tokens and requests above: "
                      "each run's own dollars; the tokens by kind and one request of each of the 6 that left no chat file (the other 1 left one, which the chat files' count holds)." + OWN_PRICE
                      + "; the other 2 keep their own dollars, $0.750 (a line of Fewer's adds up every model its run used, and names none).\n", stats.report(recs))
        # a trial with no dollar total (its time limit stopped it), and a trial out of the pairs
        # (its plain side did not run): which numbers hold their runs
        recs = [rec("a", "plain", 1.0), dict(rec("a", "fewer", None), ended="agent execution timed out (AgentTimeoutError)", fewer_runs=dict(OWN, runs=2, kinds=dict(look=2), dollars=0.05)),
                dict(rec("b", "fewer", 0.5), fewer_runs=dict(OWN, runs=1, kinds=dict(web=1), dollars=0.25))]
        rest = " In this side's trials out of the clean pairs (a bill counts them, no table): 1 run (web 1) in 1 trial, $0.250.\n"
        self.assertIn(head + "2 runs (look 2) in 1 of the 1 clean pairs' trials, $0.050, counted in the dollars, tokens and requests above: each run's own dollars, its tokens by kind and one request. "
                      "Not in the dollars: the $0.050 of 1 of these trials with no dollar total from Claude Code." + OWN_PRICE + "." + rest, stats.report(recs))
        recs[1] = rec("a", "fewer", 0.8)
        self.assertIn(head + "none in the 1 clean pairs' trials." + rest, stats.report(recs))

    def test_a_call_that_left_no_line_is_said(self):
        # collect.py's `no_line`: a trial whose chats hold more calls of `fewer look`, `fewer
        # helper` or `fewer workflow` than its store has lines of that kind (a run that ended
        # without a result writes none, and is in no number): the line names the trial, and the
        # report is otherwise the one without it, byte for byte
        recs = [rec("a", "plain", 1.0), rec("a", "fewer", 0.8), rec("b", "plain", 2.0), rec("b", "fewer", 2.2), rec("c", "fewer", 0.5)]
        before = stats.report(recs)
        recs[1]["fewer_runs"] = dict(OWN, runs=0, kinds=dict(), dollars=0.0, no_line=dict(look=2))
        tail = (" left no line in Fewer's helpers.jsonl. A run that ended without a result (stopped at its time limit, or from outside) writes none, and what it spent is in no number here; "
                "a call that started no run (a file it refused) writes none either.\n")
        totals = "plain $3.00, Fewer $3.00 (+0.0%).\n"
        self.assertEqual(stats.report(recs), before.replace(totals, totals + "\n" + OWN_HEAD % "Fewer" + "none in the 2 clean pairs' trials. Not counted: 2 calls of such a command (look 2) in 1 of this side's trials (a run 1)" + tail))
        # beside runs that are counted, and in a trial out of the pairs; a kind or a number that
        # is none of collect.py's is not said
        recs[3]["fewer_runs"] = dict(OWN, no_line=dict(helper=1, zzz=5, look=-2))
        recs[4]["fewer_runs"] = dict(OWN, runs=0, kinds=dict(), dollars=0.0, no_line=dict(workflow=1))
        self.assertIn("counted in the dollars, tokens and requests above: each run's own dollars, its tokens by kind and one request." + OWN_PRICE
                      + ". Not counted: 4 calls of such a command (helper 1, look 2, workflow 1) in 3 of this side's trials (a run 1, b run 1, c run 1)" + tail, stats.report(recs))
        for r in recs:
            r.pop("fewer_runs", None)
        self.assertEqual(stats.report(recs), before)

    def test_as_a_paid_key_pays(self):
        # the trial's tokens at the list prices (1,000 x $2 + 2,000 x $2.50 + 30,000 x $0.20 + 400
        # x $10, a million: $0.017): a `look` run's tokens are among them, one step on the chat's
        # model; a run that is not (`other`: 100, 200, 0 and 50 tokens, $0.50) keeps its own
        # dollars, its tokens taken out first: $0.0158 + $0.50
        r = dict(rec("a", "fewer", 0.8), tokens=dict(input=1000, cache_write=2000, cache_read=30000, output=400))
        self.assertAlmostEqual(stats.priced(r, "write_5m"), 0.017, places=12)
        self.assertEqual(stats.priced(dict(r, fewer_runs=OWN), "write_5m"), stats.priced(r, "write_5m"))
        r["fewer_runs"] = dict(OWN, other=dict(runs=1, dollars=0.5, tokens=dict(input=100, cache_write=200, cache_read=0, output=50)))
        self.assertAlmostEqual(stats.priced(r, "write_5m"), 0.5158, places=12)
        # the probe's trial: its record's tokens with the four runs', at claude-sonnet-5's list
        # prices, are its dollars with theirs ($0.1302778 + $0.1170935)
        probe = dict(rec("jpg-ocr-stat", "fewer", 0.24737130000000002), tokens=dict(input=30, cache_write=59823, cache_read=250769, output=4760), fewer_runs=OWN)
        self.assertAlmostEqual(stats.priced(probe, "write_5m"), 0.2473713, places=12)

    def test_the_readme_says_it(self):
        # bench/README.md, where the report's lines are described and where the login is chosen
        with open(os.path.join(HERE, "..", "README.md"), encoding="utf-8") as f:
            readme = f.read()
        flat = lambda a, b: " ".join(readme[readme.index(a):readme.index(b)].split())  # noqa: E731
        told = flat("- **The report** (`stats.py`", "The tests are written out and checked")
        for said in ["**Fewer's own runs**: with a paid key `fewer look`, `fewer web`, `fewer helper` and `fewer workflow` each start a Claude Code of their own, whose cost is in no total of the trial's own Claude Code",
                     "collect.py adds every such run that wrote its line, from that line (the store's helpers.jsonl; `fewer_runs` in the record), to the trial's dollars",
                     "Not every run writes a line: one that ended without a result (stopped at its 300 seconds, by the Bash tool's time limit, or a helper that gave none) writes none",
                     "what such a run spent is in no number", "its record says how many more (`no_line`) and that line of the report names the trial; it stays in its pair",
                     "Under the totals a line a side says how many such runs, in how many trials, their dollars, and that the numbers above count them"]:
            self.assertIn(said, told)
        choose = flat("`login` (`key`", "One trial a job.")
        for said in ["With `key`, Fewer's own commands can start a Claude Code of their own on the Fewer side", "and their cost is counted in that trial's dollars, tokens and requests",
                     "With `token`, Claude Code 2.1.332 keeps the login from the commands it runs: such a run cannot log in, spends nothing and is not counted"]:
            self.assertIn(said, choose)

    def test_under_an_arms_totals(self):
        recs = Arms().recs()
        before = stats.report(recs)
        self.assertNotIn("Fewer's own model runs", before)
        ran = next(r for r in recs if r["side"] == "fewer+defer" and r["task"] == "b")
        ran["fewer_runs"] = OWN
        text = stats.report(recs)
        # under the arm's totals against plain and against Fewer, and nowhere else: the report is
        # the one without the runs, with that line twice
        line = "\n" + OWN_HEAD % "Fewer+defer" + "4 runs (look 4) in 1 of the 3 clean pairs' trials, $0.117, counted in the dollars, tokens and requests above: each run's own dollars, its tokens by kind and one request.\nLeft out: none.\n"
        self.assertEqual(text.count(line), 2)
        self.assertEqual(text.replace(line, "\nLeft out: none.\n"), before)
        self.assertNotIn("Fewer's own model runs", text[:text.index("## The arm defer")])
        # Fewer's own trial: in the main part (with how a paid key's price counts them: that line
        # is the main part's) and under each arm's totals against Fewer
        del ran["fewer_runs"]
        next(r for r in recs if r["side"] == "fewer" and r["task"] == "a")["fewer_runs"] = OWN
        text = stats.report(recs)
        self.assertEqual((text.count(OWN_HEAD % "Fewer"), text.count(OWN_PRICE), text[:text.index("## The arm defer")].count(OWN_HEAD % "Fewer" + "4 runs (look 4) in 1 of the 3 clean pairs' trials")), (3, 1, 1))


class Arms(unittest.TestCase):
    """Made-up records of a run with two arms: plain, Fewer, fewer+defer and fewer+defer-nolist, three
    tasks."""

    def recs(self):
        out = []
        # (request 1's cache read and the dollars a side: plain 5,000 and $0.40, Fewer 3,000,
        # defer 2,000, defer-nolist 1,000; ten requests each)
        for side, read, dollars in [("plain", 5000, 0.40), ("fewer", 3000, 0.36), ("fewer+defer", 2000, 0.34), ("fewer+defer-nolist", 1000, 0.30)]:
            for i, task in enumerate(["a", "b", "c"]):
                r = rec(task, side, dollars + i / 100)
                arm = side[len("fewer+"):] if side.startswith("fewer+") else ""
                r.update(arms="defer defer-nolist", arm=arm, arm_lines={"defer": ["defer_tools = on"], "defer-nolist": ["defer_tools = on", "defer_list = off"]}.get(arm, []),
                         arm_check="ok 1 lines" if arm else None, requests=10, start_read=read, start_cached=0.9, start_write=100 + i,
                         toolsearch_calls=1 if arm and i == 0 else 0, toolsearch_loaded=["Agent"] if arm and i == 0 else [],
                         api_refused=None if side == "plain" else 0, final_output=40 + i)
                out.append(r)
        return out

    def test_the_arms_tables_sizes_and_sure_part(self):
        recs = self.recs()
        # the arm defer-nolist's check failed on task c: out of its pairs, never counted
        bad = next(r for r in recs if r["side"] == "fewer+defer-nolist" and r["task"] == "c")
        bad.update(arm_check="FAIL the line \"defer_list = off\" is in C 0 times, not once", clean=False, why="the arm check failed: FAIL x")
        text = stats.report(recs)
        # plain against Fewer: the report of those two sides alone, as before arms, then the arms
        alone = [dict((k, v) for k, v in r.items() if k not in ("arms", "arm", "arm_lines", "arm_check")) for r in recs if r["side"] in ("plain", "fewer")]
        before = stats.report(alone)
        # (but for the bill line, which then says it counts plain and Fewer only)
        said = before.replace("The bill, every trial of these records with a dollar total (the left-out ones too)",
                              "The bill, every plain and Fewer trial of these records with a dollar total (the left-out ones too; each arm's bill in its own part)")
        self.assertNotEqual(said, before)
        self.assertTrue(text.startswith(said[:-1] + "\n\n## The arm defer: Fewer with `defer_tools = on` in its config\n"), text)
        for said in ["### Fewer+defer against Plain: 3 clean pairs, 0 left out", "### Fewer+defer against Fewer: 3 clean pairs, 0 left out",
                     "## The arm defer-nolist: Fewer with `defer_tools = on` and `defer_list = off` in its config",
                     "good in 2 of its 3 trials", "### Fewer+defer-nolist against Plain: 2 clean pairs, 1 left out", "- c (run 1): fewer+defer-nolist: the arm check failed: FAIL x",
                     "| Measure | Pairs | Plain, median | Fewer+defer-nolist, median |", "| Measure | Pairs | Fewer, median | Fewer+defer-nolist, median |",
                     "| Cost ($) | 2 | 0.405 | 0.305 | -24.7% |",
                     "- Plain, 3 clean trials: request 1's cache read, median 5,000; its cache write, median 101; ToolSearch called in 0 of 3 trials counted (loaded: nothing); the API refused - (no plugin log); the final message's output tokens, median 41.",
                     "- Fewer+defer-nolist, 2 clean trials: request 1's cache read, median 1,000; its cache write, median 100.5; ToolSearch called in 1 of 2 trials counted (loaded: Agent in 1); the API refused 0 requests, by the plugin's log of 2 trials;",
                     # (Fewer: (3,000 - 5,000) x 10 requests x $0.2 a million = -$0.004, of plain's median $0.41)
                     "times plain's median requests a task (10), at the cache-read price ($0.20 a million tokens), as a percent of plain's median dollars ($0.410)",
                     "Fewer -1.0% (-2,000 tokens a request, $-0.0040 a task); Fewer+defer -1.5% (-3,000 tokens a request, $-0.0060 a task); Fewer+defer-nolist -2.0% (-4,000"]:
            self.assertIn(said, text)
        self.assertNotIn("fewer+", before)

    def test_the_main_part_counts_plain_and_fewer_only(self):
        # records that do not name the login, with one-hour cache writes on every side: the main
        # part's login line counts plain's and Fewer's six trials only, and its bill says it
        # counts those two sides ($0.40 + $0.41 + $0.42 + $0.36 + $0.37 + $0.38)
        recs = self.recs()
        for r in recs:
            r["cache_write_1h"] = 1000
        text = stats.report(recs)
        main = text[:text.index("## The arm defer")]
        self.assertIn("its records do not name it, but 6,000 of their cache-write tokens had the one-hour life", main)
        self.assertIn("\nThe bill, every plain and Fewer trial of these records with a dollar total (the left-out ones too; each arm's bill in its own part): $2.34 over 6 trials.\n", main)
        self.assertIn("The arm's bill, every trial of it with a dollar total (the left-out ones too): $1.05 over 3 trials.", text)

    def test_the_sure_part_is_the_same_however_warm_plains_start(self):
        # plain's start partly warm (3,000 more tokens read, 3,000 fewer written, as 5 of plain's 10
        # starts in the run of 2026-12-10 were): the start's size, read plus written, is the same,
        # and so is the sure part
        cold, warm = self.recs(), self.recs()
        for r in warm:
            if r["side"] == "plain":
                r.update(start_read=r["start_read"] - 3000, start_write=r["start_write"] + 3000)
        part = lambda t: t[t.index("The sure part"):]  # noqa: E731
        self.assertEqual(part(stats.report(warm)), part(stats.report(cold)))
        self.assertIn("each side's median request-1 start, its cache read plus its cache write (the same however warm the cache was), less plain's", part(stats.report(cold)))
        self.assertIn("Fewer -1.0% (-2,000 tokens a request, $-0.0040 a task); Fewer+defer -1.5% (-3,000 tokens a request, $-0.0060 a task)", part(stats.report(cold)))

    def test_mixed_records_are_refused(self):
        recs = self.recs()
        # a record of a run without arms among them
        old = dict((k, v) for k, v in recs[0].items() if k != "arms")
        with self.assertRaisesRegex(ValueError, "mix trials of a run with arms"):
            stats.report(recs + [dict(old, task="d")])
        # an arm's trial without its check in its record
        with self.assertRaisesRegex(ValueError, "without its arm's check"):
            stats.report([dict((k, v) for k, v in r.items() if k != "arm_check" or r["side"] != "fewer+defer-nolist") for r in recs])
        # an arm the run did not ask for, and runs with other arms
        with self.assertRaisesRegex(ValueError, "without its arm's check in its record, or of an arm"):
            stats.report(recs + [dict(recs[-1], side="fewer+other", arm="other")])
        with self.assertRaisesRegex(ValueError, "runs with other arms"):
            stats.report(recs + [dict(recs[0], arms="defer-nolist", task="d")])
        # a warm-up (plain and Fewer only, no arms) is no mix
        stats.report(recs + [dict(rec("a", "fewer", 0.01), run="warmup")])


class Lists(unittest.TestCase):
    def test_ten_is_its_draw(self):
        out = set(["bike-rebalance", "fix-druid-loophole-cve", "earthquake-phase-association", "fix-erlang-ssh-cve", "gravitational-wave-detection",
                   "parallel-tfidf-search", "setup-fuzzing-py", "latex-formula-extraction", "organize-messy-files", "syzkaller-ppdev-syzlang"])
        tasks = names("tasks.txt")
        self.assertEqual((len(tasks), len(set(tasks)), tasks == sorted(tasks)), (87, 87, True))
        pool = [t for t in tasks if t not in out]
        self.assertEqual(len(pool), 77)
        self.assertEqual(names("ten.txt"), sorted(random.Random(20261209).sample(pool, 10)))

    def test_the_plan(self):
        env = dict(SKB_STEP="ten", SKB_EFFORT="low", SKB_MODEL="claude-sonnet-5", SKB_TASKS="", SKB_LOGIN="key")
        ten = names("ten.txt")
        got = plan.plan(env)["include"]
        self.assertEqual(got[:2], [dict(task=ten[0], side="plain", run=1), dict(task=ten[0], side="fewer", run=1)])
        self.assertEqual(len(got), 20)
        # the warm-ups run in the first trial's task
        self.assertEqual(plan.warmup(plan.plan(env)), ten[0])
        self.assertEqual(plan.warmup(plan.plan(dict(env, SKB_TASKS="lean4-proof edit-pdf"))), "lean4-proof")
        self.assertEqual(len(plan.plan(dict(env, SKB_STEP="ten3"))["include"]), 60)
        self.assertEqual(len(plan.plan(dict(env, SKB_STEP="pass"))["include"]), 174)
        self.assertEqual(plan.plan(dict(env, SKB_STEP="oracle", SKB_TASKS=" lean4-proof  edit-pdf "))["include"],
                         [dict(task="lean4-proof", side="oracle", run=1), dict(task="edit-pdf", side="oracle", run=1)])
        for k, v, said in [("SKB_STEP", "wiring", "step"), ("SKB_EFFORT", "max", "effort"), ("SKB_MODEL", "claude sonnet", "model"), ("SKB_MODEL", "gpt-5", "model"),
                           ("SKB_LOGIN", "both", "login"), ("SKB_TASKS", "edit-pdf nosuch", "nosuch"), ("SKB_TASKS", "edit-pdf edit-pdf", "twice"),
                           ("SKB_TASKS", "$(id)", "$(id)")]:
            with self.assertRaises(ValueError) as e:
                plan.plan(dict(env, **dict([(k, v)])))
            self.assertIn(said, str(e.exception))

    def test_the_oracle_report(self):
        recs = [rec("a", "oracle", None), rec("b", "oracle", None, score=0.0, clean=False, why="no score"), rec("c", "oracle", None, score=None, clean=False, why="environment setup failed (DockerError)")]
        text = stats.report(recs)
        self.assertIn("The oracle (each task's own solution, no model): 1 of 3 tasks passed (score 1).", text)
        self.assertIn("- b: score 0.0\n- c: environment setup failed (DockerError)\n", text)


if __name__ == "__main__":
    unittest.main()
