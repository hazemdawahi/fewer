#!/usr/bin/env python3
"""The website's numbers and its generated parts, from the committed benchmark results.

    python3 site/build.py            write site/data.json, the generated parts of site/index.html, and site/assets/
    python3 site/build.py --check    change nothing; exit 1 naming what is stale
    (--results DIR, --root DIR as bench/pictures.py has them; bench/pictures.py runs this after its own work)

Every number comes through bench/pictures.py's own functions (scan, Group) and bench.py's (median_of,
summed, NAMES): nothing is counted again here. A kind of work with no committed row is "measured": false
and the page says "not measured yet". Standard library only.
"""
import decimal, json, os, re, shutil, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(ROOT, "bench"))
import bench  # noqa: E402
import pictures  # noqa: E402

REPO_URL = "https://github.com/hazemdawahi/fewer"

# The kinds of work the calculator has sliders for: (id, label, what it is, its tasks, the setup with Fewer).
# A kind is measured only when every one of its tasks has runs both alone and with Fewer.
KINDS = [
    ("long", "Long reviews", "review 20 files one by one, in one long chat", ("T9",), "fewer"),
    ("everyday", "Everyday jobs", "the 9 everyday jobs of the benchmark, together", tuple(bench.MAIN), "fewer"),
    # (the helper jobs measured for 1.3.0 with Claude Code alone beside them: A2, M1, M2, E1)
    ("helpers", "Helper jobs", "jobs done by helpers: one helper for a whole job, four at once, a workflow of four, an Explore helper; with Fewer's plugin", ("A2", "M1", "M2", "E1"), "fewer-plugin"),
    # (named for what it is: the benchmark's two short coding jobs, its weakest rows; not a coding benchmark)
    ("coding", "Short coding jobs", "the two short coding jobs: fix a bug and run its test, find why the tests fail", ("T1", "T6"), "fewer"),
]
# No list of plans to pick from: a plan's price is not ours to state, so the visitor types their own number.
PLANS = []
DEFAULTS = dict(spend=100, mix=dict(long=25, everyday=25, helpers=25, coding=25))
# Copied from assets/ into site/assets/ when they are there (by file name: a new logo changes the site with no edit here).
COPY = ["logo-light.svg", "logo-dark.svg", "logo-mark-light.svg", "logo-mark-dark.svg", "logo-small-light.svg", "logo-small-dark.svg",
        "headline-light.svg", "headline-dark.svg", "before-after-light.svg", "before-after-dark.svg",
        # the cartoon: the scene at the top, Claude Code (a terminal with a goldfish for a brain) and the elephant at the calculator's cards, the GIF in "How it works"
        "cartoon/hero-light.svg", "cartoon/hero-dark.svg", "cartoon/terminal.svg", "cartoon/elephant.svg", "cartoon.gif"]
# The GIF's words, for whoever cannot see it (the page shows the GIF only once assets/cartoon.gif is there).
GIF_ALT = ("Chat papers pile up on Claude Code, a small terminal whose glass head holds a goldfish for a brain; the "
           "goldfish goes dizzy. The elephant, Fewer, vacuums the papers up with its trunk, then sneezes back the "
           "one exact page.")

MARK = re.compile(r"<!--g:([a-z-]+)-->(.*?)<!--/g-->", re.S)
# The scene at the top of the page: the cartoon's own two pictures, inline, so they stay the one source and the
# page's script can move their parts by id. Each one's ids (and what points at them) get a prefix, l- or d-, so
# both can stand in one page, and its svg element a class by which the style shows the one for the system's
# light or dark setting; nothing else in them changes (the name tag and its mark least of all).
HERO = (("cartoon/hero-light.svg", "l-", "scene scene-l"), ("cartoon/hero-dark.svg", "d-", "scene scene-d"))
# The headline's own numbers, which the page shows big: its percent, and its sessions for the price of one.
HEADLINE_PCT = re.compile(r"up to (\d+)% fewer tokens")
HEADLINE_SESSIONS = re.compile(r"up to (\d+) Claude Code sessions for the price of (\d+)")


def inline_svg(text, prefix, cls):
    """One picture, ready to stand inline in the page: its ids prefixed, and a class on its svg element."""
    s = text.strip()
    s = re.sub(r'(\s)id="([^"]+)"', lambda m: '%sid="%s%s"' % (m.group(1), prefix, m.group(2)), s)
    s = re.sub(r'href="#([^"]+)"', lambda m: 'href="#%s%s"' % (prefix, m.group(1)), s)
    s = re.sub(r"url\(#([^)]+)\)", lambda m: "url(#%s%s)" % (prefix, m.group(1)), s)
    s = re.sub(r'aria-labelledby="([^"]+)"', lambda m: 'aria-labelledby="%s"' % " ".join(prefix + i for i in m.group(1).split()), s)
    return s.replace("<svg ", '<svg class="%s" ' % cls, 1)


def money(x):
    """calc.js's money(), for the copies of the prices the page holds before its script runs. JavaScript's
    toFixed and Math.round round a tie (an exact half in binary) up, Python's own to the even digit: so the
    float's exact value is rounded here half up, as JavaScript does (0.125 is $0.13 and 100.5 is $101 in both)."""
    d = decimal.Decimal(x)
    if x >= 100:
        return "$" + format(int(d.quantize(decimal.Decimal(1), rounding=decimal.ROUND_HALF_UP)), ",")
    return "$" + format(d.quantize(decimal.Decimal("0.01"), rounding=decimal.ROUND_HALF_UP), "f")


def usd_say(x):
    return float(bench.usd(x).lstrip("$"))


def readme_bits(text):
    """The README's headline words, install line and the alt text of its pictures."""
    h3 = re.search(r'<h3 align="center">(.*?)</h3>', text, re.S).group(1)
    headline = re.sub(r"<!--.*?-->", "", h3).strip()
    install = re.search(r"## Install.*?```sh\n(.*?)\n```", text, re.S).group(1).strip()
    alts = dict((m.group(1), m.group(2).replace("&quot;", '"')) for m in re.finditer(r'<img src="assets/([a-z-]+)-light\.svg" alt="([^"]*)"', text))
    return headline, install, alts


def kind_row(g, kid, label, about, tasks, setup):
    k = dict(id=kid, label=label, about=about, measured=False)
    if not g.has(tasks, ("claude", setup)):
        return k
    ca, cm = (bench.summed(g.got, tasks, s, bench.DOLLARS) for s in ("claude", setup))
    ta, tm = (bench.summed(g.got, tasks, s) for s in ("claude", setup))
    if not (ca and cm and ta and tm):
        return k
    # (each task's own rounds: a job may come from folders of its own, as M2 after its fixes)
    rounds = [r for r in g.rounds if any(r.got.get((t, "claude")) and r.got.get((t, setup)) for t in tasks)]
    each = pictures.runs_each(g, tasks, "claude")
    # (the ratio to 12 places: since Python 3.12 sum() adds floats another way, and data.json must be
    # the same bytes whichever Python builds it: the Windows check runs Python 3.12)
    k.update(measured=True, ratio=round(cm / ca, 12), usd_alone=usd_say(ca), usd_fewer=usd_say(cm), usd_less=pictures.pct(ca, cm), tokens_less=pictures.pct(ta, tm),
             jobs=len(tasks), runs=g.runs(tasks, ("claude", setup)), runs_each=each, rounds=[r.name for r in rounds])
    return k


def build_data(results, root):
    rounds, notes = pictures.scan(results)
    g = pictures.Group(pictures.OPUS, rounds, [])
    # (rounds made with an API key and rounds made on the plan are priced apart: never one page's numbers:
    # pictures.py's site_differ, which it asks too before it writes. Rounds all of one login are the
    # page's whichever it is: a key's is named in source.login and said in the page's source line, the
    # plan's adds nothing, so its data.json is the bytes it was)
    differ = pictures.site_differ(rounds)
    if differ:
        raise SystemExit("site/build.py: %s%s" % (pictures.REFUSED, differ))
    headline, install, alts = readme_bits(pictures.slurp(os.path.join(root, "README.md")))
    rows = []
    for t in sorted(set(k[0] for k in g.got)):
        setup = "fewer" if g.has((t,), ("claude", "fewer")) else "fewer-plugin" if g.has((t,), ("claude", "fewer-plugin")) else None
        if not setup:
            continue
        ta, tm = bench.summed(g.got, (t,), "claude"), bench.summed(g.got, (t,), setup)
        ca, cm = bench.summed(g.got, (t,), "claude", bench.DOLLARS), bench.summed(g.got, (t,), setup, bench.DOLLARS)
        rows.append(dict(name=bench.NAMES.get(t, t), tokens_less=pictures.pct(ta, tm), usd_less=pictures.pct(ca, cm), plugin=setup == "fewer-plugin"))
    rows.sort(key=lambda r: (-r["tokens_less"], r["name"]))
    data = dict(
        headline=headline, install=install,
        source=dict(model=pictures.short_name(g.model), claude_code=g.version, systems=g.systems, rounds=[r.name for r in g.rounds],
                    runs=sum(len(v) for v in g.got.values()), bench_url=REPO_URL + "/tree/main/bench", results_url=REPO_URL + "/tree/main/bench/results"),
        kinds=[kind_row(g, *k) for k in KINDS], rows=rows,
        plans=[dict(id=i, label=l, usd=u) for i, l, u in PLANS], defaults=DEFAULTS,
        pictures=dict((k, v) for k, v in alts.items() if k in ("headline", "before-after")))
    if any(r.login == "key" for r in g.rounds):
        data["source"]["login"] = "key"
    return data


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;").replace('"', "&quot;")


def pct_say(p, word_less, word_more):
    return "%d%% %s" % (p, word_less) if p >= 0 else "%d%% %s" % (-p, word_more)


def parts(data, assets, root=ROOT):
    """name -> the text between <!--g:NAME--> marks in index.html."""
    s = data["source"]
    systems = " and ".join(s["systems"])
    out = dict()
    out["headline"] = esc(data["headline"])
    # (a <wbr> after each slash: on a narrow screen the command breaks only there, never inside a word; it adds
    # no text, so Copy copies the command whole)
    out["install"] = re.sub(r"/(?=[^/\s])", "/<wbr>", esc(data["install"]))
    out["source"] = "Claude %s, Claude Code %s: %s runs on GitHub's clean %s machines.%s" % (
        esc(s["model"]), s["claude_code"], s["runs"], systems, " Logged in with an API key: the dollars are at the API's list prices." if s.get("login") == "key" else "")
    trs = []
    for r in data["rows"]:
        trs.append('<tr><td>%s%s</td><td class="n">%s</td><td class="n">%s</td></tr>' % (
            esc(r["name"]), " <small>(Fewer's plugin)</small>" if r["plugin"] else "",
            pct_say(r["tokens_less"], "fewer", "more"), pct_say(r["usd_less"], "less", "more")))
    out["table"] = "\n".join(trs)
    pics = []
    for k in ("headline", "before-after"):
        if k + "-light.svg" in assets and k in data["pictures"]:
            pics.append('<picture><source media="(prefers-color-scheme: dark)" srcset="assets/%s-dark.svg"><img src="assets/%s-light.svg" alt="%s" loading="lazy"></picture>' % (k, k, esc(data["pictures"][k])))
    out["pictures"] = "\n".join(pics)
    out["gif"] = '<p class="gif"><img src="assets/cartoon.gif" alt="%s" width="720" loading="lazy"></p>' % esc(GIF_ALT) if "cartoon.gif" in assets else ""
    out["data"] = '<script type="application/json" id="data">\n%s\n</script>' % json.dumps(data, indent=1, sort_keys=True).replace("</", "<\\/")
    # the tab icon is drawn at 16 pixels: the small form, drawn for that size, before the full mark
    icon = [f for f in ("logo-small-light.svg", "logo-mark-light.svg") if f in assets]
    out["icon"] = '<link rel="icon" href="assets/%s" type="image/svg+xml">' % icon[0] if icon else ""
    # the first screen: the scene, the headline's big number and its sessions, the long review's two prices
    pct, sessions = HEADLINE_PCT.search(data["headline"]), HEADLINE_SESSIONS.search(data["headline"])
    if not (pct and sessions):
        raise SystemExit("site/build.py: the headline no longer says 'up to N% fewer tokens' and 'up to N Claude Code sessions "
                         "for the price of M': change the page's big number and its badge with it")
    out["pct"] = pct.group(1)
    out["sessions"] = "up to %s sessions for the price of %s" % (sessions.group(1), sessions.group(2))
    long_ = [k for k in data["kinds"] if k["id"] == "long" and k["measured"]]
    out["usd-alone"] = money(long_[0]["usd_alone"]) if long_ else "-"
    out["usd-fewer"] = money(long_[0]["usd_fewer"]) if long_ else "-"
    out["replay"] = "One long review, replayed: %d measured runs" % long_[0]["runs"] if long_ else "One long review: not measured yet"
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
    for b in bad:
        print("index.html has a mark g:%s that build.py does not know" % b)
    for k in data["kinds"]:
        print("%s: %s" % (k["id"], "%d%% less in dollars, %d%% fewer tokens (%d runs)" % (k["usd_less"], k["tokens_less"], k["runs"]) if k["measured"] else "not measured yet"))
    if check:
        for p in stale:
            print("stale: %s" % p)
        print("site: green, all as the results give" if not stale and not bad else "site: %d stale: run python3 site/build.py" % len(stale))
        return 1 if stale or bad else 0
    print("site: written %s" % (", ".join(stale) if stale else "nothing (all as the results give)"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
