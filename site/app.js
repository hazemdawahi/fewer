// The page's wiring, with no library and no request: the cartoon story in the scene at the top, the
// count-up, the slider toy (its arithmetic is calc.js's) and the Copy button. Every number it shows comes
// from the page's own data (site/data.json, embedded in index.html as #data): none is typed here.
// The story plays while the scene is on the screen and the tab is shown: twice, a long rest between, then
// it rests on blinks and breathing (a click on the scene plays it again). With prefers-reduced-motion:
// reduce nothing moves: the picture as drawn, the final numbers. ?t=SECONDS freezes it at that moment.
(function () {
  "use strict";
  var html = document.documentElement;
  function media(q) { return window.matchMedia ? window.matchMedia(q) : { matches: false }; }
  var calm = media("(prefers-reduced-motion: reduce)"), dark = media("(prefers-color-scheme: dark)");
  var at = /[?&]t=([0-9.]+)/.exec(location.search);
  var frozen = at ? parseFloat(at[1]) : null;
  // (before the page is drawn: "js" shows the toy, whose numbers are the script's; the papers and the question
  // mark wait for the story to bring them in)
  html.classList.add("js");
  if (!calm.matches) { html.classList.add("story"); }

  // The story, in its own seconds, played PACE times as fast (the elephant is at work before 4 s on the clock):
  // the papers pile on (0.4), the goldfish goes dizzy (3.5), SHLOOP (5.4), ACHOO (7.75), the page handed over
  // to Claude Code, where it stays (8.3), a happy hop (9.2), at rest (11). REST is in seconds of the clock.
  var LONG = 11, REST = 14, PACE = 1.5;
  var ORDER = [9, 8, 10, 5, 11, 7, 6, 1, 2, 3, 4, 13, 14, 12];     // the order the papers land
  var TRUNK = [748, 250];                                         // where the trunk draws them in
  var ELE = [[4.8, 0, 0, 1, 1], [5.0, 10, 3, 1, 1], [5.4, -45, -6, 1.03, 0.97], [7.0, -45, -6, 1.03, 0.97], [7.6, 12, 7, 0.95, 1.08],
    [7.75, -25, -8, 1.1, 0.9], [8.0, 6, 3, 0.98, 1.03], [8.25, -2, -1, 1.01, 0.99], [8.6, 0, 0, 1, 1]];   // dx, turn, squash
  var HOP = [[9.2, 0, 1, 1], [9.35, 0, 1.06, 0.9], [9.6, -22, 0.95, 1.08], [9.8, 0, 1.08, 0.9], [10.0, 0, 0.98, 1.03], [10.25, 0, 1, 1]];
  var FISH = [[9.0, 0], [9.2, -10], [9.45, 0], [9.65, -6], [9.85, 0]];
  var HAND = [[8.3, 0, 0, 0, 1], [8.75, -110, -45, -16, 0.92], [9.15, -195, 70, 6, 0.8]];   // dx, dy, turn, size: to Claude Code's side

  function $(id) { return document.getElementById(id); }
  function cl(x) { return x < 0 ? 0 : x > 1 ? 1 : x; }
  function seg(t, a, b) { return cl((t - a) / (b - a)); }
  function inOut(p) { return p < 0.5 ? 4 * p * p * p : 1 - Math.pow(2 - 2 * p, 3) / 2; }
  function out3(p) { return 1 - Math.pow(1 - p, 3); }
  function back(p) { return p <= 0 ? 0 : p >= 1 ? 1 : 1 + 2.70158 * Math.pow(p - 1, 3) + 1.70158 * Math.pow(p - 1, 2); }
  function wave(t, period) { return Math.sin(2 * Math.PI * t / period); }
  function blink(t, period, off) { var x = (t + off) % period; return x < 0.18 ? 1 - 0.9 * Math.sin(Math.PI * x / 0.18) : 1; }
  function keys(t, list) {
    if (t <= list[0][0]) { return list[0].slice(1); }
    for (var i = 1; i < list.length; i++) {
      if (t < list[i][0]) {
        var a = list[i - 1], b = list[i], k = inOut((t - a[0]) / (b[0] - a[0]));
        return a.slice(1).map(function (v, j) { return v + (b[j + 1] - v) * k; });
      }
    }
    return list[list.length - 1].slice(1);
  }
  function r2(x) { return Math.round(x * 100) / 100; }
  function tr(x, y) { return "translate(" + r2(x) + " " + r2(y) + ")"; }
  function sc(a, b) { return "scale(" + r2(a) + " " + r2(b == null ? a : b) + ")"; }
  function ro(a) { return "rotate(" + r2(a) + ")"; }
  function about(x, y, what) { return tr(x, y) + " " + what + " " + tr(-x, -y); }

  // One picture's moving parts, by the ids its file gives them (with the page's prefix, l- or d-).
  function parts(svg, p) {
    var all = [];
    function part(id) {
      var e = svg.querySelector('[id="' + p + id + '"]');
      if (!e) { return null; }
      var base = e.getAttribute("transform") || "", b = null;
      try { b = e.getBBox(); } catch (x) { b = null; }
      var m = /translate\(([-\d.]+)[ ,]+([-\d.]+)\)/.exec(base);
      var pt = { e: e, base: base, op: parseFloat(e.getAttribute("opacity") || "1"), x: m ? +m[1] : 0, y: m ? +m[2] : 0,
        cx: b ? b.x + b.width / 2 : 0, cy: b ? b.y + b.height / 2 : 0, bottom: b ? b.y + b.height : 0 };
      all.push(pt);
      return pt;
    }
    var S = { all: all, papers: [], terminal: [part("terminal"), part("edge")], elephant: [part("elephant"), part("elephant-edge")],
      fish: part("fish"), question: part("question"), page: part("page"), glow: part("glow"), cheeks: part("cheeks"),
      sparks: [part("sparkle-1"), part("sparkle-2"), part("sparkle-3")], bubbles: [part("bubble-1"), part("bubble-2"), part("bubble-3")],
      eyes: [part("term-eye-left"), part("term-eye-right")], eleEyes: [part("eye-left"), part("eye-right")] };
    for (var i = 1; i <= ORDER.length; i++) { S.papers.push(part("paper-" + i)); }
    return S;
  }
  function put(pt, pre, post, op) {
    if (!pt) { return; }
    pt.e.setAttribute("transform", (pre ? pre + " " : "") + pt.base + (post ? " " + post : ""));
    pt.e.style.opacity = op == null ? "" : String(r2(op * pt.op));
  }
  function asDrawn(S) {
    S.all.forEach(function (pt) {
      if (pt.base) { pt.e.setAttribute("transform", pt.base); } else { pt.e.removeAttribute("transform"); }
      pt.e.style.opacity = "";
    });
  }

  function story(S, s, c, again) {
    var ele = keys(s, ELE), load = 0;
    // the papers land one by one, squash, and later go up the trunk, the top ones first
    ORDER.forEach(function (n, k) {
      var pt = S.papers[n - 1];
      if (!pt) { return; }
      var f0 = 0.4 + 0.2 * k, land = f0 + 0.55, v0 = 5.4 + 0.1 * (ORDER.length - 1 - k);
      var from = pt.x < 300 ? [-440, -30] : [0, -(pt.y + 110)];
      if (s < f0) { put(pt, tr(from[0], from[1]), "", 0); return; }
      if (s < land) { var g = 1 - Math.pow(seg(s, f0, land), 2); put(pt, tr(from[0] * g, from[1] * g), "", cl((s - f0) / 0.15)); return; }
      if (s < v0) {
        var q = seg(s, land, land + 0.35), a = 0.16 * (1 - q) * Math.cos(q * Math.PI * 2.5);
        load += seg(s, land, land + 0.2);
        put(pt, "", sc(1 + a, 1 - a), 1);
        return;
      }
      var v = Math.pow(seg(s, v0, v0 + 0.45), 3);
      load += 1 - v;
      put(pt, tr((TRUNK[0] + ele[0] - pt.x) * v, (TRUNK[1] - pt.y) * v), ro(220 * v) + " " + sc(1 - 0.85 * v), 1 - seg(v, 0.75, 1));
    });
    load /= ORDER.length;
    // Claude Code: sinks under the pile, wobbles when dizzy, hops when it has its page; breathes
    var t0 = S.terminal[0], hop = keys(s, HOP), wob = 3.5 * wave(s, 0.45) * seg(s, 3.6, 3.8) * (1 - seg(s, 4.9, 5.3)), br = 1 + 0.01 * wave(c, 2.9);
    S.terminal.forEach(function (pt) {
      if (pt && t0) { put(pt, tr(0, hop[0]), about(t0.cx, t0.bottom, ro(wob) + " " + sc((1 + 0.05 * load) * hop[1], (1 - 0.07 * load) * hop[2] * br)), null); }
    });
    var e1 = blink(c, 4.1, 0);
    S.eyes.forEach(function (pt) { if (pt) { put(pt, "", about(pt.cx, pt.cy, sc(1, e1)), null); } });
    // the goldfish, its brain: spins when dizzy, jumps for joy; bobs
    if (S.fish) { put(S.fish, tr(0, keys(s, FISH)[0] + 2 * wave(c, 2.6)), about(S.fish.cx, S.fish.cy, ro(720 * inOut(seg(s, 3.6, 4.7)))), null); }
    S.bubbles.forEach(function (pt, i) {
      if (!pt) { return; }
      var u = seg(s, 9 + 0.25 * i, 9.9 + 0.25 * i), k = u >= 1 ? back(seg(s, 10.6 + 0.1 * i, 10.9 + 0.1 * i)) : 1;
      put(pt, tr(0, -22 * (u < 1 ? u : 0)), about(pt.cx, pt.cy, sc(k)), u > 0 && u < 1 ? 1 - u : 1);
    });
    var qin = back(seg(s, 3.5, 3.9)), qout = seg(s, 6.4, 6.9);
    if (S.question) { put(S.question, "", about(S.question.cx, S.question.cy, ro(10 * wave(s, 0.7)) + " " + sc(qin * (1 - 0.6 * qout))), s < 3.5 ? 0 : cl((s - 3.5) / 0.1) * (1 - qout)); }
    // the elephant: leans in to vacuum (with a shake), rears back, sneezes, settles; breathes, blinks
    var e0 = S.elephant[0], vib = 1.2 * wave(s, 0.16) * seg(s, 5.4, 5.6) * (1 - seg(s, 6.8, 7.0)), eb = wave(c, 3.4);
    S.elephant.forEach(function (pt) {
      if (pt && e0) { put(pt, tr(ele[0], 0), about(e0.cx, e0.bottom, ro(ele[1] + vib) + " " + sc(ele[2] * (1 - 0.006 * eb), ele[3] * (1 + 0.012 * eb))), null); }
    });
    var e2 = s > 7.55 && s < 7.95 ? 0.12 : blink(c, 4.7, 1.9);
    S.eleEyes.forEach(function (pt) { if (pt) { put(pt, "", about(pt.cx, pt.cy, sc(1, e2)), null); } });
    if (S.cheeks) { put(S.cheeks, "", about(S.cheeks.cx, S.cheeks.cy, sc(1 + 0.35 * seg(s, 5.3, 5.5) * (1 - seg(s, 6.9, 7.2)))), null); }
    // the one page: put away at the start (on a replay from Claude Code's side, where the last play left it),
    // sneezed back out, then handed over to Claude Code, where it stays; its glow and sparkles go with it
    var away = inOut(seg(s, 0, 0.5)), ret = s >= 7.75, b = back(seg(s, 7.75, 8.2)), k = ret ? b : 1 - away;
    var h = ret ? keys(s, HAND) : again ? HAND[HAND.length - 1].slice(1) : [0, 0, 0, 1], at = tr(h[0], h[1]);
    put(S.page, tr(30 * (1 - k) + h[0], 70 * (1 - k) + h[1]), ro(h[2]) + " " + sc((0.3 + 0.7 * k) * h[3]), ret ? seg(s, 7.75, 7.85) : 1 - away);
    if (S.glow) { put(S.glow, at, about(S.glow.cx, S.glow.cy, sc((0.6 + 0.4 * k) * h[3])), ret ? seg(s, 7.75, 8.1) : 1 - away); }
    S.sparks.forEach(function (pt, i) {
      if (pt) { var w = ret ? back(seg(s, 7.9 + 0.12 * i, 8.25 + 0.12 * i)) : 1 - away; put(pt, at, ro(90 * (1 - w)) + " " + sc(w), null); }
    });
  }

  // the words over the scene, the two prices under it, the big number
  var say = {}, price = {}, big = {}, fmt = null, usd = null, pctTo = null;
  function word(e, s, a, d, z, shake) {
    if (!e) { return; }
    var k = back(seg(s, a, a + d));
    e.style.opacity = s < a ? 0 : String(r2(1 - seg(s, z, z + 0.3)));
    e.style.transform = "scale(" + r2(0.3 + 0.7 * k) + ") rotate(" + r2(shake ? 4 * wave(s, 0.2) : -3) + "deg)";
  }
  function words(s) {
    word(say.q, s, 3.8, 0.35, 5.1, false);
    word(say.s, s, 5.4, 0.3, 6.9, true);
    word(say.a, s, 7.72, 0.25, 8.8, false);
    // the price with Fewer stands readable from the start; it pops when the page comes back
    if (usd && price.fewer) { price.fewer.style.transform = "scale(" + r2(1 + 0.3 * Math.sin(Math.PI * seg(s, 7.8, 8.2))) + ")"; }
  }
  function count(c) {
    if (usd && price.alone) { price.alone.textContent = fmt(usd[0] * seg(c, 0.3, 2.4)); }
    if (pctTo == null || !big.pct) { return; }
    big.pct.textContent = String(Math.round(pctTo * out3(seg(c, 0.15, 1.5))));
    var l = Math.sin(Math.PI * seg(c, 1.5, 1.85));
    if (big.num) { big.num.style.transform = "scale(" + r2(1 + 0.1 * l) + "," + r2(1 - 0.08 * l) + ")"; }
  }
  function finals() {
    if (pctTo != null && big.pct) { big.pct.textContent = String(pctTo); }
    if (big.num) { big.num.style.transform = ""; }
    if (usd && price.alone) { price.alone.textContent = fmt(usd[0]); }
    if (price.fewer) { price.fewer.style.opacity = ""; price.fewer.style.transform = ""; }
    Object.keys(say).forEach(function (k) { if (say[k]) { say[k].style.opacity = ""; say[k].style.transform = ""; } });
  }

  // the big number and the price alone stand outside the scene, so they count on the page's own clock: once,
  // from the first frame shown, whether the scene is seen or not, and they end on their final values
  var t1 = null;
  function numbers(ms) {
    if (t1 == null) { t1 = ms; }
    var c = (ms - t1) / 1000;
    if (calm.matches || c >= 2.4) { count(99); return; }
    count(c);
    requestAnimationFrame(numbers);
  }

  // the clock: it runs only while the scene is seen and the tab shown
  var scenes = {}, clock = 0, last = 0, on = false, seen = true, from = 0, auto = 1, id = 0;
  function scene() {
    var e = document.querySelector(dark.matches ? ".scene-d" : ".scene-l");
    if (!e) { return null; }
    var p = e.classList.contains("scene-d") ? "d-" : "l-";
    return scenes[p] || (scenes[p] = parts(e, p));
  }
  function draw(c) {
    var s = Math.min((c - from) * PACE, LONG), S = scene();
    if (S) { story(S, s, c, from > 0); }
    words(s);
  }
  function tick(ms) {
    if (!on) { id = 0; return; }
    clock += last ? Math.min(0.1, (ms - last) / 1000) : 0;
    last = ms;
    if (auto > 0 && clock - from >= LONG / PACE + REST) { from = clock; auto -= 1; }
    draw(clock);
    id = requestAnimationFrame(tick);
  }
  // (one loop at most: the frame asked for before the tab hid is called off, or it would run a second loop beside the new one)
  function stop() { on = false; if (id) { cancelAnimationFrame(id); id = 0; } }
  function run() {
    var want = seen && !document.hidden && !calm.matches && frozen == null;
    if (want && !on) { on = true; last = 0; id = requestAnimationFrame(tick); }
    if (!want) { stop(); }
  }
  function still() {
    stop();
    html.classList.remove("story");
    Object.keys(scenes).forEach(function (p) { asDrawn(scenes[p]); });
    finals();
  }

  function hero(data, C) {
    var stage = $("stage"), m = /up to (\d+)% fewer tokens/.exec(data.headline || "");
    var long = data.kinds.filter(function (k) { return k.id === "long" && k.measured; })[0];
    fmt = C.money;
    usd = long ? [long.usd_alone, long.usd_fewer] : null;
    pctTo = m ? +m[1] : null;
    say = { q: $("say-q"), s: $("say-s"), a: $("say-a") };
    price = { alone: $("usd-alone"), fewer: $("usd-fewer") };
    big = { pct: $("pct"), num: $("num") };
    // (room for the final numbers from the start, so nothing moves aside while they count)
    if (pctTo != null && big.pct) { big.pct.style.minWidth = String(pctTo).length + "ch"; }
    if (usd && price.alone) { price.alone.style.minWidth = fmt(usd[0]).length * 0.62 + "em"; }
    if (calm.matches) { return; }
    if (frozen != null) { clock = frozen; draw(frozen); count(frozen); return; }
    draw(0);
    requestAnimationFrame(numbers);
    if (stage && "IntersectionObserver" in window) {
      seen = false;
      new IntersectionObserver(function (es) { seen = es[es.length - 1].isIntersecting; run(); }).observe(stage);
    }
    document.addEventListener("visibilitychange", run);
    if (stage) { stage.addEventListener("click", function () { if (clock - from >= LONG / PACE) { from = clock; } run(); }); }
    var change = function () { if (calm.matches) { still(); } else { html.classList.add("story"); draw(clock); run(); } };
    if (calm.addEventListener) { calm.addEventListener("change", change); } else if (calm.addListener) { calm.addListener(change); }
    run();
  }

  // the toy: one slider for the spend, two piles of paper; the mix of work behind a click
  function toy(data, C) {
    var spend = $("spend"), sliders = $("sliders"), piles = [$("pile-a"), $("pile-b")], most = 12, shown = false;
    if (!spend || !piles[0] || !piles[1]) { return; }
    var kinds = data.kinds.map(function (k) { return { id: k.id, ratio: k.measured ? k.ratio : null }; });
    var mix = JSON.parse(JSON.stringify(data.defaults.mix)), inputs = {}, notes = {};
    spend.value = data.defaults.spend;
    data.kinds.forEach(function (k) {
      var row = document.createElement("div"), lab = document.createElement("label"), val = document.createElement("output");
      var inp = document.createElement("input"), note = document.createElement("small");
      row.className = "slider"; lab.textContent = k.label; lab.htmlFor = "mix-" + k.id;
      inp.type = "range"; inp.min = 0; inp.max = 100; inp.step = 1; inp.id = "mix-" + k.id;
      inp.addEventListener("input", function () { mix = C.rebalance(mix, k.id, +inp.value); draw(true); });
      note.textContent = k.measured ? k.about : "not measured yet";
      row.appendChild(lab); row.appendChild(val); row.appendChild(inp); row.appendChild(note);
      if (sliders) { sliders.appendChild(row); }
      inputs[k.id] = inp; notes[k.id] = val;
    });
    function sheets(box, n, fresh) {
      while (box.children.length > n) { box.removeChild(box.lastChild); }
      while (box.children.length < n) {
        var i = box.children.length, e = document.createElement("i");
        e.style.bottom = i * 8 + "px";
        e.style.setProperty("--r", ((i * 37) % 11) - 5 + "deg");
        if (fresh) { e.className = "new"; e.style.animationDelay = (fresh === "all" ? i * 70 : 0) + "ms"; }
        box.appendChild(e);
      }
    }
    function bump(e) { if (!e || calm.matches) { return; } e.classList.remove("bump"); void e.offsetWidth; e.classList.add("bump"); }
    function draw(fresh) {
      data.kinds.forEach(function (k) { inputs[k.id].value = mix[k.id]; notes[k.id].textContent = mix[k.id] + "%"; });
      var v = Math.max(0, +spend.value || 0), r = C.calc(kinds, v, mix);
      $("spend-out").textContent = C.money(v);
      $("before").textContent = C.money(r.before);
      $("after").textContent = C.money(r.after);
      $("times").textContent = C.times(r.times);
      if (!shown) { return; }
      // the piles hold the measured share: all of it alone, the same work's share with Fewer
      sheets(piles[0], r.before > 0 ? most : 0, fresh);
      sheets(piles[1], r.before > 0 ? Math.max(1, Math.round(most * r.after / r.before)) : 0, fresh);
    }
    spend.addEventListener("input", function () { draw(true); bump($("before")); bump($("after")); });
    function show() { if (!shown) { shown = true; draw(calm.matches || frozen != null ? false : "all"); } }
    draw(false);
    if ("IntersectionObserver" in window && !calm.matches && frozen == null) {
      var io = new IntersectionObserver(function (es) { if (es[es.length - 1].isIntersecting) { show(); io.disconnect(); } }, { threshold: 0.3 });
      io.observe(piles[0]);
    } else { show(); }
  }

  function copy() {
    var b = $("copy"), code = $("install");
    if (!b || !code) { return; }
    b.addEventListener("click", function () {
      function done() { b.textContent = "Copied!"; b.classList.add("done"); setTimeout(function () { b.textContent = "Copy"; b.classList.remove("done"); }, 1600); }
      function select() { var r = document.createRange(); r.selectNodeContents(code); var s = getSelection(); s.removeAllRanges(); s.addRange(r); b.textContent = "Press copy"; }
      if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(code.textContent).then(done, select); } else { select(); }
    });
  }

  function start() {
    var el = $("data"), C = window.FewerCalc;
    copy();
    if (!el || !C) { still(); return; }
    var data = JSON.parse(el.textContent);
    toy(data, C);
    hero(data, C);
  }
  if (document.readyState === "loading") { document.addEventListener("DOMContentLoaded", start); } else { start(); }
})();
