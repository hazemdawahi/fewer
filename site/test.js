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
console.log("site/test.js: all passed");
