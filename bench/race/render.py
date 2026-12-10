#!/usr/bin/env python3
"""The race's video and its GIF, with the cast: one command from work folders of bench.py.

    python3 bench/race/render.py [WORK ...] [--mp4 race.mp4] [--gif assets/race.gif] [--no-runs]

WORK is a work folder of bench.py: one is that folder alone, of several the runs are pooled, as
race.py takes them. With none: race.py's own default, the main page's work folders that are there
(bench/results/main-*), which makes README.md's GIF: the two runs of its before-and-after picture
(the same rule over the same folders: race.py). Four steps:

1. VHS records bench/race/race.tape: race.py's replay of the folders, as it always was (the tape
   types race.py and nothing else; RACE_RESULTS: the folders, each an absolute path checked
   here, one space between, so the tape's shell hands race.py one argument a folder).
2. Headless Chrome draws three still parts of assets/cartoon/hero-dark.svg, each on a transparent
   ground: Claude Code (our little terminal whose glass head holds the goldfish, its brain),
   the elephant (Fewer) with the page it brings back, and the name tag (the pill with Anthropic's
   mark and the words Claude Code: the hero's group as it stands, drawn at one uniform scale).
3. ffmpeg sets the recording, unscaled and untouched, under a band of the terminal's own ground
   (BAND pixels high) and lays the parts in the band only: Claude Code over the left pane (Claude
   Code alone), the name tag beside it, by that pane's title, the elephant over the right pane
   (with Fewer). Nothing is laid on the recording, so no part covers a number, a counter or a line
   of the replay at any moment, and every part stands still from the first frame to the last.
   It writes the mp4 (H.264) and, from the same composition, the GIF (10 frames a second, 800 px
   wide, one palette).
4. Beside the GIF, the file of what was recorded (the GIF's path and .json: for README.md's GIF,
   assets/race.gif.json): the GIF's own bytes, counted, and their SHA-256, and the two runs the
   replay shows: each one's setup, its work folder's name and its own, its tokens, dollars,
   seconds and tool calls, as race.py takes them of the same folders (recorded). No test can read
   two runs out of a recording, but it can read this file: bench/race/race_test.py holds
   README.md's GIF to it (the GIF is the recording the file tells of, and its two runs are the
   ones race.py takes of the main page's folders today), and bench/pictures_test.py holds those
   two to the before-and-after picture's. --no-runs: no such file is written.

It refuses: a WORK path with a character a shell would read (the tape's shell reads it; every
folder given is checked, a space too), folders that race.py cannot replay (race.py's own
message: each must have its results and runs of both sides), a missing vhs, ffmpeg, ffprobe or
Chrome (CHROME= the path of one), and parts that would stand outside the band or on one another.
It writes nothing before the parts and the recording are made.
"""

import argparse
import hashlib
import json
import os
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import race  # noqa: E402  (its default folders, and to refuse what race.py cannot replay, before recording)

TAPE = os.path.join(HERE, "race.tape")
HERO = os.path.join(ROOT, "assets", "cartoon", "hero-dark.svg")
GROUND = "0x0d1117"  # the tape's theme's background
BAND = 200
PANE_X = (36, 666)  # where the two panes' titles start in the recording (1280 px wide, font 28)
GAP = 20
# (name, the hero's elements in the hero's order, height in pixels, margin in the hero's units:
# the light edges' strokes stand out of the shapes' box)
PARTS = (
    ("claude", ("edge", "terminal"), 176, 24),
    ("tag", ("name-tag",), 52, 2),
    ("fewer", ("page", "elephant-edge", "elephant"), 176, 12),
)
SAFE = re.compile(r"[A-Za-z0-9._/+-]+")
CHROME_MAC = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
# (one quantizer, one key frame, no psychovisual noise: the band's still parts are coded once and
# then copied, so the name tag's pixels are the same in every frame of the video too)
MP4 = ["-c:v", "libx264", "-preset", "slow", "-qp", "18", "-x264-params", "psy=0:aq-mode=0:keyint=infinite:scenecut=0",
       "-movflags", "+faststart"]


def gif(strip, rows):
    """The GIF's filters: 10 frames a second, 800 px wide, one palette without dithering. The
    palette: 48 colours the replay needs most (as before), then the band's own colours exactly
    (the input STRIP: ROWS rows of 16), then the rest of the 48's palette (its transparent
    entry, which the GIF's frames use for what did not change). So no part of the band, and no
    colour of the name tag's mark, is turned into another colour."""
    return ("fps=10,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=48:stats_mode=diff,split[pa][pb];"
            "[pa]crop=16:3:0:0[q1];[pb]crop=16:%d:0:%d[q3];[q1][%d:v][q3]vstack=inputs=3[p];"
            "[b][p]paletteuse=dither=none:diff_mode=rectangle") % (13 - rows, 3 + rows, strip)


def band_colors(drawn):
    """The colours the parts are drawn with (their SVG's #RRGGBB, in order), and the ground."""
    got = ["#" + GROUND[2:].upper()]
    for c in re.findall(r"#[0-9A-Fa-f]{6}\b", drawn):
        if c.upper() not in got:
            got.append(c.upper())
    return got


def strip_png(colors, path):
    """A PNG of the COLORS, 16 to a row (the last one repeated to fill the row): its rows."""
    rows = -(-len(colors) // 16)
    if not 1 <= rows <= 4:
        die("the band has %d colours: at most 64" % len(colors))
    cs = colors + [colors[-1]] * (rows * 16 - len(colors))
    raw = b"".join(b"\x00" + b"".join(bytes.fromhex(c[1:]) + b"\xff" for c in cs[r * 16:r * 16 + 16]) for r in range(rows))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 16, rows, 8, 6, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))
    return rows


def die(msg):
    print("render.py: " + msg, file=sys.stderr)
    sys.exit(2)


def folders(works):
    """The work folders WORKS as the tape's shell gets them: each an absolute path, refused when
    it holds a character a shell would read (anything outside SAFE: a space too). The tape's shell
    reads RACE_RESULTS unquoted, so its words must be these folders and nothing else: every folder
    is checked, never the joined text alone."""
    if not works:
        die("no work folder given, and no bench/results/main-* here")
    got = [os.path.abspath(w) for w in works]
    for w in got:
        if not SAFE.fullmatch(w):
            die("the tape types the work folder into a shell: only letters, digits and . _ / + - in its path, not %r" % w)
    return got


def results_env(works):
    """RACE_RESULTS for the tape: the checked folders (folders) with one space between."""
    return " ".join(folders(works))


def runs_file(gif_path):
    """The file of a GIF's two runs: beside the GIF, the GIF's own name and .json."""
    return gif_path + ".json"


def recorded(r, gif_path):
    """What the file beside a GIF tells (runs_file): the GIF itself, its bytes counted and their
    SHA-256, so that the file tells of this recording and of no other; the task; and the two runs
    the Race R replays, left then right: each one's setup, its work folder's name and its own (as
    README.md's before-and-after picture names its runs), and its numbers as race.py shows them
    (tokens, dollars, seconds, how many tool calls, whether it was checked right)."""
    with open(gif_path, "rb") as f:
        data = f.read()
    runs = [dict(setup=s, folder=x.folder, run=x.file, tokens=x.tokens, dollars=x.dollars, seconds=x.seconds, tool_calls=len(x.calls), right=x.right)
            for s, x in zip(r.setups, (r.left, r.right))]
    return dict(gif=dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest()), task=r.task, runs=runs)


def element(svg, eid):
    """The text of the element with the id EID as it stands in SVG: a g with all it holds, or one
    other element."""
    m = re.search(r'<(\w+) id="%s"' % re.escape(eid), svg)
    if not m:
        die("the hero has no element %s" % eid)
    s, tag = m.start(), m.group(1)
    if tag != "g":
        e = svg.index(">", s) + 1
        if svg[e - 2] != "/":
            e = svg.index("</%s>" % tag, s) + len(tag) + 3
        return svg[s:e]
    depth = 0
    for t in re.finditer(r"<g\b|</g>", svg[s:]):
        depth += -1 if t.group() == "</g>" else 1
        if depth == 0:
            return svg[s:s + t.end()]
    die("the hero's element %s does not close" % eid)


def parts(svg):
    """Each part's SVG text: the hero's defs, then its elements, each as it stands in the hero."""
    defs = svg[svg.index("<defs>"):svg.index("</defs>") + len("</defs>")]
    return {name: (defs, "".join(element(svg, i) for i in ids)) for name, ids, _, _ in PARTS}


def chrome_argv(chrome, tmp, *more):
    return [chrome, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
            "--no-default-browser-check", "--disable-extensions", "--disable-background-networking",
            "--disable-component-update", "--disable-sync", "--force-device-scale-factor=1",
            "--user-data-dir=" + os.path.join(tmp, "chrome")] + list(more)


def chrome_run(argv, done):
    """Chrome's output and its messages, read until DONE is in them (or Chrome ends); then Chrome
    is stopped. Its exit code is not read: on a Mac, headless Chrome writes what it was asked,
    then can hang at its teardown for half a minute and end with an error; what it wrote is
    checked instead."""
    p = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
    got = b""
    try:
        for line in p.stdout:
            got += line
            if done in got:
                break
    finally:
        try:
            os.killpg(p.pid, signal.SIGKILL)  # Chrome and its helpers
        except ProcessLookupError:
            pass
        p.wait()
    return got.decode("utf-8", "replace")


def measure(chrome, tmp, svg):
    """Each part's box in the hero's units (its shapes', without their strokes)."""
    names = [n for n, _, _, _ in PARTS]
    got = parts(svg)
    body = "".join('<g id="pick-%s">%s</g>' % (n, got[n][1]) for n in names)
    page = os.path.join(tmp, "measure.html")
    with open(page, "w") as f:
        f.write('<!doctype html><html><body><svg xmlns="http://www.w3.org/2000/svg" width="1200" height="500">'
                + got[names[0]][0] + body + '</svg><pre id="out"></pre><script>var o = [];'
                + "for (const n of " + json.dumps(names) + ") { const b = document.getElementById('pick-' + n).getBBox();"
                + " o.push([n, b.x, b.y, b.width, b.height].join(' ')); }"
                + " document.getElementById('out').textContent = o.join(';');</script></body></html>")
    out = chrome_run(chrome_argv(chrome, tmp, "--dump-dom", "file://" + page), b"</html>")
    m = re.search(r'<pre id="out">([^<]+)</pre>', out)
    if not m:
        die("Chrome did not measure the parts:\n" + out[-2000:])
    boxes = {}
    for x in m.group(1).split(";"):
        n, *b = x.split()
        boxes[n] = tuple(float(v) for v in b)
    return boxes


def png_size(path):
    with open(path, "rb") as f:
        head = f.read(24)
    if head[:8] != b"\x89PNG\r\n\x1a\n":
        die("%s is not a PNG" % path)
    return struct.unpack(">II", head[16:24])


def draw(chrome, tmp, svg):
    """Each part as a PNG on a transparent ground: name -> (path, width, height)."""
    boxes = measure(chrome, tmp, svg)
    got = parts(svg)
    drawn = {}
    for name, _, height, margin in PARTS:
        x, y, w, h = boxes[name]
        x, y, w, h = x - margin, y - margin, w + 2 * margin, h + 2 * margin
        width = round(height * w / h)
        page = os.path.join(tmp, name + ".html")
        png = os.path.join(tmp, name + ".png")
        with open(page, "w") as f:
            f.write('<!doctype html><html><head><style>html, body { margin: 0; padding: 0; background: transparent; overflow: hidden }'
                    ' svg { display: block }</style></head><body><svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d"'
                    ' viewBox="%g %g %g %g">%s%s</svg></body></html>' % ((width, height, x, y, w, h) + got[name]))
        out = chrome_run(chrome_argv(chrome, tmp, "--default-background-color=00000000", "--window-size=%d,%d" % (width, height),
                                     "--screenshot=" + png, "file://" + page), b"bytes written to file")
        if not os.path.isfile(png):
            die("Chrome did not draw %s:\n%s" % (name, out[-2000:]))
        if png_size(png) != (width, height):
            die("Chrome drew %s %dx%d, not %dx%d" % ((name,) + png_size(png) + (width, height)))
        drawn[name] = (png, width, height)
    return drawn


def fits(places, width, band):
    """Refuses a part outside the band (WIDTH x BAND at the top) or on another part."""
    for n, (x, y, w, h) in sorted(places.items()):
        if x < 0 or y < 0 or x + w > width or y + h > band:
            die("%s (%dx%d at %d,%d) would stand outside the band of %dx%d" % (n, w, h, x, y, width, band))
    names = sorted(places)
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            (ax, ay, aw, ah), (bx, by, bw, bh) = places[a], places[b]
            if ax < bx + bw and bx < ax + aw and ay < by + bh and by < ay + ah:
                die("%s and %s would stand on one another" % (a, b))
    return places


def layout(sizes, width, band=BAND):
    """Where each part stands in the band: name -> (x, y, w, h). SIZES: name -> (w, h)."""
    (cw, ch), (tw, th), (fw, fh) = sizes["claude"], sizes["tag"], sizes["fewer"]
    return fits(dict(claude=(PANE_X[0], (band - ch) // 2, cw, ch),
                     tag=(PANE_X[0] + cw + GAP, band - th - GAP, tw, th),
                     fewer=(PANE_X[1], (band - fh) // 2, fw, fh)), width, band)


def composition(ffmpeg, recording, pngs, places, width, height, band, then, out, more=()):
    """The ffmpeg command: the recording (WIDTH x HEIGHT) unscaled under the band, the parts
    (PNGS: name -> path) laid in the band at PLACES, then the filters THEN; OUT: the output's
    arguments. MORE: inputs that THEN reads (the first is input len(PNGS) + 1)."""
    names = sorted(pngs)
    fits(places, width, band)
    argv = [ffmpeg, "-v", "error", "-y", "-i", recording]
    for n in names + list(more):
        argv += ["-i", pngs.get(n, n)]
    g = "[0:v]format=rgb24,pad=%d:%d:0:%d:color=%s[s0]" % (width, height + band, band, GROUND)
    for k, n in enumerate(names, 1):
        g += ";[s%d][%d:v]overlay=%d:%d:format=rgb[s%d]" % (k - 1, k, places[n][0], places[n][1], k)
    g += ";[s%d]%s[v]" % (len(names), then)
    return argv + ["-filter_complex", g, "-map", "[v]"] + list(out)


def tape_size():
    with open(TAPE) as f:
        t = f.read()
    return tuple(int(re.search(r"^Set %s (\d+)$" % k, t, re.M).group(1)) for k in ("Width", "Height"))


def tool(name, env=None, mac=None):
    path = os.environ.get(env) if env else None
    path = path or shutil.which(name) or (mac if mac and os.path.isfile(mac) else None)
    if not path:
        die("no %s here%s" % (name, " (%s=the path of one)" % env if env else ""))
    return path


def run(argv, what, **kw):
    p = subprocess.run(argv, capture_output=True, text=True, **kw)
    if p.returncode:
        die("%s failed:\n%s" % (what, (p.stdout + p.stderr)[-3000:]))
    return p.stdout


def main(argv=None):
    ap = argparse.ArgumentParser(description="The race's video and GIF with the cast, from work folders of bench.py.")
    ap.add_argument("work", nargs="*", help="a work folder of bench.py, or several: their runs pooled (default: the main page's that are there, bench/results/main-*)")
    ap.add_argument("--mp4", default=os.path.join(ROOT, "race.mp4"), help="the video (default race.mp4 at the repository's root)")
    ap.add_argument("--gif", default=os.path.join(ROOT, "assets", "race.gif"), help="the GIF (default assets/race.gif)")
    ap.add_argument("--no-runs", action="store_true", help="do not write the file of the two recorded runs beside the GIF (the GIF's path and .json)")
    a = ap.parse_args(argv)
    works = folders(a.work or race.default())
    # (race.py's own refusals: no results folder, no runs of a side, no _seconds; and the two runs
    # the tape's race.py replays: it gets these folders, and its task and sides are its defaults)
    replayed = race.Race(works)
    vhs, ffmpeg, ffprobe = tool("vhs"), tool("ffmpeg"), tool("ffprobe")
    chrome = tool("google-chrome", "CHROME", CHROME_MAC)
    width, height = tape_size()
    with open(HERO) as f:
        svg = f.read()
    tmp = tempfile.mkdtemp(prefix="race-render-")
    try:
        drawn = draw(chrome, tmp, svg)
        places = layout(dict((n, (w, h)) for n, (_, w, h) in drawn.items()), width)
        pngs = dict((n, p) for n, (p, _, _) in drawn.items())
        rec = os.path.join(tmp, "race.mp4")
        run([vhs, TAPE, "-o", rec], "vhs", cwd=ROOT, env=dict(os.environ, RACE_RESULTS=results_env(works)))
        got = run([ffprobe, "-v", "error", "-select_streams", "v:0", "-show_entries", "stream=width,height", "-of", "csv=p=0", rec], "ffprobe").strip()
        if got != "%d,%d" % (width, height):
            die("the recording is %s, not %d,%d as race.tape sets" % (got, width, height))
        strip = os.path.join(tmp, "colors.png")
        rows = strip_png(band_colors("".join("".join(p) for p in parts(svg).values())), strip)
        run(composition(ffmpeg, rec, pngs, places, width, height, BAND, "format=yuv420p", MP4 + [a.mp4]), "ffmpeg (the mp4)")
        run(composition(ffmpeg, rec, pngs, places, width, height, BAND, gif(len(pngs) + 1, rows), [a.gif], [strip]), "ffmpeg (the GIF)")
        if not a.no_runs:
            with open(runs_file(a.gif), "w", encoding="utf-8", newline="\n") as f:
                f.write(json.dumps(recorded(replayed, a.gif), indent=1) + "\n")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    for p in (a.mp4, a.gif):
        print("%s: %d bytes" % (p, os.path.getsize(p)))
    if not a.no_runs:
        print("%s: %s" % (runs_file(a.gif), " and ".join("%s/%s" % (x.folder, x.file) for x in (replayed.left, replayed.right))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
