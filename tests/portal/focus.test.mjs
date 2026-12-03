// A modal keeps the keyboard inside itself: while ask() or pickFolder() is up
// the page behind it is inert, Tab wraps between its controls rather than
// walking out, and closing it returns focus to the control that opened it.
// Each behaviour is its own test, so one failure does not hide the others.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const source = readFileSync(path.join(here, "../../src/portal/app.js"), "utf8");

// A top-level function from `function name(` to its closing brace at column 0.
// Empty when the source lacks it, so the test fails at its own assertion.
function topLevel(name) {
  const at = source.indexOf(`function ${name}(`);
  if (at < 0) return "";
  const end = /\r?\n\}\r?\n/.exec(source.slice(at));
  return source.slice(at, at + end.index + end[0].length);
}
const helpers = ["focusables", "trapFocus", "ask", "pickFolder"].map(topLevel).join("\n");

// A minimal DOM: enough for the modals to build their scrims, take focus and listen for keys.
function makeDom() {
  const listeners = {};
  const root = { id: "root", inert: false };
  const document = {
    activeElement: null,
    body: {
      children: [],
      append(node) {
        this.children.push(node);
      },
    },
    getElementById: (id) => (id === "root" ? root : null),
    addEventListener(type, fn) {
      (listeners[type] ||= []).push(fn);
    },
    removeEventListener(type, fn) {
      listeners[type] = (listeners[type] || []).filter((f) => f !== fn);
    },
    dispatch(type, event) {
      for (const fn of [...(listeners[type] || [])]) fn(event);
    },
  };
  const descendants = (node) => node.children.filter((c) => typeof c === "object").flatMap((c) => [c, ...descendants(c)]);
  function element(tag, attrs = {}, ...kids) {
    const node = {
      tag,
      attrs,
      tabIndex: tag === "button" ? 0 : -1,
      disabled: false,
      isConnected: true,
      children: [],
      getAttribute: (name) => (name in attrs ? attrs[name] : null),
      addEventListener() {},
      focus() {
        document.activeElement = this;
      },
      remove() {
        this.isConnected = false;
      },
      contains(other) {
        return other === this || descendants(this).includes(other);
      },
      querySelectorAll() {
        return descendants(this);
      },
    };
    const shown = attrs.text === undefined ? kids : [attrs.text, ...kids];
    node.children = shown.filter((k) => k !== null && k !== undefined && k !== false);
    return node;
  }
  return { document, root, element };
}

// Loads ask() and pickFolder() from the real source, against the fake DOM.
function load(dom, { api } = {}) {
  const { document, element } = dom;
  const el = (tag, attrs, ...kids) => element(tag, attrs, ...kids);
  const btn = (attrs, ...kids) => element("button", attrs, ...kids);
  const icon = () => element("span", {});
  const I = { back: "back", folder: "folder" };
  const fill = (node, ...kids) => {
    node.children = kids.flat().filter((k) => k !== null && k !== undefined && k !== false);
  };
  const setText = (node, text) => {
    node.children = [text];
  };
  const listApi =
    api || (async () => ({ path: "/home/u", parent: null, home: "/home/u", entries: [] }));
  const names = ["el", "btn", "document", "icon", "I", "fill", "setText", "api", "browsable", "tilde", "state", "toast", "errorBox"];
  const values = [el, btn, document, icon, I, fill, setText, listApi, (entries) => entries, (p) => p, {}, () => {}, (m) => element("div", { text: m })];
  return new Function(...names, `${helpers}\nreturn { ask, pickFolder };`)(...values);
}

const tab = (shiftKey) => ({ key: "Tab", shiftKey, preventDefault() {} });
const escape = () => ({ key: "Escape", preventDefault() {}, stopPropagation() {} });
const flush = () => new Promise((resolve) => setImmediate(resolve));
const buttonWhere = (scope, pred) => scope.querySelectorAll().find((n) => n.tag === "button" && pred(n));
const confirmOpts = { title: "Delete it?", ok: "Delete", cancel: "Cancel", danger: true };

test("an open confirm makes the page behind it inert", async () => {
  const dom = makeDom();
  const { ask } = load(dom);
  dom.document.activeElement = dom.element("button", {}, "Open");

  const answer = ask(confirmOpts);
  assert.equal(dom.root.inert, true, "the page behind the open dialog is still reachable");

  dom.document.dispatch("keydown", escape());
  assert.equal(await answer, false);
});

test("Tab and Shift+Tab wrap between the controls of an open confirm", async () => {
  const dom = makeDom();
  const { ask } = load(dom);
  const { document } = dom;

  const answer = ask(confirmOpts);
  const scrim = document.body.children.at(-1);
  const [cancel, ok] = scrim.querySelectorAll().filter((n) => n.tag === "button");
  assert.equal(document.activeElement, ok, "focus did not start on the dialog's OK button");

  document.dispatch("keydown", tab(false));
  assert.equal(document.activeElement, cancel, "Tab walked out of the dialog instead of wrapping");

  document.dispatch("keydown", tab(true));
  assert.equal(document.activeElement, ok, "Shift+Tab walked out of the dialog instead of wrapping");

  document.dispatch("keydown", escape());
  assert.equal(await answer, false);
});

test("closing a confirm returns focus to its opener and un-inerts the page", async () => {
  const dom = makeDom();
  const { ask } = load(dom);
  const opener = dom.element("button", {}, "Open");
  dom.document.activeElement = opener;

  const answer = ask(confirmOpts);
  dom.document.dispatch("keydown", escape());
  assert.equal(await answer, false);
  assert.equal(dom.root.inert, false, "the page stayed inert after the dialog closed");
  assert.equal(dom.document.activeElement, opener, "focus did not return to the opener");
});

const rootListing = { path: "/home/u", parent: null, home: "/home/u", entries: [{ name: "proj", path: "/home/u/proj", dir: true }] };

test("the folder picker takes focus on open and returns it on close", async () => {
  const dom = makeDom();
  const { pickFolder } = load(dom, { api: async () => rootListing });
  const { document } = dom;
  const opener = dom.element("button", {}, "Adopt");
  document.activeElement = opener;

  const answer = pickFolder({ title: "Choose a folder", ok: "Use this folder", start: "" });
  const scrim = document.body.children.at(-1);
  const up = buttonWhere(scrim, (n) => n.attrs.class === "btn xs");
  assert.equal(dom.root.inert, true, "the page behind the picker is still reachable");
  assert.equal(document.activeElement, up, "focus did not enter the picker on open");

  await flush();
  assert.ok(scrim.contains(document.activeElement), "focus left the picker after its listing loaded");

  document.dispatch("keydown", escape());
  assert.equal(await answer, null);
  assert.equal(dom.root.inert, false, "the page stayed inert after the picker closed");
  assert.equal(document.activeElement, opener, "focus did not return to the opener");
});

test("a picker redraw that removes the focused control moves focus into the picker", async () => {
  const subListing = { path: "/home/u/proj", parent: "/home/u", home: "/home/u", entries: [] };
  const dom = makeDom();
  const { pickFolder } = load(dom, {
    api: async (url) => (url.includes("%2Fhome%2Fu%2Fproj") ? subListing : rootListing),
  });
  const { document } = dom;

  const answer = pickFolder({ title: "Choose a folder", ok: "Use this folder", start: "" });
  const scrim = document.body.children.at(-1);
  await flush();

  // The user tabs onto the folder row and opens it: the redraw removes that row.
  const row = buttonWhere(scrim, (n) => n.attrs.class === "open");
  document.activeElement = row;
  row.attrs.onclick();
  await flush();

  assert.ok(scrim.contains(document.activeElement), "focus was lost to the page after the redraw");
  assert.equal(document.activeElement, buttonWhere(scrim, (n) => n.attrs.class === "btn xs"), "focus did not move to the picker's first control");

  document.dispatch("keydown", escape());
  await answer;
});
