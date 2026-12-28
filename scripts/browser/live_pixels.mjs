// Pixel measurements shared by the HeroUI and Blood captures.
import assert from "node:assert/strict";
import { round } from "./live_cases.mjs";

const luma = ({ width, data }, x, y) => {
  const i = 4 * (y * width + x);
  return 0.2126 * data[i] + 0.7152 * data[i + 1] + 0.0722 * data[i + 2];
};
const chroma = ({ width, data }, x, y) => {
  const i = 4 * (y * width + x);
  return Math.max(data[i], data[i + 1], data[i + 2]) - Math.min(data[i], data[i + 1], data[i + 2]);
};

// How much colour shows along the bottom edge that is in neither neighbour. A neutral
// border has no chroma, so only the gradient bleeding past its own edge counts.
// `dark` is for our sample, which fades to black. HeroUI's demo stays colourful.
export function rimLeak(image, [x, y, w, h], scale, dark = false) {
  // Skip the rounded corners, where a neighbour can fall outside the area.
  const left = Math.round((x + 18) * scale), right = Math.round((x + w - 18) * scale);
  const bottom = Math.round((y + h) * scale);
  // Without a painted gradient there is nothing to leak.
  assert.ok(chroma(image, right, Math.round((y + h / 2) * scale)) > 40, "The color area is blank");
  if (dark) assert.ok(chroma(image, right, bottom - 6 * scale) < 40, "The color area has no dark layer");
  let worst = 0;
  for (let px = left; px < right; px += 2) {
    const inside = chroma(image, px, bottom - 6 * scale);
    const outside = chroma(image, px, bottom + 4 * scale);
    let rim = 0;
    for (let py = bottom - 3 * scale; py <= bottom + 2 * scale; py++) rim = Math.max(rim, chroma(image, px, py));
    worst = Math.max(worst, rim - Math.max(inside, outside));
  }
  return round(worst);
}

// Count separate rows of ink between two heights.
export function textLines(image, [x, y, w, h], scale) {
  const x0 = Math.round(x * scale), x1 = Math.round((x + w) * scale);
  const ground = luma(image, x0 + 2, Math.round(y * scale) + 1);
  let lines = 0, inked = false;
  for (let py = Math.round(y * scale); py < Math.round((y + h) * scale); py++) {
    let ink = 0;
    for (let px = x0; px < x1; px++) if (Math.abs(luma(image, px, py) - ground) > 40) ink++;
    const row = ink > 3;
    if (row && !inked) lines++;
    inked = row;
  }
  return lines;
}

export function pixelDelta(a, b) {
  if (a.width !== b.width || a.height !== b.height) return a.width * a.height;
  let changed = 0;
  for (let i = 0; i < a.data.length; i += 4) {
    if ([0, 1, 2].some(k => Math.abs(a.data[i + k] - b.data[i + k]) > 2)) changed++;
  }
  return changed;
}
