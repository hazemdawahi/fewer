"use strict";
// A tiny fake DOM for the map page's tests: parses the page's own markup and supports only what
// the page's script uses. innerHTML and its kin throw, so any use of them fails the tests.

const VOID = new Set(["meta", "link", "br", "hr", "img", "input", "source", "wbr", "area", "base", "col", "embed", "param", "track"]);
const RAW = new Set(["script", "style"]);

class FNode {
  constructor(doc) {
    this.ownerDocument = doc;
    this.parentNode = null;
    this.childNodes = [];
    this.listeners = {};
  }
  get firstChild() { return this.childNodes[0] || null; }
  get lastChild() { return this.childNodes[this.childNodes.length - 1] || null; }
  appendChild(c) {
    if (c.parentNode) c.parentNode.removeChild(c);
    c.parentNode = this;
    this.childNodes.push(c);
    return c;
  }
  insertBefore(c, ref) {
    if (!ref) return this.appendChild(c);
    if (c.parentNode) c.parentNode.removeChild(c);
    const i = this.childNodes.indexOf(ref);
    if (i < 0) throw new Error("insertBefore: not a child");
    c.parentNode = this;
    this.childNodes.splice(i, 0, c);
    return c;
  }
  removeChild(c) {
    const i = this.childNodes.indexOf(c);
    if (i < 0) throw new Error("removeChild: not a child");
    this.childNodes.splice(i, 1);
    c.parentNode = null;
    return c;
  }
  get textContent() { return this.childNodes.map((c) => c.textContent).join(""); }
  set textContent(v) {
    for (const c of this.childNodes) c.parentNode = null;
    this.childNodes = [];
    const s = String(v);
    if (s !== "") this.appendChild(this.ownerDocument.createTextNode(s));
  }
  addEventListener(type, fn) { (this.listeners[type] = this.listeners[type] || []).push(fn); }
  removeEventListener(type, fn) { this.listeners[type] = (this.listeners[type] || []).filter((f) => f !== fn); }
  dispatch(type, extra) {
    const ev = Object.assign({ type, target: this, defaultPrevented: false, preventDefault() { this.defaultPrevented = true; }, stopPropagation() {} }, extra || {});
    for (let n = this; n; n = n.parentNode) for (const f of (n.listeners[type] || []).slice()) f.call(n, ev);
    return ev;
  }
}

class FText extends FNode {
  constructor(doc, s) { super(doc); this.nodeType = 3; this.data = String(s); }
  get textContent() { return this.data; }
  set textContent(v) { this.data = String(v); }
}

function makeStyle() {
  const s = {};
  Object.defineProperty(s, "setProperty", { value: (k, v) => { s[k] = String(v); } });
  Object.defineProperty(s, "removeProperty", { value: (k) => { delete s[k]; } });
  return s;
}

class FElement extends FNode {
  constructor(doc, tag) {
    super(doc);
    this.nodeType = 1;
    this.localName = String(tag).toLowerCase();
    this.tagName = this.localName.toUpperCase();
    this.attrs = new Map();
    this.style = makeStyle();
  }
  setAttribute(k, v) { this.attrs.set(String(k), String(v)); }
  getAttribute(k) { return this.attrs.has(k) ? this.attrs.get(k) : null; }
  hasAttribute(k) { return this.attrs.has(k); }
  removeAttribute(k) { this.attrs.delete(k); }
  get id() { return this.getAttribute("id") || ""; }
  set id(v) { this.setAttribute("id", v); }
  get className() { return this.getAttribute("class") || ""; }
  set className(v) { this.setAttribute("class", v); }
  get hidden() { return this.hasAttribute("hidden"); }
  set hidden(v) { if (v) this.setAttribute("hidden", ""); else this.removeAttribute("hidden"); }
  get type() { return this.getAttribute("type") || ""; }
  set type(v) { this.setAttribute("type", v); }
  get children() { return this.childNodes.filter((c) => c.nodeType === 1); }
  get innerHTML() { throw new Error("innerHTML read"); }
  set innerHTML(v) { throw new Error("innerHTML used"); }
  get outerHTML() { throw new Error("outerHTML read"); }
  set outerHTML(v) { throw new Error("outerHTML used"); }
  insertAdjacentHTML() { throw new Error("insertAdjacentHTML used"); }
  click() { return this.dispatch("click"); }
  focus() { this.ownerDocument.activeElement = this; }
  blur() { if (this.ownerDocument.activeElement === this) this.ownerDocument.activeElement = null; }
  hasClass(c) { return (" " + this.className + " ").indexOf(" " + c + " ") >= 0; }
}

class FDocument extends FNode {
  constructor() {
    super(null);
    this.ownerDocument = this;
    this.nodeType = 9;
    this.activeElement = null;
    this.created = [];
  }
  createElement(tag) { const e = new FElement(this, tag); this.created.push(e); return e; }
  createElementNS(ns, tag) { const e = this.createElement(tag); e.namespaceURI = ns; return e; }
  createTextNode(s) { return new FText(this, s); }
  getElementById(id) { return find(this, (n) => n.nodeType === 1 && n.getAttribute("id") === id); }
  write() { throw new Error("document.write used"); }
  get body() { return find(this, (n) => n.localName === "body"); }
  get documentElement() { return find(this, (n) => n.localName === "html"); }
}

function find(root, pred) {
  for (const c of root.childNodes) {
    if (pred(c)) return c;
    const f = find(c, pred);
    if (f) return f;
  }
  return null;
}
function all(root, pred, out) {
  out = out || [];
  for (const c of root.childNodes) {
    if (pred(c)) out.push(c);
    all(c, pred, out);
  }
  return out;
}

const ENT = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", middot: "·" };
function decode(s) {
  return s.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (m, e) => {
    if (e[0] === "#") return String.fromCodePoint(e[1] === "x" || e[1] === "X" ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10));
    return Object.prototype.hasOwnProperty.call(ENT, e) ? ENT[e] : m;
  });
}

function parseHTML(html) {
  const doc = new FDocument();
  const stack = [doc];
  const re = /<!--[\s\S]*?-->|<!doctype[^>]*>|<\/([a-zA-Z][\w-]*)\s*>|<([a-zA-Z][\w-]*)((?:\s+[^\s=>\/]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'>]+))?)*)\s*(\/?)>|([^<]+)/gi;
  const attrRe = /([^\s=>\/]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/g;
  let m;
  while ((m = re.exec(html))) {
    const cur = stack[stack.length - 1];
    if (m[1]) {
      const tag = m[1].toLowerCase();
      for (let j = stack.length - 1; j > 0; j--) if (stack[j].localName === tag) { stack.length = j; break; }
    } else if (m[2]) {
      const el = doc.createElement(m[2]);
      let a;
      attrRe.lastIndex = 0;
      while ((a = attrRe.exec(m[3] || ""))) el.setAttribute(a[1], decode(a[2] !== undefined ? a[2] : a[3] !== undefined ? a[3] : a[4] !== undefined ? a[4] : ""));
      cur.appendChild(el);
      if (RAW.has(el.localName)) {
        const end = html.toLowerCase().indexOf("</" + el.localName, re.lastIndex);
        if (end < 0) throw new Error("unclosed " + el.localName);
        const raw = html.slice(re.lastIndex, end);
        if (raw) el.appendChild(doc.createTextNode(raw));
        re.lastIndex = html.indexOf(">", end) + 1;
      } else if (!m[4] && !VOID.has(el.localName)) {
        stack.push(el);
      }
    } else if (m[5] !== undefined) {
      cur.appendChild(doc.createTextNode(decode(m[5])));
    }
  }
  doc.created = [];
  return doc;
}

module.exports = { parseHTML, find, all, FDocument };
