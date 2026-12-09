// The calculator: its arithmetic (calc, rebalance) and the page's wiring. No request, no library.
// Every number comes from the page's own data (site/data.json, embedded in index.html).
(function (root) {
  "use strict";

  // kinds: [{id, ratio}], ratio = dollars with Fewer / dollars alone, or null when the kind is not measured yet.
  // mix: id -> percent of the spend (sums to 100). Returns each kind's and the total's dollars.
  function calc(kinds, spend, mix) {
    var rows = [], before = 0, after = 0, left = 0, measured = 0;
    kinds.forEach(function (k) {
      var share = (mix[k.id] || 0) / 100;
      var b = spend * share;
      if (k.ratio == null) {
        left += share * 100;
        rows.push({ id: k.id, measured: false, before: b, after: null, times: null });
        return;
      }
      var a = b * k.ratio;
      before += b;
      after += a;
      measured += share * 100;
      rows.push({ id: k.id, measured: true, before: b, after: a, times: k.ratio > 0 && share > 0 ? 1 / k.ratio : null });
    });
    return { rows: rows, before: before, after: after, times: before > 0 && after > 0 ? before / after : null, measured: measured, left: left };
  }

  // Sets one slider to value (0 to 100) and spreads the rest over the others in proportion to what they had,
  // in whole percents that sum to exactly 100.
  function rebalance(mix, id, value) {
    var ids = Object.keys(mix), v = Math.max(0, Math.min(100, Math.round(value)));
    var others = ids.filter(function (i) { return i !== id; });
    var rest = 100 - v, out = {}, sum = 0;
    others.forEach(function (i) { sum += mix[i]; });
    var exact = others.map(function (i) { return sum > 0 ? rest * mix[i] / sum : rest / others.length; });
    var floors = exact.map(function (x) { return Math.floor(x); });
    var short = rest - floors.reduce(function (a, b) { return a + b; }, 0);
    exact.map(function (x, n) { return [x - floors[n], n]; }).sort(function (a, b) { return b[0] - a[0] || a[1] - b[1]; })
      .slice(0, short).forEach(function (p) { floors[p[1]] += 1; });
    others.forEach(function (i, n) { out[i] = floors[n]; });
    out[id] = v;
    return out;
  }

  function money(x) {
    return x >= 100 ? "$" + Math.round(x).toLocaleString("en-US") : "$" + x.toFixed(2);
  }
  function times(x) {
    return x == null ? "-" : (x >= 10 ? x.toFixed(0) : x.toFixed(1)) + "×";
  }

  var api = { calc: calc, rebalance: rebalance, money: money, times: times };
  if (typeof module !== "undefined" && module.exports) { module.exports = api; }
  if (typeof document === "undefined") { return; }

  function $(id) { return document.getElementById(id); }
  function el(tag, cls, text) { var e = document.createElement(tag); if (cls) { e.className = cls; } if (text != null) { e.textContent = text; } return e; }

  function start() {
    var data = JSON.parse($("data").textContent);
    var kinds = data.kinds.map(function (k) { return { id: k.id, ratio: k.measured ? k.ratio : null }; });
    var mix = JSON.parse(JSON.stringify(data.defaults.mix));
    var spend = $("spend"), plan = $("plan"), sliders = $("sliders"), out = $("answer");
    spend.value = data.defaults.spend;
    // (a list of plans to pick from, only where the page has one)
    if (plan) { (data.plans || []).forEach(function (p) { var o = el("option", null, p.label + " (" + money(p.usd) + ")"); o.value = p.usd; plan.appendChild(o); }); }
    var inputs = {}, notes = {};
    data.kinds.forEach(function (k) {
      var row = el("div", "slider");
      var lab = el("label", null, k.label);
      lab.htmlFor = "mix-" + k.id;
      var val = el("output", "pct");
      var inp = el("input");
      inp.type = "range"; inp.min = 0; inp.max = 100; inp.step = 1; inp.id = "mix-" + k.id;
      inp.addEventListener("input", function () { mix = rebalance(mix, k.id, +inp.value); draw(); });
      var note = el("small", null, k.measured ? k.about : "not measured yet");
      if (!k.measured) { note.className = "unmeasured"; }
      row.appendChild(lab); row.appendChild(val); row.appendChild(inp); row.appendChild(note);
      sliders.appendChild(row);
      inputs[k.id] = inp; notes[k.id] = val;
    });
    function draw() {
      data.kinds.forEach(function (k) { inputs[k.id].value = mix[k.id]; notes[k.id].textContent = mix[k.id] + "%"; });
      var s = Math.max(0, +spend.value || 0);
      var r = calc(kinds, s, mix);
      out.textContent = "";
      var head = el("div", "cards");
      var a = el("div", "card fish"), b = el("div", "card ele");
      a.appendChild(el("h3", null, "Without Fewer"));
      a.appendChild(el("p", "big", money(r.before)));
      b.appendChild(el("h3", null, "With Fewer"));
      b.appendChild(el("p", "big", money(r.after)));
      head.appendChild(a); head.appendChild(b);
      out.appendChild(head);
      var line = el("p", "times");
      line.textContent = r.times == null ? "Move a slider to a kind of work that was measured." : "The same money buys " + times(r.times) + " the work.";
      out.appendChild(line);
      var ul = el("ul", "per");
      r.rows.forEach(function (x, n) {
        var k = data.kinds[n];
        ul.appendChild(el("li", null, x.measured ? k.label + ": " + money(x.before) + " becomes " + money(x.after) + (x.times ? " (" + times(x.times) + " the work)" : "") : k.label + ": not measured yet, left out"));
      });
      out.appendChild(ul);
      if (r.left > 0) { out.appendChild(el("p", "small", "The " + Math.round(r.left) + "% of your work in kinds not measured yet is left out of the sum.")); }
    }
    spend.addEventListener("input", function () { if (plan) { plan.value = ""; } draw(); });
    if (plan) { plan.addEventListener("change", function () { if (plan.value) { spend.value = plan.value; draw(); } }); }
    $("copy").addEventListener("click", function () {
      var t = $("install").textContent, done = function () { $("copy").textContent = "Copied"; setTimeout(function () { $("copy").textContent = "Copy"; }, 1500); };
      if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(t).then(done, function () { select(); }); } else { select(); }
      function select() { var r = document.createRange(); r.selectNodeContents($("install")); var s = getSelection(); s.removeAllRanges(); s.addRange(r); $("copy").textContent = "Press copy"; }
    });
    draw();
  }
  if (document.readyState === "loading") { document.addEventListener("DOMContentLoaded", start); } else { start(); }
})(this);
