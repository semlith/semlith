// The portal's toasts are announced by screen readers only when they change
// text in a live region that was already on the page. So the regions are made
// at boot, toast() writes into them, an error goes to role="alert", and hover
// or focus holds a toast up until it is left, for the region that shows it.
// app.js is a browser script with no exports, so the toast code is read from
// its source, as focus.test.mjs does. Each test fails at its own assertion.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const source = readFileSync(path.join(here, "../../src/portal/app.js"), "utf8");

// A top-level function from `function name(` to its closing brace at column 0.
// Empty when the source lacks it.
function topLevel(name) {
  const at = source.indexOf(`function ${name}(`);
  if (at < 0) return "";
  const end = /\r?\n\}\r?\n/.exec(source.slice(at));
  return source.slice(at, at + end.index + end[0].length);
}
const toastSource = [
  ...(source.match(/^let toast\w* = [^;\n]*;/gm) || []),
  ...["initToasts", "toastRegion", "hideToasts", "holdToast", "releaseToast", "toast"].map(topLevel),
].join("\n");

// A node with the attributes and listeners el() gives it, and enough of a DOM
// for toast() to read back what a screen reader would be told.
function fakeEl(tag, props = {}, ...kids) {
  const node = {
    tag,
    attrs: props,
    children: [],
    listeners: {},
    addEventListener(type, fn) {
      (this.listeners[type] ||= []).push(fn);
    },
    dispatch(type) {
      for (const fn of this.listeners[type] || []) fn();
    },
    replaceChildren(...items) {
      this.children = items.flat().filter((k) => k !== null && k !== undefined);
    },
  };
  if (props.text !== undefined) node.children.push({ text: String(props.text) });
  node.children.push(...kids.flat().filter((k) => k !== null && k !== undefined));
  return node;
}
const textOf = (node) => (node.text !== undefined ? node.text : node.children.map(textOf).join(""));

// The toast code with a fake clock, a fake body and the page's helpers.
function build() {
  let now = 0;
  let nextId = 1;
  const timers = new Map();
  const bodyChildren = [];
  const document = { body: { append: (...nodes) => bodyChildren.push(...nodes) } };
  const setTimeout = (fn, ms) => {
    const id = nextId++;
    timers.set(id, { fn, due: now + ms });
    return id;
  };
  const clearTimeout = (id) => timers.delete(id);
  const advance = (ms) => {
    now += ms;
    for (const [id, t] of [...timers].sort((a, b) => a[1].due - b[1].due)) {
      if (t.due <= now && timers.has(id)) {
        timers.delete(id);
        t.fn();
      }
    }
  };
  const state = { screen: "home" };
  const I = { x: "x", check: "check" };
  const icon = () => fakeEl("svg");
  const Date = { now: () => now };

  const api = new Function(
    "el", "icon", "I", "state", "document", "setTimeout", "clearTimeout", "Date",
    `${toastSource}\nreturn { initToasts: typeof initToasts === "function" ? initToasts : null, toast };`,
  )(fakeEl, icon, I, state, document, setTimeout, clearTimeout, Date);

  // Boot: the regions are made once, and must be in the page before any toast.
  assert.ok(api.initToasts, "no toast live region is set up at boot");
  api.initToasts();
  const [polite, alert] = bodyChildren;
  return { api, advance, bodyChildren, polite, alert };
}

test("boot makes two live regions, and a toast fills one of them rather than adding a node", () => {
  const { api, bodyChildren, polite, alert } = build();
  assert.equal(bodyChildren.length, 2, "the live regions are not both in the page from boot");
  assert.equal(polite.attrs.role, "status");
  assert.equal(alert.attrs.role, "alert", "the error region is not role=alert");

  api.toast("Copied");
  assert.equal(textOf(polite), "Copied", "a success toast did not reach the existing status region");
  assert.equal(textOf(alert), "", "a success toast was also written to the error region");
  assert.equal(bodyChildren.length, 2, "a toast added a node to the page instead of using the region");
});

test("a success toast clears after 2.8 s", () => {
  const { api, advance, polite } = build();
  api.toast("Copied");
  advance(2799);
  assert.equal(textOf(polite), "Copied", "the success toast cleared before its time");
  advance(1);
  assert.equal(textOf(polite), "", "the success toast did not clear after 2.8 s");
});

test("an error toast goes to the role=alert region and clears after 5.2 s", () => {
  const { api, advance, alert } = build();
  api.toast("Could not copy", true);
  assert.equal(textOf(alert), "Could not copy", "an error toast did not reach the role=alert region");
  advance(5199);
  assert.equal(textOf(alert), "Could not copy", "the error toast cleared before 5.2 s");
  advance(1);
  assert.equal(textOf(alert), "", "the error toast did not clear after 5.2 s");
});

test("hovering the toast holds it, and leaving gives back the time that was left", () => {
  const { api, advance, alert } = build();
  api.toast("Could not copy", true);
  alert.dispatch("mouseenter");
  advance(60000);
  assert.equal(textOf(alert), "Could not copy", "hover did not hold the error toast up");
  alert.dispatch("mouseleave");
  advance(5199);
  assert.equal(textOf(alert), "Could not copy", "the error toast cleared before the time left after hover");
  advance(1);
  assert.equal(textOf(alert), "", "the error toast did not clear after hover ended");
});

test("focusing the toast holds it, and leaving gives back the time that was left", () => {
  const { api, advance, alert } = build();
  api.toast("Could not copy", true);
  advance(2000);
  alert.dispatch("focusin");
  advance(60000);
  assert.equal(textOf(alert), "Could not copy", "focus did not hold the error toast up");
  alert.dispatch("focusout");
  advance(3199);
  assert.equal(textOf(alert), "Could not copy", "the error toast cleared before the time left after focus");
  advance(1);
  assert.equal(textOf(alert), "", "the error toast did not clear after focus ended");
});

test("a pointer resting on one region does not hold a toast written to the other", () => {
  const { api, advance, polite, alert } = build();
  alert.dispatch("mouseenter");
  api.toast("Copied");
  advance(2800);
  assert.equal(textOf(polite), "", "a toast written to the other region was held by a pointer on this one");
});
