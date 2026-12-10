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
of `fewer skill`. The report is Markdown, on the standard output. Python 3.9 and the standard
library only."""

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
    ("turns", "Turns"),
    ("seconds", "Agent time (s)"),
)
SIDES = ("plain", "fewer")
SIDE_NAMES = dict(plain="plain", fewer="Fewer")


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


def pairs(recs):
    """The clean pairs (task, run, plain's record, Fewer's record), and the left-out ones (task,
    run, the reason), each in the order of task and run."""
    by = dict()
    for r in recs:
        if r.get("side") in SIDES:
            by.setdefault((r.get("task"), int(r.get("run") or 1)), dict()).setdefault(r["side"], []).append(r)
    kept, dropped = [], []
    for key in sorted(by):
        sides, why = by[key], []
        for s in SIDES:
            got = sides.get(s, [])
            if len(got) != 1:
                why.append("%s: %s" % (s, "not run" if not got else "%d trials, not one" % len(got)))
            elif not got[0].get("clean"):
                why.append("%s: %s" % (s, got[0].get("why") or "not clean"))
        if why:
            dropped.append((key[0], key[1], "; ".join(why)))
        else:
            kept.append((key[0], key[1], sides["plain"][0], sides["fewer"][0]))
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


def report(recs):
    if any(r.get("side") == "oracle" for r in recs) and not any(r.get("side") in SIDES for r in recs):
        return "\n".join(["# SkillsBench, the JetBrains-style test: the oracle step"] + oracle(recs)) + "\n"
    skills = skills_of(recs)
    kept, dropped = pairs(recs)
    first = next((r for r in recs if r.get("side") in SIDES), dict())
    lines = [
        "# SkillsBench, the JetBrains-style test: Fewer against plain Claude Code, %s the tasks' skills" % ("with" if skills == "on" else "without"),
        "",
        "Model %s, effort %s, Claude Code %s; %d clean pairs, %d left out." % (first.get("model", "-"), first.get("effort", "-"), first.get("claude_code", "-"), len(kept), len(dropped)),
        "",
        "| Measure | Pairs | Plain, median | Fewer, median | Change per task, median | Wilcoxon p (how) | Reading |",
        "|---|---|---|---|---|---|---|",
    ]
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
    lines += ["", "How to read it: Pairs, the clean pairs with the measure on both sides. A p below 0.05: a difference shows; else "
              "no difference shows means this test cannot tell, not that the two sides are the same. The change that would likely "
              "show (80% of the time at p < 0.05) is a rough guide: 2.8 times the standard deviation of the changes per task, over "
              "the square root of their number. Wilcoxon: the differences rounded to 9 decimals, zero differences dropped "
              "(Wilcoxon's own way), tied sizes given their average rank; exact with 25 or fewer nonzero differences and no ties, "
              "else the normal approximation with the tie correction and no continuity correction."]
    scored = [(value(a, "score"), value(b, "score")) for _, _, a, b in kept]
    scored = [(a, b) for a, b in scored if a is not None and b is not None]
    better = sum(1 for a, b in scored if b > a)
    worse = sum(1 for a, b in scored if b < a)
    lines += ["", "Quality (the task's own score, 0 to 1): with Fewer %d better, %d worse, %d tied (sign test p = %s)." % (better, worse, len(scored) - better - worse, p_text(sign_test(better, worse)))]
    lines += [""] + skill_lines(kept)
    if skills == "on":
        # (said beside the result: what the Fewer side's setup leaves out)
        lines += ["", NAME_ONLY]
    paid = [(value(a, "dollars"), value(b, "dollars")) for _, _, a, b in kept]
    paid = [(a, b) for a, b in paid if a is not None and b is not None]
    tp, tf = sum(a for a, _ in paid), sum(b for _, b in paid)
    lines += ["", "Totals over the %d clean pairs with a dollar total on both sides (a second line only: one runaway trial can flip a total): plain $%.2f, Fewer $%.2f (%s)." % (len(paid), tp, tf, "%+.1f%%" % change(tp, tf) if tp else "-")]
    # a side that ended early in a way Harbor still scores (collect.py's `ended`) counts as it
    # scored: named here, and where Claude Code gave no dollar total, out of the cost row only
    early = ["- %s (run %d): %s: %s%s" % (task, run, s, r["ended"], "" if value(r, "dollars") is not None else "; no dollar total from Claude Code, so out of the cost row and the totals only")
             for task, run, a, b in kept for s, r in zip(SIDES, (a, b)) if r.get("ended")]
    if early:
        lines += ["", "Kept, though a side ended early (Harbor still runs the task's tests and holds the score valid: it counts against that side):"] + early
    bill = [value(r, "dollars") for r in recs if r.get("side") in SIDES]
    lines += ["", "The bill, every trial of these records with a dollar total (the left-out ones too): $%.2f over %d trials." % (sum(b for b in bill if b is not None), len(bill))]
    lines += ["", "Left out (a pair that did not run clean on either side is left out of both):" if dropped else "Left out: none."]
    lines += ["- %s (run %d): %s" % d for d in dropped]
    return "\n".join(lines) + "\n"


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
