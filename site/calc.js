// The calculator's arithmetic (calc, rebalance, money, times), for the page (app.js wires it) and its tests. No request, no library.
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
  // (the page's wiring is in app.js, which finds these here)
  root.FewerCalc = api;
})(this);
