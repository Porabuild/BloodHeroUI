// Compare independent builds of the same gallery at identical input times.
// Frame objects include packed draw buffers, semantic nodes and edit state.
import assert from "node:assert/strict";
import { readFile, realpath } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";

const dirs = await Promise.all(process.argv.slice(2).map((dir) => realpath(dir)));
assert.ok(dirs.length >= 2 && new Set(dirs).size === dirs.length,
  "Supply separate unpacked gallery directories");
const registry = await readFile(new URL("../gallery/scenes.blood", import.meta.url), "utf8");
const scenes = [...registry.split("= [")[1].split("]")[0].matchAll(/"([^"]+)"/g)]
  .map((match) => match[1]);
assert.equal(scenes.length, 182);
assert.equal(new Set(scenes).size, scenes.length);

const windows = [];
let steps = 0;
try {
  for (const dir of dirs) {
    const { openWindow } = await import(pathToFileURL(resolve(dir, "window.js")));
    const { EV } = await import(pathToFileURL(resolve(dir, "abi.js")));
    const bytes = await readFile(resolve(dir, "surface.wasm"));
    assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)), []);
    windows.push([await openWindow(bytes, 726, 420, false), EV]);
  }
  for (const scene of scenes) {
    for (const dark of [false, true]) {
      const [width, height] = scene.startsWith("focused:") ? [726, 420] :
        scene.includes(":") ? [624, 361] : [1200, 800];
      for (const [win] of windows) assert.equal(win.configure({ scene, dark, reset: true }), true);
      for (let i = 0; i < 4; i++) {
        const now = ++steps * 1000 / 120;
        const [reference, ...others] = windows.map(([win, ev]) => i
          ? win.step(now, ev.tick)
          : win.step(now, ev.resize, 0, width * 16, height * 16));
        for (const actual of others) {
          assert.deepEqual(Object.keys(actual).sort(), Object.keys(reference).sort());
          for (const key of Object.keys(reference)) {
            if (!isDeepStrictEqual(actual[key], reference[key])) {
              throw Error(`Frame mismatch on ${scene} dark=${dark} frame=${i} field=${key}`);
            }
          }
        }
      }
    }
  }
  console.log(steps, "identical frames across", windows.length, "independent Wasm builds");
} finally {
  for (const [win] of windows) win.close();
}
