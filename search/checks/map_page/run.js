"use strict";
// Tests for the Fewer map's page (search/src/map_page.html, the page `fewer analyze` writes).
// Run: node search/checks/map_page/run.js  or  bun search/checks/map_page/run.js
// (analyze_check.py runs them when node or bun is found). The page's own script runs against a
// tiny fake DOM (fake_dom.js); nothing is loaded from anywhere. sample.json is the data contract's
// example (version 1, agents included); sample_models.json is the same with the model estimate's
// block (helpers and workflows on another model); FEWER_MAP_CONTRACT, when set, names the
// contract's text to check them against. FEWER_MAP_DATA and FEWER_MAP_SAVED, when set
// (analyze_check.py sets them), name a file with a map's data as this fewer wrote it (--json, of
// the token card's days) and the whole percent its token card said Fewer saved: one test more,
// which also holds that data to 1.3's rule: what it says Fewer saved is what Fewer's own records
// count (every activity exact, the shortened outputs' the only switch on, no "est." on the page).
// sample.json keeps its estimates: the contract's example of data that says "exact": false (an
// earlier fewer's map held estimates among its switches on), which the page still draws "est." for.

const fs = require("fs");
const path = require("path");
const vm = require("vm");
const { parseHTML, all } = require("./fake_dom.js");

const HTML = fs.readFileSync(path.join(__dirname, "..", "..", "src", "map_page.html"), "utf8");
const SAMPLE_TEXT = fs.readFileSync(path.join(__dirname, "sample.json"), "utf8");
const SAMPLE = JSON.parse(SAMPLE_TEXT);
const SAMPLE_MODELS = JSON.parse(fs.readFileSync(path.join(__dirname, "sample_models.json"), "utf8"));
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
  eq(Object.keys(SAMPLE).join(","), "v,made,days,tokens,chats,messages,replies,fewerSince,activities,switches,estimate,agents,observe", "the keys, in the order fewer analyze writes them");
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
  // (the model estimate's block, when the contract has it: sample_models.json's)
  if (blocks.length >= 3) same(SAMPLE_MODELS.models, JSON.parse("{" + blocks[2] + "}").models, "sample_models.json's models");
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

// ---- Before and after: a ring at each circle's size without Fewer, "−N%" by it, "saved N%" in the center ----

const RING_IDS = ["test", "fix", "read", "chat", "build", "help", "web"]; // the sample: every circle but Searching
function cutOf(b, id) { const c = nodeOf(b, id).cut; return visible(c) ? c.textContent : null; }
// (the map's own numbers, with no part for where the tokens go: its words hold "0%" and others)
function withActs(change) { const data = clone(SAMPLE); delete data.observe; data.activities.forEach(change); return withData(data); }

test("before and after: a thin ring at each circle's size without Fewer, around it; none where Fewer saved nothing", () => {
  const b = boot();
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(Object.keys(b.ui.was).join(","), RING_IDS.join(","), "a ring for each circle Fewer saved on");
  const box = b.$("fm-box"), wrap = byClass(box, "wasbox");
  eq(wrap.length, 1, "one box for the rings");
  eq(byClass(box, "was").length, 7, "7 rings");
  ok(byClass(box, "was").every((r) => r.parentNode === wrap[0] && !r.hasClass("node") && r.localName === "div"), "plain rings in their box, none a circle one can click");
  eq(wrap[0].getAttribute("aria-hidden"), "true", "not read aloud: the words are by the circle");
  ok(box.children.indexOf(wrap[0]) < box.children.indexOf(b.ui.you), "under You and the circles");
  const k = b.api.sizeScale(b.ui.d);
  for (const a of SAMPLE.activities) {
    const w = b.ui.was[a.id], n = nodeOf(b, a.id);
    if (a.id === "search") { ok(!w, "no ring on Searching"); continue; }
    eq(a.before, a.tokens + a.saved, a.id + ": the sample's size without Fewer");
    // (the circle's own rule of size, for the tokens without Fewer; the circle as it was)
    near(parseFloat(w.el.style.width) * 10, b.api.dOf(a.before, k), a.id + " ring size");
    near(parseFloat(n.b.style.width) * 10, b.api.dOf(a.tokens, k), a.id + " circle size");
    eq(w.el.style.width, w.el.style.height, a.id + ": round");
    ok(parseFloat(w.el.style.width) > parseFloat(n.b.style.width), a.id + ": the ring is the bigger");
    for (const side of ["left", "top"]) {
      const [at, half] = w.el.style[side].split(" - ");
      eq(at, n.b.style[side].split(" - ")[0], a.id + ": the same middle (" + side + ")");
      near(parseFloat(half) * 2, parseFloat(w.el.style.width), a.id + ": placed by its own size (" + side + ")");
    }
    eq(w.el.style.opacity, "1", a.id + ": shown");
  }
  // (the numbers the sample shows)
  same(RING_IDS.map((id) => Math.round(parseFloat(b.ui.was[id].el.style.width) * 100) / 10), [138.4, 120.6, 123.8, 105.9, 92.3, 82.7, 81.9], "the rings' sizes in map units");
  same(RING_IDS.map((id) => Math.round(parseFloat(nodeOf(b, id).b.style.width) * 100) / 10), [120.6, 111.4, 108.2, 101.1, 83.1, 75.8, 69.6], "the circles' sizes in map units");
});

test("before and after: −N% by each circle's tokens, est. where any of it is an estimate; saved N% in the center", () => {
  const b = boot();
  same(b.api.ACT_IDS.map((id) => cutOf(b, id)), ["−33%", "−21% est.", "−34% est.", "−14% est.", null, "−32%", "−30% est.", "−50% est."], "what each circle says");
  eq(shownText(nodeOf(b, "test").b).trim(), "Testing 38.4M −33%");
  eq(shownText(nodeOf(b, "search").b).trim(), "Searching 11.6M");
  eq(shownText(nodeOf(b, "help").b).trim(), "Helpers and workflows 7.6M −30% est. 26 agents · up to 6 at once");
  for (const id of b.api.ACT_IDS) {
    const n = nodeOf(b, id);
    ok(n.cut.parentNode === n.tok.parentNode && n.cut.parentNode.hasClass("lbl-r") && n.cut.hasClass("lbl-c"), id + ": with the tokens, in the circle's label");
    eq(n.tok.textContent, b.api.fmtTok(SAMPLE.activities.find((a) => a.id === id).tokens), id + ": the tokens as they were");
  }
  eq(shownText(b.ui.you).trim(), "You 153.6M tokens saved 28%", "the center");
  ok(visible(b.ui.youW) && b.ui.youW.hasClass("you-w"), "its own line");
  ok(visible(b.$("fm-leg-was")), "the legend names the ring");
  eq(shownText(b.$("fm-leg-was")).trim(), "Size without Fewer (est.: estimated)");
  // exact only when the data says so: anything else is an estimate
  for (const v of [undefined, false, "true", 1, null]) {
    const e = withActs((a) => { if (a.id === "test") { if (v === undefined) delete a.exact; else a.exact = v; } });
    eq(cutOf(e, "test"), "−33% est.", "exact " + JSON.stringify(v) + ": an estimate");
    eq(cutOf(e, "build"), "−32%", "the others as they are");
  }
  // Fewer's own records everywhere: no est. anywhere, the legend neither
  const all = withActs((a) => { a.exact = true; });
  ok(!shownText(all.doc).includes("est."), "no est. when every circle is exact");
  eq(shownText(all.$("fm-leg-was")).trim(), "Size without Fewer");
  eq(shownText(all.ui.you).trim(), "You 153.6M tokens saved 28%", "the center says the same either way");
});

test("the whole percent is the token card's: a half goes up (the same cases as fewer's own test of it)", () => {
  const b = boot(), { wholePct, wasView, savedView } = b.api;
  // (used, saved, percent: analyze.rs, before_and_after_by_activity)
  const cases = [[153600000, 58400000, 28], [199, 1, 1], [201, 1, 0], [1, 199, 100], [3, 1, 25], [2, 1, 33], [1, 2, 67], [7, 1, 13], [39, 1, 3], [0, 5, 100], [38400000, 18900000, 33], [27500000, 14100000, 34], [7600000, 3200000, 30]];
  for (const [used, saved, want] of cases) {
    eq(wholePct(saved, used + saved), want, saved + " of " + (used + saved));
    // a circle with these numbers, and a map of that one circle, say it too (nothing under 1%)
    const v = wasView({ tokens: used, before: used + saved, exact: true });
    eq(v ? v.text : null, want > 0 ? "−" + want + "%" : null, "a circle with " + used + " now, " + (used + saved) + " before");
    const data = clone(SAMPLE);
    data.activities = [{ id: "test", tokens: used, count: 1, saved: saved, before: used + saved, exact: true }];
    data.switches = [];
    const sv = savedView(b.api.parseData(JSON.stringify(data)));
    eq(sv ? sv.text : null, want > 0 ? "saved " + want + "%" : null, "a map with " + used + " used, " + saved + " saved");
  }
  eq(wholePct(5, 0), 0, "of nothing: 0");
  // the center's two numbers are the card's: all the tokens, and all that was saved in them
  const d = b.api.parseData(SAMPLE_TEXT), s = b.api.sums(d);
  eq(s.total, SAMPLE.tokens, "the tokens used");
  eq(savedView(d).pct, wholePct(s.saved, s.total + s.saved));
  eq(savedView(d).text, "saved 28%", "58.4M of 212.0M");
});

test("data of before 1.3 (no sizes without Fewer): the map draws as it did", () => {
  const old = clone(SAMPLE);
  old.activities.forEach((a) => { delete a.before; delete a.exact; });
  const b = withData(old), now = boot();
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(byClass(b.doc, "was").length + byClass(b.doc, "wasbox").length, 0, "no ring, and no box for them");
  eq(Object.keys(b.ui.was).length, 0);
  ok(b.api.ACT_IDS.every((id) => hidden(nodeOf(b, id).cut) && nodeOf(b, id).cut.textContent === ""), "no −N% by any circle");
  ok(hidden(b.ui.youW), "no line more in the center");
  eq(shownText(b.ui.you).trim(), "You 153.6M tokens", "the center as it was");
  ok(hidden(b.$("fm-leg-was")), "no line for the ring in the legend");
  eq(b.api.savedView(b.ui.d), null);
  const words = shownText(b.doc);
  for (const w of ["est.", "saved 28%", "Size without Fewer", "−33%", "−50%"]) ok(!words.includes(w), "does not say " + w);
  // every circle, dashed ring, line and bar is placed, sized and coloured as with today's data:
  // the numbers without Fewer move nothing that was there
  const styles = (x) => JSON.stringify(b.api.ACT_IDS.map((id) => [nodeOf(x, id).b.style, nodeOf(x, id).ghost.style, nodeOf(x, id).b.className, x.$("fm-eb-" + id).style, x.$("fm-ed-" + id).style, x.$("fm-e-" + id).style]).concat([x.ui.bar1.segs.map((el) => el.style)]));
  eq(styles(b), styles(now), "the same places, sizes and colours");
  // and every word a person sees is today's, the rings' own words apart
  for (const id of b.api.ACT_IDS) nodeOf(now, id).cut.hidden = true;
  now.ui.youW.hidden = true;
  now.$("fm-leg-was").hidden = true;
  eq(words, shownText(now.doc), "the same words");
  // a preview and a picked circle work as they did
  switchBtn(b, "Short command output").click();
  eq(b.errors.length, 0);
  eq(nodeOf(b, "test").tag.textContent, "+18.9M");
  eq(b.ui.youS.textContent, "+24.1M");
  ok(hidden(b.ui.youW) && b.api.ACT_IDS.every((id) => hidden(nodeOf(b, id).cut)), "still none of it in a preview");
  b.$("fm-end").click();
  nodeOf(b, "read").b.click();
  eq(b.$("fm-ptitle").textContent, "Reading code");
  ok(hidden(b.ui.youW) && b.api.ACT_IDS.every((id) => hidden(nodeOf(b, id).cut)), "nor with a circle picked");
  eq(b.errors.length, 0);
});

test("before and after in a preview and with a circle picked: no ring moves; −N% gives way to the preview's tag, the center's line to its change", () => {
  const b = boot();
  const rings = () => JSON.stringify(RING_IDS.map((id) => { const s = b.ui.was[id].el.style; return [s.left, s.top, s.width, s.height]; }));
  const placed = rings();
  switchBtn(b, "Short command output").click(); // on, previewed off: Testing and Builds grow
  for (const id of b.api.ACT_IDS) {
    const changed = id === "test" || id === "build";
    eq(visible(nodeOf(b, id).tag), changed, id + ": the preview's tag");
    eq(cutOf(b, id) !== null, !changed && id !== "search", id + ": −N% only by tokens that are the real ones");
  }
  ok(hidden(b.ui.youW), "the center says the preview's change, not what was saved");
  eq(shownText(b.ui.you).trim(), "You 177.7M +24.1M");
  eq(rings(), placed, "the rings stay where they are, as big as they are");
  // (all that Fewer saved on Testing is this switch's: without it the circle is as big as its ring)
  for (const key of ["left", "top", "width", "height"]) eq(nodeOf(b, "test").b.style[key], b.ui.was.test.el.style[key], "Testing fills its ring: " + key);
  switchBtn(b, "/clear reminder").click(); // off, previewed on: six circles shrink
  eq(cutOf(b, "fix"), null, "a second switch: its circles' −N% gone too");
  eq(cutOf(b, "help"), "−30% est.", "Helpers is in neither: as it was");
  eq(cutOf(b, "web"), "−50% est.");
  eq(rings(), placed);
  b.$("fm-end").click();
  same(b.api.ACT_IDS.map((id) => cutOf(b, id)), ["−33%", "−21% est.", "−34% est.", "−14% est.", null, "−32%", "−30% est.", "−50% est."], "the preview ended: all back");
  eq(shownText(b.ui.you).trim(), "You 153.6M tokens saved 28%");
  // a picked circle: the others' rings dim with them; the words stay
  nodeOf(b, "read").b.click();
  for (const id of RING_IDS) eq(b.ui.was[id].el.style.opacity, id === "read" ? "1" : "0.3", "ring of " + id + " with Reading picked");
  for (const id of RING_IDS) eq(b.ui.was[id].el.style.opacity, nodeOf(b, id).b.style.opacity, id + ": as its circle");
  eq(cutOf(b, "test"), "−33%");
  ok(visible(b.ui.youW), "the center's line stays");
  eq(rings(), placed);
  b.$("fm-back").click();
  for (const id of RING_IDS) eq(b.ui.was[id].el.style.opacity, "1", id + ": back");
});

test("before and after at the edges: under 1% nothing is drawn; numbers are checked; all of it saved is −100%", () => {
  // a saving under half a percent: no ring that could not be told from the circle, no "−0%"
  let b = withActs((a) => { if (a.id === "test") { a.saved = 100000; a.before = a.tokens + 100000; } });
  eq(b.errors.length, 0);
  ok(!b.ui.was.test && cutOf(b, "test") === null, "0.26% on Testing: nothing");
  eq(byClass(b.$("fm-box"), "was").length, 6);
  ok(visible(b.ui.youW), "the center still has what the others saved");
  // nothing saved anywhere, or under 1% in all: no ring, no words, no legend line, the center as it was
  for (const tiny of [0, 1000]) {
    b = withActs((a) => { a.saved = tiny; a.before = a.tokens + tiny; });
    eq(byClass(b.doc, "was").length + byClass(b.doc, "wasbox").length, 0, tiny + " saved: no ring");
    ok(b.api.ACT_IDS.every((id) => cutOf(b, id) === null) && hidden(b.ui.youW) && hidden(b.$("fm-leg-was")), tiny + " saved: no words");
    eq(shownText(b.ui.you).trim(), "You 153.6M tokens");
    ok(!shownText(b.doc).includes("0%"), tiny + " saved: no 0%");
  }
  // a size without Fewer that is no number, negative or smaller than the tokens: no ring there
  for (const bad of ["57300000", null, true, -57300000, 1, 38400000, [57300000]]) {
    b = withActs((a) => { if (a.id === "test") a.before = bad; });
    eq(b.errors.length, 0, JSON.stringify(bad));
    ok(!b.ui.was.test && cutOf(b, "test") === null, "before " + JSON.stringify(bad) + ": no ring on Testing");
    eq(cutOf(b, "build"), "−32%", "the others as they are");
  }
  b = boot(JSON.stringify(SAMPLE).replace('"before":57300000', '"before":1e999'));
  ok(!b.ui.was.test && cutOf(b, "test") === null && b.errors.length === 0, "before 1e999 (not finite): no ring");
  // nothing left of it now: the smallest circle in its ring
  b = withActs((a) => { if (a.id === "web") { a.tokens = 0; a.saved = 10400000; } });
  eq(cutOf(b, "web"), "−100% est.");
  ok(parseFloat(b.ui.was.web.el.style.width) > parseFloat(nodeOf(b, "web").b.style.width));
  const shown = shownText(b.doc);
  for (const w of ["NaN", "Infinity", "undefined", "null", "−0%"]) ok(!shown.includes(w), "no " + w);
});

test("the ring is quiet and the map card's own; nothing new moves or resizes on hover", () => {
  const css = /<style>([\s\S]*?)<\/style>/.exec(HTML)[1];
  const rule = (sel) => { const m = new RegExp("(?:^|\\})\\s*" + sel.replace(/[.\\-]/g, "\\$&") + "\\{([^}]*)\\}").exec(css); ok(m, "the page's CSS has " + sel); return m[1]; };
  const ring = rule(".was");
  ok(/border:1px solid rgba\(\d+,\d+,\d+,\.[0-4]\d*\)/.test(ring), "a thin line, mostly see-through: " + ring);
  ok(/pointer-events:none/.test(ring) && /border-radius:50%/.test(ring) && !/dashed/.test(ring), "round, never in the way of a click, not the preview's dashed ring");
  ok(/overflow:hidden/.test(rule(".wasbox")) && /pointer-events:none/.test(rule(".wasbox")), "its box cuts a ring at the map's edge: none makes the map scroll");
  // the map card is dark in light and in dark, and the ring, its words and the center's line have
  // its fixed colours (the page's light and dark are the parts around it)
  ok(/^background:#100E27;/.test(rule(".mapcard")), "the map card's own dark");
  for (const sel of [".was", ".lbl-c", ".you-w"]) ok(!/var\(/.test(rule(sel)), sel + ": no light or dark of its own");
  eq(/color:(#[0-9A-F]{6})/.exec(rule(".lbl-c"))[1], /color:(#[0-9A-F]{6})/.exec(rule(".you-s.less"))[1], "the words in the map's colour for less");
  // beside a circle to the left or right the words go under the tokens, so its label is no wider
  ok(/flex-direction:column/.test(rule(".lbl-left .lbl-r,.lbl-right .lbl-r")), "left and right labels: a line of its own");
  // hover: the three rules the page had, and a circle only brightens
  const hovers = [...css.matchAll(/([^{}]+:hover[^{}]*)\{([^}]*)\}/g)].map((m) => m[1].trim() + " { " + m[2] + " }");
  same(hovers, [".endbtn:hover,.backbtn:hover { background:rgba(255,255,255,.1) }", ".node:hover { filter:brightness(1.12) }", "button.mrow:hover { border-color:var(--line) }"], "the hover rules");
  ok(!/mouseover|mouseenter|mousemove|pointerover|pointerenter/.test(HTML), "no script listens for a hover");
});

if (process.env.FEWER_MAP_DATA) test("this fewer's own map: its center says what its token card says Fewer saved", () => {
  const text = fs.readFileSync(process.env.FEWER_MAP_DATA, "utf8"), card = Number(process.env.FEWER_MAP_SAVED);
  ok(Number.isInteger(card) && card >= 0 && card <= 100, "the card's percent: " + process.env.FEWER_MAP_SAVED);
  const b = boot(text), data = JSON.parse(text);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(visible(b.ui.youW) ? b.ui.youW.textContent : null, card > 0 ? "saved " + card + "%" : null, "the center, and the card's " + card + "%");
  // and its rings are of this fewer's own numbers: one for each activity it saved a whole percent
  // or more of, exact as the data says
  for (const a of data.activities) {
    const pct = b.api.wholePct(a.before - a.tokens, a.before);
    eq(a.before, a.tokens + a.saved, a.id + ": the tokens without Fewer");
    eq(cutOf(b, a.id), pct > 0 ? "−" + pct + "%" + (a.exact ? "" : " est.") : null, a.id + ": by its circle");
    eq(!!b.ui.was[a.id], pct > 0, a.id + ": its ring");
  }
  // what this fewer says it saved is what its own records count (1.3, the founder: never a number
  // that was not counted): the outputs it shortened are its only switch on, every activity's tokens
  // without Fewer are exact, each is its tokens and what that switch saved in it, and the page
  // says "est." nowhere, its legend neither
  // (1.3: what saved.rs counted: the shortened outputs and the smaller chats, both on)
  const on = data.switches.filter((s) => s.on);
  ok(on.every((s) => s.id === "short-output" || s.id === "smaller-chats"), "the switches on: the shortened outputs' and the smaller chats' alone");
  for (const a of data.activities) {
    eq(a.exact, true, a.id + ": exact");
    eq(a.saved, on.reduce((n, s) => n + (s.effect[a.id] || 0), 0), a.id + ": saved is what the counted switches saved in it");
  }
  ok(!shownText(b.doc).includes("est."), "no est. on the page");
  if (visible(b.$("fm-leg-was"))) eq(shownText(b.$("fm-leg-was")).trim(), "Size without Fewer", "the legend: no estimate");
});

// ---- The model estimate: helpers and workflows on another model ----

function modelRows(b) { return byClass(b.$("fm-models"), "mrow").map((r) => shownText(r).trim()).join(" | "); }

test("sample_models.json is sample.json with the model estimate's block last; its tokens are the helpers'", () => {
  const rest = clone(SAMPLE_MODELS);
  delete rest.models;
  same(rest, SAMPLE, "the rest of it is sample.json");
  eq(Object.keys(SAMPLE_MODELS).join(","), Object.keys(SAMPLE).join(",") + ",models", "the block last, as fewer analyze writes it");
  eq(Object.keys(SAMPLE_MODELS.models).join(","), "ran,unpriced,stays,on,os,claudeDir,setModel,setForce,setModelFrom,setForceFrom", "its keys");
  eq(SAMPLE_MODELS.models.on.map((m) => m.id).join(","), "claude-fable-5-2,claude-opus-5-5,claude-sonnet-5-5,claude-haiku-5-5", "the benchmark's models, dearest first");
  const cents = SAMPLE_MODELS.models.ran.concat(SAMPLE_MODELS.models.on).map((m) => m.cents);
  ok(cents.every((c) => Math.abs(c * 100 - Math.round(c * 100)) < 1e-6) && cents.some((c) => c !== Math.round(c)), "cents to the hundredth: " + cents.join(","));
  const helpers = SAMPLE_MODELS.agents.kinds.filter((k) => k.id !== "main").reduce((s, k) => s + k.tokens, 0);
  eq(SAMPLE_MODELS.models.ran.reduce((s, m) => s + m.tokens, 0) + SAMPLE_MODELS.models.unpriced, helpers, "priced or not, the helpers' and workflows' tokens");
  const b = boot();
  ok(hidden(b.$("fm-models")) && !shownText(b.doc).includes("another model"), "version 1 data without the block, as before: none of it");
});

const TWO_LINES = "\"CLAUDE_CODE_SUBAGENT_MODEL\": \"claude-haiku-5-5\",\n\"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\"";
const MODEL_LINE = "\"CLAUDE_CODE_SUBAGENT_MODEL\": \"claude-haiku-5-5\"";

test("the model part: how they ran, each model the benchmark measured, the lines for the cheapest, the small print", () => {
  const b = withData(SAMPLE_MODELS);
  eq(b.errors.length, 0, b.errors.join(" | "));
  const part = b.$("fm-models");
  ok(visible(part), "the part shows");
  // (how they ran: each model's share of the tokens, said to be of the tokens, beside the dollars)
  eq(modelRows(b), "As they ran 93% of tokens on Opus 5.5 · 7% on Sonnet 5.5 about $8.61 | On Fable 5.2 92% more about $16.49 | On Opus 5.5 3% more about $8.91 | On Sonnet 5.5 48% less about $4.45 | On Haiku 5.5 97% less about $0.26");
  const rows = byClass(part, "mrow");
  eq(rows.map((r) => r.localName).join(","), "div,button,button,button,button", "how they ran is no button");
  eq(rows.slice(1).map((r) => r.getAttribute("aria-pressed")).join(","), "false,false,false,true", "the cheapest picked");
  // (both settings: the second moves Explore, Plan and the helpers given a model of their own,
  // which the first alone leaves on theirs, and the estimate puts all of them on the model)
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (~/.claude/settings.json):");
  eq(b.$("fm-mset").textContent, TWO_LINES);
  eq(b.$("fm-mshell").textContent, "Or in a terminal, before you start Claude Code:");
  eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-haiku-5-5\nexport CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1");
  eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.");
  const text = shownText(part);
  for (const w of ["Your helpers on another model", "About what your helpers and workflows cost last month at API list prices, and what the same work would cost on another Claude model. Answers may differ.",
    "It rests on one benchmark: with Fewer, the same 9 tasks on GitHub's Linux machine took about the same tokens on Opus 5.5, Sonnet 5.5, Haiku 5.5 and Fable 5.2 (176K to 177K).",
    "Your chats themselves are not in it", "Forks of your chats and fewer workflow's own sessions stay on the chat's model too, so every row has them as they ran.",
    "On a Claude plan you pay no dollars per token, and a smaller model also uses less of your plan's limits.",
    "Left out: 200K tokens whose model has no list price here or is not recorded."]) ok(text.includes(w), "the part says " + w + " in: " + text);
  // (bars by cost, the dearest whole; a cheaper one teal, a dearer one red)
  const bars = byClass(part, "mrow-b");
  eq(bars.map((x) => x.style.width).join(","), (86083 / 164895 * 100).toFixed(2) + "%,100.00%," + (89095 / 164895 * 100).toFixed(2) + "%," + (44548 / 164895 * 100).toFixed(2) + "%," + (2587 / 164895 * 100).toFixed(2) + "%");
  ok(bars[3].hasClass("less") && bars[1].hasClass("more") && !bars[0].hasClass("less") && !bars[0].hasClass("more"), "tones");
  // (no switch, and nothing in the map's tokens or savings changes)
  eq(all(part, (n) => n.nodeType === 1 && n.getAttribute("role") === "switch").length, 0, "no switch in it");
  eq(shownText(b.$("fm-totals")), shownText(boot().$("fm-totals")), "the totals as without it");
  eq(b.ui.youV.textContent, "153.6M");
  ok(b.doc.created.every((e) => ["span", "div", "button", "p", "h3"].indexOf(e.localName) >= 0), "plain elements only");
  for (const bad of ["undefined", "NaN", "Infinity", "null", "[object"]) ok(!shownText(b.doc).includes(bad), "no " + bad);
});

test("picking another model shows its lines; nothing else changes", () => {
  const b = withData(SAMPLE_MODELS);
  const sonnet = b.ui.mrows.find((r) => r.id === "claude-sonnet-5-5").btn;
  sonnet.click();
  eq(b.ui.mrows.map((r) => r.btn.getAttribute("aria-pressed")).join(","), "false,false,true,false");
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-sonnet-5-5"));
  eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-sonnet-5-5\nexport CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1");
  ok(b.$("fm-mtry").textContent.startsWith("To try Sonnet 5.5 for your helpers"), b.$("fm-mtry").textContent);
  ok(hidden(b.$("fm-banner-box")) && b.ui.youV.textContent === "153.6M", "no preview of the map");
  b.ui.mrows.find((r) => r.id === "claude-fable-5-2").btn.click();
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-fable-5-2"), "a dearer one has its lines too");
});

test("what is set already: the lines for the model it names, FORCE alone, or nothing to add", () => {
  const data = clone(SAMPLE_MODELS);
  // (CLAUDE_CODE_SUBAGENT_MODEL naming Haiku 5.5 without FORCE: FORCE's line alone, for it)
  data.models.setModel = "claude-haiku-5-5";
  let b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(b.$("fm-mtry").textContent, "CLAUDE_CODE_SUBAGENT_MODEL names Haiku 5.5 already, but Explore, Plan and the helpers given a model of their own keep theirs. To move them too, add this line to \"env\" in Claude Code's settings.json (~/.claude/settings.json):");
  eq(b.$("fm-mset").textContent, "\"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\"");
  eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1");
  eq(b.$("fm-mnote").textContent, "It needs Claude Code 2.1.257 or later. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (another model picked: both its lines, the first in place of the one set)
  b.ui.mrows.find((r) => r.id === "claude-sonnet-5-5").btn.click();
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-sonnet-5-5"));
  ok(b.$("fm-mnote").textContent.includes("The first takes the place of the model CLAUDE_CODE_SUBAGENT_MODEL names now."), b.$("fm-mnote").textContent);
  // (both set for Haiku 5.5: nothing to add, and why other models still show)
  data.models.setForce = true;
  b = withData(data);
  eq(b.$("fm-mtry").textContent, "CLAUDE_CODE_SUBAGENT_MODEL and CLAUDE_CODE_SUBAGENT_MODEL_FORCE put your helpers and workflows on Haiku 5.5 already: what ran on another model most likely ran before you set them.");
  ok(hidden(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "no lines to add");
  eq(b.$("fm-mnote").textContent, "Answers may differ. Pick another model above for its lines.");
  ok(!shownText(b.$("fm-models")).includes("export "), "no export shown");
  b.ui.mrows.find((r) => r.id === "claude-sonnet-5-5").btn.click();
  ok(visible(b.$("fm-mset")) && visible(b.$("fm-mexport")), "another model: its line shown again");
  // (FORCE on already: the model's line alone)
  eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-sonnet-5-5");
  eq(b.$("fm-mset").textContent, "\"CLAUDE_CODE_SUBAGENT_MODEL\": \"claude-sonnet-5-5\"");
  ok(b.$("fm-mnote").textContent.includes("The line takes the place of the model CLAUDE_CODE_SUBAGENT_MODEL names now."), b.$("fm-mnote").textContent);
  // (on Windows, PowerShell's form of FORCE alone)
  data.models.setForce = false;
  data.models.os = "windows";
  b = withData(data);
  eq(b.$("fm-mexport").textContent, "$env:CLAUDE_CODE_SUBAGENT_MODEL_FORCE = \"1\"");
  // (FORCE on already, no model named: the model's line alone, in both forms)
  const forceOn = clone(SAMPLE_MODELS);
  forceOn.models.setForce = true;
  b = withData(forceOn);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add this line to \"env\" in Claude Code's settings.json (~/.claude/settings.json):");
  eq(b.$("fm-mset").textContent, MODEL_LINE);
  eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-haiku-5-5");
  eq(b.$("fm-mnote").textContent, "CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: it moves Explore, Plan and the helpers given a model of their own too. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  ok(!/_FORCE": "1"|_FORCE=1/.test(shownText(b.$("fm-models"))), "no FORCE line");
  // (and another model named already: the line in its place; on Windows, PowerShell's form)
  forceOn.models.setModel = "claude-sonnet-5-5";
  forceOn.models.os = "windows";
  b = withData(forceOn);
  eq(b.$("fm-mset").textContent, MODEL_LINE);
  eq(b.$("fm-mexport").textContent, "$env:CLAUDE_CODE_SUBAGENT_MODEL = \"claude-haiku-5-5\"");
  ok(b.$("fm-mnote").textContent.includes("The line takes the place of the model CLAUDE_CODE_SUBAGENT_MODEL names now."), b.$("fm-mnote").textContent);
  // (a model the page does not know, "other", or anything else: as none set, the note aside; FORCE
  // on already: the model's line alone)
  for (const [set, force, note] of [["other", true, true], ["claude-opus-5", false, true], ["<b>x</b>", true, false], [7, true, false], [null, "true", false], ["constructor", true, false]]) {
    const d = clone(SAMPLE_MODELS);
    d.models.setModel = set;
    d.models.setForce = force;
    b = withData(d);
    eq(b.errors.length, 0, String(set));
    eq(b.$("fm-mset").textContent, force === true ? MODEL_LINE : TWO_LINES, String(set));
    eq(b.$("fm-mnote").textContent.includes("takes the place"), note, String(set));
    ok(!shownText(b.doc).includes("<b>"), "nothing of it shown");
  }
});

test("set in settings.json's \"env\": its form alone, as a shell's line would do nothing", () => {
  // (CLAUDE_CODE_SUBAGENT_MODEL naming Sonnet 5.5 there: both lines for Haiku 5.5, the first in the
  // place of the one there; no terminal's lines, which the value in settings.json would take the
  // place of)
  const data = clone(SAMPLE_MODELS);
  data.models.setModel = "claude-sonnet-5-5";
  data.models.setModelFrom = "settings";
  let b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (~/.claude/settings.json):");
  eq(b.$("fm-mset").textContent, TWO_LINES);
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "settings.json's lines alone");
  eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). The first takes the place of the one in \"env\" now. Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.");
  const text = shownText(b.$("fm-models"));
  for (const w of ["export ", "$env:", "in a terminal", "PowerShell"]) ok(!text.includes(w), "no " + w + " in: " + text);
  // (another model picked, or the one named already: settings.json's alone still)
  b.ui.mrows.find((r) => r.id === "claude-fable-5-2").btn.click();
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-fable-5-2"));
  ok(hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "another model picked");
  b.ui.mrows.find((r) => r.id === "claude-sonnet-5-5").btn.click();
  eq(b.$("fm-mset").textContent, "\"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\"");
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "FORCE's line alone, in settings.json");
  // ("env" has no FORCE: nothing for it to take the place of)
  eq(b.$("fm-mnote").textContent, "It needs Claude Code 2.1.257 or later. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (on Windows: no PowerShell's lines; FORCE on already too: the model's line alone, in the place
  // of the one there)
  data.models.os = "windows";
  b = withData(data);
  ok(hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")) && !shownText(b.$("fm-models")).includes("$env:"), "no PowerShell's lines");
  data.models.setForce = true;
  b = withData(data);
  eq(b.$("fm-mset").textContent, MODEL_LINE);
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "the model's line alone, in settings.json");
  eq(b.$("fm-mnote").textContent, "CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: it moves Explore, Plan and the helpers given a model of their own too. The line takes the place of the one in \"env\" now. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (set in a shell, data that does not say (fewer analyze's of before), or anything else: both
  // forms, as before, the first in the place of the model named)
  for (const from of ["shell", "", undefined, "Settings", "<b>settings</b>", 7, null, true]) {
    const d = clone(SAMPLE_MODELS);
    d.models.setModel = "claude-sonnet-5-5";
    if (from === undefined) delete d.models.setModelFrom;
    else d.models.setModelFrom = from;
    b = withData(d);
    eq(b.errors.length, 0, String(from));
    ok(visible(b.$("fm-mset")) && visible(b.$("fm-mshell")) && visible(b.$("fm-mexport")), "both forms: " + String(from));
    eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-haiku-5-5\nexport CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1", String(from));
    eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). The first takes the place of the model CLAUDE_CODE_SUBAGENT_MODEL names now. Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.", String(from));
    ok(!shownText(b.doc).includes("<b>"), "nothing of it shown");
  }
});

test("CLAUDE_CODE_SUBAGENT_MODEL_FORCE in settings.json's \"env\": its form alone, FORCE's line in the place of the one there", () => {
  // (FORCE there, not on ("no", say), whatever a shell exports: both lines, the second in the place
  // of the one there; no terminal's lines, which the value in settings.json would take the place of)
  const data = clone(SAMPLE_MODELS);
  data.models.setForceFrom = "settings";
  let b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (~/.claude/settings.json):");
  eq(b.$("fm-mset").textContent, TWO_LINES);
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "settings.json's lines alone");
  eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). The second takes the place of the one in \"env\" now. Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.");
  const text = shownText(b.$("fm-models"));
  for (const w of ["export ", "$env:", "in a terminal", "PowerShell", "_FORCE=1"]) ok(!text.includes(w), "no " + w + " in: " + text);
  // (another model picked: the same)
  b.ui.mrows.find((r) => r.id === "claude-fable-5-2").btn.click();
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-fable-5-2"));
  ok(hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "another model picked");
  ok(b.$("fm-mnote").textContent.includes(" The second takes the place of the one in \"env\" now. "), b.$("fm-mnote").textContent);
  // (on Windows: no PowerShell's lines)
  data.models.os = "windows";
  b = withData(data);
  ok(hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")) && !shownText(b.$("fm-models")).includes("$env:"), "no PowerShell's lines");
  // (the model picked named already, in a shell: FORCE's line alone, in settings.json, in the place
  // of the one there)
  data.models.os = "macos";
  data.models.setModel = "claude-haiku-5-5";
  data.models.setModelFrom = "shell";
  b = withData(data);
  eq(b.$("fm-mset").textContent, "\"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\"");
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "FORCE's line alone, in settings.json");
  eq(b.$("fm-mnote").textContent, "It needs Claude Code 2.1.257 or later. The line takes the place of the one in \"env\" now. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (another model picked: the first in the place of the model the shell names, the second of the
  // one in "env")
  b.ui.mrows.find((r) => r.id === "claude-sonnet-5-5").btn.click();
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-sonnet-5-5"));
  ok(hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "settings.json's lines alone");
  eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). The first takes the place of the model CLAUDE_CODE_SUBAGENT_MODEL names now. The second takes the place of the one in \"env\" now. Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.");
  // (FORCE on there: the model's line alone, in settings.json; nothing of FORCE's place)
  const on = clone(SAMPLE_MODELS);
  on.models.setForce = true;
  on.models.setForceFrom = "settings";
  b = withData(on);
  eq(b.$("fm-mset").textContent, MODEL_LINE);
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "the model's line alone, in settings.json");
  eq(b.$("fm-mnote").textContent, "CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: it moves Explore, Plan and the helpers given a model of their own too. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (set in a shell, data that does not say (fewer analyze's of before, or of the first data with
  // setModelFrom), or anything else: both forms, as before, and no line in the place of another)
  for (const from of ["shell", "", undefined, "Settings", "<b>settings</b>", 7, null, true]) {
    const d = clone(SAMPLE_MODELS);
    if (from === undefined) delete d.models.setForceFrom;
    else d.models.setForceFrom = from;
    b = withData(d);
    eq(b.errors.length, 0, String(from));
    ok(visible(b.$("fm-mset")) && visible(b.$("fm-mshell")) && visible(b.$("fm-mexport")), "both forms: " + String(from));
    eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-haiku-5-5\nexport CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1", String(from));
    ok(!b.$("fm-mnote").textContent.includes("takes the place"), String(from) + ": " + b.$("fm-mnote").textContent);
    ok(!shownText(b.doc).includes("<b>"), "nothing of it shown");
  }
  // (data of before: neither key)
  const before = clone(SAMPLE_MODELS);
  delete before.models.setModelFrom;
  delete before.models.setForceFrom;
  b = withData(before);
  ok(visible(b.$("fm-mset")) && visible(b.$("fm-mshell")) && visible(b.$("fm-mexport")), "data of before: both forms");
  eq(b.$("fm-mset").textContent, TWO_LINES);
});

test("CLAUDE_CODE_SUBAGENT_MODEL in settings.json's \"env\" naming none (\"inherit\", \"default\", \"\"): its line in the place of the one there", () => {
  // (no model named, but the variable there: the first line in its place, so it is not there twice)
  const data = clone(SAMPLE_MODELS);
  data.models.setModelFrom = "settings";
  let b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(b.$("fm-mset").textContent, TWO_LINES);
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "settings.json's lines alone");
  eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). The first takes the place of the one in \"env\" now. Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.");
  // (another model picked: the same)
  b.ui.mrows.find((r) => r.id === "claude-opus-5-5").btn.click();
  eq(b.$("fm-mset").textContent, TWO_LINES.replace("claude-haiku-5-5", "claude-opus-5-5"));
  ok(b.$("fm-mnote").textContent.includes(" The first takes the place of the one in \"env\" now. "), b.$("fm-mnote").textContent);
  // (FORCE on already: the model's line alone, in its place)
  data.models.setForce = true;
  b = withData(data);
  eq(b.$("fm-mset").textContent, MODEL_LINE);
  eq(b.$("fm-mnote").textContent, "CLAUDE_CODE_SUBAGENT_MODEL_FORCE is on already: it moves Explore, Plan and the helpers given a model of their own too. The line takes the place of the one in \"env\" now. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (FORCE there too, not on: both lines, each in the place of the one there; on Windows the same)
  data.models.setForce = false;
  data.models.setForceFrom = "settings";
  data.models.os = "windows";
  b = withData(data);
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (%USERPROFILE%\\.claude\\settings.json):");
  eq(b.$("fm-mset").textContent, TWO_LINES);
  ok(visible(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "settings.json's lines alone");
  eq(b.$("fm-mnote").textContent, "The second line moves Explore, Plan and the helpers given a model of their own too (Claude Code 2.1.257 or later). Each takes the place of the one in \"env\" now. Your choice: Fewer never sets them, and answers may differ. Pick another model above for its lines.");
  // (a model named there and picked, FORCE there not on: FORCE's line alone, in its place)
  data.models.setModel = "claude-haiku-5-5";
  b = withData(data);
  eq(b.$("fm-mset").textContent, "\"CLAUDE_CODE_SUBAGENT_MODEL_FORCE\": \"1\"");
  eq(b.$("fm-mnote").textContent, "It needs Claude Code 2.1.257 or later. The line takes the place of the one in \"env\" now. Your choice: Fewer never sets it, and answers may differ. Pick another model above for its lines.");
  // (and both on it there: nothing to add)
  data.models.setForce = true;
  b = withData(data);
  ok(hidden(b.$("fm-mset")) && hidden(b.$("fm-mshell")) && hidden(b.$("fm-mexport")), "no lines to add");
  eq(b.$("fm-mnote").textContent, "Answers may differ. Pick another model above for its lines.");
});

test("much dearer: so many times as much", () => {
  // (a mix mostly on Haiku 5.5: Fable 5.2 37.9 times as much, Opus 5.5 19 times, Sonnet 5.5 9.5)
  const data = clone(SAMPLE_MODELS);
  data.models.ran = [{ id: "claude-haiku-5-5", tokens: 7000000, cents: 30 }, { id: "claude-sonnet-5-5", tokens: 400000, cents: 13.5 }];
  data.models.on = [{ id: "claude-fable-5-2", cents: 1648.95 }, { id: "claude-opus-5-5", cents: 826.5 }, { id: "claude-sonnet-5-5", cents: 413.25 }, { id: "claude-haiku-5-5", cents: 24.13 }];
  const b = withData(data);
  eq(modelRows(b), "As they ran 95% of tokens on Haiku 5.5 · 5% on Sonnet 5.5 about $0.44 | On Fable 5.2 38 times as much about $16.49 | On Opus 5.5 19 times as much about $8.27 | On Sonnet 5.5 9.5 times as much about $4.13 | On Haiku 5.5 45% less about $0.24");
  // (twice as much, and below it: 99.3% more)
  data.models.on[2].cents = 86.7;
  data.models.on[1].cents = 87;
  eq(modelRows(withData(data)).split(" | ").slice(2, 4).join(" | "), "On Opus 5.5 2 times as much about $0.87 | On Sonnet 5.5 99% more about $0.87");
});

test("the lead names the days shown", () => {
  for (const [days, words] of [[30, "cost last month at"], [7, "cost last week at"], [1, "cost in the last day at"], [90, "cost in the last 90 days at"]]) {
    const data = clone(SAMPLE_MODELS);
    data.days = days;
    const lead = withData(data).$("fm-models-lead").textContent;
    ok(lead.includes("About what your helpers and workflows " + words + " API list prices"), lead);
  }
});

test("forks and fewer workflow's own sessions: their tokens said", () => {
  const data = clone(SAMPLE_MODELS);
  data.models.stays = 1250000;
  const foot = withData(data).$("fm-mfoot").textContent;
  ok(foot.includes("Forks of your chats and fewer workflow's own sessions stay on the chat's model too, so every row has them as they ran (1.3M tokens)."), foot);
  data.models.stays = "<b>9</b>";
  ok(withData(data).$("fm-mfoot").textContent.includes("as they ran. On a Claude plan"), "no number when it is none");
});

test("all on one model: its own row is how they ran; nothing left out, not said", () => {
  const data = clone(SAMPLE_MODELS);
  data.models.ran = [{ id: "claude-opus-5-5", tokens: 7600000, cents: 891 }];
  data.models.unpriced = 0;
  const b = withData(data);
  eq(modelRows(b), "As they ran Opus 5.5 about $8.91 | On Fable 5.2 85% more about $16.49 | On Sonnet 5.5 50% less about $4.45 | On Haiku 5.5 97% less about $0.26");
  ok(!shownText(b.$("fm-models")).includes("Left out"), "no left-out line");
});

test("a few cents: how much less or more from hundredths of a cent, as it is", () => {
  // (Opus 5.5 at $0.1108; the same tokens at $0.2016 on Fable 5.2, half on Sonnet 5.5, and on
  // Haiku 5.5 at its dearer price past 100K tokens of prompt: in whole cents, 45% and 82% less)
  const data = clone(SAMPLE_MODELS);
  data.models.ran = [{ id: "claude-opus-5-5", tokens: 106200, cents: 11.08 }];
  data.models.on = [{ id: "claude-fable-5-2", cents: 20.16 }, { id: "claude-opus-5-5", cents: 11.08 }, { id: "claude-sonnet-5-5", cents: 5.54 }, { id: "claude-haiku-5-5", cents: 1.64 }];
  data.models.unpriced = 0;
  const b = withData(data);
  eq(modelRows(b), "As they ran Opus 5.5 about $0.11 | On Fable 5.2 82% more about $0.20 | On Sonnet 5.5 50% less about $0.06 | On Haiku 5.5 85% less about $0.02");
  // (under 10 cents as they ran: none of it, as fewer analyze writes none)
  eq(b.api.MODEL_FLOOR, 10, "the floor, in cents");
  data.models.ran[0].cents = 9.99;
  ok(hidden(withData(data).$("fm-models")), "under the floor: hidden");
  data.models.ran[0].cents = 10;
  ok(visible(withData(data).$("fm-models")), "at the floor: shown");
});

test("where the lines go: Windows has PowerShell's form, a folder CLAUDE_CONFIG_DIR names is said so", () => {
  const data = clone(SAMPLE_MODELS);
  data.models.os = "windows";
  let b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (%USERPROFILE%\\.claude\\settings.json):");
  eq(b.$("fm-mset").textContent, TWO_LINES, "settings.json's lines, the same everywhere");
  eq(b.$("fm-mshell").textContent, "Or in PowerShell, before you start Claude Code:");
  eq(b.$("fm-mexport").textContent, "$env:CLAUDE_CODE_SUBAGENT_MODEL = \"claude-haiku-5-5\"\n$env:CLAUDE_CODE_SUBAGENT_MODEL_FORCE = \"1\"");
  b.ui.mrows.find((r) => r.id === "claude-sonnet-5-5").btn.click();
  eq(b.$("fm-mexport").textContent, "$env:CLAUDE_CODE_SUBAGENT_MODEL = \"claude-sonnet-5-5\"\n$env:CLAUDE_CODE_SUBAGENT_MODEL_FORCE = \"1\"", "another model picked");
  ok(!shownText(b.$("fm-models")).includes("export "), "no export on Windows");
  data.models.claudeDir = "set";
  b = withData(data);
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (in the folder CLAUDE_CONFIG_DIR names):");
  data.models.os = "linux";
  b = withData(data);
  eq(b.$("fm-mtry").textContent, "To try Haiku 5.5 for your helpers and workflows, add these two lines to \"env\" in Claude Code's settings.json (in the folder CLAUDE_CONFIG_DIR names):");
  eq(b.$("fm-mexport").textContent, "export CLAUDE_CODE_SUBAGENT_MODEL=claude-haiku-5-5\nexport CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1");
  // (anything else than these ids: the usual folder, and a terminal's form)
  for (const [os, dir] of [[7, "<b>set</b>"], ["<img src=x onerror=alert(1)>", null], [undefined, undefined]]) {
    data.models.os = os;
    data.models.claudeDir = dir;
    b = withData(data);
    eq(b.errors.length, 0, b.errors.join(" | "));
    ok(b.$("fm-mtry").textContent.endsWith("(~/.claude/settings.json):") && b.$("fm-mexport").textContent.startsWith("export "), String(os) + " " + String(dir));
    ok(!shownText(b.doc).includes("onerror"), "nothing of it shown");
  }
});

test("none of it when no model would cost less, or the block is broken", () => {
  const cases = [
    ["all on the cheapest", (m) => { m.ran = [{ id: "claude-haiku-5-5", tokens: 7400000, cents: 25.87 }]; }],
    ["less than 10 cents as they ran", (m) => { m.ran = [{ id: "claude-opus-5-5", tokens: 5310, cents: 0.55 }]; m.on = [{ id: "claude-fable-5-2", cents: 1 }, { id: "claude-opus-5-5", cents: 0.55 }, { id: "claude-sonnet-5-5", cents: 0.28 }, { id: "claude-haiku-5-5", cents: 0.02 }]; }],
    ["a dearer one only", (m) => { m.on = m.on.filter((x) => x.id === "claude-fable-5-2"); }],
    ["no model it ran on", (m) => { m.ran = []; }],
    ["only models the page does not know", (m) => { m.ran = [{ id: "claude-opus-4-7", tokens: 5, cents: 900 }]; }],
    ["no benchmark models", (m) => { m.on = [{ id: "gpt", cents: 1 }]; }],
    ["not an object", (m, d) => { d.models = "<b>x</b>"; }],
    ["no lists", (m, d) => { d.models = { ran: {}, on: 3 }; }],
  ];
  for (const [what, change] of cases) {
    const data = clone(SAMPLE_MODELS);
    change(data.models, data);
    const b = withData(data);
    eq(b.errors.length, 0, what);
    ok(hidden(b.$("fm-models")), what + ": hidden");
    ok(!shownText(b.doc).includes("another model"), what + ": no words of it");
    ok(visible(b.$("fm-app")), what + ": the map still shows");
  }
});

test("model ids the page does not know, and values that are no number, never reach the page", () => {
  const data = clone(SAMPLE_MODELS);
  data.models.ran.push({ id: "<img src=x onerror=alert(1)>", tokens: 5, cents: 5 }, { id: "claude-opus-4-7", tokens: 9, cents: 9 }, { id: "constructor", tokens: 1, cents: 1 }, { id: "claude-opus-5-5", tokens: 1, cents: 99999 });
  data.models.on.push({ id: "gpt", cents: 1 }, { id: "__proto__", cents: 1 }, { id: "claude-haiku-5-5", cents: 1 });
  data.models.on[3].cents = "<b>26</b>";
  data.models.unpriced = -5;
  const b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  // (the first of each id counts; a string is 0: less than a cent)
  eq(modelRows(b), "As they ran 93% of tokens on Opus 5.5 · 7% on Sonnet 5.5 about $8.61 | On Fable 5.2 92% more about $16.49 | On Opus 5.5 3% more about $8.91 | On Sonnet 5.5 48% less about $4.45 | On Haiku 5.5 100% less under $0.01");
  const text = shownText(b.doc);
  for (const w of ["<", "onerror", "claude-opus-4-7", "gpt", "constructor", "__proto__", "Left out"]) ok(!text.includes(w), "does not show " + w);
  const made = b.doc.created.map((e) => e.localName);
  for (const tag of ["img", "b", "script"]) ok(made.indexOf(tag) < 0, "no " + tag + " element made");
});

test("dollars as the summary says them", () => {
  const { fmtUsd } = boot().api;
  // (cents to the hundredth, as the data gives them; fewer analyze's own cases, from hundredths of
  // a cent)
  const cases = [[0, "under $0.01"], [0.49, "under $0.01"], [0.5, "$0.01"], [1, "$0.01"], [87, "$0.87"], [87.49, "$0.87"], [2617, "$26.17"], [9999.49, "$99.99"], [9999.5, "$100"],
    [10000, "$100"], [10049.5, "$100"], [10050, "$101"], [41249.49, "$412"], [41250, "$413"], [123456, "$1,235"], [-5, "under $0.01"], [NaN, "under $0.01"], ["12", "under $0.01"]];
  for (const [c, want] of cases) eq(fmtUsd(c), want, "fmtUsd(" + c + ")");
});

test("the model part in light and dark: the page's own colours", () => {
  ok(/\.models\{background:var\(--card\);border:1px solid var\(--line\)/.test(HTML), "a card like the totals");
  // (a long name, CLAUDE_CODE_SUBAGENT_MODEL_FORCE, wraps on a narrow screen rather than run past it)
  for (const cls of ["models-head p", "mtry p", "mfoot", "mcode"]) ok(new RegExp("\\." + cls + "\\{[^}]*overflow-wrap:anywhere").test(HTML), cls + " wraps");
  const dark = /@media \(prefers-color-scheme: dark\)\{:root\{([^}]*)\}\}/.exec(HTML);
  for (const v of ["--more", "--pick", "--code"]) ok(new RegExp(v + ":").test(/:root\{([^}]*)\}/.exec(HTML)[1]) && dark && new RegExp(v + ":").test(dark[1]), v + " in light and dark");
});

// ---- Where the tokens go (observe) ----

test("where your tokens go: the largest facts, the days, the bands, the curves, the chats, the agents", () => {
  const b = boot();
  eq(b.errors.length, 0, b.errors.join(" | "));
  const part = b.$("fm-observe");
  ok(visible(part), "the part shows");
  const facts = byClass(part, "obs-fact").map((e) => e.textContent);
  eq(facts[0], "Your chats' own replies re-read 345K tokens each, the largest 728K; an agent's reply 253K; made small 3 times (Claude Code 2, you 1)");
  eq(facts[1], "77% of your tokens are in replies that re-read over 200K");
  eq(facts[2], "4 chats hold 72% of your tokens");
  eq(facts[3], "Who used them: your chats 13%, helpers 2%, workflow agents 85%");
  ok(/^39% of your chats' replies answer a notice, not a message you typed; 60% of their tokens were read while work ran/.test(facts[4]), facts[4]);
  eq(facts.length, 5);
  // (each day a column, stacked by who; a day with nothing has no part)
  const days = byClass(b.$("fm-obs-days"), "obs-day");
  eq(days.length, 8, "8 days");
  eq(days.map((d) => byClass(d, "obs-seg").length).join(","), "3,3,0,0,3,3,3,3");
  ok(days[0].getAttribute("title").startsWith("Nov 24: "), days[0].getAttribute("title"));
  eq(byClass(b.$("fm-obs-legend"), "obs-key").length, 3, "a key for each who");
  eq(byClass(b.$("fm-obs-axis"), "obs-axis").length + b.$("fm-obs-axis").childNodes.length, 3, "three dates on the axis");
  // (the bands: their share of the tokens as a bar, and in words)
  const bands = byClass(b.$("fm-obs-bands"), "obs-band");
  eq(bands.length, 4);
  ok(bands[0].textContent.startsWith("Under 60K") && bands[3].textContent.includes("Over 500K"), "the bands in order");
  eq(byClass(bands[2], "obs-bb")[0].style.width, (82139652 / 153600000 * 100).toFixed(2) + "%");
  // (the curves: a column for each point, a mark where the chat was made small, by whom)
  const sparks = byClass(b.$("fm-obs-curves"), "obs-spark");
  eq(sparks.map((s) => byClass(s, "obs-pt").length).join(","), "24,20,16");
  eq(sparks.map((s) => byClass(s, "obs-mk").map((m) => m.hasClass("mcode") ? "code" : m.hasClass("mperson") ? "person" : "fewer").join("+")).join(","), "code+person,code,");
  const first = sparks[0].childNodes.map((c) => c.hasClass("obs-mk") ? "|" : "-").join("");
  eq(first.indexOf("|"), 8, "a mark before the 9th reply");
  ok(sparks[0].getAttribute("aria-label").includes("proj-a · Nov 10 · 3f9a1c"), "named by folder, day and id");
  // (the largest chats: a row each, the columns named; no column for what Fewer saved without data of it)
  const table = b.$("fm-obs-table");
  const rows = byClass(table, "obs-tr");
  eq(rows.length, 5, "the heading and 4 chats");
  eq(byClass(rows[0], "obs-c").length, 9);
  const cells = byClass(rows[1], "obs-c").map((c) => c.textContent);
  eq(cells.join("|"), "proj-a · Nov 10 · 3f9a1c|24|13.1M|60.0M|554K|728K|1 by Claude Code, 1 by you|42%|60%");
  eq(byClass(rows[3], "obs-c")[6].textContent, "never");
  ok(byClass(rows[1], "obs-c")[6].getAttribute("data-label") === "Made small", "each cell names its column, for a narrow screen");
  ok(shownText(part).includes("not in this data"), "it says what Fewer saved per chat is not in the data");
  const agents = byClass(b.$("fm-obs-agents"), "obs-tr");
  eq(agents.length, 5);
  eq(byClass(agents[2], "obs-c").map((c) => c.textContent).join("|"), "Workflow agents|20|492|130.6M|253K");
  for (const bad of ["undefined", "NaN", "Infinity", "null", "[object"]) ok(!shownText(part).includes(bad), "no " + bad);
});

test("where your tokens go: what Fewer saved, beside what was used, when the data has it", () => {
  const data = clone(SAMPLE);
  data.observe.top[0].saved = 5000000;
  data.observe.top[1].saved = 0;
  data.observe.days[0].saved = 1200000;
  const b = withData(data);
  eq(b.errors.length, 0, b.errors.join(" | "));
  const rows = byClass(b.$("fm-obs-table"), "obs-tr");
  eq(byClass(rows[0], "obs-c").map((c) => c.textContent).pop(), "Fewer saved");
  eq(byClass(rows[1], "obs-c").pop().textContent, "5.0M");
  eq(byClass(rows[2], "obs-c").pop().textContent, "0");
  eq(byClass(rows[3], "obs-c").pop().textContent, "");
  ok(byClass(b.$("fm-obs-days"), "obs-day")[0].getAttribute("title").endsWith("; Fewer saved 1.2M"), "the day says what was saved");
  ok(!shownText(b.$("fm-observe")).includes("not in this data"));
});

test("where your tokens go: data of before shows no part, and what has nothing to say shows nothing", () => {
  const old = clone(SAMPLE);
  delete old.observe;
  let b = withData(old);
  eq(b.errors.length, 0, b.errors.join(" | "));
  ok(hidden(b.$("fm-observe")), "no observe: no part");
  ok(visible(b.$("fm-app")), "the map as it was");
  for (const bad of [null, [], "x", { days: [], top: [] }, { days: [], top: [], who: [{ id: "chat", tokens: 0 }] }]) {
    const d = clone(SAMPLE);
    d.observe = bad;
    b = withData(d);
    eq(b.errors.length, 0, b.errors.join(" | "));
    ok(hidden(b.$("fm-observe")), JSON.stringify(bad) + ": no part");
  }
  // (no curves, no agents, no days with tokens: those parts are not shown, the rest is)
  const d = clone(SAMPLE);
  d.observe.curves = [];
  d.observe.agents = [];
  d.observe.days.forEach((x) => { x.chat = x.helper = x.workflow = [0, 0, 0, 0]; });
  b = withData(d);
  eq(b.errors.length, 0, b.errors.join(" | "));
  ok(visible(b.$("fm-observe")) && hidden(b.$("fm-obs-curvebox")) && hidden(b.$("fm-obs-agentsbox")) && hidden(b.$("fm-obs-daysbox")), "only the parts with something to say");
  ok(visible(b.$("fm-obs-bands")) && visible(b.$("fm-obs-table")), "the rest stays");
});

test("where your tokens go: a chat's name, ids and numbers are checked; nothing from the data becomes markup", () => {
  const d = clone(SAMPLE);
  const o = d.observe;
  o.top[0].name = "<img src=x onerror=alert(1)>";
  o.top[0].id = "<b>zzzzzzzzzzzzzz</b>";
  o.top[0].first = "</script>";
  o.top[1].replies = "<b>20</b>";
  o.top[1].small = { code: "<i>1</i>", person: -3, fewer: 2 };
  o.curves[0].points.push(["<b>", 5], [25, "x"], [26, -1], [27, NaN], "p");
  o.curves[0].marks.push([5, "<b>"], ["a", "code"], [0, "code"]);
  o.agents.push({ id: "<svg onload=alert(2)>", tokens: 5 });
  o.days.push({ d: "<b>2026-12-02</b>", chat: [1, 1, 1, 1] });
  for (let i = 0; i < 15; i++) o.top.push(clone(o.top[3]));
  const b = withData(d);
  eq(b.errors.length, 0, b.errors.join(" | "));
  const made = b.doc.created.map((e) => e.localName);
  for (const tag of ["script", "img", "b", "i", "svg", "iframe", "object", "link", "style", "table"]) ok(made.indexOf(tag) < 0, "no " + tag + " element made");
  const text = shownText(b.$("fm-observe"));
  // (a name is cut to letters, digits and . _ + ~ - and spaces: no tag, no quote, no parenthesis)
  for (const w of ["<", ">", "alert(", "=", "\"", "zzzz"]) ok(!text.includes(w), "page text has no " + w);
  eq(byClass(b.$("fm-obs-table"), "obs-tr").length, 11, "the ten largest chats and the heading");
  const rows = byClass(b.$("fm-obs-table"), "obs-tr");
  ok(byClass(rows[1], "obs-c")[0].textContent.startsWith("img srcx onerroralert1"), byClass(rows[1], "obs-c")[0].textContent);
  eq(byClass(b.$("fm-obs-curves"), "obs-spark")[0].childNodes.length, 24 + 2, "the bad points and marks are dropped");
  eq(byClass(rows[2], "obs-c")[6].textContent, "2 by Fewer", "a bad number is 0");
  eq(byClass(b.$("fm-obs-days"), "obs-day").length, 8, "a bad date is dropped");
  // (a curve's points are cut to 200)
  const many = clone(SAMPLE);
  many.observe.curves[2].points = Array.from({ length: 500 }, (_, i) => [i + 1, 1000 + i]);
  many.observe.curves[2].replies = 500;
  const m = withData(many);
  eq(byClass(byClass(m.$("fm-obs-curves"), "obs-spark")[2], "obs-pt").length, 200);
});

test("where your tokens go: light and dark colors, and a narrow screen's cards, are in the page's style", () => {
  const roots = HTML.match(/:root\{[^}]*\}/g);
  eq(roots.length, 2, "a light and a dark set");
  for (const r of roots) for (const v of ["--o0", "--o1", "--o2", "--o3"]) ok(r.includes(v + ":"), v + " in " + r.slice(0, 30));
  ok(!HTML.match(/\.obs[^{]*\{[^}]*#[0-9A-Fa-f]{3,6}/), "the part's colors are the page's own variables");
  ok(/@media \(max-width:640px\)\{[^@]*\.obs-tr\.head\{display:none!important\}[^@]*\.obs-c::before\{content:attr\(data-label\)/.test(HTML), "at a phone's width a row is a card");
  ok(/\.obs-spark\{[^}]*overflow:hidden/.test(HTML) && /\.obs-scroll\{overflow-x:auto/.test(HTML), "nothing makes the page wider than the screen");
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
