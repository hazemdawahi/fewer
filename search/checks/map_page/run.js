"use strict";
// Tests for the Fewer map's page (search/src/map_page.html, the page `fewer analyze` writes).
// Run: node search/checks/map_page/run.js  or  bun search/checks/map_page/run.js
// (analyze_check.py runs them when node or bun is found). The page's own script runs against a
// tiny fake DOM (fake_dom.js); nothing is loaded from anywhere. sample.json is the data contract's
// example (version 1, agents included); FEWER_MAP_CONTRACT, when set, names the contract's text to
// check it against.

const fs = require("fs");
const path = require("path");
const vm = require("vm");
const { parseHTML, all } = require("./fake_dom.js");

const HTML = fs.readFileSync(path.join(__dirname, "..", "..", "src", "map_page.html"), "utf8");
const SAMPLE_TEXT = fs.readFileSync(path.join(__dirname, "sample.json"), "utf8");
const SAMPLE = JSON.parse(SAMPLE_TEXT);
const CONTRACT = process.env.FEWER_MAP_CONTRACT || "";

let passed = 0, failed = 0;
function test(name, fn) {
  try {
    fn();
    passed++;
    console.log("ok   " + name);
  } catch (e) {
    failed++;
    console.log("FAIL " + name + "\n     " + String((e && e.stack) || e).split("\n").slice(0, 5).join("\n     "));
  }
}
function ok(c, msg) { if (!c) throw new Error(msg || "not ok"); }
function eq(a, b, msg) { if (a !== b) throw new Error((msg ? msg + ": " : "") + "expected " + JSON.stringify(b) + ", got " + JSON.stringify(a)); }
function canon(x) {
  if (Array.isArray(x)) return x.map(canon);
  if (x && typeof x === "object") { const o = {}; Object.keys(x).sort().forEach((k) => { o[k] = canon(x[k]); }); return o; }
  return x;
}
function same(a, b, msg) { eq(JSON.stringify(canon(a)), JSON.stringify(canon(b)), msg); }
function near(a, b, msg) { ok(Math.abs(a - b) < 0.05, (msg || "") + " expected about " + b + ", got " + a); }
function clone(x) { return JSON.parse(JSON.stringify(x)); }

// ---- Loading the page ----
// data: undefined = the page as shipped; null = no data element; a string = the element's text.
// prep: called with the parsed page before its script runs (a screen's sizes, say).
function boot(data, prep) {
  const doc = parseHTML(HTML);
  const el = doc.getElementById("fewer-map-data");
  if (data === null) el.parentNode.removeChild(el);
  else if (data !== undefined) el.textContent = data;
  if (prep) prep(doc);
  const scripts = all(doc, (n) => n.localName === "script" && !n.hasAttribute("type"));
  eq(scripts.length, 1, "one page script");
  const errors = [];
  const ctx = { document: doc, console: { log() {}, warn() {}, error: (...a) => errors.push(a.map(String).join(" ")) } };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(scripts[0].textContent, ctx, { filename: "map_page.html" });
  const $ = (id) => doc.getElementById(id);
  return { doc, $, api: ctx.FewerMap, ui: ctx.FewerMap.ui, errors };
}
const withData = (obj) => boot(JSON.stringify(obj));

function hidden(el) { for (let n = el; n && n.nodeType === 1; n = n.parentNode) if (n.hidden) return true; return false; }
function visible(el) { return !!el && !hidden(el); }
function byClass(root, cls) { return all(root, (n) => n.nodeType === 1 && n.hasClass(cls)); }
function shownText(root) {
  // The words a person sees: visible text, without scripts and styles.
  let out = "";
  (function walk(n) {
    if (n.nodeType === 3) { out += n.data + " "; return; }
    if (n.nodeType === 1 && (n.hidden || n.localName === "script" || n.localName === "style" || n.localName === "noscript")) return;
    for (const c of n.childNodes) walk(c);
  })(root);
  return out.replace(/\s+/g, " ");
}
function switchBtn(b, name) {
  const s = all(b.doc, (n) => n.nodeType === 1 && n.getAttribute("role") === "switch" && n.getAttribute("aria-label") === name);
  eq(s.length, 1, "one switch named " + name);
  return s[0];
}
function nodeOf(b, id) { return b.ui.nodes[id]; }
function sumEff(sw) { return Object.keys(sw.effect).reduce((s, k) => s + sw.effect[k], 0); }

const M = (n) => n * 1e6;
const MON = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
// A date as the page shows it: in this computer's own time zone, whatever it is.
function localDay(iso, year) { const t = new Date(iso); return MON[t.getMonth()] + " " + t.getDate() + (year ? ", " + t.getFullYear() : ""); }

// ---- The data ----

test("sample.json has the contract's shape, agents included (and is its example when FEWER_MAP_CONTRACT names it)", () => {
  eq(Object.keys(SAMPLE).join(","), "v,made,days,tokens,chats,messages,replies,fewerSince,activities,switches,estimate,agents", "the keys, in the order fewer analyze writes them");
  eq(SAMPLE.activities.map((a) => a.id).join(","), "test,fix,read,chat,search,build,help,web", "the 8 activities in order");
  eq(Object.keys(SAMPLE.agents).join(","), "peak,kinds", "the agents' keys");
  eq(SAMPLE.agents.kinds.map((k) => k.id).join(","), "main,workflow,explore,review,general,fewer,own", "the 7 agent kinds in order");
  eq(SAMPLE.activities.reduce((s, a) => s + a.tokens, 0), SAMPLE.tokens, "the activities add up to tokens");
  eq(SAMPLE.agents.kinds.reduce((s, k) => s + k.tokens, 0), SAMPLE.tokens, "the agent kinds add up to tokens");
  if (!CONTRACT) return;
  const md = fs.readFileSync(CONTRACT, "utf8");
  const blocks = [...md.matchAll(/```json\n([\s\S]*?)```/g)].map((m) => m[1]);
  ok(blocks.length >= 2, "two json blocks in the contract");
  const main = JSON.parse(blocks[0]);
  main.agents = JSON.parse("{" + blocks[1] + "}").agents;
  same(SAMPLE, main, "sample.json");
});

test("the page ships with the sample in its data element", () => {
  const doc = parseHTML(HTML);
  same(JSON.parse(doc.getElementById("fewer-map-data").textContent), SAMPLE, "inline data");
  eq(all(doc, (n) => n.nodeType === 1 && n.getAttribute("id") === "fewer-map-data").length, 1, "one data element");
});

test("formatting: tokens, counts and words", () => {
  const { fmtTok, fmtCount, plural } = boot().api;
  const cases = [[153600000, "153.6M"], [900000, "900K"], [0, "0"], [999, "999"], [1000, "1K"], [994400, "994K"], [995000, "1.0M"], [5200000, "5.2M"], [38400000, "38.4M"], [999940000, "999.9M"], [1.2e9, "1.2B"], [-5, "0"], [NaN, "0"], [Infinity, "0"], ["12", "0"], [null, "0"]];
  for (const [v, want] of cases) eq(fmtTok(v), want, "fmtTok(" + v + ")");
  eq(fmtCount(1036), "1,036");
  eq(fmtCount(2190), "2,190");
  eq(fmtCount(1234567), "1,234,567");
  eq(plural(1, "edit", "edits"), "1 edit");
  eq(plural(318, "edit", "edits"), "318 edits");
});

test("heat: red 30M+, orange 20-30M, yellow 10-20M, blue under 10M; only red pulses", () => {
  const { heat } = boot().api;
  const cases = [[M(38.4), "#EF4444", true], [M(30), "#EF4444", true], [M(29.9), "#F97316", false], [M(20), "#F97316", false], [M(19.99), "#EAB308", false], [M(10), "#EAB308", false], [M(9.99), "#3B82F6", false], [0, "#3B82F6", false]];
  for (const [t, c, hot] of cases) { eq(heat(t).c, c, "heat(" + t + ")"); eq(heat(t).hot, hot, "hot(" + t + ")"); }
});

test("sums add up: activities, savings, switches and agents", () => {
  const b = boot();
  const d = b.api.parseData(SAMPLE_TEXT);
  const tokens = d.acts.reduce((s, a) => s + a.tokens, 0);
  eq(tokens, SAMPLE.tokens, "activities add up to tokens");
  const saved = d.acts.reduce((s, a) => s + a.saved, 0);
  const onEff = d.switches.filter((s) => s.on).reduce((s, sw) => s + sumEff(sw), 0);
  eq(saved, onEff, "saved = effects of the switches that are on");
  for (const a of d.acts) eq(d.switches.filter((s) => s.on).reduce((s, sw) => s + sw.effect[a.id], 0), a.saved, "saved per activity: " + a.id);
  eq(d.agents.kinds.reduce((s, k) => s + k.tokens, 0), SAMPLE.tokens, "agent kinds add up to tokens");
  eq(d.agents.kinds.reduce((s, k) => s + k.saved, 0), saved, "agent savings add up to the activities' savings");
  const s = b.api.sums(d);
  eq(s.total, M(153.6));
  eq(s.saved, M(58.4));
  eq(s.could, M(38.1));
  const totals = shownText(b.$("fm-totals"));
  for (const w of ["Your tokens, last 30 days", "about 153.6M", "12 chats · 337 messages · 2,190 replies", "Fewer saved you", "about 58.4M", "Without Fewer: about 212.0M", "You could save more", "about 38.1M", "Try the switches beside the map"]) ok(totals.includes(w), "totals show " + w + " in: " + totals);
  eq(b.ui.youV.textContent, "153.6M", "You");
  const w1 = b.ui.bar1.segs.reduce((s, el) => s + parseFloat(el.style.width), 0);
  near(w1, 100, "the bar's parts fill it");
  ok(hidden(b.ui.bar2.row), "no second bar without a preview");
});

test("the sample renders without errors", () => {
  const b = boot();
  eq(b.errors.length, 0, "errors: " + b.errors.join(" | "));
  ok(visible(b.$("fm-app")), "the map shows");
  ok(hidden(b.$("fm-none")), "the plain line is hidden");
  eq(byClass(b.$("fm-box"), "node").length, 9, "You and 8 circles");
  eq(all(b.doc, (n) => n.nodeType === 1 && n.getAttribute("role") === "switch").length, 8, "8 switches");
  const text = shownText(b.doc);
  for (const w of ["Fewer map", "Where your Claude Code tokens go, and how to use fewer.", "Last 30 days", "Fewer on since " + localDay(SAMPLE.fewerSince, false), "Where your tokens go", "Testing", "Fixing code", "Reading code", "Chat replies", "Searching", "Builds and logs", "Helpers and workflows", "Web", "38.4M", "30.2M", "27.5M", "22.1M", "11.6M", "11.0M", "7.6M", "5.2M", "On now", "Try these", "A lot: 30M or more", "20M to 30M", "10M to 20M", "Under 10M", "Size before the preview", "Made from your own chats on this computer. Nothing is sent anywhere.", "Numbers from " + localDay(SAMPLE.made, true) + "."]) ok(text.includes(w), "shows " + w);
  for (const bad of ["undefined", "NaN", "Infinity", "null", "[object"]) ok(!text.includes(bad), "no " + bad + " on the page");
  // red circles pulse, the rest do not
  for (const id of b.api.ACT_IDS) eq(nodeOf(b, id).b.hasClass("hot"), id === "test" || id === "fix", "pulse on " + id);
  eq(nodeOf(b, "test").b.style.backgroundColor, "#EF4444");
  eq(nodeOf(b, "chat").b.style.backgroundColor, "#F97316");
  eq(nodeOf(b, "search").b.style.backgroundColor, "#EAB308");
  eq(nodeOf(b, "web").b.style.backgroundColor, "#3B82F6");
  ok(nodeOf(b, "test").b.style.boxShadow.includes("0 0 34px"), "glow");
  ok(parseFloat(nodeOf(b, "test").b.style.width) > parseFloat(nodeOf(b, "web").b.style.width), "sized by tokens");
  ok(b.$("fm-eb-test").getAttribute("d").startsWith("M 500.0 350.0"), "the lines start at You");
  ok(hidden(b.$("fm-banner-box")) && hidden(b.$("fm-end")), "no preview banner yet");
  ok(visible(b.$("fm-made")), "made date");
  eq(b.api.ACT_IDS.filter((id) => visible(nodeOf(b, id).tag)).length, 0, "no tags without a preview");
});

test("a preview of each switch changes exactly its effect's activities", () => {
  for (const sw of SAMPLE.switches) {
    const b = boot();
    const d = b.api.parseData(SAMPLE_TEXT);
    const over = {};
    over[sw.id] = !sw.on;
    const p = b.api.preview(d, over);
    const total = sumEff(sw);
    for (const id of b.api.ACT_IDS) {
      const e = sw.effect[id] || 0;
      eq(p.change[id], sw.on ? e : -e, sw.id + " model change on " + id);
    }
    eq(p.diff, sw.on ? total : -total, sw.id + " total change");

    const name = b.api.SW[sw.id].name;
    const btn = switchBtn(b, name);
    eq(btn.getAttribute("aria-checked"), String(sw.on));
    btn.click();
    eq(btn.getAttribute("aria-checked"), String(!sw.on), sw.id + " flipped");
    eq(shownText(btn).trim(), sw.on ? "Off" : "On", sw.id + " says its state in words");
    for (const id of b.api.ACT_IDS) {
      const e = sw.effect[id] || 0, n = nodeOf(b, id);
      eq(visible(n.tag), e > 0, sw.id + " tag on " + id);
      if (e > 0) {
        eq(n.tag.textContent, (sw.on ? "+" : "−") + b.api.fmtTok(e), sw.id + " tag text on " + id);
        ok(n.tag.hasClass(sw.on ? "more" : "less"), sw.id + " tag colour on " + id);
      }
      eq(n.ghost.hasClass("on"), e > 0, sw.id + " dashed ring on " + id);
      eq(n.tok.textContent, b.api.fmtTok(SAMPLE.activities.find((a) => a.id === id).tokens + (sw.on ? e : -e)), sw.id + " tokens on " + id);
    }
    ok(visible(b.$("fm-banner-box")), sw.id + " banner");
    eq(b.$("fm-banner-main").textContent, "about " + b.api.fmtTok(M(153.6) + (sw.on ? total : -total)) + " instead of 153.6M", sw.id + " banner main");
    eq(b.$("fm-banner-diff").textContent, "· " + b.api.fmtTok(total) + (sw.on ? " more" : " less"), sw.id + " banner diff");
    ok(b.$("fm-banner-what").textContent.includes(name + (sw.on ? " off" : " on")), sw.id + " banner says what was flipped");
    ok(visible(b.ui.bar2.row), sw.id + " before and after bars");
    eq(b.ui.bar2.v.textContent, b.api.fmtTok(M(153.6) + (sw.on ? total : -total)), sw.id + " after bar total");
    eq(visible(b.ui.bar2.cut), !sw.on, sw.id + " the less part of the bar");
    eq(b.ui.bar1.l.textContent, "Last month", sw.id + " before bar label");
    const row = b.ui.rows.find((r) => r.sw.id === sw.id);
    ok(row.row.hasClass("changed") && visible(row.chip), sw.id + " row marked as preview");
    eq(b.ui.youS.textContent, (sw.on ? "+" : "−") + b.api.fmtTok(total), sw.id + " You shows the change");
    const others = b.ui.rows.filter((r) => r.sw.id !== sw.id);
    ok(others.every((r) => !r.row.hasClass("changed")), sw.id + " other rows unchanged");

    ok(visible(b.$("fm-end")), sw.id + " End the preview");
    b.$("fm-end").click();
    ok(hidden(b.$("fm-banner-box")) && hidden(b.$("fm-end")) && hidden(b.ui.bar2.row), sw.id + " preview ended");
    eq(btn.getAttribute("aria-checked"), String(sw.on), sw.id + " back to how it is");
    eq(b.api.ACT_IDS.filter((id) => visible(nodeOf(b, id).tag)).length, 0, sw.id + " no tags after the preview");
    eq(b.ui.youV.textContent, "153.6M");
  }
});

test("two switches together: the changes add up", () => {
  const b = boot();
  switchBtn(b, "/clear reminder").click();
  switchBtn(b, "Smaller start").click();
  eq(b.$("fm-banner-main").textContent, "about 115.5M instead of 153.6M");
  eq(b.$("fm-banner-diff").textContent, "· 38.1M less");
  ok(b.$("fm-banner-what").textContent.startsWith("Last month, with /clear reminder on, Smaller start on."), b.$("fm-banner-what").textContent);
  eq(nodeOf(b, "test").tag.textContent, "−10.3M");
  eq(nodeOf(b, "help").tag.textContent, "−100K");
  eq(nodeOf(b, "web").tag.hidden, true);
  const w2 = b.ui.bar2.segs.reduce((s, el) => s + parseFloat(el.style.width), 0) + parseFloat(b.ui.bar2.cut.style.width);
  near(w2, 100, "after bar and the less part fill it");
  switchBtn(b, "Smaller start").click();
  eq(b.$("fm-banner-diff").textContent, "· 35.3M less", "one switched back");
  switchBtn(b, "/clear reminder").click();
  ok(hidden(b.$("fm-banner-box")), "both back: no preview");
});

test("click a circle: it is picked, the others dim, the panel shows its switches", () => {
  const b = boot();
  nodeOf(b, "test").b.click();
  eq(nodeOf(b, "test").b.getAttribute("aria-pressed"), "true");
  eq(b.ui.you.getAttribute("aria-pressed"), "false");
  for (const id of b.api.ACT_IDS) eq(nodeOf(b, id).b.style.opacity, id === "test" ? "1" : "0.3", "dim " + id);
  eq(b.$("fm-e-fix").style.opacity, "0.12", "other lines dim");
  eq(b.$("fm-ptitle").textContent, "Testing");
  eq(b.$("fm-psub").textContent, "Running tests and reading what failed · 412 test runs");
  ok(visible(b.$("fm-back")), "All of it");
  eq(b.ui.rows.map((r) => r.sw.id).join(","), "short-output,clear-reminder,smaller-start");
  const panel = shownText(b.$("fm-panel"));
  for (const w of ["Fewer saves you here", "about 18.9M", "Without Fewer: about 57.3M", "On now", "saves you about 18.9M", "Try these", "up to about 10.3M less", "Saves you about 18.9M", "Could save about 9.6M", "Could save about 700K", "25% of all"]) ok(panel.includes(w), "panel shows " + w + " in: " + panel);
  ok(!visible(b.$("fm-kinds")), "no agents list for Testing");
  switchBtn(b, "Short command output").click();
  ok(shownText(b.$("fm-panel")).includes("Without it: about 18.9M more"), "row amount in the preview");
  eq(b.$("fm-an").textContent, "last month: 38.4M");
  b.$("fm-back").click();
  eq(b.$("fm-ptitle").textContent, "Fewer for you");
  eq(b.doc.activeElement, b.$("fm-ptitle"), "focus moves to the panel title");
  ok(hidden(b.$("fm-back")));
  nodeOf(b, "read").b.click();
  b.doc.dispatch("keydown", { key: "Escape" });
  eq(b.$("fm-ptitle").textContent, "Fewer for you", "Escape goes back to all of it");
});

test("agents: the help circle shows them, picking it shows small circles and the list", () => {
  const b = boot();
  const help = nodeOf(b, "help").b;
  ok(shownText(help).includes("26 agents · up to 6 at once"), shownText(help));
  ok(!b.$("fm-box").hasClass("agents-on"), "small circles hidden before");
  const circles = byClass(b.$("fm-box"), "agent");
  eq(circles.length, 3, "one small circle per kind with tokens, main left out");
  help.click();
  ok(b.$("fm-box").hasClass("agents-on"), "small circles shown");
  const texts = circles.map((c) => shownText(c).trim());
  eq(texts.join(" | "), "Workflows 4.6M saved 2.1M | Explore 1.9M saved 700K | Review 1.1M saved 400K");
  for (const c of circles) {
    ok(byClass(c, "tag")[0].hasClass("less"), "teal tag");
    ok(c.style.left.startsWith("calc(") && parseFloat(c.style.width) > 0, "placed");
  }
  ok(parseFloat(circles[0].style.width) > parseFloat(circles[2].style.width), "sized by tokens");
  const kinds = byClass(b.$("fm-kinds"), "kind");
  ok(visible(b.$("fm-kinds")), "the list shows");
  eq(kinds.length, 7, "all kinds listed");
  eq(kinds.map((k) => byClass(k, "kind-name")[0].textContent).join(","), "Your chats,Workflow agents,Explore agents,Review agents,Other Claude Code helpers,Fewer's helpers,Your own agents");
  eq(shownText(kinds[0]).trim(), "Your chats 146.0M 12 chats Fewer saved about 55.2M");
  eq(shownText(kinds[1]).trim(), "Workflow agents 4.6M 20 agents Fewer saved about 2.1M");
  eq(shownText(kinds[6]).trim(), "Your own agents 0 0 agents Nothing saved");
  ok(shownText(b.$("fm-kinds")).includes("26 agents · up to 6 at once"));
  nodeOf(b, "test").b.click();
  ok(!b.$("fm-box").hasClass("agents-on") && hidden(b.$("fm-kinds")), "gone when another circle is picked");
  const d = b.api.parseData(SAMPLE_TEXT);
  const info = b.api.agentsInfo(d);
  eq(info.runs, 26);
  eq(info.peak, 6);
});

test("without agents none of it shows", () => {
  const data = clone(SAMPLE);
  delete data.agents;
  const b = withData(data);
  eq(b.errors.length, 0);
  ok(!shownText(nodeOf(b, "help").b).includes("agents"), "no agents line");
  eq(byClass(b.$("fm-box"), "agent").length, 0, "no small circles");
  nodeOf(b, "help").b.click();
  ok(!b.$("fm-box").hasClass("agents-on") && hidden(b.$("fm-kinds")), "no agents list");
  ok(!shownText(b.doc).includes("at once"), "no agents words at all");
  ok(shownText(b.$("fm-panel")).includes("Helpers and workflows"), "help panel still works");
});

test("agent circles, 1 to 6 kinds: clear of each other, of Web and of help; labels apart at 700px and 960px", () => {
  const api = boot().api;
  const css = (re) => { const m = re.exec(HTML); ok(m, "the page's CSS has " + re); return m.slice(1).map(Number); };
  const [padV, , gap] = css(/\.agent \.lbl\{padding:(\d+)px (\d+)px;gap:(\d+)px\}/);
  const f1 = css(/\.agent \.lbl-n,\.agent \.lbl-t\{font-size:clamp\((\d+)px,([\d.]+)cqw,(\d+)px\)\}/);
  const f2 = css(/\.agent \.tag\{font-size:clamp\((\d+)px,([\d.]+)cqw,(\d+)px\);line-height:[\d.]+\}/);
  const [tagLh] = css(/\.agent \.tag\{font-size:[^;]*;line-height:([\d.]+)\}/);
  const [lh] = css(/\.lbl-n\{[^}]*line-height:([\d.]+)/);
  const [tagPad] = css(/\.tag\{padding:(\d+)px/);
  const web = api.at(api.ACT.web.ang), help = api.at(api.ACT.help.ang);
  const biggest = api.dOf(40e6, 1); // the biggest an activity circle gets without a preview
  const dist = (a, c) => Math.hypot(a.x - c.x, a.y - c.y);
  const ids = ["workflow", "explore", "review", "general", "fewer", "own"];
  for (let n = 1; n <= 6; n++) {
    const data = clone(SAMPLE);
    data.agents = { peak: 12, kinds: [{ id: "main", tokens: M(60), count: 9, saved: M(20) }].concat(ids.slice(0, n).map((id, i) => ({ id, tokens: M(146) / (i + 1), count: 300, saved: M(9) }))) };
    const spots = api.agentSpots(api.agentsInfo(api.parseData(JSON.stringify(data))));
    eq(spots.length, Math.min(n, 4), n + " kinds: circles shown");
    spots.forEach((s, i) => {
      const at = n + " kinds, circle " + i + ": ";
      ok(s.d >= 16 && s.d <= 40, at + "size " + s.d);
      ok(dist(s, web) >= (biggest + s.d) / 2, at + "clear of the Web circle at its biggest");
      ok(dist(s, help) >= (biggest + s.d) / 2, at + "clear of the help circle at its biggest");
      if (i > 0) ok(dist(s, spots[i - 1]) >= (s.d + spots[i - 1].d) / 2 + 4, at + "clear of the one above");
      for (const W of [700, 960]) {
        const u = W / 1000, size = (c) => Math.max(c[0], Math.min(c[1] * W / 100, c[2]));
        const h = (2 * padV + lh * size(f1) + gap + tagLh * size(f2) + 2 * tagPad) / u; // the label's height in map units
        ok(s.y + h / 2 <= 700, at + "label inside the map at " + W + "px");
        if (i > 0) ok(s.y - spots[i - 1].y >= h, at + "label clear of the one above at " + W + "px: " + (s.y - spots[i - 1].y) + " < " + h.toFixed(1));
      }
    });
  }
});

test("more than 4 agent kinds: the 4th circle stands for the rest; the panel lists every kind", () => {
  const data = clone(SAMPLE);
  const k = (id, t, s) => ({ id, tokens: M(t), count: 3, saved: M(s) });
  data.agents = { peak: 9, kinds: [k("main", 120, 50), k("workflow", 12, 1), k("explore", 9, 2), k("review", 6, 0), k("general", 3, 0.5), k("fewer", 2, 1), k("own", 1.6, 0)] };
  const b = withData(data);
  eq(b.errors.length, 0);
  nodeOf(b, "help").b.click();
  const circles = byClass(b.$("fm-box"), "agent");
  eq(circles.map((c) => shownText(c).trim()).join(" | "), "Workflows 12.0M saved 1.0M | Explore 9.0M saved 2.0M | Review 6.0M | 3 more 6.6M saved 1.5M");
  eq(byClass(b.$("fm-kinds"), "kind").length, 7, "all kinds in the panel");
  ok(shownText(nodeOf(b, "help").b).includes("18 agents · up to 9 at once"));
});

test("Escape on a switch in a circle's panel moves focus to the panel title; on a circle it stays", () => {
  const b = boot();
  nodeOf(b, "test").b.click();
  const sw = b.ui.rows[0].btn;
  sw.focus();
  sw.click();
  eq(b.doc.activeElement, sw, "focus stays on the flipped switch");
  b.doc.dispatch("keydown", { key: "Escape" });
  eq(b.$("fm-ptitle").textContent, "Fewer for you");
  eq(b.doc.activeElement, b.$("fm-ptitle"), "focus moves to the panel title");
  nodeOf(b, "read").b.click();
  nodeOf(b, "read").b.focus();
  b.doc.dispatch("keydown", { key: "Escape" });
  eq(b.$("fm-ptitle").textContent, "Fewer for you");
  eq(b.doc.activeElement, nodeOf(b, "read").b, "focus on a circle stays");
});

test("plain words at the edges: no agents, one at a time, a switch that saved nothing, nothing left to try", () => {
  const data = clone(SAMPLE);
  data.agents = { peak: 1, kinds: [{ id: "main", tokens: M(153.6), count: 12, saved: M(58.4) }] };
  let b = withData(data);
  const help = shownText(nodeOf(b, "help").b);
  ok(help.includes("No agents") && !help.includes("at once") && !help.includes("0 agents"), help);
  eq(byClass(b.$("fm-box"), "agent").length, 0, "no small circles");
  eq(b.api.agentsLine({ runs: 3, peak: 1 }), "3 agents");
  eq(b.api.agentsLine({ runs: 1, peak: 2 }), "1 agent · up to 2 at once");
  const z = clone(SAMPLE);
  z.switches[3].effect = {}; // Web pages in short: on, saved nothing
  z.switches[7].effect = {}; // Smaller start: off, would have saved nothing
  b = withData(z);
  const amt = (id) => b.ui.rows.find((r) => r.sw.id === id).amt.textContent;
  eq(amt("web-short"), "Nothing saved yet");
  eq(amt("smaller-start"), "Nothing to save yet");
  switchBtn(b, "Smaller start").click();
  eq(amt("smaller-start"), "No change");
  eq(b.$("fm-banner-diff").textContent, "· no change");
  ok(!/about 0\b/.test(shownText(b.doc)), "no 'about 0'");
  const allOn = clone(SAMPLE);
  allOn.switches = allOn.switches.filter((s) => s.on);
  b = withData(allOn);
  const totals = shownText(b.$("fm-totals"));
  ok(totals.includes("You could save more 0 Nothing more to try now") && !totals.includes("Try the switches"), totals);
});

test("unknown ids are ignored", () => {
  const data = clone(SAMPLE);
  data.activities.push({ id: "bogus", tokens: M(99), count: 5, saved: 0 }, { id: "constructor", tokens: M(5) }, { id: "__proto__", tokens: M(5) });
  data.activities.push({ id: "test", tokens: M(1), count: 1, saved: 0 }); // a second "test": the first one counts
  data.switches.push({ id: "nope", on: true, by: "fewer", effect: { test: M(5) } }, { id: "toString", on: false, effect: { fix: 1 } });
  data.switches[0].effect.zzz = M(7);
  data.switches[0].effect.constructor = M(7);
  data.agents.kinds.push({ id: "alien", tokens: M(3), count: 9, saved: 0 }, { id: "hasOwnProperty", tokens: 1 });
  const b = withData(data);
  eq(b.errors.length, 0);
  const d = b.api.parseData(JSON.stringify(data));
  eq(d.acts.length, 8);
  eq(d.acts.reduce((s, a) => s + a.tokens, 0), M(153.6), "unknown activities left out");
  eq(d.switches.map((s) => s.id).join(","), SAMPLE.switches.map((s) => s.id).join(","));
  eq(Object.keys(d.switches[0].effect).join(","), b.api.ACT_IDS.join(","));
  eq(d.agents.kinds.length, 7);
  eq(all(b.doc, (n) => n.nodeType === 1 && n.getAttribute("role") === "switch").length, 8);
  eq(byClass(b.$("fm-box"), "node").length, 9);
  const text = shownText(b.doc);
  for (const w of ["bogus", "nope", "alien", "zzz", "toString", "constructor", "hasOwnProperty", "__proto__"]) ok(!text.includes(w), "does not show " + w);
  eq(b.ui.youV.textContent, "153.6M");
});

test("a data value with <script> or HTML never becomes part of the page", () => {
  const data = clone(SAMPLE);
  data.activities[0].tokens = "<script>alert(1)</script>";
  data.activities[1].count = "<b>318</b>";
  data.activities.push({ id: "<img src=x onerror=alert(2)>", tokens: 5 });
  data.switches.push({ id: "<script>alert(3)</script>", on: true, effect: { test: 1 } });
  data.switches[1].effect["<i>x</i>"] = 5;
  data.switches[2].by = "<b>claude</b>";
  data.agents.kinds.push({ id: "<svg onload=alert(4)>", tokens: 5 });
  data.made = "<script>alert(5)</script>";
  data.fewerSince = "</script><script>alert(6)</script>";
  data.days = "<b>30</b>";
  data.chats = "<em>12</em>";
  const b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  ok(visible(b.$("fm-app")), "the map still shows");
  const made = b.doc.created.map((e) => e.localName);
  for (const tag of ["script", "img", "b", "i", "em", "svg", "iframe", "object", "embed", "link", "style"]) ok(made.indexOf(tag) < 0, "no " + tag + " element made");
  const text = shownText(b.doc);
  for (const w of ["<", ">", "alert(", "onerror", "onload"]) ok(!text.includes(w), "page text has no " + w);
  eq(nodeOf(b, "test").tok.textContent, "0", "a string is not a number");
  ok(hidden(b.$("fm-made")), "a broken date is left out");
  // If a data value ever did reach the page, it would be text: the page only uses textContent.
  const el = b.doc.createElement("span");
  el.textContent = "<script>alert(7)</script>";
  eq(el.childNodes.length, 1);
  eq(el.firstChild.nodeType, 3, "text, not an element");
});

test("numbers are checked: not finite or negative counts as 0", () => {
  const data = clone(SAMPLE);
  const text = JSON.stringify(data).replace('"tokens":38400000', '"tokens":1e999').replace('"tokens":30200000', '"tokens":-30200000').replace('"count":1036', '"count":null').replace('"saved":3600000', '"saved":true');
  const b = boot(text);
  eq(b.errors.length, 0);
  eq(nodeOf(b, "test").tok.textContent, "0", "1e999 is Infinity: 0");
  eq(nodeOf(b, "fix").tok.textContent, "0", "negative: 0");
  const d = b.api.parseData(text);
  eq(d.acts[2].count, 0);
  eq(d.acts[3].saved, 0);
  const shown = shownText(b.doc);
  for (const bad of ["NaN", "Infinity", "undefined", "null"]) ok(!shown.includes(bad), "no " + bad);
  ok(!/(^|\s)-\d/.test(shown), "no negative numbers shown");
});

test("missing or broken data shows one plain line instead of the map", () => {
  const cases = [null, "", "   ", "not json", "{", "null", "[]", "42", "\"text\"", "{\"v\":1}", "{\"activities\":\"x\"}", "{\"activities\":null}"];
  for (const c of cases) {
    const b = boot(c);
    ok(hidden(b.$("fm-app")), "map hidden for " + JSON.stringify(c));
    ok(visible(b.$("fm-none")), "plain line for " + JSON.stringify(c));
    eq(b.$("fm-none").textContent, "There is no map data in this page. Run fewer analyze to make it again.");
    eq(byClass(b.doc, "node").length, 0, "no circles for " + JSON.stringify(c));
    eq(b.errors.length, 0);
  }
  const empty = withData({ activities: [] });
  ok(visible(empty.$("fm-app")), "an empty but whole map still draws");
  eq(empty.errors.length, 0);
  ok(shownText(empty.$("fm-panel")).includes("Fewer has nothing on yet."), "empty groups say so");
});

test("'about' only when estimate is true", () => {
  const data = clone(SAMPLE);
  data.estimate = false;
  const b = withData(data);
  ok(!/\babout\b/.test(shownText(b.doc)), "no about");
  ok(/\babout 153\.6M\b/.test(shownText(boot().doc)), "about with the sample");
});

test("a switch set by Claude Code says so; a switch that is off says how to turn it on", () => {
  const data = clone(SAMPLE);
  data.switches[7].by = "claude";
  const b = withData(data);
  const panel = shownText(b.$("fm-panel"));
  ok(panel.includes("A Claude Code setting; Fewer only suggests it."));
  ok(panel.includes(b.api.SW["clear-reminder"].how) && panel.includes(b.api.SW["smaller-start"].how), "how to turn them on");
  ok(!panel.includes(b.api.SW["short-output"].how), "not for the ones that are on");
});

test("a narrow screen starts the map's scroll with You in the middle; a wide one is left as it is", () => {
  // (the scroll box's sizes as a browser gives them: 10px of padding each side of a map that is
  // never narrower than 700px, the box 16px from the screen's left edge)
  const screen = (view, start) => (doc) => {
    const sc = doc.getElementById("fm-scroll"), box = doc.getElementById("fm-box");
    const width = Math.max(700, view - 20);
    sc.clientWidth = view;
    sc.scrollWidth = Math.max(view, width + 20);
    sc.scrollLeft = start;
    sc.getBoundingClientRect = () => ({ left: 16, width: view });
    box.getBoundingClientRect = () => ({ left: 16 + 10 - sc.scrollLeft, width: width });
  };
  for (const [view, start] of [[360, 0], [400, 0], [390, 37], [719, 0]]) {
    const b = boot(undefined, screen(view, start));
    eq(b.errors.length, 0);
    const sc = b.$("fm-scroll");
    const youX = 10 + 700 * 500 / 1000; // You in the scroll box's content, in px
    eq(sc.scrollLeft, Math.round(youX - view / 2), view + "px: the scroll starts with You in the middle");
    ok(sc.scrollLeft > 0 && sc.scrollLeft <= sc.scrollWidth - sc.clientWidth, view + "px: within what can scroll");
  }
  for (const view of [720, 1000, 1400]) {
    const b = boot(undefined, screen(view, 0));
    eq(b.$("fm-scroll").scrollLeft, 0, view + "px: nothing to scroll, left as it is");
  }
  // (a browser or a test without sizes: nothing done, no error)
  const plain = boot();
  eq(plain.errors.length, 0);
  eq(plain.$("fm-scroll").scrollLeft, undefined, "no sizes: not touched");
});

// ---- The file itself ----

test("no network use: nothing in the file loads or sends anything", () => {
  const banned = [/fetch\s*\(/, /XMLHttpRequest/, /WebSocket/, /EventSource/, /sendBeacon/, /\bimport\s*\(/, /importScripts/, /<[^>]+\ssrc\s*=/i, /\.src\s*=/, /<[^>]+\shref\s*=/i, /\.href\s*=/, /srcset/i, /url\s*\(/i, /@import/i, /https?:/i, /\bftp:/i, /<link\b/i, /<iframe\b/i, /<img\b/i, /<object\b/i, /<embed\b/i, /<audio\b/i, /<video\b/i, /<form\b/i, /\.open\s*\(/, /location\s*[.=]/, /navigator\./, /Worker\s*\(/, /support\.js/];
  for (const re of banned) ok(!re.test(HTML), "the file has " + re);
  const csp = /<meta http-equiv="Content-Security-Policy" content="([^"]*)">/.exec(HTML);
  ok(csp && /default-src 'none'/.test(csp[1]) && !/connect-src/.test(csp[1]), "a policy that blocks all loads");
  const b = boot();
  const made = b.doc.created.map((e) => e.localName);
  ok(made.every((t) => ["span", "div", "button", "p", "h3"].indexOf(t) >= 0), "the script makes only plain elements: " + [...new Set(made)].join(","));
});

test("the script never writes HTML: textContent and createElement only", () => {
  const code = all(parseHTML(HTML), (n) => n.localName === "script" && !n.hasAttribute("type"))[0].textContent;
  for (const re of [/innerHTML/, /outerHTML/, /insertAdjacentHTML/, /document\.write/, /\beval\s*\(/, /new Function/, /setAttribute\(\s*["']on/, /DOMParser/, /createContextualFragment/]) ok(!re.test(code), "script has " + re);
});

test("the page carries light and dark, phone width and reduced motion", () => {
  ok(/@media \(prefers-color-scheme: dark\)/.test(HTML), "dark");
  ok(/@media \(prefers-reduced-motion: reduce\)\{\*,\*::before,\*::after\{animation:none!important;transition:none!important\}\}/.test(HTML), "reduced motion");
  ok(/<meta name="viewport" content="width=device-width, initial-scale=1">/.test(HTML), "viewport");
  ok(/\.mapscroll\{overflow-x:auto/.test(HTML) && /\.mapbox\{[^}]*min-width:700px/.test(HTML), "the map scrolls in its own box");
  ok(/<div class="mapscroll" id="fm-scroll">/.test(HTML), "the scroll box the page centres on You");
  ok(!/<script[^>]*\bsrc=/.test(HTML) && !/font-face/.test(HTML), "no outside files or fonts");
  ok(!/sc-for|sc-if|DCLogic|\{\{/.test(HTML), "nothing of the design canvas left");
});

console.log("\n" + passed + " passed, " + failed + " failed");
process.exit(failed ? 1 : 0);
