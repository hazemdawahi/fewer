// Tests of the page and its script: run with `node site/test.js`.
"use strict";
const assert = require("assert");
const fs = require("fs");
const path = require("path");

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
  .replace(/&quot;|&amp;|&lt;|&gt;/g, " ").replace(/Apache 2\.0|review of 20 files/g, " ");
const unknown = (visible.match(/\d[\d,]*(?:\.\d+)?/g) || []).filter((n) => !known.has(canon(n)));
assert.deepStrictEqual(unknown, [], "numbers on the page that data.json does not hold: " + unknown.join(", "));
// the page's sources of anything outside itself: none
assert.ok(!/(src|href)="https?:\/\/(?!github\.com\/hazemdawahi\/fewer)/.test(html), "a request to another server");
assert.ok(!/<script[^>]+src="https?:/.test(html) && !/url\(\s*["']?https?:/.test(fs.readFileSync(path.join(__dirname, "style.css"), "utf8")));
assert.ok(!/(src|href)="\//.test(html), "an absolute path: the page must work under a sub-path");

// The page made cartoon-first: one living scene, three cards, the table behind one click.
const style = fs.readFileSync(path.join(__dirname, "style.css"), "utf8");
const app = fs.readFileSync(path.join(__dirname, "app.js"), "utf8");
// every number on the page is data.json's: outside the data block and build.py's marked copies (<!--g:NAME-->)
// index.html holds no digit before a % and no money amount, and the script and the style type none either
const bare = html.replace(/<!--g:([a-z-]+)-->[\s\S]*?<!--\/g-->/g, " ");
assert.ok(!/\d\s*%/.test(bare), "a percent typed into index.html: " + (bare.match(/.{0,40}\d\s*%/) || [""])[0]);
assert.ok(!/\$\s*\d/.test(bare), "an amount typed into index.html: " + (bare.match(/.{0,40}\$\s*\d/) || [""])[0]);
const literals = (src) => src.match(/"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'/g) || [];
assert.deepStrictEqual(literals(app).filter((s) => /\d\s*%|\$\s*\d/.test(s)), [], "app.js types a percent or an amount");
assert.ok(!/content:\s*["'][^"']*\d/.test(style), "style.css types a number into the page");
// the big number is the data's, read by the script from the data
assert.ok(/data\.low/.test(app) && /data\.high/.test(app), "app.js does not read its number from the data");
// the page says nothing about money and nothing weak: not in its text, its data, its script or its style
const clean = /dollar|\busd\b|\bprices?\b|pricing|cheap|\bcosts?\b|\bbill|\bmoney|\bspen[dt]|\$\s*\d|\bweak|\bleast\b|not measured|not proven|being measured|swing/i;
for (const [name, src] of [["index.html", html.replace(/<svg[\s\S]*?<\/svg>/g, " ")], ["data.json", raw], ["app.js", app], ["style.css", style]]) {
  assert.ok(!clean.test(src), name + " says: " + (src.match(new RegExp(".{0,30}(" + clean.source + ").{0,30}", "i")) || [""])[0]);
}
assert.ok(!("rows" in data) && !/<table|<details/.test(html), "the page or its data holds per-job rows again");
// no address on the page but Fewer's own on GitHub (and the svg namespace its inline pictures name); no request from its code
const addrs = (html.match(/https?:\/\/[^\s"'<>)\\]+/g) || []).filter((u) => u !== "http://www.w3.org/2000/svg" && !u.startsWith("https://github.com/hazemdawahi/fewer"));
assert.deepStrictEqual(addrs, [], "addresses on the page that are not Fewer's on GitHub");
for (const [name, src] of [["app.js", app], ["style.css", style]]) {
  assert.ok(!/https?:\/\//.test(src), name + " names an address");
  assert.ok(!/\bfetch\(|XMLHttpRequest|WebSocket|sendBeacon|EventSource|\bimport\(|@import|url\(/.test(src), name + " makes a request");
}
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
// where the numbers were measured
assert.ok(/Every number is measured: <!--g:source-->/.test(html), "the line that every number is measured, and where");
// the cartoon's new cast: no sentence says bowl; the footer's line on Anthropic is gone (the founder's word, 2026-12-10)
assert.ok(!/\bbowl/i.test(visible), "a sentence on the page still says bowl");
assert.ok(!/affiliated with|endorsed by|trademarks of Anthropic/i.test(html), "the footer's line on Anthropic is back on the page");

// The review's findings on the scene (rel13-s2), each held here.
// The install command breaks only after a slash on a narrow screen (a <wbr> there), never inside a word, and is whole.
const inst = html.match(/<code id="install"><!--g:install-->([\s\S]*?)<!--\/g--><\/code>/);
assert.ok(inst && inst[1].replace(/<wbr>/g, "") === data.install, "the install command is not the data's, whole");
assert.ok(/https:\/\/<wbr>github\.com\/<wbr>hazemdawahi\/<wbr>/.test(inst[1]), "no place to break after a slash in the install command");
assert.ok(!/overflow-wrap:\s*anywhere|word-break:\s*break-all/.test((style.match(/\.install code \{[^}]*\}/) || [""])[0]), "the install command breaks inside words");
// The big number is the measured range of the 9 jobs added together: no "up to", no single job, no replay line.
assert.ok(!/class="upto"|up to <|class="replay"|long review/.test(html), "the page still has the 'up to' pill, the long review or its replay line");
assert.ok(new RegExp("on " + data.source.jobs + " everyday jobs added together").test(html.replace(/<!--\/?g:?\w*-->/g, "")), "the big number does not name its job");
assert.ok(!("long" in data) && !("pct" in data), "data.json still has long or pct");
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

// The page's script on a made-up page (no browser): its frames, the scene seen or not, the tab shown or hidden.
const vm = require("vm");
const loTo = String(data.low), hiTo = String(data.high);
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
  ["data", "stage", "lo", "hi", "num", "say-q", "say-s", "say-a"].forEach((id) => node(id));
  byId.data.textContent = raw; byId.lo.textContent = loTo; byId.hi.textContent = hiTo;
  const win = { location: { search }, navigator: {},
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
// the scene never seen (the page opened lower down): the big number still ends on its value
let P = page("");
P.frames(250);
assert.strictEqual(P.el.lo.textContent, loTo, "the big number's low end, the scene not seen");
assert.strictEqual(P.el.hi.textContent, hiTo, "the big number's high end, the scene not seen");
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
