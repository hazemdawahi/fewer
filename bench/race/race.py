#!/usr/bin/env python3
"""The race: a replay of two measured benchmark runs of one job, side by side in one terminal.

    python3 bench/race/race.py [WORK ...] [--task T9] [--left claude] [--right fewer] [--fast]

WORK is a work folder of bench.py: its results/TASK-SETUP-N.json. One folder is that folder
alone; of several the runs are pooled, each run told by its folder's name and its own (two
folders' T9-fewer-2 are two runs). With none: the main page's work folders that are there
(bench/results/main-*), the folders README.md's before-and-after picture is drawn from. Each side
is its setup's median run by the rule that picture uses too (bench.median_run: the runs sorted by
tokens, then by dollars, then by their folder's name, then by their own; of an even count, the
lower middle one), so the race and the picture show the same two runs (bench/pictures_test.py
holds them together). In each pane the run's own tool calls (its _calls: the tool and its input,
cut short) come one after another while three counters climb to the run's own numbers:

- tokens: bench.tokens, the number bench.py's totals add up: the input, cache-read and
  cache-creation tokens of every model in the run's modelUsage, plus its helpers' tokens (output
  tokens are not in it);
- dollars: bench.cost, the run's total_cost_usd plus its helpers';
- seconds: the run's _seconds.

Both panes play on one clock: the runs' seconds divided by one speed (to one decimal, rounded up
so that the slower run takes at most --seconds), shown on screen. The records hold no count per
reply: each counter climbs evenly over its run's seconds, and the run's calls come evenly spaced
in it. Under the job's name, the job's own rule when RULES holds one (T9: each file read whole),
so that what an answer says of it stands with the job that asked it. At the end: each answer's
first lines (the record's result, without its markdown marks: answer_lines; for a job with a rule
in RULES, from its first finding, without an opening paragraph that only says how the job was
done; any other job's answer from its start, as its opening often is the answer), "same answer" only when both
runs were checked right (_score), and one line with the ratios of the two runs' tokens and dollars,
rounded down.

A frame is a pure function of the moment, so the same input gives the same frames; --fast prints
the last frame at once. bench/race/race.tape records the replay with VHS.
"""

import argparse
import glob
import json
import math
import os
import re
import shutil
import sys
import textwrap
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.dirname(HERE))
import bench  # noqa: E402  (tokens, cost, median_run, usd, secs and NAMES: the benchmark's own)

# (the main page's work folders, by name: what default() takes when no folder is given)
MAIN = os.path.join(glob.escape(os.path.join(ROOT, "bench", "results")), "main-*")
SMALL = "a replay of two measured benchmark runs: the totals, the seconds and the tool calls are the runs' own"
TITLES = {"claude": "Claude Code", "fewer": "Claude Code + Fewer"}
# (a job's own rule, one line under its name: the job's words hold it, and an answer may say it
# kept it; a task with no entry gets no such line, its row left blank, and its answers are shown
# from their start: answer_lines leaves an opening out only for a job in RULES)
RULES = {"T9": "each file read whole"}
# (an answer's first finding, where its shown part begins: a heading, a list item, a table row or
# a line that begins in bold)
FINDING = re.compile(r"(#+\s|[-*+]\s|\d+[.)]\s|\||\*\*)")
# (an opening that warns is never left out: a run that says it could not keep the job's rule, or
# that something stood between it and the files, must be seen saying so)
WARNS = re.compile(r"(?i)\b(?:caveat|however|unable|cannot|can[’']t|could not|couldn[’']t|did not read|didn[’']t read|not whole)\b")
# (the logo's orange and teal for the two sides, its light indigo for the tools; GitHub's dark greys)
COLORS = {"fg": "#e6edf3", "dim": "#8b949e", "rule": "#30363d", "tool": "#a5b4fc",
          "left": "#fb923c", "right": "#2dd4bf", "ok": "#3fb950", "bad": "#f85149"}

# The counters' digits, 3 x 5 pixels, two pixel rows to a line of the terminal (half blocks).
FONT = {
    "0": ("###", "#.#", "#.#", "#.#", "###"),
    "1": (".#.", "##.", ".#.", ".#.", "###"),
    "2": ("###", "..#", "###", "#..", "###"),
    "3": ("###", "..#", "###", "..#", "###"),
    "4": ("#.#", "#.#", "###", "..#", "..#"),
    "5": ("###", "#..", "###", "..#", "###"),
    "6": ("###", "#..", "###", "#.#", "###"),
    "7": ("###", "..#", "..#", "..#", "..#"),
    "8": ("###", "#.#", "###", "#.#", "###"),
    "9": ("###", "#.#", "###", "..#", "###"),
    # (a sixth pixel row: the comma's tail below the digits)
    ",": (".", ".", ".", ".", "#", "#"),
}
BLOCKS = {("#", "#"): "█", ("#", "."): "▀", (".", "#"): "▄", (".", "."): " "}


def die(msg):
    print("race.py: " + msg, file=sys.stderr)
    sys.exit(2)


def big(text):
    """TEXT (digits and commas) in the counters' big digits: three lines."""
    px = [""] * 6
    for ch in text:
        g = FONT[ch]
        g = g + ("." * len(g[0]),) * (6 - len(g))
        for i in range(6):
            px[i] += g[i] + "."
    px = [p[:-1] for p in px]
    return ["".join(BLOCKS[ab] for ab in zip(px[2 * r], px[2 * r + 1])) for r in range(3)]


def call(c):
    """One of a record's _calls as (tool, input): the input on one line, without the run's own
    work folder (.../runs/TASK-SETUP-N/)."""
    if not isinstance(c, dict):
        return "?", str(c)
    inp = c.get("input", "")
    if not isinstance(inp, str):
        inp = json.dumps(inp, ensure_ascii=False)
    inp = re.sub(r"\S*/runs/[^/\s]+/", "", inp)
    return str(c.get("tool") or "?"), " ".join(inp.split())


def default():
    """The work folders when none is given: the main page's that are there (MAIN), by name. They
    are the folders README.md's before-and-after picture is drawn from (bench/pictures_test.py
    holds that), so the race with no folder replays that picture's two runs."""
    return sorted(d for d in glob.glob(MAIN) if os.path.isdir(os.path.join(d, "results")))


def folder_name(work):
    """A work folder's name, as bench/pictures.py names a round: the last part of its path."""
    return os.path.basename(os.path.abspath(work))


class Run:
    """One measured run (results/TASK-SETUP-N.json) as the race shows it. folder: its work folder's
    name; file: its own (TASK-SETUP-N), so that two folders' T9-fewer-2 are two runs."""

    def __init__(self, path, setup, n, folder=""):
        with open(path, encoding="utf-8") as f:
            res = json.load(f)
        self.name = "%s-%d" % (setup, n)
        self.n = n
        self.folder = folder
        self.file = os.path.basename(path)[:-5]
        self.tokens = bench.tokens(res)
        self.dollars = bench.cost(res)
        self.seconds = res.get("_seconds")
        self.calls = [call(c) for c in res.get("_calls") or []]
        self.right = not res.get("error") and res.get("_score") == "right"
        self.answer = res.get("result") or ""


def runs(work, task, setup):
    """The runs of TASK with SETUP in the work folder WORK."""
    rd = os.path.join(work, "results")
    if not os.path.isdir(rd):
        die("no results folder in %s" % work)
    got = []
    for fn in sorted(os.listdir(rd)):
        if fn.endswith(".json"):
            t, _, rest = fn[:-5].partition("-")
            s, _, n = rest.rpartition("-")
            if t == task and s == setup and n.isdigit():
                got.append(Run(os.path.join(rd, fn), s, int(n), folder_name(work)))
    return got


def median(rs):
    """The median run of RS by bench.median_run, the one rule of the race and of the
    before-and-after picture (bench/pictures.py's median_record): sorted by tokens, then by
    dollars, then by the work folder's name, then by the run's own (TASK-SETUP-N); of an even
    count, the lower middle one."""
    return bench.median_run([(r.tokens, r.dollars, r.folder, r.file, r) for r in rs])[4]


def times(a, b):
    """a / b rounded down: whole from 10 up, else to one decimal; None when b is 0."""
    if not b:
        return None
    r = a / b
    return "%dx" % math.floor(r + 1e-9) if r >= 10 else "%gx" % (math.floor(r * 10 + 1e-9) / 10)


def less(a, b, what):
    """'69x fewer tokens' (or '2.5x more tokens') of b against a."""
    return "%s fewer %s" % (times(a, b), what) if a >= b else "%s more %s" % (times(b, a), what)


class Race:
    """The two sides (each its setup's median run: median) and the one clock they play on. WORK: one
    work folder (that folder alone), or a list of them: their runs pooled, every folder held to
    what one folder is held to (a results folder, runs of both sides)."""

    def __init__(self, work, task="T9", left="claude", right="fewer", seconds=20.0):
        works = [work] if isinstance(work, (str, os.PathLike)) else list(work)
        if not works:
            die("no work folder")
        names = [folder_name(w) for w in works]
        for n in names:
            # (the rule tells a run by its folder's name and its own: one folder given twice, or two
            # folders of one name, would leave two runs that nothing tells apart)
            if names.count(n) > 1:
                die("two work folders are named %s: a run is told by its folder's name and its own" % n)
        sides = []
        for s in (left, right):
            rs = []
            for w in works:
                mine = runs(w, task, s)
                if not mine:
                    die("no runs of %s with %s in %s" % (task, s, w))
                rs += mine
            m = median(rs)
            if m.seconds is None:
                die("the run %s of %s has no _seconds" % (m.name if len(works) == 1 else "%s/%s" % (m.folder, m.file), task))
            sides.append(m)
        self.works = works
        self.left, self.right = sides
        self.setups = (left, right)
        self.task = task
        slow = max(r.seconds for r in sides)
        # (one speed for both, to one decimal, rounded up: the slower run takes at most SECONDS)
        self.speed = max(0.1, math.ceil(round(slow / seconds * 10, 6)) / 10)
        self.end = slow / self.speed

    def ratio(self):
        """The last line: the two runs' tokens and dollars against each other, rounded down."""
        a, b = self.left, self.right
        said = [less(a.tokens, b.tokens, "tokens") if b.tokens and a.tokens else None,
                less(a.dollars, b.dollars, "dollars") if b.dollars and a.dollars else None]
        return "%s: %s" % (TITLES.get(self.setups[1], "Claude Code + " + self.setups[1]), ", ".join(x for x in said if x))


def sgr(style):
    """The escape code of a style: a colour name, '+b' for bold."""
    name, _, b = style.partition("+")
    h = COLORS[name]
    return "\x1b[%s38;2;%d;%d;%dm" % ("1;" if b else "", int(h[1:3], 16), int(h[3:5], 16), int(h[5:7], 16))


def paint(segs, width, color):
    """Segments (text, style) as one line of exactly WIDTH columns, cut at its end."""
    out, used = "", 0
    for text, style in segs:
        text = text[: max(0, width - used)]
        if text:
            used += len(text)
            out += sgr(style) + text + "\x1b[0m" if color and style else text
    return out + " " * (width - used)


def answer_lines(text, width, n, from_finding=False):
    """The first N lines of an answer wrapped to WIDTH, without markdown's marks. With
    FROM_FINDING (only a job with a rule in RULES: its opening repeats the job's rule), from its
    first finding: when its first line is a paragraph that leads into nothing (it does not end in
    ':') and its second is a FINDING, the first is left out (as 'I read all 20 modules in full, in
    order, without grep.': how the job was done, not what it found), unless it warns of something
    (WARNS: 'One caveat: ...' is always shown). Else from its start (another job's opening is
    often the answer itself: '163 tests ran: 161 passed, ...')."""
    kept = []
    for raw in text.splitlines():
        raw = raw.strip()
        line = re.sub(r"^#+\s*", "", raw).replace("**", "").replace("`", "")
        if line and not set(line) <= set("|-: "):
            kept.append((raw, line))
    if (from_finding and len(kept) > 1 and not FINDING.match(kept[0][0]) and not kept[0][1].endswith(":")
            and not WARNS.search(kept[0][1]) and FINDING.match(kept[1][0])):
        kept = kept[1:]
    out = []
    for raw, line in kept:
        out += textwrap.wrap(line, width)
    if len(out) > n:
        out = out[:n]
        if out:
            out[-1] = out[-1][: width - 1] + "…"
    return out


def pane(run, r, p, rows, side, setup, from_finding=False):
    """One side's rows (lists of segments) at the records' second R, P columns wide (FROM_FINDING:
    answer_lines's)."""
    done = r >= run.seconds
    f = 1.0 if done or run.seconds <= 0 else r / run.seconds
    n = len(run.calls)
    k = n if done else min(n, int(f * (n + 1)))
    tokens = run.tokens if done else int(run.tokens * f)
    out = [[(TITLES.get(setup, "Claude Code + " + setup), side + "+b")], []]
    num = "{:,}".format(tokens)
    b = big(num)
    out += [[(x, side + "+b")] for x in b] if len(b[0]) <= p else [[], [(num, side + "+b")], []]
    out.append([("tokens", "dim"), ("  ·  ", "dim"), (bench.usd(run.dollars if done else run.dollars * f), side + "+b")])
    out.append([(bench.secs(run.seconds if done else r), "fg"), ("  ·  ", "dim"), ("%d tool call%s" % (k, "" if k == 1 else "s"), "fg")])
    area = rows - 14
    if done:
        label = "answer, checked right" if run.right else "answer, not right"
        out.append([("── " + label + " ", "ok" if run.right else "bad"), ("─" * p, "rule")])
        out += [[(x, "fg")] for x in answer_lines(run.answer, p, area, from_finding)]
    else:
        out.append([("─" * p, "rule")])
        for tool, inp in run.calls[max(0, k - area):k]:
            room = p - len(tool) - 1
            out.append([(tool, "tool"), (" " + (inp if len(inp) <= room else inp[: max(0, room - 1)] + "…"), "fg")])
    return out + [[]] * (rows - 6 - len(out))


def frame(race, v, cols, rows, color=True):
    """The screen at moment V of the replay (seconds since it started): ROWS lines of COLS."""
    p = (cols - 3) // 2
    r = v * race.speed
    end = v >= race.end - 1e-9
    job = "the same job: " + bench.NAMES.get(race.task, race.task)
    speed = "x%g speed" % race.speed
    job = job[: max(0, cols - len(speed) - 1)]
    lines = [paint([(job, "dim"), (" " * (cols - len(job) - len(speed)), None), (speed, "dim")], cols, color)]
    rule = RULES.get(race.task)
    # (the job's rule under its name, in the row that is blank without one: no row taken)
    lines.append(paint([(" " * len("the same job: "), None), (rule, "dim")], cols, color) if rule else " " * cols)
    a = pane(race.left, r, p, rows, "left", race.setups[0], race.task in RULES)
    b = pane(race.right, r, p, rows, "right", race.setups[1], race.task in RULES)
    for x, y in zip(a, b):
        lines.append(paint(x, p, color) + paint([(" │ ", "rule")], 3, color) + paint(y, cols - p - 3, color))
    same = end and race.left.right and race.right.right
    for text, style in (("same answer" if same else "", "ok+b"), (race.ratio() if end else "", "fg+b")):
        pad = max(0, (cols - len(text)) // 2)
        lines.append(paint([(" " * pad, None), (text, style)], cols, color))
    small = textwrap.wrap(SMALL, cols)[:2]
    lines += [paint([(x, "dim")], cols, color) for x in [""] * (2 - len(small)) + small]
    return lines


def play(race, cols, rows, fps, lead, hold):
    """The replay in real time: frame 0 for LEAD seconds, a frame every 1/FPS of the clock, the
    last one for HOLD seconds."""
    out = sys.stdout
    dt = 1.0 / fps
    last = math.ceil(race.end / dt - 1e-9)

    def draw(v):
        out.write("".join("\x1b[%d;1H%s" % (i + 1, x) for i, x in enumerate(frame(race, v, cols, rows))))
        out.flush()

    out.write("\x1b[?25l\x1b[2J")
    t0 = time.monotonic()
    try:
        draw(0.0)
        for k in range(1, last + 1):
            time.sleep(max(0.0, t0 + lead + k * dt - time.monotonic()))
            draw(min(k * dt, race.end))
        time.sleep(hold)
    finally:
        out.write("\x1b[0m\x1b[?25h\x1b[%d;1H\n" % rows)
        out.flush()


def main(argv=None):
    # (standard output and error as UTF-8 whatever the system's default: Windows opens them as
    # cp1252 when they are no terminal, which has no box-drawing characters for the frames)
    for s in (sys.stdout, sys.stderr):
        if hasattr(s, "reconfigure"):
            s.reconfigure(encoding="utf-8", errors=s.errors)
    ap = argparse.ArgumentParser(description="A replay of two measured benchmark runs of one job, side by side.")
    ap.add_argument("work", nargs="*", help="a work folder of bench.py, or several: their runs pooled (default: the main page's that are there, bench/results/main-*)")
    ap.add_argument("--task", default="T9", help="the task (default T9, the long review)")
    ap.add_argument("--left", default="claude", help="the left side's setup (default claude)")
    ap.add_argument("--right", default="fewer", help="the right side's setup (default fewer)")
    ap.add_argument("--seconds", type=float, default=20.0, help="the most seconds the slower run takes on screen (default 20)")
    ap.add_argument("--fast", action="store_true", help="print the last frame at once")
    ap.add_argument("--size", help="COLSxROWS (default: the terminal's)")
    ap.add_argument("--fps", type=float, default=10.0)
    ap.add_argument("--lead", type=float, default=1.0, help="seconds of the first frame before the clock starts")
    ap.add_argument("--hold", type=float, default=6.0, help="seconds of the last frame")
    a = ap.parse_args(argv)
    if a.size:
        m = re.fullmatch(r"(\d+)x(\d+)", a.size)
        if not m:
            die("--size is COLSxROWS, as 80x22")
        cols, rows = int(m.group(1)), int(m.group(2))
    else:
        cols, rows = shutil.get_terminal_size((80, 24))
    if cols < 60 or rows < 18:
        die("the terminal is %dx%d: the race needs at least 60x18" % (cols, rows))
    works = a.work or default()
    if not works:
        die("no work folder given, and no bench/results/main-* here")
    race = Race(works, a.task, a.left, a.right, a.seconds)
    if a.fast:
        print("\n".join(frame(race, race.end, cols, rows, color=sys.stdout.isatty())))
        return 0
    play(race, cols, rows, a.fps, a.lead, a.hold)
    return 0


if __name__ == "__main__":
    sys.exit(main())
