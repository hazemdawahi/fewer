#!/usr/bin/env python3
"""The website's numbers and its generated parts, from the committed benchmark results.

    python3 site/build.py            write site/data.json, the generated parts of site/index.html, and site/assets/
    python3 site/build.py --check    change nothing; exit 1 naming what is stale
    (--results DIR, --root DIR as bench/pictures.py has them; bench/pictures.py runs this after its own work)

Every number comes through bench/pictures.py's own functions (scan, Group) and bench.py's (summed,
NAMES, MAIN): nothing is counted again here. The page shows the 9 everyday jobs (bench.MAIN), each with
its saving in tokens. Standard library only.
"""
import json, os, re, shutil, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(ROOT, "bench"))
import bench  # noqa: E402
import pictures  # noqa: E402

REPO_URL = "https://github.com/hazemdawahi/fewer"

# The long review of 20 files: the job of the page's big number.
LONG = "T9"
# Copied from assets/ into site/assets/ when they are there (by file name: a new logo changes the site with no edit here).
# Nothing else stays in site/assets/: a file that is not listed here is taken out of it.
COPY = ["logo-light.svg", "logo-dark.svg", "logo-mark-light.svg", "logo-mark-dark.svg", "logo-small-light.svg", "logo-small-dark.svg",
        # the cartoon: the scene at the top, Claude Code (a terminal with a goldfish for a brain) and the elephant in "How it works", the GIF
        "cartoon/hero-light.svg", "cartoon/hero-dark.svg", "cartoon/terminal.svg", "cartoon/elephant.svg", "cartoon.gif"]
# The GIF's words, for whoever cannot see it (the page shows the GIF only once assets/cartoon.gif is there).
GIF_ALT = ("Chat papers pile up on Claude Code, a small terminal whose glass head holds a goldfish for a brain; the "
           "goldfish goes dizzy. The elephant, Fewer, vacuums the papers up with its trunk, then sneezes back the "
           "one exact page.")

MARK = re.compile(r"<!--g:([a-z-]+)-->(.*?)<!--/g-->", re.S)
# The scene at the top of the page: the cartoon's own two pictures, inline, so they stay the one source and the
# page's script can move their parts by id. Each one's ids (and what points at them) get a prefix, l- or d-, so
# both can stand in one page, and its svg element a class by which the style shows the one for the system's
# light or dark setting; nothing else in them changes (the name tag and its mark above all).
HERO = (("cartoon/hero-light.svg", "l-", "scene scene-l"), ("cartoon/hero-dark.svg", "d-", "scene scene-d"))
# The headline's own number, which the page shows big: its percent of fewer tokens.
HEADLINE_PCT = re.compile(r"up to (\d+)% fewer tokens")


def inline_svg(text, prefix, cls):
    """One picture, ready to stand inline in the page: its ids prefixed, and a class on its svg element."""
    s = text.strip()
    s = re.sub(r'(\s)id="([^"]+)"', lambda m: '%sid="%s%s"' % (m.group(1), prefix, m.group(2)), s)
    s = re.sub(r'href="#([^"]+)"', lambda m: 'href="#%s%s"' % (prefix, m.group(1)), s)
    s = re.sub(r"url\(#([^)]+)\)", lambda m: "url(#%s%s)" % (prefix, m.group(1)), s)
    s = re.sub(r'aria-labelledby="([^"]+)"', lambda m: 'aria-labelledby="%s"' % " ".join(prefix + i for i in m.group(1).split()), s)
    return s.replace("<svg ", '<svg class="%s" ' % cls, 1)


def readme_bits(text):
    """The README's headline words and install line."""
    h3 = re.search(r'<h3 align="center">(.*?)</h3>', text, re.S).group(1)
    headline = re.sub(r"<!--.*?-->", "", h3).strip()
    install = re.search(r"## Install.*?```sh\n(.*?)\n```", text, re.S).group(1).strip()
    return headline, install


def build_data(results, root):
    rounds, notes = pictures.scan(results)
    g = pictures.Group(pictures.OPUS, rounds, [])
    # (rounds of two kinds of login are never one page's numbers: pictures.py's site_differ, which it asks
    # too before it writes. Rounds all of one login are the page's whichever it is)
    differ = pictures.site_differ(rounds)
    if differ:
        raise SystemExit("site/build.py: %s%s" % (pictures.REFUSED, differ))
    headline, install = readme_bits(pictures.slurp(os.path.join(root, "README.md")))
    pct = HEADLINE_PCT.search(headline)
    if not pct:
        raise SystemExit("site/build.py: the README's headline no longer says 'up to N% fewer tokens': change the page's big number with it")
    pct = int(pct.group(1))
    both = ("claude", "fewer")
    rows = []
    for t in bench.MAIN:
        if not g.has((t,), both):
            continue
        less = pictures.pct(bench.summed(g.got, (t,), "claude"), bench.summed(g.got, (t,), "fewer"))
        if t == LONG:
            # (the long review has one number on the page: the headline's, the lowest round's)
            less = pct
        if less > 0:
            rows.append(dict(name=bench.NAMES.get(t, t), tokens_less=less))
    rows.sort(key=lambda r: (-r["tokens_less"], r["name"]))
    data = dict(
        pct=pct, install=install,
        source=dict(model=pictures.short_name(g.model), claude_code=g.version, systems=g.systems, jobs=len(rows),
                    runs=g.runs(tuple(bench.MAIN), both), bench_url=REPO_URL + "/tree/main/bench", results_url=REPO_URL + "/tree/main/bench/results"),
        long=dict(runs=g.runs((LONG,), both)) if g.has((LONG,), both) else None, rows=rows)
    return data


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")


def parts(data, assets, root=ROOT):
    """name -> the text between <!--g:NAME--> marks in index.html."""
    s = data["source"]
    systems = " and ".join(s["systems"])
    out = dict()
    # (a <wbr> after each slash: on a narrow screen the command breaks only there, never inside a word; it adds
    # no text, so Copy copies the command whole)
    out["install"] = re.sub(r"/(?=[^/\s])", "/<wbr>", esc(data["install"]))
    out["source"] = "Claude %s, Claude Code %s: %d runs of the %d everyday jobs on GitHub's clean %s machines." % (
        esc(s["model"]), s["claude_code"], s["runs"], s["jobs"], systems)
    out["table"] = "\n".join('<tr><td>%s</td><td class="n">%d%% fewer</td></tr>' % (esc(r["name"]), r["tokens_less"]) for r in data["rows"])
    out["gif"] = '<p class="gif"><img src="assets/cartoon.gif" alt="%s" width="720" loading="lazy"></p>' % esc(GIF_ALT) if "cartoon.gif" in assets else ""
    out["data"] = '<script type="application/json" id="data">\n%s\n</script>' % json.dumps(data, indent=1, sort_keys=True).replace("</", "<\\/")
    # the tab icon is drawn at 16 pixels: the small form, drawn for that size, before the full mark
    icon = [f for f in ("logo-small-light.svg", "logo-mark-light.svg") if f in assets]
    out["icon"] = '<link rel="icon" href="assets/%s" type="image/svg+xml">' % icon[0] if icon else ""
    # the first screen: the scene, the headline's big number, the long review's replay
    out["pct"] = str(data["pct"])
    out["replay"] = "One long review, replayed: %d measured runs" % data["long"]["runs"] if data["long"] else ""
    out["rows"] = str(len(data["rows"]))
    out["hero"] = "\n".join(inline_svg(pictures.slurp(os.path.join(root, "assets", f)), pre, cls) for f, pre, cls in HERO if f in assets)
    return out


def main(argv):
    check = "--check" in argv
    results = argv[argv.index("--results") + 1] if "--results" in argv else os.path.join(ROOT, "bench", "results")
    root = argv[argv.index("--root") + 1] if "--root" in argv else ROOT
    site = os.path.join(root, "site")
    data = build_data(results, root)
    assets = [f for f in COPY if os.path.exists(os.path.join(root, "assets", f))]
    want = dict()
    want[os.path.join(site, "data.json")] = json.dumps(data, indent=1, sort_keys=True) + "\n"
    ip = os.path.join(site, "index.html")
    html = pictures.slurp(ip)
    new = parts(data, assets, root)
    used = set()

    def put(m):
        used.add(m.group(1))
        return "<!--g:%s-->%s<!--/g-->" % (m.group(1), new[m.group(1)]) if m.group(1) in new else m.group(0)

    want[ip] = MARK.sub(put, html)
    bad = [k for k in used if k not in new]
    stale = []
    for p, text in sorted(want.items()):
        old = pictures.slurp(p) if os.path.exists(p) else None
        if old != text:
            stale.append(os.path.relpath(p, root).replace(os.sep, "/"))
            if not check:
                with open(p, "w", encoding="utf-8", newline="\n") as fh:
                    fh.write(text)
    for f in assets:
        src, dst = os.path.join(root, "assets", f), os.path.join(site, "assets", f)
        if not os.path.exists(dst) or open(src, "rb").read() != open(dst, "rb").read():
            stale.append(os.path.relpath(dst, root).replace(os.sep, "/"))
            if not check:
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                shutil.copyfile(src, dst)
    # (site/assets holds the listed files and nothing else: a picture the page no longer shows is taken out)
    here = os.path.join(site, "assets")
    for dp, _, fs in os.walk(here):
        for f in fs:
            full = os.path.join(dp, f)
            if os.path.relpath(full, here).replace(os.sep, "/") not in COPY:
                stale.append(os.path.relpath(full, root).replace(os.sep, "/"))
                if not check:
                    os.remove(full)
    for b in bad:
        print("index.html has a mark g:%s that build.py does not know" % b)
    print("%d everyday jobs, %d runs" % (data["source"]["jobs"], data["source"]["runs"]))
    if check:
        for p in stale:
            print("stale: %s" % p)
        print("site: green, all as the results give" if not stale and not bad else "site: %d stale: run python3 site/build.py" % len(stale))
        return 1 if stale or bad else 0
    print("site: written %s" % (", ".join(stale) if stale else "nothing (all as the results give)"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
