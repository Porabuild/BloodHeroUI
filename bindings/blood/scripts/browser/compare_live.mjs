// Compare the shipped bundle with HeroUI in the states a resting screenshot cannot show.
//
//   node compare_live.mjs <web>                 surface facts against the recorded HeroUI
//   node compare_live.mjs <web> --pages         add painted pixels and in-app navigation
//   node compare_live.mjs <web> --pages --live  measure heroui.com now, and report drift
//   node compare_live.mjs --record              refresh the recorded HeroUI facts
//   node compare_live.mjs --must-fail           the published v0.1.4 bundle has to be caught
//
// --pages, --live and --record need Playwright. Run them from a copy of this directory
// and add --reference <repository>/docs/evidence/heroui-live.json.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { rmSync } from "node:fs";
import { access, mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { measureBlood } from "./live_blood.mjs";
import { CASES, CONTRACT, judge } from "./live_cases.mjs";

// Every bug in the "caught" column was reported against this release.
const CONTROL = {
  url: "https://github.com/Porabuild/BloodHeroUI/releases/download/v0.1.4/wasm32-web.tar.gz",
  sha256: "dbf811775fd2f3b367be04302cba4d2b6f0aef9df9e7423f4b6d0320d2fde74f",
};

async function fetchControl() {
  let data;
  for (let attempt = 1; !data; attempt++) {
    try {
      const response = await fetch(CONTROL.url, { signal: AbortSignal.timeout(60_000) });
      if (!response.ok) throw Error(`HTTP ${response.status} for ${CONTROL.url}`);
      data = Buffer.from(await response.arrayBuffer());
    } catch (error) {
      if (attempt === 3) throw error;
      await new Promise(done => setTimeout(done, 1000 * attempt));
    }
  }
  assert.equal(createHash("sha256").update(data).digest("hex"), CONTROL.sha256, "Control bundle digest mismatch");
  const folder = await mkdtemp(join(tmpdir(), "bloodheroui-control-"));
  await writeFile(join(folder, "web.tar.gz"), data);
  await mkdir(join(folder, "web"));
  execFileSync("tar", ["-xzf", join(folder, "web.tar.gz"), "-C", join(folder, "web")]);
  return folder;
}

const { values: flags, positionals: [bundle] } = parseArgs({
  allowPositionals: true,
  options: {
    pages: { type: "boolean" }, live: { type: "boolean" }, record: { type: "boolean" },
    "must-fail": { type: "boolean" }, engine: { type: "string", default: "webkit" },
    reference: { type: "string" }, report: { type: "string" },
  },
});
assert.ok(bundle || flags.record || flags["must-fail"], "Pass the unpacked web bundle");
assert.ok(!(bundle && flags["must-fail"]), "--must-fail uses the pinned v0.1.4 bundle");
const control = flags["must-fail"] ? await fetchControl() : null;
process.on("exit", () => control && rmSync(control, { recursive: true, force: true }));
const web = control ? join(control, "web") : bundle;
const recorded = resolve(flags.reference ?? fileURLToPath(new URL("../../docs/evidence/heroui-live.json", import.meta.url)));
await access(flags.record ? dirname(recorded) : recorded);
const live = flags.live || flags.record ? await (await import("./live_heroui.mjs")).measureHeroui() : null;
if (flags.record) {
  const missing = CASES.filter(c => c.source !== "contract" && !Number.isFinite(live.facts[c.id])).map(c => c.id);
  assert.deepEqual(missing, [], "Unmeasured HeroUI facts");
  assert.ok(live.version, "No HeroUI version on any page");
  const facts = Object.fromEntries(CASES.filter(c => c.source !== "contract").map(c => [c.id, live.facts[c.id]]));
  const data = { source: "https://heroui.com/en/docs/react/components", version: live.version, facts };
  await writeFile(recorded, JSON.stringify(data, null, 2) + "\n");
  console.log(`Recorded ${Object.keys(facts).length} facts from HeroUI ${live.version}`);
  if (!web) process.exit(0);
}
const pinned = JSON.parse(await readFile(recorded, "utf8"));
const drift = live ? CASES.filter(c => c.id in pinned.facts && !judge({ ...c, max: false }, live.facts[c.id], pinned.facts[c.id])) : [];
const { facts: actual, area } = await measureBlood(web);
const expected = { ...CONTRACT, ...(live ?? pinned).facts };
const cases = CASES.filter(c => flags.pages || !c.page);
if (flags.pages) {
  const { measurePages } = await import("./live_pages.mjs");
  const { expected_lines, parked, ...pages } = await measurePages(web, area, flags.engine);
  Object.assign(actual, pages);
  assert.equal(expected_lines, CONTRACT["emptystate.text_lines"], "The browser wraps the sample text differently");
  // Prove the navigation check on every run: an embed left at its parked size has to fail.
  const spec = CASES.find(c => c.id === "navigation.size_delta");
  assert.ok(!judge(spec, parked, expected[spec.id]), "A shrunken embed went unnoticed");
  console.log(`Control: an embed stuck at 300x150 is off by ${parked}px and fails`);
}
const rows = cases.map(c => ({
  id: c.id, axis: c.axis, blood: actual[c.id], heroui: expected[c.id], unit: c.unit,
  source: c.source ?? "live", ok: judge(c, actual[c.id], expected[c.id]), caught: c.caught,
}));
if (flags.report) {
  const out = resolve(flags.report);
  await mkdir(dirname(out), { recursive: true });
  await writeFile(out, JSON.stringify({ heroui: (live ?? pinned).version, measured: live ? "live" : "recorded", rows }, null, 2) + "\n");
}
console.log(`HeroUI ${(live ?? pinned).version} ${live ? "measured now" : "as recorded"}`);
for (const r of rows) {
  const reference = r.source === "contract" ? "required" : "HeroUI";
  console.log(`${r.ok ? "ok  " : "FAIL"} ${r.axis.padEnd(13)}${r.id.padEnd(28)}${reference} ${r.heroui}, Blood ${r.blood} ${r.unit}`);
}
for (const c of drift) console.log(`DRIFT ${c.id}: recorded ${pinned.facts[c.id]}, live ${live.facts[c.id]}`);
const failed = rows.filter(r => !r.ok);
if (flags["must-fail"]) {
  const missed = rows.filter(r => r.caught && r.ok);
  const surprise = failed.filter(r => !r.caught);
  assert.deepEqual(missed.map(r => r.id), [], "Reported bugs went unnoticed");
  assert.deepEqual(surprise.map(r => r.id), [], "Unexpected failures in the control");
  console.log(`v0.1.4 fails all ${failed.length} checks tied to its reported bugs:`);
  for (const r of failed) console.log(`  ${r.caught}`);
} else if (failed.length || drift.length) {
  console.error(`${failed.length} differences from HeroUI, ${drift.length} recorded facts out of date`);
  process.exitCode = 1;
} else {
  console.log(`${rows.length} facts match`);
}
