// Drive the shipped Wasm surface without a browser and measure the facts in live_cases.mjs.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inset, jump, round } from "./live_cases.mjs";

const FRAME = 1000 / 60;
const TAB = 9, DOWN = 63233, RIGHT = 63235;

export async function measureBlood(dir) {
  const { openWindow } = await import(pathToFileURL(resolve(dir, "window.js")));
  const { EV, QUAD, STRIDE, QUAD_OVERLAY, A11Y_FLAG } = await import(pathToFileURL(resolve(dir, "abi.js")));
  const { decodeHalf } = await import(pathToFileURL(resolve(dir, "render.js")));
  const win = await openWindow(await readFile(resolve(dir, "surface.wasm")), 726, 420, false);
  let now = 0;
  const step = (...event) => { now += FRAME; return win.step(now, ...event); };
  const settle = frame => {
    for (let i = 0; i < 240 && frame.wakeup.kind === "now"; i++) frame = step();
    assert.notEqual(frame.wakeup.kind, "now", "The scene never settles");
    return frame;
  };
  const open = (scene, [width, height] = [726, 420]) => {
    assert.ok(win.configure({ scene, dark: true, accent: "blood-red", reset: true }), scene);
    settle(step(EV.resize, 0, width * 16, height * 16));
    return settle(step(EV.move, 0, 64, 64));
  };
  const label = c => c.name || c.value;
  const find = (frame, name) => {
    const control = frame.controls.find(c => label(c) === name);
    assert.ok(control, `Missing control ${name}`);
    return control;
  };
  const center = ({ rect: [x, y, w, h] }) => [Math.round((x + w / 2) * 16), Math.round((y + h / 2) * 16)];
  const hover = control => step(EV.move, 0, ...center(control));
  const tap = control => {
    hover(control);
    step(EV.down, 0, ...center(control));
    return step(EV.up, 0, ...center(control));
  };
  const quads = frame => {
    const data = new DataView(frame.quads.buffer, frame.quads.byteOffset, frame.quads.byteLength);
    return Array.from({ length: frame.count }, (_, i) => {
      const at = i * STRIDE.quad;
      return {
        rect: [0, 4, 8, 12].map(o => data.getFloat32(at + QUAD.rect + o, true)),
        radius: Math.max(...[0, 2, 4, 6].map(o => decodeHalf(data.getUint16(at + QUAD.radii + o, true)))),
        fill: [0, 2, 4, 6].map(o => decodeHalf(data.getUint16(at + QUAD.fill + o, true))),
        overlay: !!(data.getUint32(at + QUAD.flags, true) & QUAD_OVERLAY),
      };
    });
  };
  const near = (a, b, tol = 1) => Math.abs(a - b) <= tol;
  const contains = ([x, y, w, h], [a, b, c, d]) => x <= a + 1 && y <= b + 1 && x + w >= a + c - 1 && y + h >= b + d - 1;
  const facts = {};
  try {
    // Hover: the row fill must reach the card edges.
    const card = frame => quads(frame).filter(q => q.fill[3] > 0.5 && q.rect[2] > 400 && q.rect[2] < 700 && q.rect[3] > 100)[0].rect;
    let frame = open("focused:accordion");
    let row = find(frame, "What keyboard controls are available?");
    const before = new Set(quads(frame).map(q => JSON.stringify(q)));
    frame = settle(hover(row));
    const fill = quads(frame).find(q => !before.has(JSON.stringify(q)) && near(q.rect[3], row.rect[3]));
    assert.ok(fill, "The accordion row has no hover fill");
    facts["accordion.hover_inset"] = inset(card(frame), fill.rect);

    // Hover: an attached group already has its outline at rest.
    frame = open("focused:toolbar");
    const surface = quads(frame).find(q => q.rect[2] > 100 && q.rect[2] < 700 && q.radius > 0).rect;
    const group = ["Copy", "Cut"].map(name => find(frame, name).rect);
    const painted = quads(frame).filter(q => q.fill[3] > 0.05 && q.rect[2] < surface[2] - 8 && q.rect[2] > 8);
    facts["toolbar.rest_cover"] = round(group.filter(r => painted.some(q => contains(q.rect, r))).length / group.length);

    // Hover: sweep a pending range across two week boundaries, one point at a time.
    frame = open("focused:rangecalendar");
    frame = settle(tap(find(frame, "2026-09-09")));
    const [x, from] = center(find(frame, "2026-09-16"));
    const [, to] = center(find(frame, "2026-09-30"));
    let held = 0;
    facts["calendar.sweep_dropouts"] = 0;
    for (let y = from; y <= to; y += 16) {
      frame = settle(step(EV.move, 0, x, y));
      const days = frame.controls.filter(c => c.flags & A11Y_FLAG.selected).length;
      if (days < held) facts["calendar.sweep_dropouts"]++;
      held = Math.max(held, days);
    }
    // The scene opens with 8 selected days, so a dead preview would hold that number.
    assert.ok(held > 8, "The range never grew");

    // Multi-select: three adjacent rows, measured on their painted fills.
    frame = open("focused:listbox");
    for (const name of ["hero.theme", "hero"]) frame = settle(tap(find(frame, name)));
    frame = settle(step(EV.move, 0, 64, 64));
    const rows = frame.controls.filter(c => c.flags & A11Y_FLAG.selected);
    const fills = rows.map(c => quads(frame).find(q => contains(c.rect, q.rect) && near(q.rect[2], c.rect[2])).rect);
    facts["listbox.selected_rows"] = rows.length;
    facts["listbox.row_gap"] = round(Math.min(...fills.slice(1).map((r, i) => r[1] - fills[i][1] - fills[i][3])));

    frame = open("focused:tabs");
    const tab = find(frame, "Overview").rect;
    facts["tabs.track_height"] = round(quads(frame).find(q => q.rect[2] > tab[2] * 2.5 && contains(q.rect, tab) && q.rect[2] < 700).rect[3]);

    // Focus: a click never shows the ring, the keyboard always does.
    for (const [name, scene, target, key] of [
      ["button", "focused:button", null, TAB],
      ["accordion", "focused:accordion", "What keyboard controls are available?", TAB],
      ["tabs", "focused:tabs", "Overview", RIGHT],
      ["listbox", "focused:listbox", "hero.core", DOWN],
    ]) {
      frame = open(scene);
      frame = settle(tap(target ? find(frame, target) : frame.controls[0]));
      facts[`focus.${name}.mouse_ring`] = Number(frame.ring);
      frame = settle(step(EV.key, 0, key, 0));
      facts[`focus.${name}.key_ring`] = Number(frame.ring);
      if (name === "accordion") {
        const focused = frame.controls.find(c => c.id === frame.focus);
        assert.ok(focused, "The keyboard did not focus an accordion row");
        facts["focus.accordion.inset"] = inset(card(frame), focused.rect);
      }
    }

    // Motion: a label may appear or disappear, never travel. A readout keeps its place
    // while its text changes, so follow its centre from the resting frame on.
    const travel = (control, match, readout = false) => {
      const seen = new Map();
      const labels = f => f.runs.filter(match);
      const texts = f => labels(f).map(run => run.text).join(" ");
      const follow = f => labels(f).forEach((run, index) => {
        const key = readout ? index : run.text;
        const at = seen.get(key) ?? seen.set(key, { x: [], y: [] }).get(key);
        at.x.push(readout ? run.x + run.w / 2 : run.x);
        at.y.push(run.y);
      });
      const before = texts(frame);
      if (readout) follow(frame);
      let current = tap(control);
      for (let i = 0; i < 40; i++) {
        follow(current);
        current = step();
      }
      assert.ok(before && texts(current), "No label to follow");
      assert.notEqual(texts(current), before, "The labels never changed");
      const span = list => Math.max(...list) - Math.min(...list);
      return round(Math.max(...[...seen.values()].flatMap(({ x, y }) => [span(x), span(y)])));
    };
    frame = open("focused:pagination");
    facts["pagination.label_slide"] = travel(find(frame, "12"), run => /^(\d+|…)$/.test(run.text));
    frame = open("focused:progresscircle");
    facts["progress.label_drift"] = travel(find(frame, "+10%"), run => /^\d+%$/.test(run.text), true);

    // Motion: follow every toast title through two more pushes and one dismissal.
    frame = open("focused:toast");
    const buttons = new Set(["Success Toast", "Warning Toast", "Danger Toast"]);
    const toastTitles = f => f.runs.filter(r => r.size === 14 && !buttons.has(r.text));
    const follow = first => {
      const paths = new Map();
      let overlap = 0, current = first;
      for (let i = 0; i < 45; i++) {
        const live = toastTitles(current);
        for (const run of live) (paths.get(run.text) ?? paths.set(run.text, []).get(run.text)).push([i * FRAME, run.y]);
        if (live.some((a, n) => live.slice(n + 1).some(b => Math.abs(a.y - b.y) < a.h * 0.75))) overlap++;
        current = step();
      }
      return { paths, overlap, frame: settle(current) };
    };
    // Start each path from its resting place, so a jump on the first frame counts.
    // Every toast has to survive, except the one being dismissed, which may leave at once.
    const act = (control, dismissed) => {
      const resting = toastTitles(frame).map(r => [r.text, r.y]);
      const result = follow(tap(control));
      for (const [text, y] of resting) result.paths.get(text)?.unshift([-FRAME, y]);
      frame = result.frame;
      const left = toastTitles(frame).map(r => r.text);
      const lost = resting.map(([text]) => text).filter(text => text !== dismissed && !left.includes(text));
      assert.deepEqual(lost, [], "Toasts disappeared");
      assert.ok(!left.includes(dismissed), "The toast was not dismissed");
      const moved = resting.filter(([text]) => text !== dismissed || result.paths.has(text));
      return { ...result, worst: Math.max(0, ...moved.map(([text]) => jump(result.paths.get(text)))) };
    };
    frame = follow(tap(find(frame, "Success Toast"))).frame;
    facts["toast.push_jump"] = Math.max(act(find(frame, "Warning Toast")).worst, act(find(frame, "Danger Toast")).worst);
    const middle = toastTitles(frame).sort((a, b) => a.y - b.y)[1];
    const close = frame.controls.find(c => c.name === "Dismiss notification" && Math.abs(c.rect[1] - middle.y) < 12);
    assert.ok(close, "The middle toast cannot be dismissed");
    const dismissed = act(close, middle.text);
    facts["toast.dismiss_jump"] = dismissed.worst;
    facts["toast.dismiss_overlap"] = dismissed.overlap;

    // Overlays: the full gallery page, not the isolated component view.
    frame = open("overlays", [1200, 800]);
    const trigger = find(frame, "Dropdown").rect;
    frame = settle(tap(find(frame, "Dropdown")));
    const layers = quads(frame).filter(q => q.overlay && q.fill[3] > 0);
    facts["dropdown.scrim"] = layers.filter(q => q.rect[2] >= 1190 && q.rect[3] >= 790).length;
    const panel = layers.filter(q => q.rect[2] < 1190).sort((a, b) => b.rect[2] * b.rect[3] - a.rect[2] * a.rect[3])[0].rect;
    facts["dropdown.anchor_offset"] = round(Math.abs(panel[0] - trigger[0]));

    frame = open("command-palette-open", [1200, 800]);
    const field = find(frame, "Type a command or search…").rect;
    const box = quads(frame).filter(q => q.overlay && contains(q.rect, field) && q.rect[3] < field[3] * 1.6)
      .sort((a, b) => b.radius - a.radius)[0];
    assert.ok(box, "The search field has no box");
    facts["search.radius_ratio"] = round(Math.min(0.5, box.radius / box.rect[3]));

    frame = open("focused:colorarea");
    const area = frame.controls.find(c => near(c.rect[2], 224, 4) && near(c.rect[3], 224, 4));
    assert.ok(area, "Missing the color area");
    return { facts, area: [...area.rect] };
  } finally {
    win.close();
  }
}
