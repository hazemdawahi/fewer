"""The JetBrains-style comparison of SkillsBench trials, task by task: Fewer against plain Claude
Code on the same tasks.
    python3 stats.py [--csv FILE] RECORDS...     (files of collect.py's JSON lines, or folders
                                                  searched for record.json)
The pairs: a task's run with a clean trial on both sides; a pair that did not run clean on
either side is left out of both, named with the reason. Per measure the median on each side, the
median change per task in percent, and a two-sided Wilcoxon signed-rank test on the differences
(exact up to 25 nonzero differences without ties, else the normal approximation with the tie
correction); the score: better, worse and tied, with a two-sided exact sign test. The totals only
on a second line (one runaway trial can flip a total). Its first line says whether the trials had
the tasks' skills (a record without `skills`, from before they were given, had none); records that
mix trials with and without them are refused. A line a side counts the calls of the Skill tool and
of `fewer skill`. The requests (one model call each: what the bill follows) above the turns; under
the table, the trials whose session ended more than once (their turns added up). Under the totals,
which login the run used and the same medians and totals as a paid key pays (every cache write at
the five-minute price, from each trial's tokens by kind at its model's list prices: PRICES). A line
a side for the starts (how many trials' first request read nothing from the cache, or less than the
side's most) and one for the warm-up (run=warmup: one request a side before the trials, in no pair,
its dollars apart). The report is Markdown, on the standard output. With arms in the records
(sides fewer+NAME: Fewer with an arm's lines in its config, run.sh), after all of that, from
those two sides only as before (its bill line then says it counts plain and Fewer only): for each arm the same table against plain and against Fewer (pairs
by task and run, both trials clean: an arm's trial is clean only with its check's good verdict);
then the sizes, a line a side, and the sure part (arithmetic on the recorded tokens). Records that
mix trials of a run with arms (collect.py's `arms`) and trials without, or an arm's trial without
its check, are refused. Without arms the report is what it was before arms, byte for byte. Where a
side's trials ran commands of Fewer's that start a Claude Code of their own (collect.py's
`fewer_runs`: `fewer look`, `fewer web`, `fewer helper`, `fewer workflow`), a line under the
totals says how many, in how many trials, their dollars, and that the dollars, tokens and requests
above count them (and how the line "As a paid key pays" prices them), and names the trials whose
chats hold more calls of such a command than their store has lines (`no_line`: a run that ended
without a result writes none, and is in no number); with no such run or call in the records the
report is what it was before them, byte for byte. Python 3.9 and the standard library
only."""

import csv
import json
import math
import os
import statistics
import sys

# (key, name in the report): the dollars from Claude Code's own total, the tokens by kind
MEASURES = (
    ("dollars", "Cost ($)"),
    ("output", "Output tokens"),
    ("input", "New input tokens"),
    ("cache_write", "Cache-write tokens"),
    ("cache_read", "Re-read (cache) tokens"),
    ("requests", "Requests"),
    ("turns", "Turns"),
    ("seconds", "Agent time (s)"),
)
SIDES = ("plain", "fewer")
SIDE_NAMES = dict(plain="plain", fewer="Fewer")
# a warm-up's record (run.sh SIDE TASK warmup): in no pair, its dollars apart
WARMUP = "warmup"
# list prices, dollars a million tokens, as Claude Code's own totals bill them (they give every
# trial's total of the two runs of 2026-12-10 from its tokens): input, a cache write with the
# one-hour life (a plan's login gives it to the main chat), one with the five-minute life (a paid
# key: every write), a cache read, output
PRICES = {"claude-sonnet-5": dict(input=2.0, write_1h=4.0, write_5m=2.5, read=0.2, output=10.0)}
# an arm's side (run.sh fewer+NAME: the Fewer side with the arm's lines in Fewer's config)
ARM = "fewer+"


def side_name(s):
    """A side's name in the arms' part of the report: Plain, Fewer, Fewer+NAME."""
    return dict(plain="Plain", fewer="Fewer").get(s) or "Fewer+" + str(s)[len(ARM):]


def value(rec, key):
    v = (rec.get("tokens") or dict()).get(key) if key in ("output", "input", "cache_write", "cache_read") else rec.get(key)
    return v if isinstance(v, (int, float)) and not isinstance(v, bool) else None


def ranks(values):
    """The ranks of VALUES (1 up), ties given their average rank; and the sizes of the ties."""
    order = sorted(range(len(values)), key=lambda i: values[i])
    r, ties, i = [0.0] * len(values), [], 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and values[order[j + 1]] == values[order[i]]:
            j += 1
        for k in range(i, j + 1):
            r[order[k]] = (i + j) / 2 + 1
        if j > i:
            ties.append(j - i + 1)
        i = j + 1
    return r, ties


def wilcoxon(diffs):
    """The two-sided Wilcoxon signed-rank test (zero differences dropped): a dict with n (the
    nonzero differences), w_plus, w_minus, w (the smaller), p and how p was found. Each difference
    is rounded to 9 decimals first, so that equal changes in dollars tie as they are (0.8 - 1.0 and
    2.2 - 2.0 differ in binary floating point)."""
    d = [x for x in (round(x, 9) for x in diffs) if x != 0]
    n = len(d)
    if n == 0:
        return dict(n=0, w_plus=0.0, w_minus=0.0, w=0.0, p=1.0, method="none")
    r, ties = ranks([abs(x) for x in d])
    w_plus = sum(rk for rk, x in zip(r, d) if x > 0)
    w_minus = n * (n + 1) / 2 - w_plus
    out = dict(n=n, w_plus=w_plus, w_minus=w_minus, w=min(w_plus, w_minus))
    if n <= 25 and not ties:
        # the exact distribution of W+: how many of the 2^n sign choices give each sum of ranks
        ways = [1] + [0] * (n * (n + 1) // 2)
        for k in range(1, n + 1):
            for s in range(len(ways) - 1, k - 1, -1):
                ways[s] += ways[s - k]
        low = sum(ways[: int(min(w_plus, w_minus)) + 1])
        out.update(p=min(1.0, 2 * low / 2 ** n), method="exact")
    else:
        mean = n * (n + 1) / 4
        var = n * (n + 1) * (2 * n + 1) / 24 - sum(t ** 3 - t for t in ties) / 48
        z = (w_plus - mean) / math.sqrt(var) if var > 0 else 0.0
        out.update(p=math.erfc(abs(z) / math.sqrt(2)), method="normal", mean=mean, var=var, z=z)
    return out


def sign_test(better, worse):
    """The two-sided exact sign test (ties left out): the binomial with p = 1/2."""
    n = better + worse
    if n == 0:
        return 1.0
    tail = sum(math.comb(n, i) for i in range(min(better, worse) + 1))
    return min(1.0, 2 * tail / 2 ** n)


def load(paths):
    """The records: a file of JSON lines as given; in a folder, its own record.json and its
    subfolders' (where run.sh and the workflow's download put them), never deeper: below them is
    jobs/, which the container writes, and nothing there is read as a record."""
    recs = []
    for p in paths:
        files = [p]
        if os.path.isdir(p):
            near = [os.path.join(p, "record.json")] + sorted(os.path.join(p, n, "record.json") for n in os.listdir(p))
            files = [f for f in near if os.path.isfile(f)]
        for f in files:
            with open(f, encoding="utf-8") as fh:
                recs.extend(json.loads(line) for line in fh if line.strip())
    return recs


def pairs(recs, two=SIDES):
    """The clean pairs (task, run, plain's record, Fewer's record: TWO's first side's and its
    second's), and the left-out ones (task, run, the reason), each in the order of task and run."""
    by = dict()
    for r in recs:
        if r.get("side") in two and r.get("run") != WARMUP:
            by.setdefault((r.get("task"), int(r.get("run") or 1)), dict()).setdefault(r["side"], []).append(r)
    kept, dropped = [], []
    for key in sorted(by):
        sides, why = by[key], []
        for s in two:
            got = sides.get(s, [])
            if len(got) != 1:
                why.append("%s: %s" % (s, "not run" if not got else "%d trials, not one" % len(got)))
            elif not got[0].get("clean"):
                why.append("%s: %s" % (s, got[0].get("why") or "not clean"))
        if why:
            dropped.append((key[0], key[1], "; ".join(why)))
        else:
            kept.append((key[0], key[1], sides[two[0]][0], sides[two[1]][0]))
    return kept, dropped


def number(v, key):
    if v is None:
        return "-"
    if key == "dollars":
        return "%.3f" % v
    return "%.1f" % v if v != int(v) else "{:,}".format(int(v))


def p_text(p):
    return "< 0.001" if p < 0.001 else "%.3f" % p


def change(p, f):
    return (f - p) / p * 100 if p else None


def oracle(recs):
    """The oracle step's report: which tasks built and passed with their own solution."""
    ran = sorted((r for r in recs if r.get("side") == "oracle"), key=lambda r: str(r.get("task")))
    passed = [r for r in ran if r.get("clean") and value(r, "score") == 1]
    lines = ["", "The oracle (each task's own solution, no model): %d of %d tasks passed (score 1)." % (len(passed), len(ran))]
    lines += ["- %s: %s" % (r.get("task"), "score %s" % value(r, "score") if r.get("clean") or value(r, "score") is not None else r.get("why")) for r in ran if r not in passed]
    return lines


def skills_of(recs):
    """Whether the two sides' trials had the tasks' skills: "on" or "off" (a record without
    `skills`, from before they were given, had none). Records that mix the two are refused."""
    kinds = sorted(set(r.get("skills") or "off" for r in recs if r.get("side") in SIDES))
    if len(kinds) > 1:
        raise ValueError("these records mix trials with the tasks' skills and trials without them (skills %s): compare one kind at a time" % " and ".join(kinds))
    return kinds[0] if kinds else "off"


# Fewer's own listing of skills by name only, not measured with the tasks' skills: `fewer install`
# lists by name only (skillOverrides) the skills already in Claude Code's folder, and in a trial it
# runs before Harbor copies the task's skills in (skills-check.sh fails a trial where one is named)
NAME_ONLY = ("Not measured: Fewer's listing of skills by name only. `fewer install` lists by name only the skills already in Claude Code's folder; "
             "in these trials it ran before Harbor copied the task's skills in, so both sides got them listed with their descriptions. "
             "A person who installs Fewer with such skills already there gets them listed by name only: these results do not show that setup.")


def skill_lines(kept):
    """A line a side: the calls of the Skill tool and of `fewer skill` (Bash calls that start with
    it) in the clean pairs' trials."""
    lines = []
    for i, s in enumerate(SIDES):
        rs = [pair[2 + i] for pair in kept]
        counted = [r for r in rs if isinstance(r.get("skill_calls"), int) and isinstance(r.get("fewer_skill_calls"), int)]
        if not counted:
            lines.append("Skills used, %s: not counted in these records." % SIDE_NAMES[s])
            continue
        used = sum(1 for r in counted if r["skill_calls"] + r["fewer_skill_calls"] > 0)
        lines.append("Skills used, %s: the Skill tool %d times, `fewer skill` %d times, in %d of the %d clean pairs' trials counted (a skill used in %d)." % (
            SIDE_NAMES[s], sum(r["skill_calls"] for r in counted), sum(r["fewer_skill_calls"] for r in counted), len(counted), len(rs), used))
    return lines


def runs_of(rec):
    """A trial's count of Fewer's own model runs (collect.py's `fewer_runs`: one for each line of
    its store's helpers.jsonl), or None when it ran none."""
    got = rec.get("fewer_runs")
    return got if isinstance(got, dict) and value(got, "runs") else None


def no_line_of(rec):
    """By kind, a trial's Bash calls of `fewer look`, `fewer helper` and `fewer workflow` more than
    the lines of that kind in its store's helpers.jsonl (collect.py's `fewer_runs`, `no_line`), or
    None when it has none."""
    got = rec.get("fewer_runs")
    got = got.get("no_line") if isinstance(got, dict) else None
    got = dict((k, n) for k, n in got.items() if k in ("look", "helper", "workflow") and isinstance(n, int) and not isinstance(n, bool) and n > 0) if isinstance(got, dict) else None
    return got or None


def priced(rec, write):
    """The trial's dollars from its tokens by kind at its model's list prices, every cache write at
    the price WRITE (write_5m: as a paid key pays; write_1h); None without the prices or tokens.
    Fewer's own runs are in those tokens (collect.py's `fewer_runs`): a `look` run is one step on
    the chat's model, priced with them; a run of another kind that left no chat file (its `other`:
    a line of helpers.jsonl names no model and adds up every model its run used) keeps its own
    dollars, its tokens taken out first."""
    price = PRICES.get(rec.get("model"))
    got = [value(rec, k) for k in ("input", "cache_write", "cache_read", "output")]
    if not price or None in got:
        return None
    other = (runs_of(rec) or dict()).get("other")
    other = other if isinstance(other, dict) and value(other, "runs") else None
    if other:
        got = [g - (value(other, k) or 0) for g, k in zip(got, ("input", "cache_write", "cache_read", "output"))]
    dollars = (got[0] * price["input"] + got[1] * price[write] + got[2] * price["read"] + got[3] * price["output"]) / 1e6
    return dollars + (value(other, "dollars") or 0) if other else dollars


def runs_lines(kept, names, recs, sides, price=False):
    """Under a table's totals, a line for each of its two sides (NAMES in the report, SIDES in the
    records) whose trials ran commands of Fewer's that start a Claude Code of their own (`fewer
    look`, `fewer web`, `fewer helper`, `fewer workflow`: with a paid key, which Claude Code gives
    to the commands it runs): how many runs, by kind, in how many of the clean pairs' trials (KEPT),
    their dollars, and how the numbers above count them (collect.py's `fewer_runs`); then the same
    for the side's trials of RECS out of those pairs, which only a bill counts. PRICE: also how
    the line "As a paid key pays" prices them. Last, the side's trials of RECS whose chats hold more
    calls of `fewer look`, `fewer helper` or `fewer workflow` than their store has lines of that
    kind (collect.py's `no_line`): how many calls, and the trials by name (the first five). A side
    whose trials ran none and have no such call has no line: the report is then what it was before
    these runs were counted."""
    lines = []

    def said(rs):
        runs, kinds = [runs_of(r) for r in rs], dict()
        for g in runs:
            for k, n in (g.get("kinds") or dict()).items():
                kinds[k] = kinds.get(k, 0) + n
        n = sum(g["runs"] for g in runs)
        return "%d run%s (%s)" % (n, "" if n == 1 else "s", ", ".join("%s %d" % kn for kn in sorted(kinds.items()))), sum(value(g, "dollars") or 0 for g in runs)
    for i, (name, side) in enumerate(zip(names, sides)):
        mine = [pair[2 + i] for pair in kept]
        had = [r for r in mine if runs_of(r)]
        rest = [r for r in recs if r.get("side") == side and runs_of(r) and not any(r is m for m in mine)]
        gone = [r for r in recs if r.get("side") == side and no_line_of(r)]
        if not had and not rest and not gone:
            continue
        line = "Fewer's own model runs, %s (`fewer look`, `fewer web`, a helper or workflow command: each starts a Claude Code of its own, as a paid key's login lets it): " % name
        if had:
            runs = [runs_of(r) for r in had]
            total, chats = sum(g["runs"] for g in runs), sum(value(g, "in_chats") or 0 for g in runs)
            how = "each run's own dollars, its tokens by kind and one request" if not chats else (
                "each run's own dollars; the tokens by kind and one request of each of the %d that left no chat file "
                "(the other %d left one, which the chat files' count holds)" % (total - chats, chats))
            line += "%s in %d of the %d clean pairs' trials, $%.3f, counted in the dollars, tokens and requests above: %s." % (said(had)[0], len(had), len(mine), said(had)[1], how)
            lost = [r for r in had if value(r, "dollars") is None]
            if lost:
                line += " Not in the dollars: the $%.3f of %d of these trials with no dollar total from Claude Code." % (said(lost)[1], len(lost))
            if price:
                others = [g["other"] for g in runs if isinstance(g.get("other"), dict) and value(g["other"], "runs")]
                line += (" As a paid key pays (below), a run's tokens are priced with the trial's, at its model's list prices, where the run is one step on the chat's model (`look`) "
                         "or left a chat file%s." % ("" if not others else "; the other %d keep their own dollars, $%.3f (a line of Fewer's adds up every model its run used, and names none)" % (
                             sum(o["runs"] for o in others), sum(value(o, "dollars") or 0 for o in others))))
        else:
            line += "none in the %d clean pairs' trials." % len(mine)
        if rest:
            line += " In this side's trials out of the clean pairs (a bill counts them, no table): %s in %d trial%s, $%.3f." % (said(rest)[0], len(rest), "" if len(rest) == 1 else "s", said(rest)[1])
        if gone:
            kinds = dict()
            for r in gone:
                for k, n in no_line_of(r).items():
                    kinds[k] = kinds.get(k, 0) + n
            n = sum(kinds.values())
            line += (" Not counted: %d call%s of such a command (%s) in %d of this side's trials (%s%s) left no line in Fewer's helpers.jsonl. A run that ended without a result "
                     "(stopped at its time limit, or from outside) writes none, and what it spent is in no number here; a call that started no run (a file it refused) writes none either." % (
                         n, "" if n == 1 else "s", ", ".join("%s %d" % kn for kn in sorted(kinds.items())), len(gone),
                         ", ".join("%s run %s" % (r.get("task"), r.get("run")) for r in gone[:5]), "" if len(gone) <= 5 else ", and %d more" % (len(gone) - 5)))
        lines.append(line)
    return lines


def login_line(recs):
    """Which login the run used (run.sh's `login`; else what the writes' life shows) and what a
    paid key pays."""
    logins = sorted(set(r.get("login") for r in recs if r.get("login")))
    hours = [r.get("cache_write_1h") for r in recs]
    known = [h for h in hours if isinstance(h, int)]
    key = "a paid key (ANTHROPIC_API_KEY, as JetBrains ran) pays the five-minute price, 1.25 times the input price, for every write"
    if logins == ["token"] or (not logins and sum(known) > 0):
        said = "" if logins else ": its records do not name it, but %s of their cache-write tokens had the one-hour life, which only a plan's login gets" % "{:,}".format(sum(known))
        return ("This run used a plan's login (CLAUDE_CODE_OAUTH_TOKEN)%s. With it Claude Code wrote the main chat's cache with the one-hour life, "
                "at 2 times the input price, and the dollars above are that; %s: the line below." % (said, key))
    if logins == ["key"] or (not logins and recs and len(known) == len(hours)):
        return "This run used a paid key (ANTHROPIC_API_KEY, as JetBrains ran): every cache write had the five-minute price already, so the line below is the dollars above, re-priced from the tokens."
    return "Which login this run used is not in its records: a plan's login pays the one-hour price (2 times the input price) for the main chat's cache writes; %s: the line below." % key


def at_key_price(kept):
    """The cost row's pairs (a dollar total on both sides) re-priced as a paid key pays: the
    medians, the change per task, the Wilcoxon test and the totals, in one line."""
    paid = [(a, b) for _, _, a, b in kept if value(a, "dollars") is not None and value(b, "dollars") is not None]
    both = [(priced(a, "write_5m"), priced(b, "write_5m")) for a, b in paid]
    unpriced = sorted(set(str(r.get("model")) for a, b in paid for r in (a, b) if priced(r, "write_5m") is None))
    if not both or unpriced:
        return "As a paid key pays: not re-priced (%s)." % ("no pairs with a dollar total" if not both else "no list prices or tokens here for " + " ".join(unpriced))
    pcts = [c for c in (change(a, b) for a, b in both) if c is not None]
    w = wilcoxon([b - a for a, b in both])
    how = "%s, %d nonzero of %d" % (w["method"], w["n"], len(both)) if w["n"] else "all %d differences zero" % len(both)
    tp, tf = sum(a for a, _ in both), sum(b for _, b in both)
    model = paid[0][0].get("model")
    p = PRICES[model]
    return ("As a paid key pays (every cache write at the five-minute price; re-priced from each trial's tokens by kind at %s's list prices, a million tokens: "
            "$%.2f input, $%.2f a cache write, $%.2f a re-read, $%.2f output), over the same %d pairs: cost per task, median plain $%.3f, Fewer $%.3f, "
            "change per task, median %s (Wilcoxon p = %s, %s); totals plain $%.2f, Fewer $%.2f (%s)." % (
                model, p["input"], p["write_5m"], p["read"], p["output"], len(both), statistics.median(a for a, _ in both), statistics.median(b for _, b in both),
                "%+.1f%%" % statistics.median(pcts) if pcts else "-", p_text(w["p"]), how, tp, tf, "%+.1f%%" % change(tp, tf) if tp else "-"))


def start_lines(kept):
    """A line a side: the clean pairs' trials whose first request read nothing from the cache
    (cold: its start written at the cache-write price) or less than the side's most (partly)."""
    lines = []
    for i, s in enumerate(SIDES):
        got = [(k[0], k[1], k[2 + i]) for k in kept]
        got = [(t, run, r) for t, run, r in got if isinstance(r.get("start_read"), int) and value(r, "start_cached") is not None]
        if not got:
            lines.append("Starts, %s: not counted in these records." % SIDE_NAMES[s])
            continue
        most = max(r["start_read"] for _, _, r in got)
        named = lambda ts: " (%s)" % ", ".join("%s%s" % (t, "" if run == 1 else " run %d" % run) for t, run in ts) if ts else ""  # noqa: E731
        cold = [(t, run) for t, run, r in got if r["start_read"] == 0]
        partly = [(t, run) for t, run, r in got if 0 < r["start_read"] < most]
        lines.append("Starts, %s: the first request's share read from the cache, median %.3f; started cold (read nothing: its start written at the cache-write price) %d of %d%s; partly (read less than the side's most, %s tokens) %d%s." % (
            SIDE_NAMES[s], statistics.median(value(r, "start_cached") for _, _, r in got), len(cold), len(got), named(cold), "{:,}".format(most), len(partly), named(partly)))
    return lines


def warmup_line(warm):
    """The warm-up's dollars a side, apart: in no pair."""
    if not warm:
        return "Warm-up: none in these records (a side's first trial may have started cold: the starts above say)."
    parts = []
    for s in SIDES:
        rs = [r for r in warm if r.get("side") == s]
        d = [value(r, "dollars") for r in rs]
        n = [value(r, "requests") for r in rs]
        parts.append("%s %s (%s)" % (SIDE_NAMES[s], "$%.3f" % sum(x for x in d if x is not None) if any(x is not None for x in d) else "no dollar total",
                                     "%d requests" % sum(x for x in n if x is not None) if any(x is not None for x in n) else "not run" if not rs else "requests not counted"))
    return ("Warm-up, in no pair (one request a side before the trials, in the first trial's task: it warms Fewer's start for every task, plain's only for the tasks "
            "in that task's working folder, so the starts above may still name plain trials partly cold): %s." % ", ".join(parts))


def report(recs):
    warm = [r for r in recs if r.get("run") == WARMUP]
    recs = [r for r in recs if r.get("run") != WARMUP]
    if any(r.get("side") == "oracle" for r in recs) and not any(r.get("side") in SIDES for r in recs):
        return "\n".join(["# SkillsBench, the JetBrains-style test: the oracle step"] + oracle(recs)) + "\n"
    skills = skills_of(recs)
    arms = arms_of(recs)
    kept, dropped = pairs(recs)
    first = next((r for r in recs if r.get("side") in SIDES), dict())
    lines = [
        "# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, %s the tasks' skills" % ("with" if skills == "on" else "without"),
        "",
        "Model %s, effort %s, Claude Code %s; %d clean pairs, %d left out." % (first.get("model", "-"), first.get("effort", "-"), first.get("claude_code", "-"), len(kept), len(dropped)),
        "",
    ] + table(kept, ("Plain", "Fewer"))
    again = sorted((str(r.get("task")), SIDE_NAMES[r["side"]], r.get("run") or 1, r["results"]) for r in recs
                   if r.get("side") in SIDES and isinstance(r.get("results"), int) and r["results"] > 1)
    if again:
        lines += ["", "Sessions that ended more than once (Claude Code took the session up again, as when a command it had sent to the background ended): "
                  "Turns adds up the turns of every end, Requests counts each model call once: %s." % "; ".join("%s (%s, run %s: %d ends)" % a for a in again)]
    lines += ["", "How to read it: Pairs, the clean pairs with the measure on both sides. A p below 0.05: a difference shows; else "
              "no difference shows means this test cannot tell, not that the two sides are the same. The change that would likely "
              "show (80% of the time at p < 0.05) is a rough guide: 2.8 times the standard deviation of the changes per task, over "
              "the square root of their number. Wilcoxon: the differences rounded to 9 decimals, zero differences dropped "
              "(Wilcoxon's own way), tied sizes given their average rank; exact with 25 or fewer nonzero differences and no ties, "
              "else the normal approximation with the tie correction and no continuity correction."]
    better, worse, tied, p = quality(kept)
    lines += ["", "Quality (the task's own score, 0 to 1): with Fewer %d better, %d worse, %d tied (sign test p = %s)." % (better, worse, tied, p_text(p))]
    lines += [""] + skill_lines(kept)
    if skills == "on":
        # (said beside the result: what the Fewer side's setup leaves out)
        lines += ["", NAME_ONLY]
    paid = [(value(a, "dollars"), value(b, "dollars")) for _, _, a, b in kept]
    paid = [(a, b) for a, b in paid if a is not None and b is not None]
    tp, tf = sum(a for a, _ in paid), sum(b for _, b in paid)
    lines += ["", "Totals over the %d clean pairs with a dollar total on both sides (a second line only: one runaway trial can flip a total): plain $%.2f, Fewer $%.2f (%s)." % (len(paid), tp, tf, "%+.1f%%" % change(tp, tf) if tp else "-")]
    # (a line a side whose trials ran commands of Fewer's that start a Claude Code of their own;
    # none ran: nothing here)
    for line in runs_lines(kept, [SIDE_NAMES[s] for s in SIDES], recs, SIDES, price=True):
        lines += ["", line]
    # (the login of plain's and Fewer's trials: an arm's trials are in their own part)
    lines += ["", login_line([r for r in recs if not str(r.get("side") or "").startswith(ARM)]), "", at_key_price(kept)]
    # a side that ended early in a way Harbor still scores (collect.py's `ended`) counts as it
    # scored: named here, and where Claude Code gave no dollar total, out of the cost row only
    early = ["- %s (run %d): %s: %s%s" % (task, run, s, r["ended"], "" if value(r, "dollars") is not None else "; no dollar total from Claude Code, so out of the cost row and the totals only")
             for task, run, a, b in kept for s, r in zip(SIDES, (a, b)) if r.get("ended")]
    if early:
        lines += ["", "Kept, though a side ended early (Harbor still runs the task's tests and holds the score valid: it counts against that side):"] + early
    bill = [value(r, "dollars") for r in recs if r.get("side") in SIDES]
    lines += ["", "The bill, every %strial of these records with a dollar total (the left-out ones too%s): $%.2f over %d trials." % (
        "plain and Fewer " if arms else "", "; each arm's bill in its own part" if arms else "", sum(b for b in bill if b is not None), len(bill))]
    lines += [""] + start_lines(kept) + ["", warmup_line(warm)]
    lines += ["", "Left out (a pair that did not run clean on either side is left out of both):" if dropped else "Left out: none."]
    lines += ["- %s (run %d): %s" % d for d in dropped]
    # (with arms only: what follows is new; above, plain against Fewer as before arms)
    for name in arms:
        lines += arm_section(recs, name)
    if arms:
        lines += size_lines(recs, list(SIDES) + [ARM + a for a in arms], first.get("model"))
    return "\n".join(lines) + "\n"


def table(kept, names):
    """The table of the measures over the pairs KEPT, its two sides named NAMES (the first the one
    the change is from)."""
    lines = ["| Measure | Pairs | %s, median | %s, median | Change per task, median | Wilcoxon p (how) | Reading |" % names, "|---|---|---|---|---|---|---|"]
    for key, name in MEASURES:
        both = [(value(a, key), value(b, key)) for _, _, a, b in kept]
        both = [(a, b) for a, b in both if a is not None and b is not None]
        if not both:
            lines.append("| %s | 0 | - | - | - | - | - |" % name)
            continue
        pcts = [c for c in (change(a, b) for a, b in both) if c is not None]
        w = wilcoxon([b - a for a, b in both])
        how = "%s, %d nonzero of %d" % (w["method"], w["n"], len(both)) if w["n"] else "all %d differences zero" % len(both)
        spread = statistics.stdev(pcts) if len(pcts) > 1 else 0
        reading = "a difference shows" if w["p"] < 0.05 else "no difference shows" + (
            " (a change of about %.1f%% or more would likely show)" % (2.8 * spread / math.sqrt(len(pcts))) if spread else "")
        lines.append("| %s | %d | %s | %s | %s | %s (%s) | %s |" % (
            name, len(both), number(statistics.median(a for a, _ in both), key), number(statistics.median(b for _, b in both), key),
            "%+.1f%%" % statistics.median(pcts) if pcts else "-", p_text(w["p"]), how, reading))
    return lines


def quality(kept):
    """The scores of the pairs KEPT: the second side better, worse, tied, and the sign test's p."""
    scored = [(value(a, "score"), value(b, "score")) for _, _, a, b in kept]
    scored = [(a, b) for a, b in scored if a is not None and b is not None]
    better = sum(1 for a, b in scored if b > a)
    worse = sum(1 for a, b in scored if b < a)
    return better, worse, len(scored) - better - worse, sign_test(better, worse)


def arms_of(recs):
    """The arms of these records (their sides fewer+NAME), in the order their `arms` names them.
    Refused: records that mix trials of a run with arms (collect.py's `arms`, which run.sh gives
    every trial of a run with SKB_ARMS) and trials without, runs with other arms, and an arm's trial
    whose record has no arm check (`arm_check`) or names another arm."""
    said = sorted(set(str(r.get("arms")) for r in recs if "arms" in r))
    if said and any("arms" not in r for r in recs):
        raise ValueError("these records mix trials of a run with arms (each with its arm's check) and trials without: compare one run at a time")
    if len(said) > 1:
        raise ValueError("these records are of runs with other arms (%s): compare one run at a time" % " and ".join(repr(a) for a in said))
    arms = said[0].split() if said else []
    for r in recs:
        side = str(r.get("side") or "")
        if side.startswith(ARM) and (side[len(ARM):] not in arms or r.get("arm") != side[len(ARM):] or "arm_check" not in r):
            raise ValueError("a trial of the side %s (task %s, run %s) without its arm's check in its record, or of an arm the run did not ask for: refused" % (side, r.get("task"), r.get("run")))
    return arms


def arm_section(recs, name):
    """The arm NAME: its lines and checks, its table against plain and against Fewer as shipped
    (pairs by task and run, both trials clean), the score, the totals and the pairs left out."""
    side = ARM + name
    rs = [r for r in recs if r.get("side") == side]
    said = next((r.get("arm_lines") for r in rs if r.get("arm_lines")), None)
    good = sum(1 for r in rs if str(r.get("arm_check") or "").startswith("ok "))
    lines = ["", "## The arm %s: Fewer with %s in its config" % (name, " and ".join("`%s`" % x for x in said) if said else "the arm's lines (not in these records)"), "",
             "Its check (each of the arm's lines in the container's Fewer config once, before Claude Code started): good in %d of its %d trials; "
             "a trial without it did not run: never counted as the arm or as Fewer." % (good, len(rs))]
    for other in SIDES:
        kept, dropped = pairs(recs, (other, side))
        lines += ["", "### %s against %s: %d clean pairs, %d left out" % (side_name(side), side_name(other), len(kept), len(dropped)), ""]
        lines += table(kept, (side_name(other), side_name(side)))
        better, worse, tied, p = quality(kept)
        paid = [(value(a, "dollars"), value(b, "dollars")) for _, _, a, b in kept]
        paid = [(a, b) for a, b in paid if a is not None and b is not None]
        ta, tb = sum(a for a, _ in paid), sum(b for _, b in paid)
        lines += ["", "Quality: with the arm %d better, %d worse, %d tied (sign test p = %s). Totals over the %d pairs with a dollar total on both sides: %s $%.2f, %s $%.2f (%s)." % (
            better, worse, tied, p_text(p), len(paid), side_name(other), ta, side_name(side), tb, "%+.1f%%" % change(ta, tb) if ta else "-")]
        lines += runs_lines(kept, (side_name(other), side_name(side)), recs, (other, side))
        lines += ["Left out: none." if not dropped else "Left out:"] + ["- %s (run %d): %s" % d for d in dropped]
    bill = [value(r, "dollars") for r in rs]
    lines += ["", "The arm's bill, every trial of it with a dollar total (the left-out ones too): $%.2f over %d trials." % (sum(b for b in bill if b is not None), len(bill))]
    return lines


def size_lines(recs, sides, model):
    """SIZES, a line a side over its clean trials (collect.py's reading of the chat records and the
    plugin's log); then the sure part: each side's median request-1 start (its cache read plus its
    cache write, the same however warm the cache was) less plain's, times plain's median requests a
    task, at the cache-read price, as a percent of plain's median dollars."""
    lines = ["", "## Sizes, a line a side (its clean trials; from the chat records and the plugin's log, as collect.py reads the tokens)", ""]
    med = dict()
    for s in sides:
        rs = [r for r in recs if r.get("side") == s and r.get("clean") and r.get("run") != WARMUP]

        def median(key):
            got = [value(r, key) for r in rs]
            got = [v for v in got if v is not None]
            return statistics.median(got) if got else None
        starts = [(value(r, "start_read"), value(r, "start_write")) for r in rs]
        starts = [a + b for a, b in starts if a is not None and b is not None]
        med[s] = (statistics.median(starts) if starts else None, median("requests"), median("dollars"), median("start_read"))
        counted = [r for r in rs if isinstance(r.get("toolsearch_calls"), int)]
        loaded = dict()
        for r in counted:
            for t in r.get("toolsearch_loaded") or []:
                loaded[t] = loaded.get(t, 0) + 1
        refused = [r["api_refused"] for r in rs if isinstance(r.get("api_refused"), int)]
        lines.append("- %s, %d clean trials: request 1's cache read, median %s; its cache write, median %s; ToolSearch called in %s; the API refused %s; the final message's output tokens, median %s." % (
            side_name(s), len(rs), number(med[s][3], "tokens"), number(median("start_write"), "tokens"),
            ("%d of %d trials counted (loaded: %s)" % (sum(1 for r in counted if r["toolsearch_calls"] > 0), len(counted), ", ".join("%s in %d" % (t, n) for t, n in sorted(loaded.items())) or "nothing")) if counted else "- (not counted)",
            ("%d requests, by the plugin's log of %d trials" % (sum(refused), len(refused))) if refused else "- (no plugin log)", number(median("final_output"), "tokens")))
    read, req, dollars, _ = med.get("plain", (None, None, None, None))
    price = (PRICES.get(model) or dict()).get("read")
    parts = []
    for s in sides:
        if s == "plain":
            continue
        if None in (med[s][0], read, req) or not price or not dollars:
            parts.append("%s not counted" % side_name(s))
            continue
        d = (med[s][0] - read) * req * price / 1e6
        parts.append("%s %+.1f%% (%s tokens a request, $%+.4f a task)" % (side_name(s), d / dollars * 100, "{:+,.0f}".format(med[s][0] - read), d))
    lines += ["", "The sure part (arithmetic on the recorded tokens, not a measured difference: each side's median request-1 start, its cache read plus its cache write "
              "(the same however warm the cache was), less plain's, "
              "times plain's median requests a task (%s), at the cache-read price (%s a million tokens), as a percent of plain's median dollars (%s): "
              "the part that moves neither with how many requests the model happens to make nor with how warm the cache was; what a switch moves "
              "from written to read, or within the start, is not in it): %s." % (
                  number(req, "requests"), "$%.2f" % price if price else "not known for %s" % model, "$%.3f" % dollars if dollars else "-", "; ".join(parts))]
    return lines


def write_csv(path, recs):
    kept, _ = pairs(recs)
    keys = ["score"] + [k for k, _ in MEASURES]
    with open(path, "w", newline="", encoding="utf-8") as f:
        out = csv.writer(f)
        out.writerow(["task", "run"] + ["%s_%s" % (s, k) for k in keys for s in SIDES])
        for task, run, a, b in kept:
            out.writerow([task, run] + [value(r, k) for k in keys for r in (a, b)])


def main(argv):
    csv_path = None
    if argv[:1] == ["--csv"] and len(argv) > 1:
        csv_path, argv = argv[1], argv[2:]
    if not argv:
        sys.exit("usage: python3 stats.py [--csv FILE] RECORDS...")
    recs = load(argv)
    try:
        text = report(recs)
    except ValueError as e:
        sys.exit("stats.py: %s" % e)
    sys.stdout.write(text)
    if csv_path:
        write_csv(csv_path, recs)


if __name__ == "__main__":
    main(sys.argv[1:])
