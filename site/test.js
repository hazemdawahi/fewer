// Tests of the calculator's arithmetic, on made-up data, and of the page: run with `node site/test.js`.
"use strict";
const assert = require("assert");
const fs = require("fs");
const path = require("path");
const { calc, rebalance, money, times } = require("./calc.js");

const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-9, a + " is not " + b);
// made-up kinds: a costs a quarter with Fewer, b costs half, c and d were not measured
const kinds = [{ id: "a", ratio: 0.25 }, { id: "b", ratio: 0.5 }, { id: "c", ratio: null }, { id: "d", ratio: null }];

// the sum: 100 dollars, half on a, a quarter on b, a quarter on c (not measured)
let r = calc(kinds, 100, { a: 50, b: 25, c: 25, d: 0 });
near(r.before, 75); near(r.after, 12.5 + 12.5); near(r.times, 3);
near(r.rows[0].after, 12.5); near(r.rows[0].times, 4); near(r.rows[1].times, 2);
assert.strictEqual(r.rows[2].measured, false);
assert.strictEqual(r.rows[2].after, null);
near(r.left, 25); near(r.measured, 75);

// a kind with no row is left out, never guessed: all the work there gives no answer
r = calc(kinds, 100, { a: 0, b: 0, c: 100, d: 0 });
assert.strictEqual(r.times, null); near(r.before, 0); near(r.after, 0); near(r.left, 100);

// sliders at 100% and at 0
r = calc(kinds, 40, { a: 100, b: 0, c: 0, d: 0 });
near(r.before, 40); near(r.after, 10); near(r.times, 4); assert.strictEqual(r.rows[1].times, null);
r = calc(kinds, 0, { a: 100, b: 0, c: 0, d: 0 });
assert.strictEqual(r.times, null);

// the sliders always sum to 100 and the moved one keeps its value
const mix = { a: 25, b: 25, c: 25, d: 25 };
for (const id of Object.keys(mix)) {
  for (const v of [0, 1, 33, 50, 99, 100]) {
    const m = rebalance(mix, id, v);
    assert.strictEqual(Object.values(m).reduce((x, y) => x + y, 0), 100, id + " " + v);
    assert.strictEqual(m[id], v);
    Object.values(m).forEach((x) => assert.ok(Number.isInteger(x) && x >= 0));
  }
}
assert.deepStrictEqual(rebalance({ a: 50, b: 30, c: 20, d: 0 }, "a", 0), { a: 0, b: 60, c: 40, d: 0 });
// the others all at 0: the rest is spread evenly
assert.deepStrictEqual(rebalance({ a: 100, b: 0, c: 0, d: 0 }, "a", 70), { a: 70, b: 10, c: 10, d: 10 });
// the kinds keep their proportions
assert.deepStrictEqual(rebalance({ a: 50, b: 25, c: 15, d: 10 }, "a", 0), { a: 0, b: 50, c: 30, d: 20 });
// uneven rest: whole percents, largest remainders first
assert.deepStrictEqual(rebalance({ a: 40, b: 20, c: 20, d: 20 }, "a", 20), { a: 20, b: 27, c: 27, d: 26 });

// words
assert.strictEqual(times(3), "3.0×"); assert.strictEqual(times(12.4), "12×"); assert.strictEqual(times(null), "-");
assert.strictEqual(money(12.5), "$12.50"); assert.strictEqual(money(1234), "$1,234");

// the page holds no number that is not in data.json (its text, its picture descriptions, its table)
const html = fs.readFileSync(path.join(__dirname, "index.html"), "utf8");
const raw = fs.readFileSync(path.join(__dirname, "data.json"), "utf8");
const data = JSON.parse(raw);
const canon = (s) => String(parseFloat(String(s).replace(/,/g, "")));
const known = new Set((raw.match(/\d[\d,]*(?:\.\d+)?/g) || []).map(canon));
const embedded = html.match(/<script type="application\/json" id="data">\n([\s\S]*?)\n<\/script>/);
assert.ok(embedded, "the page has no embedded data");
assert.deepStrictEqual(JSON.parse(embedded[1].replace(/<\\\//g, "</")), data, "the page's embedded data is not data.json");
const visible = html
  .replace(/<script[\s\S]*?<\/script>/g, " ").replace(/<style[\s\S]*?<\/style>/g, " ").replace(/<svg[\s\S]*?<\/svg>/g, " ")
  .replace(/<!--[\s\S]*?-->/g, " ")
  .replace(/<[^>]*?\balt="([^"]*)"[^>]*>/g, " $1 ").replace(/<[^>]*>/g, " ")
  .replace(/&quot;|&amp;|&lt;|&gt;/g, " ");
const unknown = (visible.match(/\d[\d,]*(?:\.\d+)?/g) || []).filter((n) => !known.has(canon(n)));
assert.deepStrictEqual(unknown, [], "numbers on the page that data.json does not hold: " + unknown.join(", "));
// the page's sources of anything outside itself: none
assert.ok(!/(src|href)="https?:\/\/(?!github\.com\/hazemdawahi\/fewer)/.test(html), "a request to another server");
assert.ok(!/<script[^>]+src="https?:/.test(html) && !/url\(\s*["']?https?:/.test(fs.readFileSync(path.join(__dirname, "style.css"), "utf8")));
assert.ok(!/(src|href)="\//.test(html), "an absolute path: the page must work under a sub-path");

// The page made cartoon-first: one living scene, one slider toy, three cards, the table behind one click.
const style = fs.readFileSync(path.join(__dirname, "style.css"), "utf8");
const app = fs.readFileSync(path.join(__dirname, "app.js"), "utf8");
const calcJs = fs.readFileSync(path.join(__dirname, "calc.js"), "utf8");
// every number on the page is data.json's: outside the data block and build.py's marked copies (<!--g:NAME-->)
// index.html holds no digit before a % and no dollar amount, and the script and the style type none either
const bare = html.replace(/<!--g:([a-z-]+)-->[\s\S]*?<!--\/g-->/g, " ");
assert.ok(!/\d\s*%/.test(bare), "a percent typed into index.html: " + (bare.match(/.{0,40}\d\s*%/) || [""])[0]);
assert.ok(!/\$\s*\d/.test(bare), "a dollar amount typed into index.html: " + (bare.match(/.{0,40}\$\s*\d/) || [""])[0]);
const literals = (src) => src.match(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'/g) || [];
for (const [name, src] of [["app.js", app], ["calc.js", calcJs]]) {
  assert.deepStrictEqual(literals(src).filter((s) => /\d\s*%|\$\s*\d/.test(s)), [], name + " types a percent or a dollar amount");
}
assert.ok(!/content:\s*["'][^"']*\d/.test(style), "style.css types a number into the page");
// the big number and the two prices are the headline's and the long review's, read by the script from the data
assert.ok(/data\.headline/.test(app) && /usd_alone/.test(app) && /usd_fewer/.test(app), "app.js does not read its numbers from the data");
// no address on the page but Fewer's own on GitHub (and the svg namespace its inline pictures name); no request from its code
const addrs = (html.match(/https?:\/\/[^\s"'<>)\\]+/g) || []).filter((u) => u !== "http://www.w3.org/2000/svg" && !u.startsWith("https://github.com/hazemdawahi/fewer"));
assert.deepStrictEqual(addrs, [], "addresses on the page that are not Fewer's on GitHub");
for (const [name, src] of [["app.js", app], ["calc.js", calcJs], ["style.css", style]]) {
  assert.ok(!/https?:\/\//.test(src), name + " names an address");
  assert.ok(!/\bfetch\(|XMLHttpRequest|WebSocket|sendBeacon|EventSource|\bimport\(|@import|url\(/.test(src), name + " makes a request");
}
// the toy keeps calc.js's arithmetic: app.js calls it and has no copy of its own
assert.ok(/C\.calc\(/.test(app) && /C\.rebalance\(/.test(app) && !/function (calc|rebalance)\(/.test(app), "app.js does its own arithmetic");
// with prefers-reduced-motion: reduce nothing moves: the style ends every animation and transition, the script plays nothing;
// and no endless animation in the style (the script's story rests on blinks and breathing)
const calmRule = style.match(/@media \(prefers-reduced-motion: reduce\) \{([\s\S]*?\})\s*\}/);
assert.ok(calmRule && /\*, \*::before, \*::after \{[^}]*animation: none !important;[^}]*transition: none !important;/.test(calmRule[1]), "no reduced-motion rule that ends every animation and transition");
assert.ok(/prefers-reduced-motion: reduce/.test(app), "app.js does not ask for reduced motion");
assert.ok(!/infinite/.test(style), "an endless animation in style.css");
// few words: about 60 on the first screen, at most 250 on the page before anything a visitor must click to open
// (a <wbr> is a place to break a line, not a space: the install command stays one word per word)
const words = (s) => s.replace(/<wbr>/g, "").replace(/<script[\s\S]*?<\/script>|<svg[\s\S]*?<\/svg>|<details[\s\S]*?<\/details>|<noscript[\s\S]*?<\/noscript>|<head[\s\S]*?<\/head>/g, " ")
  .replace(/<[^>]*>/g, " ").replace(/&[a-z]+;/g, " ").split(/\s+/).filter((w) => /[A-Za-z0-9]/.test(w));
assert.ok(html.includes("<!--/first-->"), "the end of the first screen is not marked");
const first = html.slice(html.indexOf("<body"), html.indexOf("<!--/first-->"));
assert.ok(words(first).length <= 64, "words on the first screen: " + words(first).length);
assert.ok(words(html).length <= 250, "words on the page: " + words(html).length);
// it does its job on the first screen: the install command with Copy, Fewer on GitHub, free and open source
assert.ok(first.includes('id="install"') && first.includes('id="copy"') && first.includes(">Fewer on GitHub<") && first.includes("Apache 2.0"), "the first screen misses its job");
assert.ok(/Savings depend on your own work/.test(html), "the honest line is missing");
// the table, all its rows, behind one click, with where the numbers were measured
const table = html.slice(html.indexOf('<details class="all">'), html.indexOf("</details>", html.indexOf('<details class="all">')));
assert.strictEqual((table.match(/<tr>/g) || []).length, data.rows.length + 1, "the table behind the click does not hold every row");
assert.ok(/Every number is measured: <!--g:source-->/.test(html), "the line that every number is measured, and where");
// the cartoon's new cast: no sentence says bowl; the footer says once that Fewer is not Anthropic's
assert.ok(!/\bbowl/i.test(visible), "a sentence on the page still says bowl");
const legal = "Fewer is an independent project, not affiliated with or endorsed by Anthropic. Claude and Claude Code are trademarks of Anthropic, PBC.";
assert.strictEqual(html.split(legal).length, 2, "the footer's line, once and exactly");

// The review's findings on the scene (rel13-s2), each held here.
// The install command breaks only after a slash on a narrow screen (a <wbr> there), never inside a word, and is whole.
const inst = html.match(/<code id="install"><!--g:install-->([\s\S]*?)<!--\/g--><\/code>/);
assert.ok(inst && inst[1].replace(/<wbr>/g, "") === data.install, "the install command is not the data's, whole");
assert.ok(/https:\/\/<wbr>github\.com\/<wbr>hazemdawahi\/<wbr>/.test(inst[1]), "no place to break after a slash in the install command");
assert.ok(!/overflow-wrap:\s*anywhere|word-break:\s*break-all/.test((style.match(/\.install code \{[^}]*\}/) || [""])[0]), "the install command breaks inside words");
// The badge keeps the headline's "up to".
assert.ok(html.includes("<!--g:sessions-->up to "), "the sessions badge drops the headline's 'up to'");
// SHLOOP stands clear of the trunk, where the papers go (the trunk's point with the elephant's lean, in the 1200 x 500 picture).
const shloop = style.match(/\.say-s \{ left: ([\d.]+)%; top: ([\d.]+)%; font-size: max\(([\d.]+)px, ([\d.]+)cqw\)/);
assert.ok(shloop, "SHLOOP's place in style.css");
const trunk = app.match(/var TRUNK = \[(\d+), (\d+)\]/), lean = Math.min.apply(null, app.match(/var ELE = ([^;]*);/)[1].match(/\[[\d.]+, (-?\d+)/g).map((m) => +m.split(", ")[1]));
const em = Math.max(12 * shloop[4], shloop[3] * 1200 / 366), sx = shloop[1] * 12, sy = shloop[2] * 5, tx = +trunk[1] + lean, ty = +trunk[2];
assert.ok(!(tx > sx - 20 && tx < sx + 7 * 0.8 * em + 20 && ty > sy - 20 && ty < sy + 1.2 * em + 20), "SHLOOP covers the trunk at " + tx + "," + ty);
// The why within five seconds: the elephant is at work before 4 s; the question's words leave before SHLOOP comes.
const pace = +app.match(/PACE = ([\d.]+);/)[1], at = (w) => app.match(new RegExp("word\\(say\\." + w + ", s, ([\\d.]+), ([\\d.]+), ([\\d.]+)"));
assert.ok(at("s")[1] / pace < 4 && at("a")[1] / pace < 5.5, "SHLOOP at " + at("s")[1] / pace + " s, ACHOO at " + at("a")[1] / pace + " s");
assert.ok(+at("q")[3] + 0.3 <= +at("s")[1], "the question's words still stand when SHLOOP comes");
// With no script the toy hides, as its numbers are the script's.
assert.ok(/html:not\(\.js\) \.spend, html:not\(\.js\) \.duel, html:not\(\.js\) \.mix \{ display: none; \}/.test(style), "with no script the toy shows dashes");
// build.py's copy of a price (what the page shows before its script runs) is calc.js's money() to the digit, ties too.
const vals = [0, 0.06, 0.125, 0.375, 1.005, 1.98, 2.5, 12.5, 99.995, 99.999, 100.5, 101.5, 1234.5];
const py = require("child_process").spawnSync("python3", ["-c", "import json, sys; sys.path.insert(0, sys.argv[1]); import build; print(json.dumps([build.money(v) for v in json.loads(sys.argv[2])]))", __dirname, JSON.stringify(vals)], { encoding: "utf8" });
if (!py.error) { assert.strictEqual(py.status, 0, py.stderr); assert.deepStrictEqual(JSON.parse(py.stdout), vals.map(money), "build.py's money() is not calc.js's"); }

// The page's script on a made-up page (no browser): its frames, the scene seen or not, the tab shown or hidden.
const vm = require("vm");
const long = data.kinds.filter((k) => k.id === "long")[0], pctTo = data.headline.match(/up to (\d+)% fewer tokens/)[1];
function page(search) {
  const byId = {}, queue = [], watchers = [], heard = {};
  let ids = 0, now = 1000;
  function node(id, attrs) {
    const a = Object.assign({}, attrs), cls = new Set();
    const e = { style: { setProperty() {} }, textContent: "", attrs: a, addEventListener() {},
      classList: { add: (c) => cls.add(c), remove: (c) => cls.delete(c), contains: (c) => cls.has(c) },
      getAttribute: (k) => (k in a ? a[k] : null), setAttribute: (k, v) => { a[k] = String(v); }, removeAttribute: (k) => { delete a[k]; },
      getBBox: () => ({ x: -50, y: -60, width: 100, height: 120 }) };
    if (id) { byId[id] = e; }
    return e;
  }
  const pic = { "l-page": node(null, { transform: "translate(728 170) rotate(-8)" }), "l-terminal": node(null, { transform: "translate(380 256) rotate(-6) scale(1.05)" }), "l-glow": node(null) };
  const svg = node(null);
  svg.querySelector = (s) => pic[s.slice(5, -2)] || null;
  ["data", "stage", "pct", "num", "usd-alone", "usd-fewer", "say-q", "say-s", "say-a"].forEach((id) => node(id));
  byId.data.textContent = raw; byId.pct.textContent = pctTo; byId["usd-alone"].textContent = money(long.usd_alone);
  const win = { location: { search }, navigator: {}, FewerCalc: require("./calc.js"),
    matchMedia: () => ({ matches: false, addEventListener() {} }),
    requestAnimationFrame: (f) => { queue.push({ id: ++ids, f }); return ids; },
    cancelAnimationFrame: (id) => { const i = queue.findIndex((x) => x.id === id); if (i >= 0) { queue.splice(i, 1); } },
    IntersectionObserver: function (cb) { this.observe = () => watchers.push(cb); this.disconnect = () => {}; },
    document: { documentElement: node(null), readyState: "complete", hidden: false, getElementById: (id) => byId[id] || null,
      querySelector: (s) => (s === ".scene-l" ? svg : null), addEventListener: (t, f) => { heard[t] = f; } } };
  win.window = win;
  vm.runInNewContext(app, win);
  return { el: byId, pic, html: win.document.documentElement, ticks: () => queue.filter((x) => x.f.name === "tick").length,
    frames: (n) => { for (let i = 0; i < n; i++) { now += 16; queue.splice(0).forEach((x) => x.f(now)); } },
    seen: (v) => watchers.forEach((cb) => cb([{ isIntersecting: v }])),
    hide: (v) => { win.document.hidden = v; heard.visibilitychange(); } };
}
// the scene never seen (the page opened lower down): the big number and the price alone still end on their values,
// and the price with Fewer is readable from the first moment; the script marks the page as its own (the toy shows)
let P = page("");
assert.ok(P.html.classList.contains("js"), "the script does not mark the page");
assert.ok(!P.el["usd-fewer"].style.opacity || +P.el["usd-fewer"].style.opacity === 1, "the price with Fewer is dimmed: " + P.el["usd-fewer"].style.opacity);
P.frames(250);
assert.strictEqual(P.el.pct.textContent, pctTo, "the big number, the scene not seen");
assert.strictEqual(P.el["usd-alone"].textContent, money(long.usd_alone), "the price alone, the scene not seen");
// one story loop, however often the tab hides and comes back
P.seen(true); P.frames(3);
assert.strictEqual(P.ticks(), 1, "story loops: " + P.ticks());
for (let i = 0; i < 3; i++) { P.hide(true); P.hide(false); P.frames(2); }
assert.strictEqual(P.ticks(), 1, "story loops after the tab hid three times: " + P.ticks());
P.hide(true); P.frames(1);
assert.strictEqual(P.ticks(), 0, "a story loop runs while the tab is hidden");
// at rest, the page is with Claude Code (its left edge at the terminal's right one), not with the elephant
P = page("?t=30");
const held = /^translate\(([-\d.]+) ([-\d.]+)\) translate\(728 170\)/.exec(P.pic["l-page"].attrs.transform);
assert.ok(held && 728 + +held[1] - 380 <= 160, "at rest the page is not handed over: " + P.pic["l-page"].attrs.transform);
console.log("site/test.js: all passed");
