#!/usr/bin/env python3
"""The benchmark's pictures and the README's numbers, by script, from the committed results.

    python3 bench/pictures.py            rewrite every number and picture that differs
    python3 bench/pictures.py --check    change nothing; exit 1 naming each number or picture that differs
    python3 bench/pictures.py --results DIR   (the folder holding the work folders; default bench/results)
    python3 bench/pictures.py --results DIR --root DIR   (other folders. Rounds that are all of one login
                                         are drawn whichever it is: README.md says a key's, login_words)

Reads every work folder under bench/results (a folder = one round: its setup.json and results/; where it
has no facts.json, each run's own _score, which bench.py wrote when it scored the run, says whether it
was right) and groups the runs by what the files say: setup.json's model and Claude Code version, never
a folder's name. The Fewer commits a group's folders name are said in the output, never split on (the
pictures' small line names Fewer's version where every folder names the same one). A folder that holds
another tool's setup (bench.OTHERS) is the tools' batch: its runs are drawn in the tools' picture only.
A folder of runs made as the VS Code extension makes them (setup.json: sdk) is in no picture: it gives
the README's VS Code table only (VSCODE, n:vscode). A folder with no claude runs is a control: it gives
the controls' README numbers only (CONTROLS). A
folder with a run that ended in an error is left out of every number, and the output says why.
SlopCodeBench is not bench.py's format: bench/scb/count.py's summaries of its runs sit beside the
results folder (results-scb/*.json) and give README's n:scb-* numbers only (scb_numbers).
bench.py's own load() and summed() do the adding; nothing is added up twice here. Standard library only.

Every saving is said as each round's own (the range of the rounds), the bars as the runs' medians.

To add or change a picture: one entry in PICTURES below (file, title, what it shows: the model(s), the
tasks, the setups, and the drawing function's name). A picture whose rows are not in the results is left
as it is ("not in the results: kept"); the numbers in README.md sit between <!--n:NAME-->...<!--/n-->
(numbers() below: each name). A new folder is taken as it comes: no change here.
"""
import copy, glob, json, math, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
import bench  # noqa: E402

OPUS, SONNET, HAIKU, FABLE = "claude-opus-5-5", "claude-sonnet-5-5", "claude-haiku-5-5", "claude-fable-5-2"
EVERYDAY = tuple(bench.MAIN)

# One entry a picture. draw: the function that draws it (below); model(s): setup.json's model; tasks and
# setups: the rows it needs (a picture is drawn only when all of them are in the results), and the
# rounds it takes: those that ran all of them (or the tasks of need), on the systems of systems where
# it names them; each=True: a task's rows from every round that ran it; more: tasks drawn when they are
# in the results; batch="tools": the tools' batch only. labels: short names for tasks (where
# bench.NAMES is too long for the picture).
PICTURES = [
    dict(file="benchmark", title="Tokens used on the same tasks", draw="main", models=(OPUS,), tasks=EVERYDAY, setups=("claude", "fewer")),
    dict(file="bench-tasks", title="Each task, before and after", draw="tasks", models=(OPUS,), tasks=EVERYDAY, setups=("claude", "fewer")),
    # (Opus: the main page's Linux rounds; the other models ran on Linux)
    dict(file="bench-models", title="fewer tokens, on every Claude model", draw="models", models=(OPUS, SONNET, HAIKU, FABLE), tasks=EVERYDAY, setups=("claude", "fewer"),
         systems=("Linux",)),
    # (drawn by hand today: its per-message curve is not drawn by code yet; kept as it is)
    dict(file="bench-workday", title="A long workday", draw=None, models=(OPUS,), tasks=("L3",), setups=("claude", "fewer", "fewer-clear")),
    dict(file="bench-tools", title="Other tools, on the same 9 jobs", draw="tools", models=(OPUS,), tasks=EVERYDAY, batch="tools",
         setups=("claude", "fewer", "concise", "rtk", "caveman", "headroom", "context-mode")),
    # (the labels: bench.NAMES said short)
    dict(file="bench-agents", title="Long jobs with helpers", draw="tasks", models=(OPUS,), tasks=("A2", "M1", "M2", "E1"), more=("W1",), each=True,
         setups=("claude", "fewer-plugin"),
         labels=dict(A2="One helper reads 40 files, one at a time", M1="Four helpers at once review 20 files", M2="A workflow of four agents reviews 20 files",
                     E1="An Explore agent reviews 20 files", W1="A long chat with a command and a helper")),
    dict(file="bench-fable", title="Dollars on the 9 everyday jobs", draw="fable", models=(FABLE, OPUS), tasks=EVERYDAY, setups=("claude", "fewer"), systems=("Linux",)),
    dict(file="headline", title="Fewer in numbers", draw="headline", models=(OPUS,), tasks=EVERYDAY, setups=("claude", "fewer")),
    # (the long review of the main page's rounds: need, the tasks a round must have run)
    dict(file="before-after", title="One job, before and after", draw="before_after", models=(OPUS,), tasks=("T9",), need=EVERYDAY, setups=("claude", "fewer")),
]
# The controls (the folders with no claude runs: Round.kind "control"): no picture, one README line
# each: each round's tokens of each setup (README: n:NAME-SETUP, where SETUP is said without "fewer-":
# a1-plugin, a1-handoff100), the second setup against the first, each round, in tokens and in dollars
# (n:NAME-tokens, n:NAME-dollars: "3% and 4% more") and the right answers (n:NAME-right)
CONTROLS = [dict(name="a1", model=OPUS, tasks=("A1",), setups=("fewer-plugin", "fewer-handoff100")),
            # (one helper unless the person says how many: the plugin against the same without that sentence)
            dict(name="together", model=OPUS, tasks=("M1C",), setups=("fewer-plugin", "fewer-nosplit")),
            # (helper_window = 100000 against the plugin's defaults)
            dict(name="window", model=OPUS, tasks=("A2",), setups=("fewer-plugin", "fewer-window"))]
# The VS Code way (the sdk folders): one row each of README's n:vscode table, from the folders whose name
# starts with prefix and that ran task with claude and setup; of a list, the first whose folders are
# there; a row whose folders are not there is left out. label: said after the job's name.
VSCODE = [
    [dict(prefix="w1-vscode-linux-", task="W1", setup="fewer-plugin", label=""),
     dict(prefix="w1-vscode-busy-fresh-linux-", task="W1", setup="fewer-busy-fresh", label="with the fresh chat while work runs (`busy = fresh`)")],
    [dict(prefix="w1-vscode-before-linux-", task="W1", setup="fewer-plugin", label="Fewer 1.3 before its new default")],
    [dict(prefix="web-vscode-linux-", task="T22", setup="fewer-plugin", label="")],
    [dict(prefix="web-vscode-linux-", task="T21", setup="fewer-plugin", label="")],
]

LIGHT = dict(ink="#1F2937", mute="#6B7280", bar="#D1D5DB", teal="#0D9488", rule="#E5E7EB", deep="#9CA3AF", mint="#5EEAD4", card="#F3F4F6")
DARK = dict(ink="#E6EDF3", mute="#9CA3AF", bar="#484F58", teal="#2DD4BF", rule="#30363D", deep="#6E7681", mint="#115E59", card="#161B22")
# (the main picture's own greys)
MAIN_LIGHT = dict(LIGHT, bar="#9CA3AF")
MAIN_DARK = dict(DARK, ink="#E5E7EB", bar="#6B7280", rule="#374151")
FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"


# ---------------------------------------------------------------- the results

def task_setup(fn):
    """T1-fewer-plugin-3.json -> (T1, fewer-plugin), as bench.load reads a run's file name."""
    t, rest = fn[:-5].split("-", 1)
    return t, rest.rsplit("-", 1)[0]


def load_scored(work):
    """bench.load's rows for a folder with no facts.json (GitHub's artifact): whether a run was right is
    its own _score, which bench.py wrote when it scored the run; the rest as bench.load reads it."""
    got = dict()
    rd = os.path.join(work, "results")
    for fn in sorted(os.listdir(rd)):
        if not fn.endswith(".json"):
            continue
        t, s = task_setup(fn)
        res = slurp(os.path.join(rd, fn), True)
        right = not res.get("error") and res.get("_score") == "right"
        checked = t not in bench.WEB or res.get("_calls") is not None
        got.setdefault((t, s), []).append((bench.tokens(res), right, bench.cost(res), checked, res.get("_compactions"), res.get("_agents"),
                                          res.get("_seconds"), res.get("_cpu_seconds"), res.get("_peak_mb"), res.get("_fresh")))
    return got


class Round:
    """One work folder: its setup.json, its runs (bench.load where it has facts.json, else each run's own
    _score), the runs that ended in an error (a round with one is not clean) and its kind: "sdk"
    (setup.json: sdk), "rules" (setup.json: claude_md, the runs made with the project's CLAUDE.md
    loaded), "tools" (it holds another tool's setup: the tools' batch), "control" (no claude runs:
    CONTROLS) or "plain"."""

    def __init__(self, path):
        self.path = path
        self.name = os.path.basename(os.path.normpath(path))
        sp = os.path.join(path, "setup.json")
        self.setup = slurp(sp, True) if os.path.exists(sp) else dict()
        fp = os.path.join(path, "facts.json")
        self.facts = slurp(fp, True) if os.path.exists(fp) else None
        self.got = bench.load(path) if self.facts is not None else load_scored(path)
        self.raw = dict()
        self.errors = []
        rd = os.path.join(path, "results")
        for fn in sorted(os.listdir(rd)):
            if not fn.endswith(".json"):
                continue
            res = slurp(os.path.join(rd, fn), True)
            self.raw.setdefault(task_setup(fn), []).append((fn[:-5], res))
            if res.get("error") or res.get("is_error"):
                self.errors.append((fn[:-5], " ".join(str(res.get("error") or res.get("result") or "no message").split())))
        self.clean = not self.errors
        setups = set(s for _, s in self.raw)
        self.kind = ("sdk" if self.setup.get("sdk") else "rules" if self.setup.get("claude_md")
                     else "tools" if setups & set(bench.OTHERS) else "control" if "claude" not in setups else "plain")

    def right(self, task, res):
        """Whether one run was right: checked again against facts.json where the folder has one, else its own _score."""
        if res.get("error"):
            return False
        return bench.score(task, res, self.facts) == "right" if self.facts is not None else res.get("_score") == "right"

    @property
    def model(self):
        return self.setup.get("model")

    @property
    def version(self):
        return self.setup.get("claude_code")

    def _said(self):
        # (bench.py's own names in setup.json: "fewer", what fewer --version said, "commit", and "also":
        # a later run's, made by another Fewer or commit)
        return [self.setup] + [x for x in self.setup.get("also") or [] if isinstance(x, dict)]

    @property
    def fewers(self):
        """The Fewer versions its setup.json names ("1.3.0"); none in a folder made before bench.py named them."""
        return sorted(set(str(x["fewer"]).replace("fewer ", "") for x in self._said() if x.get("fewer") and x.get("fewer") != "unknown"))

    @property
    def commits(self):
        out = []
        for x in self._said():
            c = str(x.get("commit") or "")[:7]
            if c and c != "unknown" and c not in out:
                out.append(c)
        return out

    @property
    def login(self):
        """The login its runs were made with, by name, as its setup.json has it: "key" (an API key), "token"
        (the plan's token) or "own"; a folder from before bench.py named it counts as the plan's token."""
        return self.setup.get("login") or "token"


REFUSED = "refused: "
KEY_SAY = "; made with an API key: the dollars are at the key's prices (cache writes at the five-minute price), not the plan's"


def logins_differ(named):
    """What to say when NAMED, the (name, login) of every round of one picture or number, were priced two
    ways: some with an API key ("key") and some on the plan ("token", "own"; none named: the plan's token).
    None when they were priced one way. A key's cache writes are at the five-minute price and the plan's at
    the one-hour price (the same tokens, other dollars), so the two are never in one picture or number."""
    key, plan = [n for n, l in named if l == "key"], [n for n, l in named if l != "key"]
    if not key or not plan:
        return None
    return ("made with different logins, an API key (%s) and the plan's (%s): a key's cache writes are priced at the five-minute price and the plan's main chat's at the one-hour price, "
            "so the two are never in one picture or number; keep one login's in these results and the other's in a folder of their own (--results)" % (", ".join(key), ", ".join(plan)))


def of_rounds(rounds):
    """(name, login) of each round, once, for logins_differ."""
    return sorted(set((r.name, r.login) for r in rounds))


def key_say(rounds):
    return KEY_SAY if any(r.login == "key" for r in rounds) else ""


def login_of(named):
    """"key" or "plan": the one login of NAMED, the (name, login) of rounds that logins_differ let through."""
    return "key" if any(l == "key" for n, l in named) else "plan"


# The login, said in README.md (login_words below). The page's login is the headline's rounds': the plan's
# is today's words with nothing more (no piece at all); a key's is one marked piece, <!--n:login-->, right
# after "in Claude Code V with MODEL.".
LOGIN_KEY = " The runs were logged in with an API key, so the dollars are at the API's list prices."
# A part made from folders of its own may be of another login than the page only where its own words say
# so beside its dollars: part -> (its marked piece, the mark whose paragraph the piece ends). A part the
# page shows that is not named here (SlopCodeBench: its dollars are in the main table too; the helpers',
# the models' and the Fable picture) is refused by name when its login is not the page's.
OWN_WORDS = dict([("bench-tools", ("login-tools", "tools-runs")), ("vscode", ("login-vscode", "vscode"))] +
                 [("controls " + c["name"], ("login-" + c["name"], c["name"] + "-dollars")) for c in CONTROLS])
LOGIN_OWN = dict(key=" These runs were logged in with an API key: their dollars are at the API's list prices.",
                 plan=" These runs were logged in with a Claude plan, not an API key: their dollars are Claude Code's own count, the main chat's cache writes at the one-hour price.")
LOGIN_NAME = dict(key="an API key", plan="a plan")


def site_differ(rounds):
    """site/build.py's rule, which pictures.py asks too before it writes anything (so README.md and the
    pictures are never new beside an old site): the website's numbers are summed over every round of
    Opus 5.5 in the results, so those are of one login (whichever: the site says a key's). What to
    say, or None."""
    g = Group(OPUS, rounds, [])
    said = logins_differ(of_rounds(g.rounds))
    return "the rounds of %s were %s" % (short_name(g.model), said) if said else None


def scan(results):
    """Every work folder under RESULTS (one with results/): (rounds, notes). The clean sdk and control
    rounds are in rounds too, of their own kind: a Group of a picture never takes them."""
    rounds, notes, sdk, rules = [], [], [], []
    for d in sorted(glob.glob(os.path.join(results, "*"))):
        if not os.path.isdir(os.path.join(d, "results")):
            continue
        r = Round(d)
        if not r.model or not r.version:
            notes.append("%s: no model or Claude Code version in its setup.json: left out" % r.name)
            continue
        if r.kind == "sdk":
            sdk.append(r.name)
        if r.kind == "rules":
            # (bench.py --claude-md: "not the main page's numbers", so never pooled with them)
            rules.append(r.name)
        elif not r.clean:
            name, said = r.errors[0]
            notes.append("%s: left out, never drawn (%s, Claude Code %s): its run %s ended in an error: %s%s" % (
                r.name, bench_name(r.model), r.version, name, said[:120], "" if len(r.errors) == 1 else " (and %d more)" % (len(r.errors) - 1)))
        else:
            rounds.append(r)
    if sdk:
        notes.append("sdk: %d folder%s, in no picture (%s: Claude Code started as the VS Code extension starts it)" % (len(sdk), "" if len(sdk) == 1 else "s", ", ".join(sdk)))
    if rules:
        notes.append("rules: %d folder%s, in no picture (%s: run with the project's CLAUDE.md loaded)" % (len(rules), "" if len(rules) == 1 else "s", ", ".join(rules)))
    return rounds, notes


class Group:
    """The clean rounds of one model and one kind ("plain", "tools": the tools' batch, "control", "sdk"), of one Claude
    Code version (the one with most runs), whatever Fewer commit made them: their runs together."""

    def __init__(self, model, rounds, notes, kind="plain"):
        mine = [r for r in rounds if r.model == model and r.kind == kind]
        versions = dict()
        for r in mine:
            versions.setdefault(r.version, []).append(r)
        self.model, self.kind, self.rounds, self.version = model, kind, [], None
        if versions:
            best = max(versions, key=lambda v: (sum(len(x) for r in versions[v] for x in r.got.values()), v))
            self.rounds = versions[best]
            self.version = best
            for v, rs in versions.items():
                if v != best:
                    notes.append("%s: %s, Claude Code %s: not added to the runs of Claude Code %s" % (", ".join(r.name for r in rs), bench_name(model), v, best))
        self._pool()

    def _pool(self):
        self.got = dict()
        for r in self.rounds:
            for k, v in r.got.items():
                self.got.setdefault(k, []).extend(v)
        self.systems = sorted(set(r.setup.get("system") for r in self.rounds if r.setup.get("system")))

    def only(self, tasks, setups, systems=None, any_task=False):
        """The same group with only the rounds that ran all of these (any_task: any one task with all the
        setups), on SYSTEMS where it names them."""
        sub = copy.copy(self)
        if any_task:
            sub.rounds = [r for r in self.rounds if any(all(r.got.get((t, s)) for s in setups) for t in tasks)]
        else:
            sub.rounds = self.of_rounds(tasks, setups)
        sub.rounds = [r for r in sub.rounds if not systems or r.setup.get("system") in systems]
        sub._pool()
        return sub

    @property
    def fewer(self):
        """The Fewer version every one of its rounds names, the same; else None."""
        vs = set(tuple(r.fewers) for r in self.rounds)
        return vs.pop()[0] if len(vs) == 1 and len(next(iter(vs))) == 1 else None

    def made_say(self):
        """Which Fewer made its runs, as its folders name it: versions and commits (older folders name none)."""
        named = [r for r in self.rounds if r.fewers]
        if not named:
            return "Fewer not named in setup.json"
        cs = []
        for r in named:
            cs.extend(c for c in r.commits if c not in cs)
        none = [r.name for r in self.rounds if not r.fewers]
        return "Fewer %s at %s%s" % (", ".join(sorted(set(v for r in named for v in r.fewers))), ", ".join(cs) or "no commit named",
                                     "; %s name%s none" % (", ".join(none), "s" if len(none) == 1 else "") if none else "")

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
    with open(path, encoding="utf-8") as fh:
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


def per_round(g, tasks, setup, field=bench.TOKENS):
    """Each round's own saving with SETUP against Claude Code alone on TASKS, in percent (the sums of
    its own medians), the rounds that ran both: one number a round."""
    out = []
    for r in g.of_rounds(tasks, ("claude", setup)):
        a, m = bench.summed(r.got, tasks, "claude", field), bench.summed(r.got, tasks, setup, field)
        if a and m is not None:
            out.append(100 * (1 - m / a))
    return out


def saving(g, tasks, setup, field=bench.TOKENS):
    """The rounds' range of a saving ("89–94%"); where no round ran every one of TASKS (each job from
    its own rounds), the saving of the medians of all the runs."""
    rs = per_round(g, tasks, setup, field)
    if rs:
        return rng(rs)
    return "%d%%" % pct(bench.summed(g.got, tasks, "claude", field), bench.summed(g.got, tasks, setup, field))


def times_say(g, tasks, setup):
    """How many times each task ran with SETUP: "12 times (4 rounds)", "twice (2 rounds)", "once"."""
    n = runs_each(g, tasks, setup)
    ns = [len(g.got.get((t, setup), [])) for t in tasks]
    word = {1: "once", 2: "twice"}.get(n, "%d times" % n) if n else "%d to %d times" % (min(ns), max(ns))
    rs = set(sum(1 for r in g.rounds if r.got.get((t, setup))) for t in tasks)
    nr = rs.pop() if len(rs) == 1 else None
    return word + (" (%d rounds)" % nr if nr and nr > 1 else "")


def rounds_word(n):
    return "one round" if n == 1 else "%s rounds" % {2: "two", 3: "three", 4: "four"}.get(n, str(n))


def rounds_right(oks, ns):
    """Each round's right answers: "8 of 9 right each round", "8 of 9, then 9 of 9 right"."""
    if len(set(oks)) == 1 and len(set(ns)) == 1:
        return "%d of %d right%s" % (oks[0], ns[0], " each round" if len(oks) > 1 else "")
    return "%s right" % ", then ".join("%d of %d" % x for x in zip(oks, ns))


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


def legend(sv, x1, x2, y=74, mine="with Fewer"):
    p = sv.pal
    sv.rect(x1, y, 14, 10, 2, p["bar"])
    sv.text(x1 + 20, y + 9, "Claude Code alone", 12, p["mute"])
    sv.rect(x2, y, 14, 10, 2, p["teal"])
    sv.text(x2 + 20, y + 9, mine, 12, p["teal"], 600)
    sv.out[-4:] = [sv.out[-4] + sv.out[-3], sv.out[-2] + sv.out[-1]]


def small_stats(g, tasks, setups):
    """The runs a task in each round (None where the rounds differ) and the rounds."""
    n, nr = runs_each(g, tasks, setups[0]), len(g.of_rounds(tasks, setups))
    return (n // nr if n and nr and n % nr == 0 else None), nr


def runs_a_task(n):
    return "%d run%s a task" % (n, "" if n == 1 else "s") if n else "runs"


# ---------------------------------------------------------------- the pictures; each: (svg light, svg dark, alt) or None

def draw_main(e, groups, pal):
    g = groups[0]
    code = [t for t in e["tasks"] if t not in bench.WEB]
    web = [t for t in e["tasks"] if t in bench.WEB]
    cols = [("%d code tasks" % len(code), code, 305), ("%d web tasks" % len(web), web, 600)]
    ok, n = g.right(e["tasks"], e["setups"])
    sub = "%d real Claude Code runs (%s) on clean %s machines; %s" % (n, bench_name(g.model), systems_say(g.systems), "every answer right" if ok == n else "%d of %d answers right" % (ok, n))
    vals = [(bench.summed(g.got, ts, "claude"), bench.summed(g.got, ts, "fewer")) for _, ts, _ in cols]
    each = [saving(g, ts, "fewer") for _, ts, _ in cols]
    desc_bits = ["Code tasks: Fewer %s tokens against %s alone (each round %s fewer)" % (comma(vals[0][1]), comma(vals[0][0]), each[0]),
                 "web tasks: Fewer %s against %s (each round %s fewer)" % (comma(vals[1][1]), comma(vals[1][0]), each[1])]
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
        for (name, _, x), (a, m), s in zip(cols, vals, each):
            w = round(190 * m / a)
            sv.rect(x + 1, 147, w, 16, 3, p["teal"])
            sv.text(x + 1 + w + 7, 159, "%s  ·  %s fewer" % (kilo(m), s), 12, p["teal"], 700)
        out.append(sv.done())
    return out[0], out[1], alt


def task_label(e, t):
    return e.get("labels", dict()).get(t) or bench.NAMES[t]


def draw_tasks(e, groups, pal):
    g = groups[0]
    a_s, m_s = e["setups"]
    rows = sorted(e["tasks"], key=lambda t: -bench.median_of(g.got[(t, a_s)]))
    med = {t: (bench.median_of(g.got[(t, a_s)]), bench.median_of(g.got[(t, m_s)])) for t in rows}
    each = {t: saving(g, (t,), m_s) for t in rows}
    top = max(a for a, _ in med.values())
    tot_a, tot_m = bench.summed(g.got, rows, a_s), bench.summed(g.got, rows, m_s)
    title = e["title"]
    ok_a, n_a = g.right(rows, (a_s,))
    ok_m, n_m = g.right(rows, (m_s,))
    with_ = "with Fewer" if m_s == "fewer" else "with Fewer's plugin"
    if ok_a == n_a and ok_m == n_m:
        said_right = "Every answer was right both ways."
    else:
        said_right = "Right answers: %d of %d alone, %d of %d %s." % (ok_a, n_a, ok_m, n_m, with_)
    sub = "%s%s: each %s run %s, alone and %s." % (bench_name(g.model), ", Fewer " + g.fewer if g.fewer else "", "task" if e["file"] == "bench-tasks" else "job",
                                                  times_say(g, rows, a_s), with_)
    # (one line where it fits, else the right answers on a line of their own)
    subs = [sub + " " + said_right] if len(sub) + len(said_right) < 112 else [sub, said_right]
    down = 18 * (len(subs) - 1)
    desc = "; ".join("%s: %s alone, %s %s, %s fewer" % (task_label(e, t), comma(med[t][0]), comma(med[t][1]), with_, each[t]) for t in rows)
    alt = "%s, Claude Code alone then %s (each round's saving): %s. All %d %s: %s then %s (%s). %s" % (
        "Each task" if e["file"] == "bench-tasks" else title, with_,
        "; ".join("%s %s then %s (%s%s)" % (task_label(e, t)[0].lower() + task_label(e, t)[1:], comma(med[t][0]), comma(med[t][1]), each[t], " fewer" if i == 0 else "") for i, t in enumerate(rows)),
        len(rows), "tasks" if e["file"] == "bench-tasks" else "jobs", comma(tot_a), comma(tot_m), saving(g, rows, m_s), said_right)
    out = []
    for p in pal:
        sv = Svg(880, 120 + down + 40 * len(rows), title, desc, p)
        sv.text(20, 32, title, 20, p["ink"], 700)
        for j, s in enumerate(subs):
            sv.text(20, 56 + 18 * j, s, 13, p["mute"])
        legend(sv, 330, 470, 74 + down, with_)
        for i, t in enumerate(rows):
            y = 108 + down + 40 * i
            a, m = med[t]
            wa, wm = round(400 * a / top, 1), round(400 * m / top, 1)
            sv.text(20, y + 14, task_label(e, t), 13, p["ink"], 400)
            sv.rect(330, y, "%.1f" % wa, 10, 3, p["bar"])
            sv.text("%.1f" % (330 + wa + 8), y + 8, kilo(a), 12, p["mute"])
            sv.rect(330, y + 14, "%.1f" % wm, 10, 3, p["teal"])
            sv.text("%.1f" % (330 + wm + 8), y + 22, kilo(m), 12, p["teal"], 600)
            sv.text(860, y + 19, each[t], 16, p["teal"], 800, "end")
            if i < len(rows) - 1:
                sv.line(20, y + 30, 860, y + 30, p["rule"])
        out.append(sv.done())
    return out[0], out[1], alt


def draw_models(e, groups, pal):
    rows = []
    for g in groups:
        a, m = bench.summed(g.got, e["tasks"], "claude"), bench.summed(g.got, e["tasks"], "fewer")
        rows.append(dict(g=g, a=a, m=m, rounds=per_round(g, e["tasks"], "fewer")))
    top = max(r["a"] for r in rows)
    title = "%s %s" % (rng([v for r in rows for v in r["rounds"]]), e["title"])
    bad = []
    for r in rows:
        for s, said_s in (("fewer", "with Fewer"), ("claude", "alone")):
            ok, n = r["g"].right(e["tasks"], (s,))
            if ok != n:
                bad.append("%s %s, %d of %d" % (short_name(r["g"].model), said_s, ok, n))
    sub = "The same %d tasks, with and without Fewer. %s" % (len(e["tasks"]), "Every answer was right both ways." if not bad else "Every answer right but: %s." % "; ".join(bad))
    fewer = set(r["g"].fewer for r in rows)
    foot = "Each model on GitHub's clean %s machine%s, Claude Code %s%s; its runs a task and rounds are under its name." % (
        systems_say(sorted(set(s for r in rows for s in r["g"].systems))), "s" if len(set(s for r in rows for s in r["g"].systems)) > 1 else "", groups[0].version,
        ", Fewer %s" % fewer.pop() if len(fewer) == 1 and None not in fewer else "")
    one = lambda r: ", one round" if len(r["rounds"]) == 1 else ""
    desc = "; ".join("%s: %s alone, %s with Fewer, %s fewer%s" % (bench_name(r["g"].model), comma(r["a"]), comma(r["m"]), rng(r["rounds"]), one(r)) for r in rows)
    alt = "The same %d tasks on every Claude model, Claude Code alone then with Fewer, each round's saving: %s. %s" % (len(e["tasks"]), "; ".join(
        "%s %s then %s (%s%s%s)" % (short_name(r["g"].model), comma(r["a"]), comma(r["m"]), rng(r["rounds"]), " fewer" if i == 0 else "", one(r)) for i, r in enumerate(rows)), sub.split(". ", 1)[1])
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
            sv.text(20, y + 18, bench_name(r["g"].model), 15, p["ink"], 700)
            sv.text(20, y + 36, "%s, %s" % (runs_a_task(n), rounds_word(nr)), 11, p["mute"])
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
        vals = [(bench.summed(r.got, e["tasks"], "claude"), bench.summed(r.got, e["tasks"], s)) for r in rs]
        dols = [(bench.summed(r.got, e["tasks"], "claude", bench.DOLLARS), bench.summed(r.got, e["tasks"], s, bench.DOLLARS)) for r in rs]
        oks = [sum(1 for t in e["tasks"] for x in r.got[(t, s)] if x[1]) for r in rs]
        ns = [sum(len(r.got[(t, s)]) for t in e["tasks"]) for r in rs]
        rows.append(dict(s=s, vals=vals, dols=dols, right=rounds_right(oks, ns)))
    allp = [100 * (m / a - 1) for r in rows for a, m in r["vals"]]
    lo, hi = -100, max(20, int((max(allp) + 19) // 20 * 20))
    x0, x1 = 250, 560

    def X(v):
        return x0 + (v - lo) / (hi - lo) * (x1 - x0)

    n_each = small_stats(g, e["tasks"], ("claude",))[0]
    sub = "The same %d jobs, each run %s a round: every dot is one round; left of the line is fewer tokens than Claude Code alone, right is more." % (
        len(e["tasks"]), {1: "once", 2: "twice"}.get(n_each, "%d times" % n_each) if n_each else "several times")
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
            sv.text(20, y + 26, r["right"], 11, p["mute"])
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
        rows.append((short_name(g.model) + " alone", bench.summed(g.got, e["tasks"], "claude", bench.DOLLARS), g, False))
    for g in groups:
        rows.append((short_name(g.model) + " + Fewer", bench.summed(g.got, e["tasks"], "fewer", bench.DOLLARS), g, True))
    top = max(v for _, v, _, _ in rows)
    # the caption: Fable with Fewer against Opus alone, each round's own sums (every pair of rounds)
    fg, og = [g for g in groups if g.model == FABLE][0], [g for g in groups if g.model == OPUS][0]
    fable_f = [bench.summed(r.got, e["tasks"], "fewer", bench.DOLLARS) for r in fg.of_rounds(e["tasks"], e["setups"])]
    opus_a = [bench.summed(r.got, e["tasks"], "claude", bench.DOLLARS) for r in og.of_rounds(e["tasks"], e["setups"])]
    vs = [100 * (1 - f / o) for f in fable_f for o in opus_a]
    cmp_ = ("%s less" % rng(vs)) if min(vs) >= 0 else ("%s more" % rng([-v for v in vs])) if max(vs) < 0 else "from %d%% more to %d%% less" % (round(-min(vs)), round(max(vs)))
    caption = "%s with Fewer%s: %s than %s alone (%s against %s)." % (short_name(FABLE), ", one round" if len(fable_f) == 1 else "", cmp_, short_name(OPUS),
                                                                    " and ".join(bench.usd(x) for x in fable_f), " and ".join(bench.usd(x) for x in opus_a))
    sub = "The same %d jobs, in dollars at Claude Code's list prices (the sum of each job's median run)." % len(e["tasks"])
    notes = "; ".join("%s: %s, %s" % (short_name(g.model), rounds_word(small_stats(g, e["tasks"], e["setups"])[1]), runs_a_task(small_stats(g, e["tasks"], e["setups"])[0]))
                      for g in groups)
    notes += ". On GitHub's clean %s machine%s." % (systems_say(sorted(set(s for g in groups for s in g.systems))), "s" if len(set(s for g in groups for s in g.systems)) > 1 else "")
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
        sv.text(20, 276, caption, 14, p["ink"], 700)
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
    """(svg group, its height) for a drawing of the cartoon (terminal, elephant), None where it is not there."""
    path = os.path.join(ROOT, "assets", "cartoon", name + ".svg")
    if os.path.exists(path):
        return inline(path, x, y, size)
    if name == "elephant" and logo:
        # the logo's mark, the elephant holding up the one page (from the comment 'the mark' to the one for 'the name'), until the cartoon's elephant is there
        t = slurp(os.path.join(ROOT, "assets", "logo-%s.svg" % theme))
        mark = t.split("<!-- the mark", 1)[1].split("-->", 1)[1].split("<!-- the name", 1)[0]
        return '<g transform="translate(%s %s) scale(%.4f)">%s</g>' % (x, y, size / 160.0, mark.strip()), size
    return None


def headline_facts(g, e):
    """The long review's "up to": the LOWEST round's percent, rounded down, and its dollars, Claude Code
    alone over Fewer, the lowest round's; the 9 jobs: each round's own savings (a range)."""
    t9 = per_round(g, ("T9",), "fewer")
    ratios = []
    for r in g.of_rounds(("T9",), ("claude", "fewer")):
        d9a, d9m = bench.median_of(r.got[("T9", "claude")], bench.DOLLARS), bench.median_of(r.got[("T9", "fewer")], bench.DOLLARS)
        if d9m:
            ratios.append(d9a / d9m)
    ok, n = g.right(e["tasks"], e["setups"])
    return dict(t9=int(math.floor(min(t9))), t9_rounds=t9, ratio=min(ratios) if ratios else None, ratios=ratios,
                tokens=per_round(g, e["tasks"], "fewer"), dollars=per_round(g, e["tasks"], "fewer", bench.DOLLARS),
                seconds=per_round(g, e["tasks"], "fewer", bench.SECONDS) or None, ok=ok, n=n, runs=g.runs(e["tasks"], e["setups"]))


def draw_headline(e, groups, pal):
    g = groups[0]
    f = headline_facts(g, e)
    tiles = [(rng(f["tokens"]), "fewer tokens, 9 everyday jobs together"), (rng(f["dollars"]), "less in dollars, the same 9 jobs")]
    if f["seconds"] is not None:
        tiles.append((rng(f["seconds"]), "less time waiting, the same 9 jobs"))
    tiles.append(("%d of %d" % (f["ok"], f["n"]), "answers right, with and without Fewer"))
    small = "%s, Claude Code %s%s, measured on GitHub's machines: %s real runs." % (bench_name(g.model), g.version, ", Fewer %s" % g.fewer if g.fewer else "", comma(f["runs"]))
    title = "Fewer in numbers"
    desc = "Up to %d%% fewer tokens (the long review, its lowest round). The 9 everyday jobs together, each round: %s." % (f["t9"], "; ".join("%s %s" % a for a in tiles)) + " " + small
    alt = "Fewer in numbers: up to %d%% fewer tokens on a long review; on the 9 everyday jobs together, each round, %s fewer tokens, %s less in dollars%s; %d of %d answers right. %s" % (
        f["t9"], rng(f["tokens"]), rng(f["dollars"]), ", %s less time" % rng(f["seconds"]) if f["seconds"] is not None else "", f["ok"], f["n"], small)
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
    """((round name, run name, record, right), how many runs): the row's median run over every round's
    runs, by bench.median_run (by tokens, then by dollars, then by round, then by run name; of an even
    count the lower middle one): the race's rule too (race/race.py), so both show the same run."""
    runs = []
    for r in g.rounds:
        for name, res in r.raw.get((task, setup), []):
            runs.append((bench.tokens(res), bench.cost(res), r.name, name, res, r.right(task, res)))
    return bench.median_run(runs)[2:], len(runs)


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
    sub = "One real run of each: the median run by tokens, then by dollars, out of %s." % " and ".join("%d %s" % (x["n"], "alone" if x["s"] == "claude" else "with Fewer") for x in sides)
    heads = ("Claude Code alone", "With Fewer")
    # (a run's seconds as the benchmark writes them, bench.secs: one decimal under 100 s, none from 100 s up, as the
    # race's counters write them (race/race.py), so the same run reads the same in both)
    rows = [("Input tokens", lambda x: comma(x["parts"][0])), ("Cache writes", lambda x: comma(x["parts"][1])), ("Cache reads", lambda x: comma(x["parts"][2])),
            ("Output tokens", lambda x: comma(x["parts"][3])), ("Tokens (input + cache)", lambda x: comma(x["tok"])),
            ("Dollars", lambda x: bench.usd(x["usd"])), ("Seconds", lambda x: bench.secs(x["secs"])), ("Tool calls", lambda x: calls_say(x["res"]))]
    desc = title + ". " + "; ".join("%s: %s tokens, %s, %s" % (h, comma(x["tok"]), bench.usd(x["usd"]), bench.secs(x["secs"])) for h, x in zip(heads, sides))
    alt = "%s. %s. %s" % (title, "; ".join("%s: %s tokens, %s, %s, %s tool calls" % (h, comma(x["tok"]), bench.usd(x["usd"]), bench.secs(x["secs"]), calls_say(x["res"]).split(":")[0]) for h, x in zip(heads, sides)),
                          "Same answer under both." if same else "Not both answers were right.")
    out = []
    for th, p in zip(("light", "dark"), pal):
        sv = Svg(880, 600, title, desc, p)
        sv.text(20, 32, title, 20, p["ink"], 700)
        sv.text(20, 56, sub, 13, p["mute"])
        for i, x in enumerate(sides):
            x0 = 20 if i == 0 else 460
            # Claude Code alone: the terminal, its goldfish for a brain in its glass head; with Fewer: the terminal and the elephant
            term, fig = drawing("terminal", th, x0, 70, 84, False), drawing("elephant", th, x0 + 86, 78, 70, False) if i else None
            for d in (term, fig):
                if d:
                    sv.raw(d[0])
            # the words start just past the figures: past the terminal alone on the left, past the terminal and the elephant on the right
            tx = x0 + (170 if fig else 100 if term else 0)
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


DRAW = dict(main=draw_main, tasks=draw_tasks, models=draw_models, tools=draw_tools, fable=draw_fable, headline=draw_headline, before_after=draw_before_after)
MAIN_STYLE = ("main",)


# ---------------------------------------------------------------- the README's numbers

# every number README.md may mark; one the results do not give is left as it is
NUMBER_NAMES = ("t9-tokens", "t9-sessions", "tasks-count", "runs-each", "rounds-tokens", "dollars-less", "main-right", "t6-tokens", "t1-tokens",
                "claude-code-version", "model-name", "plugin-within", "plugin-right", "models-dollars", "tools-runs") + tuple(
    "%s-%s" % (m, k) for m in ("opus", "sonnet", "haiku", "fable") for k in ("tokens", "right", "rounds")) + tuple(
    "%s-%s" % (c["name"], k) for c in CONTROLS for k in tuple(s.replace("fewer-", "") for s in c["setups"]) + ("tokens", "dollars", "right")) + ("vscode",) + (
    "scb-5-tokens", "scb-5-dollars", "scb-8-tokens", "scb-8-dollars", "scb-tests") + (
    # (the logins' pieces: left as they are by readme_new, written, put in or taken out by login_words)
    ("login",) + tuple(sorted(name for name, at in OWN_WORDS.values())))


def right_words(ok, n):
    return "every answer right" if ok == n else "%d of %d answers right" % (ok, n)


def numbers(used, controls):
    """name -> text for every <!--n:NAME--> in README.md that the results give: the main page's (the
    headline's rounds), the models', the tools' and the controls'; None where they do not."""
    out = dict((k, None) for k in NUMBER_NAMES)
    if "headline" in used:
        (g,), e = used["headline"]
        f = headline_facts(g, e)
        each = set(len(g.got[(t, "claude")]) for t in e["tasks"])
        ratio = f["ratio"]
        t = lambda x: saving(g, (x,), "fewer") if g.has((x,), ("claude", "fewer")) else None
        ok_a, n_a = g.right(e["tasks"], ("claude",))
        ok_m, n_m = g.right(e["tasks"], ("fewer",))
        out.update({"t9-tokens": "%d%%" % f["t9"],
                    # (the README says "up to 30": the long review's dollars, Claude Code alone over Fewer, the lowest round's, rounded down to a multiple of 5)
                    "t9-sessions": "%d" % (int(ratio // 5 * 5) if ratio >= 5 else int(ratio)) if ratio else None,
                    "tasks-count": "%d" % len(e["tasks"]), "runs-each": "%d" % each.pop() if len(each) == 1 else None,
                    "rounds-tokens": rng(f["tokens"]), "dollars-less": rng(f["dollars"]), "t6-tokens": t("T6"), "t1-tokens": t("T1"),
                    "main-right": "Every answer was right both ways" if (ok_a, ok_m) == (n_a, n_m) else "Right answers: %d of %d alone, %d of %d with Fewer" % (ok_a, n_a, ok_m, n_m),
                    "claude-code-version": g.version, "model-name": short_name(g.model)})
        # Fewer with its plugin (installed as a person installs it), in the same rounds: how near Fewer's tokens, each round
        pr = g.of_rounds(e["tasks"], ("fewer", "fewer-plugin"))
        if pr:
            far = max(abs(bench.summed(r.got, e["tasks"], "fewer-plugin") / bench.summed(r.got, e["tasks"], "fewer") - 1) * 100 for r in pr)
            out["plugin-within"] = "%d%%" % max(1, math.ceil(far))
            out["plugin-right"] = right_words(*g.only(e["tasks"], ("fewer-plugin",)).right(e["tasks"], ("fewer-plugin",)))
    if "bench-models" in used:
        groups, e = used["bench-models"]
        for g in groups:
            k = short_name(g.model).split()[0].lower()
            out["%s-tokens" % k] = rng(per_round(g, e["tasks"], "fewer"))
            out["%s-right" % k] = "%d of %d" % g.right(e["tasks"], ("fewer",))
            out["%s-rounds" % k] = rounds_word(len(g.of_rounds(e["tasks"], e["setups"])))
        # (in dollars, the models but the main page's)
        out["models-dollars"] = rng([v for g in groups if g.model != OPUS for v in per_round(g, e["tasks"], "fewer", bench.DOLLARS)])
    if "bench-tools" in used:
        (g,), e = used["bench-tools"]
        n = set(len(r.got[(t, "claude")]) for r in g.of_rounds(e["tasks"], e["setups"]) for t in e["tasks"])
        out["tools-runs"] = ("one run" if n == set([1]) else "%d runs" % min(n)) if len(n) == 1 else None
    out.update(controls)
    return out


def control_numbers(rounds, msgs, seen=None):
    """The controls' numbers (CONTROLS): each round's tokens of each setup, in the folders' order, and the right answers.
    SEEN (here and in vscode_numbers and scb_numbers): a list that gets (part, login) of each part made, for login_words."""
    out = dict()
    seen = [] if seen is None else seen
    for c in CONTROLS:
        g = Group(c["model"], rounds, [], "control").only(c["tasks"], c["setups"])
        if not g.rounds:
            msgs.append("controls %s: not in the results (%s against %s on %s)" % (c["name"], c["setups"][0], c["setups"][1], ", ".join(c["tasks"])))
            continue
        said = logins_differ(of_rounds(g.rounds))
        if said:
            msgs.append("%scontrols %s: its rounds were %s" % (REFUSED, c["name"], said))
            continue
        seen.append(("controls " + c["name"], login_of(of_rounds(g.rounds))))
        first, second = c["setups"]
        meds = []
        for s in c["setups"]:
            out["%s-%s" % (c["name"], s.replace("fewer-", ""))] = " and ".join(kilo(bench.summed(r.got, c["tasks"], s)) for r in g.rounds)
            meds.append("%s %s" % (s, out["%s-%s" % (c["name"], s.replace("fewer-", ""))]))
        for k, field, less in (("tokens", bench.TOKENS, "fewer"), ("dollars", bench.DOLLARS, "less")):
            out["%s-%s" % (c["name"], k)] = more_words([100 * (bench.summed(r.got, c["tasks"], second, field) / bench.summed(r.got, c["tasks"], first, field) - 1)
                                                        for r in g.rounds], less)
        rights = [g.right(c["tasks"], (s,)) for s in c["setups"]]
        out["%s-right" % c["name"]] = (right_words(*g.right(c["tasks"], c["setups"])) if all(ok == n for ok, n in rights)
                                       else "%d of %d answers right against %d of %d" % (rights[0] + rights[1]))
        msgs.append("controls %s: from %s (%s, %d runs: %s; %s): the medians, each round: %s; %s against %s, each round: %s in tokens, %s in dollars; right: %s%s" % (
            c["name"], short_name(g.model), rounds_word(len(g.rounds)), g.runs(c["tasks"], c["setups"]), ", ".join(r.name for r in g.rounds), g.made_say(),
            ", ".join(meds), second, first, out["%s-tokens" % c["name"]], out["%s-dollars" % c["name"]],
            ", ".join("%s %d of %d" % ((s,) + x) for s, x in zip(c["setups"], rights)), key_say(g.rounds)))
    return out


def more_words(vals, less):
    """Each round's percent of one setup over another: 3.1, 4.0 -> "3% and 4% more"; LESS: the word of a
    decrease ("fewer", "less"), said for each round where the rounds differ in it; under half a percent: "the same"."""
    ps = [round(v) for v in vals]
    ws = ["the same" if p == 0 else "more" if p > 0 else less for p in ps]
    if len(set(ws)) == 1:
        return ws[0] if ps[0] == 0 else "%s %s" % (" and ".join("%d%%" % abs(p) for p in ps), ws[0])
    return " and ".join(w if p == 0 else "%d%% %s" % (abs(p), w) for p, w in zip(ps, ws))


def each_round(vals):
    """Each round's saving in percent: 42.4, 41.6 -> "42% and 42%"; a round that spent more: "5% more"."""
    return " and ".join("%d%%" % round(v) if round(v) >= 0 else "%d%% more" % -round(v) for v in vals)


def vscode_numbers(rounds, msgs, seen=None):
    """README's n:vscode table (VSCODE): one row a job, from the sdk folders of its name."""
    seen = [] if seen is None else seen
    g = Group(OPUS, rounds, [], "sdk")
    lines, said, took = [], [], []
    for alts in VSCODE:
        for v in alts:
            t, s = v["task"], v["setup"]
            sub = copy.copy(g)
            sub.rounds = [r for r in g.rounds if r.name.startswith(v["prefix"]) and all(r.got.get((t, x)) for x in ("claude", s))]
            if not sub.rounds:
                continue
            sub._pool()
            ns = sorted(set(len(r.got[(t, x)]) for r in sub.rounds for x in ("claude", s)))
            lines.append("| %s | %s | %s | %s (%s) | %d of %d alone, %d of %d with Fewer |" % (
                (bench.NAMES.get(t, t) + (", " + v["label"] if v["label"] else ""), each_round(per_round(sub, (t,), s)), each_round(per_round(sub, (t,), s, bench.DOLLARS)),
                 " to ".join(str(n) for n in ns), rounds_word(len(sub.rounds))) + sub.right((t,), ("claude",)) + sub.right((t,), (s,))))
            said.append("%s with %s: %s" % (t, s, ", ".join(r.name for r in sub.rounds)))
            took.extend(sub.rounds)
            break
    if not lines:
        msgs.append("vscode: not in the results")
        return dict(vscode=None)
    differ = logins_differ(of_rounds(took))
    if differ:
        msgs.append("%svscode: the table's rounds were %s" % (REFUSED, differ))
        return dict(vscode=None)
    seen.append(("vscode", login_of(of_rounds(took))))
    msgs.append("vscode: the table from %s, Claude Code %s (%s; %s)%s" % (short_name(g.model), g.version, "; ".join(said), g.made_say(), key_say(took)))
    head = ["| Job, the VS Code way | Fewer tokens, each round | Less in dollars, each round | Runs a round | Answers right |", "|---|---|---|---|---|"]
    return dict(vscode="\n\n" + "\n".join(head + lines) + "\n\n")


def less_words(alone, mine):
    p = pct(alone, mine)
    return "%d%%" % p if p >= 0 else "%d%% more" % -p


def and_words(xs):
    return xs[0] if len(xs) == 1 else ", ".join(xs[:-1]) + " and " + xs[-1]


def scb_numbers(results, msgs, seen=None):
    """README's n:scb-* numbers from bench/scb/count.py's summaries beside the results folder (results-scb/*.json,
    one a SlopCodeBench run; tokens from the chat's records), never pooled with bench.py's folders: scb-5-tokens:
    fewer tokens over checkpoints 1 to 5, each run (the runs of fewer checkpoints first), and scb-5-dollars, each
    said as less or more; scb-8-tokens and scb-8-dollars: the runs of 8 checkpoints, all 8; scb-tests: the tests
    passed, checkpoint by checkpoint."""
    out = dict((k, None) for k in NUMBER_NAMES if k.startswith("scb-"))
    folder = os.path.join(os.path.dirname(os.path.abspath(results)), "results-scb")
    runs = sorted((slurp(p, as_json=True) for p in glob.glob(os.path.join(folder, "*.json"))), key=lambda s: (s["checkpoints"], str(s["run"])))
    if not runs:
        msgs.append("scb: not in the results (no summary in %s)" % os.path.basename(folder))
        return out
    # (a summary names its run's login, by name; one from before count.py named it: the plan's token)
    named = [("run %s" % s["run"], s.get("login") or "token") for s in runs]
    differ = logins_differ(named)
    if differ:
        msgs.append("%sscb: the runs' summaries were %s" % (REFUSED, differ))
        return out
    if seen is not None:
        seen.append(("scb", login_of(named)))
    first = lambda s, side, field, n: sum(s[side][field][:n])
    five = [s for s in runs if s["checkpoints"] >= 5]
    if five:
        out["scb-5-tokens"] = and_words([less_words(first(s, "alone", "tokens", 5), first(s, "fewer", "tokens", 5)) for s in five])
        less_more = lambda w: w if w.endswith("more") else w + " less"
        out["scb-5-dollars"] = and_words([less_more(less_words(first(s, "alone", "usd", 5), first(s, "fewer", "usd", 5))) for s in five])
    eight = [s for s in runs if s["checkpoints"] == 8]
    if eight:
        out["scb-8-tokens"] = and_words([less_words(first(s, "alone", "tokens", 8), first(s, "fewer", "tokens", 8)) for s in eight])
        out["scb-8-dollars"] = and_words([less_words(first(s, "alone", "usd", 8), first(s, "fewer", "usd", 8)) for s in eight])
    pairs = [(a, f) for s in runs for a, f in zip(s["alone"]["passed"], s["fewer"]["passed"])]
    more, fewer = sum(1 for a, f in pairs if f > a), sum(1 for a, f in pairs if f < a)
    if fewer:
        out["scb-tests"] = "Fewer's program passed more tests at %d checkpoints, as many at %d and fewer at %d" % (more, len(pairs) - more - fewer, fewer)
    elif more:
        out["scb-tests"] = "Fewer's program passed as many tests or more at all %d checkpoints (more at %d of them)" % (len(pairs), more)
    else:
        out["scb-tests"] = "Fewer's program passed as many tests at all %d checkpoints" % len(pairs)
    msgs.append("scb: from bench/scb/count.py's summaries (%s): %s" % ("; ".join("run %s, %d checkpoints%s" % (s["run"], s["checkpoints"], ", an API key" if s.get("login") == "key" else "") for s in runs),
                                                                       "; ".join("%s: %s" % (k, v) for k, v in sorted(out.items()) if v is not None)))
    return out


def each_from(g, tasks, setups):
    """Which folders each job came from: "A2, M1, E1: helpers-linux-1, helpers-linux-2; M2: m2-linux-1, m2-linux-2"."""
    by = []
    for t in tasks:
        names = ", ".join(r.name for r in g.of_rounds((t,), setups))
        for b in by:
            if b[0] == names:
                b[1].append(t)
                break
        else:
            by.append((names, [t]))
    return "; ".join("%s: %s" % (", ".join(ts), names) for names, ts in by)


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


def piece(text, name, words, anchor=None, sentence=False):
    """TEXT with the marked piece NAME (<!--n:NAME-->...<!--/n-->) holding WORDS: written where the piece
    is; where it is not, put in after the mark ANCHOR (SENTENCE: right after that mark's full stop; else
    at the end of that mark's paragraph). WORDS empty: the piece taken out whole, mark and all, so the
    text is what it was before any piece. WORDS None: TEXT as it is. None where WORDS have no place."""
    if words is None:
        return text
    mine = re.compile(r"<!--n:%s-->.*?<!--/n-->" % re.escape(name), re.S)
    new = "<!--n:%s-->%s<!--/n-->" % (name, words) if words else ""
    if mine.search(text):
        return mine.sub(lambda m: new, text)
    if not words:
        return text
    m = re.search(r"<!--n:%s-->.*?<!--/n-->%s" % (re.escape(anchor), r"\." if sentence else ""), text, re.S) if anchor else None
    if not m:
        return None
    at = m.end()
    if not sentence:
        at = text.find("\n\n", at)
        if at < 0:
            at = len(text.rstrip("\n"))
    return text[:at] + new + text[at:]


def shown(text, part):
    """Whether README.md's TEXT shows PART at all: its picture, or one of its marked numbers."""
    if part.startswith("controls "):
        return "<!--n:%s-" % part.split()[1] in text
    if part in ("vscode", "scb"):
        return "<!--n:%s" % part in text
    return "assets/%s-light.svg" % part in text or (part == "bench-tools" and "<!--n:tools-runs-->" in text)


def login_words(text, page, seen):
    """README.md's TEXT with the logins said, and what is refused: (text, refusals). PAGE: the login of the
    main page's rounds ("key", "plan"; None: not in the results, its piece left as it is). The plan's: no
    piece (today's words); a key's: LOGIN_KEY in the piece n:login, and a README.md with no place for it
    is refused. SEEN: (part, login) of every other part made: one of the page's login has no piece; one of
    another login that README.md shows says so in its own piece (OWN_WORDS, LOGIN_OWN), or is refused."""
    refused = []
    new = piece(text, "login", LOGIN_KEY if page == "key" else "" if page else None, "model-name", sentence=True)
    if new is None:
        refused.append(REFUSED + "login: the main page's rounds were logged in with an API key, and README.md has no place to say so: "
                       "its sentence that ends \"with <!--n:model-name-->MODEL<!--/n-->.\" is not there")
    text = text if new is None else new
    for part, login in seen:
        name, anchor = OWN_WORDS.get(part, (None, None))
        if (login == "key") == (page == "key"):
            text = piece(text, name, "") if name else text
            continue
        if not shown(text, part):
            continue
        new = piece(text, name, LOGIN_OWN[login], anchor) if name else None
        if new is None:
            refused.append("%s%s: its rounds were logged in with %s and the main page's with %s, and README.md has no words of this part's own to say so beside its dollars%s: keep this part's rounds on the page's login" % (
                REFUSED, part, LOGIN_NAME[login], LOGIN_NAME["key" if page == "key" else "plan"], " (no <!--n:%s--> mark to put them after)" % anchor if name else ""))
            continue
        text = new
    return text, refused


# ---------------------------------------------------------------- the whole

def build(results, root):
    """(files, messages): files = path -> new text of every picture drawn and of README.md; messages = what was said of each picture."""
    rounds, notes = scan(results)
    msgs = list(notes)
    # (the whole page's refusal, asked before anything is written, since main() rewrites nothing once one
    # thing is refused: where this root has a site, the site's own rule, so that README.md and the
    # pictures are never new beside a site that then refuses)
    if os.path.exists(os.path.join(root, "site", "build.py")):
        differ = site_differ(rounds)
        if differ:
            msgs.append("%ssite: not built again: %s" % (REFUSED, differ))
    files, alts, used = dict(), dict(), dict()
    seen = []
    whole = dict()
    for e in PICTURES:
        pal = (MAIN_LIGHT, MAIN_DARK) if e["draw"] in MAIN_STYLE else (LIGHT, DARK)
        kind = e.get("batch", "plain")
        groups = []
        for m in e["models"]:
            if (m, kind) not in whole:
                whole[(m, kind)] = Group(m, rounds, msgs, kind)
            g = whole[(m, kind)]
            if e.get("each"):
                groups.append(g.only(tuple(e["tasks"]) + tuple(e.get("more", ())), e["setups"], e.get("systems"), any_task=True))
            else:
                groups.append(g.only(e.get("need", e["tasks"]), e["setups"], e.get("systems")))
        tasks = tuple(e["tasks"]) + tuple(t for t in e.get("more", ()) if all(g.has((t,), e["setups"]) for g in groups))
        have = all(g.rounds and g.has(tasks, e["setups"]) for g in groups)
        if e["draw"] is None or not have:
            msgs.append("%s: not in the results: %s" % (e["file"], "kept" if os.path.exists(os.path.join(root, "assets", e["file"] + "-light.svg")) else "not drawn"))
            continue
        # (rounds made with an API key and rounds made on the plan are priced apart: never one picture)
        mine = [r for g in groups for r in g.rounds]
        differ = logins_differ(of_rounds(mine))
        if differ:
            msgs.append("%s%s: not drawn again: its rounds were %s" % (REFUSED, e["file"], differ))
            continue
        seen.append((e["file"], login_of(of_rounds(mine))))
        e = dict(e, tasks=tasks)
        light, dark, alt = DRAW[e["draw"]](e, groups, pal)
        files[os.path.join(root, "assets", e["file"] + "-light.svg")] = light
        files[os.path.join(root, "assets", e["file"] + "-dark.svg")] = dark
        alts[e["file"]] = alt
        used[e["file"]] = (groups, e)
        for g in groups:
            if len(g.rounds) == 1 and e["draw"] in ("models", "tools", "fable", "tasks"):
                msgs.append("%s: %s has one round only" % (e["file"], short_name(g.model)))
        msgs.append("%s: drawn from %s%s%s" % (e["file"], "; ".join("%s (%d round%s, %d runs: %s; %s)" % (
            short_name(g.model), len(g.rounds), "" if len(g.rounds) == 1 else "s", g.runs(tasks, e["setups"]), ", ".join(r.name for r in g.rounds), g.made_say()) for g in groups),
            "; each job from its own folders: " + each_from(groups[0], tasks, e["setups"]) if e.get("each") else "", key_say(mine)))
    # (the page's login: the headline's rounds', which are the rounds of the README's "Each job ran" sentence)
    page = dict(seen).get("headline")
    ctl = control_numbers(rounds, msgs, seen)
    ctl.update(vscode_numbers(rounds, msgs, seen))
    ctl.update(scb_numbers(results, msgs, seen))
    rp = os.path.join(root, "README.md")
    if os.path.exists(rp):
        text = slurp(rp)
        new, problems = readme_new(text, numbers(used, ctl), alts)
        new, refusals = login_words(new, page, [x for x in seen if x[0] != "headline"])
        msgs.extend(problems + refusals)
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
    # (a picture or a number whose rounds were made with two logins is refused, and so are a part of
    # another login than the page that has no words of its own, a key's page with no place for its
    # words and a site that would refuse: then nothing at all is rewritten or called green, so no page
    # is half of one state and half of another)
    refused = [m for m in msgs if m.startswith(REFUSED)]
    differs = []
    for path, text in sorted(files.items()):
        old = slurp(path) if os.path.exists(path) else None
        if old != text:
            differs.append(path)
            if not check and not refused:
                with open(path, "w", encoding="utf-8", newline="\n") as fh:
                    fh.write(text)
    for m in msgs:
        print(m)
    if refused:
        print("%d refused (an API key's rounds are never in one picture or number with the plan's, and a part of another login than the page says so in its own words): nothing is %s" % (len(refused), "checked" if check else "rewritten"))
        return 1
    rel = lambda p: os.path.relpath(p, root).replace(os.sep, "/")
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
