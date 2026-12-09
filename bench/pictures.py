#!/usr/bin/env python3
"""The benchmark's pictures and the README's numbers, by script, from the committed results.

    python3 bench/pictures.py            rewrite every number and picture that differs
    python3 bench/pictures.py --check    change nothing; exit 1 naming each number or picture that differs
    python3 bench/pictures.py --results DIR   (the folder holding the work folders; default bench/results)

Reads every work folder under bench/results (a folder = one round) and groups the runs by what the
files say: setup.json's model and Claude Code version (and Fewer's, where it says), never a folder's name.
bench.py's own load() and totals() do the adding; nothing is added up twice here. Standard library only.

To add or change a picture: one entry in PICTURES below (file, title, what it shows: the model(s), the
tasks, the setups, and the drawing function's name). A picture whose rows are not in the results is left
as it is ("not in the results: kept"); the numbers in README.md sit between <!--n:NAME-->...<!--/n-->.
"""
import copy, glob, json, os, re, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import bench  # noqa: E402

OPUS, SONNET, HAIKU, FABLE = "claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5", "claude-fable-5-2"
EVERYDAY = tuple(bench.MAIN)

# One entry a picture. draw: the function that draws it (below); model(s): setup.json's model; tasks and
# setups: the rows it needs (a picture is drawn only when all of them are in the results); labels: short
# names for tasks (where bench.NAMES is too long for the picture).
PICTURES = [
    dict(file="benchmark", title="Tokens used on the same tasks", draw="main", models=(OPUS,), tasks=EVERYDAY, setups=("claude", "fewer")),
    dict(file="bench-tasks", title="Each task, before and after", draw="tasks", models=(OPUS,), tasks=EVERYDAY, setups=("claude", "fewer")),
    dict(file="bench-models", title="fewer tokens, on every Claude model", draw="models", models=(OPUS, SONNET, HAIKU, FABLE), tasks=EVERYDAY, setups=("claude", "fewer")),
    # (drawn by hand today: its per-message curve is not drawn by code yet; kept as it is)
    dict(file="bench-workday", title="A long workday", draw=None, models=(OPUS,), tasks=("L3",), setups=("claude", "fewer", "fewer-clear")),
    dict(file="bench-tools", title="Other tools, on the same 9 jobs", draw="tools", models=(OPUS,), tasks=EVERYDAY,
         setups=("claude", "fewer", "concise", "rtk", "caveman", "headroom", "context-mode")),
    dict(file="bench-agents", title="Long jobs with helpers", draw="tasks", models=(OPUS,), tasks=("A1", "A2", "A3", "M1", "M2", "W1"), setups=("claude", "fewer-plugin"),
         labels=dict(A1="One helper: fix 10 bugs, review 40 files", A2="One helper: read 40 files, then early ones",
                     A3="The same 40-file review asked again", M1="Helpers review 20 files at once", M2="A workflow of helpers",
                     W1="A long chat with a command and a helper"), alt_title="Long jobs with helpers, Claude Code alone then with Fewer's plugin"),
    dict(file="bench-fable", title="Dollars on the 9 everyday jobs", draw="fable", models=(FABLE, OPUS), tasks=EVERYDAY, setups=("claude", "fewer")),
    dict(file="headline", title="Fewer in numbers", draw="headline", models=(OPUS,), tasks=EVERYDAY, setups=("claude", "fewer")),
    dict(file="before-after", title="One job, before and after", draw="before_after", models=(OPUS,), tasks=("T9",), setups=("claude", "fewer")),
]

LIGHT = dict(ink="#1F2937", mute="#6B7280", bar="#D1D5DB", teal="#0D9488", rule="#E5E7EB", deep="#9CA3AF", mint="#5EEAD4", card="#F3F4F6")
DARK = dict(ink="#E6EDF3", mute="#9CA3AF", bar="#484F58", teal="#2DD4BF", rule="#30363D", deep="#6E7681", mint="#115E59", card="#161B22")
# (the main picture's own greys)
MAIN_LIGHT = dict(LIGHT, bar="#9CA3AF")
MAIN_DARK = dict(DARK, ink="#E5E7EB", bar="#6B7280", rule="#374151")
FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"


# ---------------------------------------------------------------- the results

class Round:
    """One work folder: its setup.json, its runs (bench.load) and whether it is clean (no run ended in an error)."""

    def __init__(self, path):
        self.path = path
        self.name = os.path.basename(os.path.normpath(path))
        sp = os.path.join(path, "setup.json")
        self.setup = slurp(sp, True) if os.path.exists(sp) else dict()
        self.got = bench.load(path)
        self.raw = dict()
        self.clean = True
        rd = os.path.join(path, "results")
        for fn in sorted(os.listdir(rd)):
            if not fn.endswith(".json"):
                continue
            res = slurp(os.path.join(rd, fn), True)
            t, rest = fn[:-5].split("-", 1)
            s, _ = rest.rsplit("-", 1)
            self.raw.setdefault((t, s), []).append((fn[:-5], res))
            if res.get("error") or res.get("is_error"):
                self.clean = False
        self.facts = slurp(os.path.join(path, "facts.json"), True)

    @property
    def model(self):
        return self.setup.get("model")

    @property
    def version(self):
        return self.setup.get("claude_code")

    @property
    def fewer(self):
        # (bench.py's own names in a run's setup.json: "fewer", what fewer --version said, and
        # "commit"; the commit said short)
        said = [str(self.setup.get("fewer") or ""), str(self.setup.get("commit") or "")[:7]]
        return " ".join(s for s in said if s and s != "unknown") or None


def scan(results):
    """Every work folder under RESULTS: (rounds, notes)."""
    rounds, notes = [], []
    for d in sorted(glob.glob(os.path.join(results, "*"))):
        if not (os.path.isdir(os.path.join(d, "results")) and os.path.exists(os.path.join(d, "facts.json"))):
            continue
        r = Round(d)
        if not r.model or not r.version:
            notes.append("%s: no model or Claude Code version in its setup.json: left out" % r.name)
        elif not r.clean:
            notes.append("%s: a run ended in an error (%s, %s): left out, never drawn" % (r.name, bench_name(r.model), r.version))
        else:
            rounds.append(r)
    return rounds, notes


class Group:
    """The clean rounds of one model (and of one Claude Code version, the one with most runs): their runs together."""

    def __init__(self, model, rounds, notes):
        mine = [r for r in rounds if r.model == model]
        versions = dict()
        for r in mine:
            versions.setdefault((r.version, r.fewer), []).append(r)
        self.model, self.rounds, self.version, self.fewer = model, [], None, None
        if versions:
            best = max(versions, key=lambda v: sum(len(x) for r in versions[v] for x in r.got.values()))
            self.rounds = versions[best]
            self.version, self.fewer = best
            for v, rs in versions.items():
                if v != best:
                    notes.append("%s: %s, Claude Code %s, Fewer %s: not added to the runs of Claude Code %s, Fewer %s" % (", ".join(r.name for r in rs), bench_name(model), v[0], v[1] or "?", best[0], best[1] or "?"))
        self._pool()

    def _pool(self):
        self.got = dict()
        for r in self.rounds:
            for k, v in r.got.items():
                self.got.setdefault(k, []).extend(v)
        self.systems = sorted(set(r.setup.get("system") for r in self.rounds if r.setup.get("system")))

    def only(self, tasks, setups):
        """The same group with only the rounds that ran all of these (a picture that sets setups side by side)."""
        sub = copy.copy(self)
        sub.rounds = self.of_rounds(tasks, setups)
        sub._pool()
        return sub

    def has(self, tasks, setups):
        return all(self.got.get((t, s)) for t in tasks for s in setups)

    def of_rounds(self, tasks, setups):
        return [r for r in self.rounds if all(r.got.get((t, s)) for t in tasks for s in setups)]

    def runs(self, tasks, setups):
        return sum(len(self.got.get((t, s), [])) for t in tasks for s in setups)

    def right(self, tasks, setups):
        return sum(x[1] for t in tasks for s in setups for x in self.got.get((t, s), [])), self.runs(tasks, setups)


def bench_name(mid):
    """claude-opus-5-5 -> Claude Opus 5.5"""
    p = [x for x in mid.split("-") if x != "claude"]
    return "Claude %s %s" % (" ".join(x.capitalize() for x in p if not x.isdigit()), ".".join(x for x in p if x.isdigit()))


def short_name(mid):
    return bench_name(mid)[len("Claude "):]


# ---------------------------------------------------------------- small words and numbers

def pct(alone, mine):
    return round(100 * (1 - mine / alone))


def rng(vals, suffix="%"):
    """87.3, 87.5, 93.1 -> 87–93%; rounds that agree to the percent but not to the tenth: 88.1–88.4%; all the same: 88%"""
    lo, hi = min(vals), max(vals)
    if round(lo) == round(hi):
        return ("%.1f–%.1f%s" % (lo, hi, suffix)) if len(vals) > 1 and abs(hi - lo) >= 0.05 and round(lo, 1) != round(hi, 1) else "%d%s" % (round(lo), suffix)
    return "%d–%d%s" % (round(lo), round(hi), suffix)


def slurp(path, as_json=False):
    with open(path) as fh:
        return json.load(fh) if as_json else fh.read()


def kilo(n):
    return "%d" % n if n < 1000 else "%.1fM" % (n / 1e6) if round(n / 1e3) >= 1000 else "%dK" % round(n / 1e3)


def comma(n):
    return "{:,}".format(int(n))


def said(mine, alone):
    """Signed words for one number against Claude Code alone's: 89% fewer, 41% more (a decrease is good)."""
    p = round(100 * (1 - mine / alone))
    return "%d%% fewer" % p if p >= 0 else "%d%% more" % -p


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def systems_say(systems):
    return " and ".join(systems) if systems else "GitHub's"


def runs_each(g, tasks, setup):
    ns = set(len(g.got.get((t, setup), [])) for t in tasks)
    return ns.pop() if len(ns) == 1 else None


def right_say(ok, n, both=False):
    return ("Every answer was right%s." % (" both ways" if both else "")) if ok == n else "Right answers: %d of %d." % (ok, n)


class Svg:
    def __init__(self, w, h, title, desc, pal):
        self.w, self.h, self.pal = w, h, pal
        self.out = ['<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d" role="img" aria-labelledby="t d">' % (w, h, w, h),
                    '<title id="t">%s</title>' % esc(title), '<desc id="d">%s</desc>' % esc(desc), '<g font-family="%s">' % FONT]

    def text(self, x, y, s, size, fill, weight=None, anchor=None, mono=False):
        self.out.append('<text x="%s" y="%s" font-size="%s"%s%s%s fill="%s">%s</text>' % (
            x, y, size, ' font-weight="%s"' % weight if weight else "", ' text-anchor="%s"' % anchor if anchor else "",
            ' font-family="%s"' % MONO if mono else "", fill, esc(s)))

    def rect(self, x, y, w, h, rx, fill, extra=""):
        self.out.append('<rect x="%s" y="%s" width="%s" height="%s" rx="%s" fill="%s"%s/>' % (x, y, w, h, rx, fill, extra))

    def line(self, x1, y1, x2, y2, stroke, width=1, extra=""):
        self.out.append('<line x1="%s" y1="%s" x2="%s" y2="%s" stroke="%s" stroke-width="%s"%s/>' % (x1, y1, x2, y2, stroke, width, extra))

    def raw(self, s):
        self.out.append(s)

    def done(self):
        # (the main picture's file ends without a newline, as it always did; the others with one)
        return "\n".join(self.out + ["</g></svg>"]) + ("" if self.pal in (MAIN_LIGHT, MAIN_DARK) else "\n")


def legend(sv, x1, x2, y=74):
    p = sv.pal
    sv.rect(x1, y, 14, 10, 2, p["bar"])
    sv.text(x1 + 20, y + 9, "Claude Code alone", 12, p["mute"])
    sv.rect(x2, y, 14, 10, 2, p["teal"])
    sv.text(x2 + 20, y + 9, "with Fewer", 12, p["teal"], 600)
    sv.out[-4:] = [sv.out[-4] + sv.out[-3], sv.out[-2] + sv.out[-1]]


def small_stats(g, tasks, setups):
    """Words for the footer: the runs a task, the rounds."""
    n = runs_each(g, tasks, setups[0])
    return n, len(g.of_rounds(tasks, setups))


# ---------------------------------------------------------------- the pictures; each: (svg light, svg dark, alt) or None

def draw_main(e, groups, pal):
    g = groups[0]
    code = [t for t in e["tasks"] if t not in bench.WEB]
    web = [t for t in e["tasks"] if t in bench.WEB]
    cols = [("%d code tasks" % len(code), code, 305), ("%d web tasks" % len(web), web, 600)]
    ok, n = g.right(e["tasks"], e["setups"])
    sub = "%d real Claude Code runs (%s) on clean %s machines; %s" % (n, bench_name(g.model), systems_say(g.systems), "every answer right" if ok == n else "%d of %d answers right" % (ok, n))
    vals = [(bench.summed(g.got, ts, "claude"), bench.summed(g.got, ts, "fewer")) for _, ts, _ in cols]
    desc_bits = ["Code tasks: Fewer %s tokens (%d%% fewer than Claude Code alone, %s)" % (comma(vals[0][1]), pct(*vals[0]), comma(vals[0][0])),
                 "web tasks: Fewer %s (%d%% fewer than %s)" % (comma(vals[1][1]), pct(*vals[1]), comma(vals[1][0]))]
    desc = "%d real Claude Code runs. %s." % (n, "; ".join(desc_bits))
    alt = "%s. %s." % (e["title"], "; ".join(desc_bits))
    out = []
    for p in pal:
        sv = Svg(880, 182, e["title"], desc, p)
        sv.text(20, 30, e["title"], 20, p["ink"], 700)
        sv.text(860, 30, "lower is better", 13, p["mute"], anchor="end")
        sv.text(20, 54, sub, 13, p["mute"])
        for (name, _, x), (a, m) in zip(cols, vals):
            sv.text(x, 92, name, 13, p["ink"], 700)
            sv.line(x, 102, x, 170, p["rule"])
        sv.text(20, 127, "Claude Code alone", 13, p["ink"], 400)
        for (name, _, x), (a, m) in zip(cols, vals):
            sv.rect(x + 1, 115, 190, 16, 3, p["bar"])
            sv.text(x + 198, 127, kilo(a), 12, p["mute"], 400)
        sv.text(20, 159, "With Fewer", 13, p["ink"], 700)
        for (name, _, x), (a, m) in zip(cols, vals):
            w = round(190 * m / a)
            sv.rect(x + 1, 147, w, 16, 3, p["teal"])
            sv.text(x + 1 + w + 7, 159, "%s  ·  %d%% fewer" % (kilo(m), pct(a, m)), 12, p["teal"], 700)
        out.append(sv.done())
    return out[0], out[1], alt


def task_label(e, t):
    return e.get("labels", dict()).get(t) or bench.NAMES[t]


def draw_tasks(e, groups, pal):
    g = groups[0]
    a_s, m_s = e["setups"]
    rows = sorted(e["tasks"], key=lambda t: -bench.median_of(g.got[(t, a_s)]))
    med = {t: (bench.median_of(g.got[(t, a_s)]), bench.median_of(g.got[(t, m_s)])) for t in rows}
    top = max(a for a, _ in med.values())
    tot_a, tot_m = bench.summed(g.got, rows, a_s), bench.summed(g.got, rows, m_s)
    title = e.get("alt_title") and e["title"] or e["title"]
    ok_a, n_a = g.right(rows, (a_s,))
    ok_m, n_m = g.right(rows, (m_s,))
    each = runs_each(g, rows, a_s)
    if ok_a == n_a and ok_m == n_m:
        said_right = "Every answer was right both ways."
    else:
        said_right = "Right answers: %d of %d alone, %d of %d with Fewer." % (ok_a, n_a, ok_m, n_m)
    sub = "%s: each task run %s with and without Fewer. %s" % (bench_name(g.model), "%d times" % each if each else "several times", said_right)
    if m_s != "fewer":
        sub = "%s: each task run %s alone and with Fewer's plugin. %s" % (bench_name(g.model), "%d times" % each if each else "several times", said_right)
    desc = "; ".join("%s: %s alone, %s with Fewer, %d%% fewer" % (task_label(e, t), comma(med[t][0]), comma(med[t][1]), pct(*med[t])) for t in rows)
    alt = "%s, Claude Code alone then with Fewer: %s. All %d tasks: %s then %s (%d%%)." % (
        "Each task" if e["file"] == "bench-tasks" else e.get("alt_title", title),
        "; ".join("%s %s then %s (%d%%%s)" % (task_label(e, t)[0].lower() + task_label(e, t)[1:], comma(med[t][0]), comma(med[t][1]), pct(*med[t]), " fewer" if i == 0 else "") for i, t in enumerate(rows)),
        len(rows), comma(tot_a), comma(tot_m), pct(tot_a, tot_m))
    out = []
    for p in pal:
        sv = Svg(880, 120 + 40 * len(rows), title, desc, p)
        sv.text(20, 32, title, 20, p["ink"], 700)
        sv.text(20, 56, sub, 13, p["mute"])
        legend(sv, 330, 470)
        for i, t in enumerate(rows):
            y = 108 + 40 * i
            a, m = med[t]
            wa, wm = round(400 * a / top, 1), round(400 * m / top, 1)
            sv.text(20, y + 14, task_label(e, t), 13, p["ink"], 400)
            sv.rect(330, y, "%.1f" % wa, 10, 3, p["bar"])
            sv.text("%.1f" % (330 + wa + 8), y + 8, kilo(a), 12, p["mute"])
            sv.rect(330, y + 14, "%.1f" % wm, 10, 3, p["teal"])
            sv.text("%.1f" % (330 + wm + 8), y + 22, kilo(m), 12, p["teal"], 600)
            sv.text(860, y + 19, "%d%%" % pct(a, m), 16, p["teal"], 800, "end")
            if i < len(rows) - 1:
                sv.line(20, y + 30, 860, y + 30, p["rule"])
        out.append(sv.done())
    return out[0], out[1], alt


def round_pcts(g, tasks, setups):
    """Each round's own saving: the tokens of its totals (bench.totals), one number a round."""
    return [100 * (1 - m / a) for a, m in (bench.totals(r.got, setups[1]) for r in g.of_rounds(tasks, setups))]


def draw_models(e, groups, pal):
    rows = []
    for g in groups:
        a, m = bench.summed(g.got, e["tasks"], "claude"), bench.summed(g.got, e["tasks"], "fewer")
        rows.append(dict(g=g, a=a, m=m, rounds=round_pcts(g, e["tasks"], e["setups"])))
    top = max(r["a"] for r in rows)
    lows = [min(pct(r["a"], r["m"]), min(r["rounds"])) for r in rows]
    highs = [max(pct(r["a"], r["m"]), max(r["rounds"])) for r in rows]
    title = "%s %s" % (rng([round(min(lows)), round(max(highs))]), e["title"])
    bad = [(short_name(r["g"].model), *r["g"].right(e["tasks"], ("fewer",))) for r in rows if r["g"].right(e["tasks"], ("fewer",))[0] != r["g"].right(e["tasks"], ("fewer",))[1]]
    sub = "The same %d tasks, with and without Fewer. %s" % (len(e["tasks"]), "Every answer was right with Fewer." if not bad else "Right with Fewer: %s." % ", ".join(
        "%s %d of %d" % b for b in bad))
    foot = "Runs a task and rounds are under each name. On GitHub's clean machines (%s), Claude Code %s." % (
        systems_say(sorted(set(s for r in rows for s in r["g"].systems))), groups[0].version)
    desc = "; ".join("%s: %s alone, %s with Fewer, %s fewer" % (bench_name(r["g"].model), comma(r["a"]), comma(r["m"]), rng(r["rounds"], "%")) for r in rows)
    alt = "The same %d tasks on every Claude model, Claude Code alone then with Fewer: %s." % (len(e["tasks"]), "; ".join(
        "%s %s then %s (%s%s)" % (short_name(r["g"].model), comma(r["a"]), comma(r["m"]), rng(r["rounds"], "%"), " fewer" if i == 0 else "") for i, r in enumerate(rows)))
    out = []
    for p in pal:
        sv = Svg(880, 132 + 62 * len(rows) + 16, title, desc, p)
        sv.text(20, 32, title, 20, p["ink"], 700)
        sv.text(20, 56, sub, 13, p["mute"])
        legend(sv, 230, 370)
        for i, r in enumerate(rows):
            y = 115 + 62 * i
            wa, wm = round(470 * r["a"] / top, 1), round(470 * r["m"] / top, 1)
            n, nr = small_stats(r["g"], e["tasks"], e["setups"])
            ok, tot = r["g"].right(e["tasks"], ("fewer",))
            sv.text(20, y + 18, bench_name(r["g"].model), 15, p["ink"], 700)
            sv.text(20, y + 36, "%s a task, %s%s" % ("%d runs" % n if n else "runs", "%d rounds" % nr if nr > 1 else "1 round only", "" if ok == tot else ", %d of %d right" % (ok, tot)), 11, p["mute"])
            sv.rect(230, y, "%.1f" % wa, 14, 3, p["bar"])
            sv.text("%.1f" % (230 + wa + 8), y + 12, kilo(r["a"]), 12, p["mute"])
            sv.rect(230, y + 18, "%.1f" % wm, 14, 3, p["teal"])
            sv.text("%.1f" % (230 + wm + 8), y + 30, kilo(r["m"]), 12, p["teal"], 600)
            sv.text(860, y + 26, rng(r["rounds"]), 24, p["teal"], 800, "end")
            if i < len(rows) - 1:
                sv.line(20, y + 45, 860, y + 45, p["rule"])
        sv.text(20, 132 + 62 * len(rows) - 2 + 0, foot, 12, p["mute"])
        out.append(sv.done())
    return out[0], out[1], alt


def tool_name(s):
    return "Fewer" if s == "fewer" else bench.OTHERS.get(s, s)


def draw_tools(e, groups, pal):
    # (only the rounds that ran every tool: each tool's marks are the same rounds')
    g = groups[0].only(e["tasks"], e["setups"])
    others = [s for s in e["setups"] if s != "claude"]
    rows = []
    for s in others:
        rs = g.of_rounds(e["tasks"], ("claude", s))
        vals = [bench.totals(r.got, s) for r in rs]
        dols = [bench.totals(r.got, s, bench.DOLLARS) for r in rs]
        ok, n = g.right(e["tasks"], (s,))
        rows.append(dict(s=s, vals=vals, dols=dols, ok=ok, n=n))
    allp = [100 * (m / a - 1) for r in rows for a, m in r["vals"]]
    lo, hi = -100, max(20, int((max(allp) + 19) // 20 * 20))
    x0, x1 = 250, 560

    def X(v):
        return x0 + (v - lo) / (hi - lo) * (x1 - x0)

    n_each = runs_each(g, e["tasks"], "claude")
    sub = "The same %d jobs, %s a round: every dot is one round; left of the line is fewer tokens than Claude Code alone, right is more." % (
        len(e["tasks"]), "%d run%s" % (n_each // max(1, len(g.rounds)), "" if n_each == len(g.rounds) else "s") if n_each else "some runs")
    desc = "; ".join("%s: %s" % (tool_name(r["s"]), ", ".join(said(m, a) for a, m in r["vals"])) for r in rows)
    alt = "Tokens against Claude Code alone on the same %d jobs, each round on its own: %s." % (len(e["tasks"]), desc)
    out = []
    for p in pal:
        sv = Svg(880, 120 + 54 * len(rows), e["title"], desc, p)
        sv.text(20, 32, e["title"], 20, p["ink"], 700)
        sv.text(20, 56, sub, 13, p["mute"])
        sv.raw('<circle cx="256" cy="79" r="5" fill="%s"/>' % p["mute"])
        sv.text(266, 83, "round 1", 12, p["mute"])
        sv.raw('<circle cx="336" cy="79" r="4" fill="none" stroke="%s" stroke-width="2"/>' % p["mute"])
        sv.text(346, 83, "round 2", 12, p["mute"])
        sv.text(x0, 106, "← fewer tokens", 11, p["mute"])
        sv.text(round(X(0)), 106, "Claude Code alone", 11, p["mute"], anchor="middle")
        sv.text(x1, 106, "more tokens →", 11, p["mute"], anchor="end")
        for i, r in enumerate(rows):
            y = 120 + 54 * i
            mid = y + 12
            fewer = r["s"] == "fewer"
            colour = p["teal"] if fewer else p["ink"]
            sv.text(20, y + 8, tool_name(r["s"]), 14, p["ink"], 700 if fewer else 600)
            sv.text(20, y + 26, "%d of %d right" % (r["ok"], r["n"]), 11, p["mute"])
            sv.line(x0, mid, x1, mid, p["rule"])
            ps = [100 * (m / a - 1) for a, m in r["vals"]]
            if len(ps) > 1:
                sv.line(round(X(min(ps)), 1), mid, round(X(max(ps)), 1), mid, colour, 3, ' stroke-linecap="round" opacity="0.35"')
            for j, v in enumerate(ps):
                if j == 0:
                    sv.raw('<circle cx="%.1f" cy="%d" r="6" fill="%s"/>' % (X(v), mid, colour))
                else:
                    sv.raw('<circle cx="%.1f" cy="%d" r="5" fill="%s" stroke="%s" stroke-width="2.5"/>' % (X(v), mid, p["card"] if False else "none", colour))
            sv.text(860, y + 8, "  ·  ".join(said(m, a) for a, m in r["vals"]), 13, colour, 700, "end")
            sv.text(860, y + 26, "dollars: " + "  ·  ".join(said(m, a).replace("fewer", "less") for a, m in r["dols"]), 11, p["mute"], anchor="end")
            if i < len(rows) - 1:
                sv.line(20, y + 40, 860, y + 40, p["rule"])
        sv.line(round(X(0)), 112, round(X(0)), 120 + 54 * len(rows) - 14, p["mute"], 1, ' stroke-dasharray="3 3"')
        out.append(sv.done())
    return out[0], out[1], alt


def draw_fable(e, groups, pal):
    rows = []
    for g in groups:
        a, m = bench.totals(g.got, "fewer", bench.DOLLARS)
        rows.append((short_name(g.model) + " alone", a, g, False))
    for g in groups:
        a, m = bench.totals(g.got, "fewer", bench.DOLLARS)
        rows.append((short_name(g.model) + " + Fewer", m, g, True))
    top = max(v for _, v, _, _ in rows)
    fable_f = [v for n, v, g, f in rows if f and g.model == FABLE][0]
    opus_a = [v for n, v, g, f in rows if not f and g.model == OPUS][0]
    cmp_ = bench.less(fable_f, opus_a, "")
    caption = "Fable with Fewer: %s; Opus alone: %s (%s than Opus alone)." % (bench.usd(fable_f), bench.usd(opus_a), cmp_.replace(" less", " less").replace(" more", " more"))
    sub = "The same %d jobs, in dollars at Claude Code's list prices (the sum of each job's median run)." % len(e["tasks"])
    notes = "; ".join("%s: %d round%s, %s a task" % (short_name(g.model), len(g.of_rounds(e["tasks"], e["setups"])), "" if len(g.of_rounds(e["tasks"], e["setups"])) == 1 else "s",
                                                    "%d runs" % runs_each(g, e["tasks"], "claude") if runs_each(g, e["tasks"], "claude") else "runs") for g in groups)
    desc = "; ".join("%s %s" % (n, bench.usd(v)) for n, v, _, _ in rows) + ". " + caption
    alt = "The same %d everyday jobs in dollars: %s. %s" % (len(e["tasks"]), "; ".join("%s %s" % (n, bench.usd(v)) for n, v, _, _ in rows), caption)
    out = []
    for p in pal:
        sv = Svg(880, 330, e["title"], desc, p)
        sv.text(20, 32, e["title"], 20, p["ink"], 700)
        sv.text(20, 56, sub, 13, p["mute"])
        for i, (n, v, g, f) in enumerate(rows):
            y = 84 + 40 * i
            w = round(500 * v / top, 1)
            sv.text(20, y + 17, n, 14, p["ink"], 700 if f else 400)
            sv.rect(190, y, "%.1f" % w, 24, 4, p["teal"] if f else p["bar"])
            sv.text("%.1f" % (190 + w + 8), y + 17, bench.usd(v), 14, p["teal"] if f else p["mute"], 700 if f else 400)
        sv.text(20, 276, caption, 15, p["ink"], 700)
        sv.text(20, 302, notes, 12, p["mute"])
        out.append(sv.done())
    return out[0], out[1], alt


# ---- the cartoon's drawings, where they are (assets/cartoon/NAME.svg); the elephant, else the logo's

def inline(path, x, y, size):
    """An SVG file's drawing as a group at (x, y), SIZE wide (its viewBox's height kept in proportion)."""
    t = slurp(path)
    m = re.search(r'viewBox="([\d.\s-]+)"', t)
    vb = [float(v) for v in m.group(1).split()] if m else [0, 0, size, size]
    inner = re.sub(r"^.*?<svg[^>]*>", "", t, flags=re.S)
    inner = re.sub(r"</svg>\s*$", "", inner)
    inner = re.sub(r"<title[^>]*>.*?</title>|<desc[^>]*>.*?</desc>", "", inner, flags=re.S)
    k = size / vb[2]
    return '<g transform="translate(%s %s) scale(%.4f) translate(%s %s)">%s</g>' % (x, y, k, -vb[0], -vb[1], inner.strip()), vb[3] * k


def drawing(name, theme, x, y, size, logo=True):
    """(svg group, its height) for a drawing of the cartoon (terminal, goldfish, elephant), None where it is not there."""
    path = os.path.join(ROOT, "assets", "cartoon", name + ".svg")
    if os.path.exists(path):
        return inline(path, x, y, size)
    if name == "elephant" and logo:
        # the logo's mark, the elephant holding up the goldfish's bowl (from the comment 'the mark' to the one for 'the name'), until the cartoon's elephant is there
        t = slurp(os.path.join(ROOT, "assets", "logo-%s.svg" % theme))
        mark = t.split("<!-- the mark", 1)[1].split("-->", 1)[1].split("<!-- the name", 1)[0]
        return '<g transform="translate(%s %s) scale(%.4f)">%s</g>' % (x, y, size / 160.0, mark.strip()), size
    return None


def headline_facts(g, e):
    t9a, t9m = bench.median_of(g.got[("T9", "claude")]), bench.median_of(g.got[("T9", "fewer")])
    d9a, d9m = bench.median_of(g.got[("T9", "claude")], bench.DOLLARS), bench.median_of(g.got[("T9", "fewer")], bench.DOLLARS)
    ta, tm = bench.totals(g.got, "fewer")
    da, dm = bench.totals(g.got, "fewer", bench.DOLLARS)
    sa, sm = bench.totals(g.got, "fewer", bench.SECONDS)
    ok, n = g.right(e["tasks"], e["setups"])
    return dict(t9=pct(t9a, t9m), t9a=t9a, t9m=t9m, ratio=d9a / d9m if d9m else None, tokens=pct(ta, tm), dollars=pct(da, dm), seconds=pct(sa, sm) if sa and sm else None, ok=ok, n=n,
                runs=g.runs(e["tasks"], e["setups"]), ta=ta, tm=tm, da=da, dm=dm)


def draw_headline(e, groups, pal):
    g = groups[0]
    f = headline_facts(g, e)
    tiles = [("%d%%" % f["tokens"], "fewer tokens, 9 everyday jobs together"), ("%d%%" % f["dollars"], "less in dollars, the same 9 jobs")]
    if f["seconds"] is not None:
        tiles.append(("%d%%" % f["seconds"], "less time waiting, the same 9 jobs"))
    tiles.append(("%d of %d" % (f["ok"], f["n"]), "answers right, with and without Fewer"))
    small = "%s, Claude Code %s%s, measured on GitHub's machines: %s real runs." % (bench_name(g.model), g.version, ", Fewer %s" % g.fewer if g.fewer else "", comma(f["runs"]))
    title = "Fewer in numbers"
    desc = "Up to %d%% fewer tokens (the long review). The 9 everyday jobs together: %s." % (f["t9"], "; ".join("%s %s" % a for a in tiles)) + " " + small
    alt = "Fewer in numbers: up to %d%% fewer tokens on a long review; on the 9 everyday jobs together %d%% fewer tokens, %d%% less in dollars%s; %d of %d answers right. %s" % (
        f["t9"], f["tokens"], f["dollars"], ", %d%% less time" % f["seconds"] if f["seconds"] is not None else "", f["ok"], f["n"], small)
    out = []
    for th, p in zip(("light", "dark"), pal):
        sv = Svg(880, 330, title, desc, p)
        sv.text(20, 34, title, 20, p["ink"], 700)
        # the elephant: one piece, drawing("elephant"): swap the file and it changes here
        d = drawing("elephant", th, 20, 70, 150)
        if d:
            sv.raw(d[0])
        sv.text(230, 78, "up to", 15, p["mute"], 600)
        sv.text(230, 142, "%d%%" % f["t9"], 72, p["teal"], 800)
        sv.text(230, 172, "fewer tokens on a long review (20 files, one by one)", 15, p["ink"])
        w = (860 - 230) / len(tiles)
        for i, (big, words) in enumerate(tiles):
            x = 230 + w * i
            sv.text(round(x), 236, big, 30, p["teal"], 800)
            sv.text(round(x), 258, words[:words.rfind(" ", 0, 22)] if len(words) > 22 else words, 12, p["ink"])
            if len(words) > 22:
                sv.text(round(x), 274, words[words.rfind(" ", 0, 22) + 1:], 12, p["ink"])
        sv.text(20, 312, small, 12, p["mute"])
        out.append(sv.done())
    return out[0], out[1], alt


def median_record(g, task, setup):
    """(round name, run name, record, right) of the run with the median tokens, over every round's runs."""
    runs = []
    for r in g.rounds:
        for name, res in r.raw.get((task, setup), []):
            runs.append((bench.tokens(res), r.name, name, res, not res.get("error") and bench.score(task, res, r.facts) == "right"))
    med = statistics.median(x[0] for x in runs)
    runs.sort(key=lambda x: (abs(x[0] - med), x[1], x[2]))
    return runs[0][1:], len(runs)


def parts(res):
    mu = (res.get("modelUsage") or dict()).values()
    s = lambda k: sum(int(m.get(k) or 0) for m in mu)
    return s("inputTokens"), s("cacheCreationInputTokens"), s("cacheReadInputTokens"), s("outputTokens")


def calls_say(res):
    c = res.get("_calls")
    if c is None:
        return "not recorded"
    kinds = dict()
    for x in c:
        kinds[x.get("tool")] = kinds.get(x.get("tool"), 0) + 1
    top = sorted(kinds.items(), key=lambda kv: (-kv[1], str(kv[0])))
    return "%d" % len(c) + (": " + ", ".join("%s %d" % kv for kv in top[:3]) + (", and %d more kinds" % (len(top) - 3) if len(top) > 3 else "") if c else "")


def draw_before_after(e, groups, pal):
    g = groups[0]
    task = e["tasks"][0]
    sides = []
    for s in e["setups"]:
        (rname, name, res, right), n = median_record(g, task, s)
        sides.append(dict(s=s, rname=rname, name=name, res=res, right=right, n=n, parts=parts(res), tok=bench.tokens(res), usd=bench.cost(res), secs=res.get("_seconds"),
                          lines=[x.rstrip() for x in (res.get("result") or "").splitlines() if x.strip()]))
    same = all(x["right"] for x in sides)
    k = min(6, *[len(x["lines"]) for x in sides])
    cut = lambda s: s if len(s) <= 52 else s[:51] + "…"
    title = "One job, before and after: %s" % bench.NAMES[task][0].lower() + bench.NAMES[task][1:]
    sub = "One real run of each: the median run by tokens, out of %s." % " and ".join("%d %s" % (x["n"], "alone" if x["s"] == "claude" else "with Fewer") for x in sides)
    heads = ("Claude Code alone", "With Fewer")
    rows = [("Input tokens", lambda x: comma(x["parts"][0])), ("Cache writes", lambda x: comma(x["parts"][1])), ("Cache reads", lambda x: comma(x["parts"][2])),
            ("Output tokens", lambda x: comma(x["parts"][3])), ("Tokens (input + cache)", lambda x: comma(x["tok"])),
            ("Dollars", lambda x: bench.usd(x["usd"])), ("Seconds", lambda x: "-" if x["secs"] is None else "%.1f s" % x["secs"]), ("Tool calls", lambda x: calls_say(x["res"]))]
    desc = title + ". " + "; ".join("%s: %s tokens, %s, %s" % (h, comma(x["tok"]), bench.usd(x["usd"]), secs_say(x["secs"])) for h, x in zip(heads, sides))
    alt = "%s. %s. %s" % (title, "; ".join("%s: %s tokens, %s, %s, %s tool calls" % (h, comma(x["tok"]), bench.usd(x["usd"]), secs_say(x["secs"]), calls_say(x["res"]).split(":")[0]) for h, x in zip(heads, sides)),
                          "Same answer under both." if same else "Not both answers were right.")
    out = []
    for th, p in zip(("light", "dark"), pal):
        sv = Svg(880, 600, title, desc, p)
        sv.text(20, 32, title, 20, p["ink"], 700)
        sv.text(20, 56, sub, 13, p["mute"])
        for i, x in enumerate(sides):
            x0 = 20 if i == 0 else 460
            term, fig = drawing("terminal", th, x0, 70, 84, False), drawing("goldfish" if i == 0 else "elephant", th, x0 + 86, 78, 70, False)
            for d in (term, fig):
                if d:
                    sv.raw(d[0])
            tx = x0 + (170 if term or fig else 0)
            sv.text(tx, 104, heads[i], 18, p["ink"] if i == 0 else p["teal"], 700)
            sv.text(tx, 124, "%s tokens" % comma(x["tok"]), 13, p["mute"])
            for j, (label, fn) in enumerate(rows):
                y = 178 + 26 * j
                bold = j == 4
                sv.text(x0, y, label, 13, p["ink"], 700 if bold else 400)
                sv.text(x0 + 400, y, fn(x), 13 if j < 7 else 11, p["teal"] if (bold and i) else p["ink"], 700 if bold else 400, "end")
                sv.line(x0, y + 8, x0 + 400, y + 8, p["rule"])
            wmax = max(y_["tok"] for y_ in sides)
            sv.rect(x0, 148, "%.1f" % max(2, 400 * x["tok"] / wmax), 10, 3, p["bar"] if i == 0 else p["teal"])
            sv.text(x0, 408 + 0, "The answer, its first %d lines" % k, 12, p["mute"], 700)
            for j, line in enumerate(x["lines"][:k]):
                sv.text(x0, 428 + 17 * j, cut(line), 11, p["ink"], mono=True)
            sv.text(x0, 428 + 17 * k + 8, "%s/%s" % (x["rname"], x["name"]), 11, p["mute"])
        sv.text(440, 408, "", 1, p["mute"])
        sv.text(20, 560, "Same answer under both (both right)." if same else "Not both answers were right: the answers are shown as they are.", 15, p["teal"] if same else p["ink"], 700)
        sv.text(20, 584, "%s, Claude Code %s, measured on GitHub's machines. Every number is from the runs' own records." % (bench_name(g.model), g.version), 12, p["mute"])
        out.append(sv.done())
    return out[0], out[1], alt


def secs_say(s):
    return "-" if s is None else "%.1f s" % s


DRAW = dict(main=draw_main, tasks=draw_tasks, models=draw_models, tools=draw_tools, fable=draw_fable, headline=draw_headline, before_after=draw_before_after)
MAIN_STYLE = ("main",)


# ---------------------------------------------------------------- the README's numbers

def numbers(g, e):
    """name -> text for every <!--n:NAME--> in README.md that the results give (the headline group's)."""
    f = headline_facts(g, e)
    rounds = [100 * (1 - m / a) for a, m in (bench.totals(r.got, "fewer") for r in g.of_rounds(e["tasks"], e["setups"]))]
    each = set(len(g.got[(t, "claude")]) for t in e["tasks"])
    ratio = f["ratio"]
    t = lambda x: ("%d%%" % pct(bench.median_of(g.got[(x, "claude")]), bench.median_of(g.got[(x, "fewer")]))) if g.has((x,), ("claude", "fewer")) else None
    return {"t9-tokens": "%d%%" % f["t9"],
            # (the README says "up to 30": the dollars ratio of the long review, rounded down to a multiple of 5)
            "t9-sessions": "%d" % (int(ratio // 5 * 5) if ratio >= 5 else int(ratio)),
            "tasks-count": "%d" % len(e["tasks"]), "runs-each": "%d" % each.pop() if len(each) == 1 else None,
            "rounds-tokens": rng(rounds), "dollars-less": "%d%%" % f["dollars"], "t6-tokens": t("T6"), "t1-tokens": t("T1"),
            "claude-code-version": g.version, "model-name": short_name(g.model)}


MARK = re.compile(r"<!--n:([a-z0-9-]+)-->(.*?)<!--/n-->", re.S)


def readme_new(text, nums, alts):
    """README.md's text with every marked number as the results give it, and the alt text of the pictures drawn here."""
    problems = []

    def put(m):
        name = m.group(1)
        if name not in nums:
            problems.append("a number marked n:%s is not one pictures.py knows" % name)
            return m.group(0)
        if nums[name] is None:
            return m.group(0)
        return "<!--n:%s-->%s<!--/n-->" % (name, nums[name])

    text = MARK.sub(put, text)
    for stem, alt in alts.items():
        text = re.sub(r'(<img src="assets/%s-light\.svg" alt=")[^"]*(")' % re.escape(stem), lambda m: m.group(1) + alt.replace('"', "&quot;") + m.group(2), text)
    return text, problems


# ---------------------------------------------------------------- the whole

def build(results, root):
    """(files, messages): files = path -> new text of every picture drawn and of README.md; messages = what was said of each picture."""
    rounds, notes = scan(results)
    msgs = list(notes)
    files, alts = dict(), dict()
    by_model = dict()
    headline = None
    for e in PICTURES:
        pal = (MAIN_LIGHT, MAIN_DARK) if e["draw"] in MAIN_STYLE else (LIGHT, DARK)
        groups = [by_model.setdefault(m, Group(m, rounds, msgs)) for m in e["models"]]
        have = all(g.has(e["tasks"], e["setups"]) for g in groups)
        if e["draw"] is None or not have:
            msgs.append("%s: not in the results: %s" % (e["file"], "kept" if os.path.exists(os.path.join(root, "assets", e["file"] + "-light.svg")) else "not drawn"))
            continue
        light, dark, alt = DRAW[e["draw"]](e, groups, pal)
        files[os.path.join(root, "assets", e["file"] + "-light.svg")] = light
        files[os.path.join(root, "assets", e["file"] + "-dark.svg")] = dark
        alts[e["file"]] = alt
        for g in groups:
            if len(g.of_rounds(e["tasks"], e["setups"])) == 1 and len(g.rounds) >= 1 and e["draw"] in ("models", "tools", "fable"):
                msgs.append("%s: %s has one round only" % (e["file"], short_name(g.model)))
        msgs.append("%s: drawn from %s" % (e["file"], "; ".join("%s (%d round%s, %d runs)" % (short_name(g.model), len(g.of_rounds(e["tasks"], e["setups"])), "" if len(g.of_rounds(e["tasks"], e["setups"])) == 1 else "s", g.runs(e["tasks"], e["setups"])) for g in groups)))
        if e["file"] == "headline":
            headline = (groups[0], e)
    rp = os.path.join(root, "README.md")
    if os.path.exists(rp):
        text = slurp(rp)
        nums = numbers(*headline) if headline else dict((k, None) for k in ("t9-tokens", "t9-sessions", "tasks-count", "runs-each", "rounds-tokens", "dollars-less", "t6-tokens", "t1-tokens", "claude-code-version", "model-name"))
        new, problems = readme_new(text, nums, alts)
        msgs.extend(problems)
        files[rp] = new
    return files, msgs


def main(argv):
    check = "--check" in argv
    results = os.path.join(HERE, "results")
    if "--results" in argv:
        results = argv[argv.index("--results") + 1]
    root = ROOT
    if "--root" in argv:
        root = argv[argv.index("--root") + 1]
    files, msgs = build(results, root)
    differs = []
    for path, text in sorted(files.items()):
        old = slurp(path) if os.path.exists(path) else None
        if old != text:
            differs.append(path)
            if not check:
                with open(path, "w") as fh:
                    fh.write(text)
    for m in msgs:
        print(m)
    rel = lambda p: os.path.relpath(p, root)
    site = os.path.join(root, "site", "build.py")
    site_args = [sys.executable, site, "--results", results, "--root", root]
    if check:
        for p in differs:
            print("differs from the results: %s" % rel(p))
        print("green: every number and picture is what the results give" if not differs else "%d differ: run python3 bench/pictures.py" % len(differs))
        # (the website's data.json and generated parts too: stale when they differ from what the results give)
        site_bad = False
        if os.path.exists(site) and not differs:
            print("site/build.py --check:")
            site_bad = subprocess.call(site_args + ["--check"], cwd=root) != 0
        return 1 if differs or site_bad else 0
    print("rewritten: %s" % (", ".join(rel(p) for p in differs) if differs else "nothing (all as the results give)"))
    if os.path.exists(site):
        print("site/build.py:")
        return subprocess.call(site_args, cwd=root)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
