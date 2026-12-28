// The facts compared between live HeroUI and the shipped Wasm bundle. Each one is a
// measurement both sides can produce, so different demo content does not matter.
//   axis   what kind of state it covers
//   tol    allowed absolute difference from the reference
//   max    one-sided: Blood may be smoother than HeroUI, never worse by more than tol
//   caught the v0.1.4 bug this fact reproduces (the negative control requires a failure)
//   source "live" is measured on heroui.com, "contract" has no live counterpart
export const CASES = [
  { id: "accordion.hover_inset", axis: "hover", tol: 1, unit: "px", caught: "accordion hover box inset from the card" },
  { id: "toolbar.rest_cover", axis: "hover", tol: 0, unit: "share", caught: "square group cells turn rounded on hover" },
  { id: "calendar.sweep_dropouts", axis: "hover", tol: 0, unit: "steps", caught: "range preview blinks between week rows" },
  { id: "listbox.selected_rows", axis: "multi-select", tol: 0, unit: "rows" },
  { id: "listbox.row_gap", axis: "multi-select", tol: 1, unit: "px", caught: "adjacent selected rows touch" },
  { id: "tabs.track_height", axis: "variant", tol: 1, unit: "px", caught: "tab strip height depends on the variant" },
  ...["button", "accordion", "tabs", "listbox"].flatMap(name => [
    { id: `focus.${name}.mouse_ring`, axis: "focus", tol: 0, unit: "ring" },
    { id: `focus.${name}.key_ring`, axis: "focus", tol: 0, unit: "ring" },
  ]),
  { id: "focus.accordion.inset", axis: "focus", tol: 1, unit: "px", caught: "accordion focus box inset from the card" },
  { id: "pagination.label_slide", axis: "motion", tol: 0.5, unit: "px", caught: "page numbers slide over each other" },
  { id: "progress.label_drift", axis: "motion", tol: 0.5, unit: "px", caught: "percentage text jumps when the value changes" },
  { id: "toast.push_jump", axis: "motion", tol: 0.15, max: true, unit: "share/frame", caught: "toasts teleport when one appears" },
  { id: "toast.dismiss_jump", axis: "motion", tol: 0.15, max: true, unit: "share/frame", caught: "toasts teleport when one is dismissed" },
  { id: "toast.dismiss_overlap", axis: "motion", tol: 0, unit: "frames", caught: "dismissed toast overlaps its neighbour" },
  { id: "dropdown.scrim", axis: "overlay", tol: 0, unit: "layers", caught: "dropdown opens over a blurred backdrop" },
  { id: "dropdown.anchor_offset", axis: "overlay", tol: 1, unit: "px", caught: "dropdown panel opens in the wrong place" },
  { id: "search.radius_ratio", axis: "overlay", tol: 0.2, unit: "r/h", caught: "gallery search field is square" },
  { id: "colorarea.rim_leak", axis: "pixels", tol: 12, max: true, page: true, unit: "chroma", caught: "color area leaks along its border" },
  { id: "emptystate.text_lines", axis: "pixels", tol: 0, page: true, unit: "lines", source: "contract", caught: "empty state text is squeezed" },
  { id: "navigation.size_delta", axis: "navigation", tol: 1, page: true, unit: "px" },
  { id: "navigation.pixel_delta", axis: "navigation", tol: 0, page: true, unit: "px", source: "contract" },
  { id: "navigation.live_apps", axis: "navigation", tol: 0, page: true, unit: "apps", source: "contract", caught: "examples are not live" },
];

// Requirements of this library. HeroUI has no public page or an equivalent fact.
export const CONTRACT = {
  "emptystate.text_lines": 2, // compare_live.mjs asserts this against the DOM layout of the same string
  "navigation.pixel_delta": 0,
  "navigation.live_apps": 4,
};

export function judge(spec, actual, reference) {
  if (!Number.isFinite(actual) || !Number.isFinite(reference)) return false;
  const delta = actual - reference;
  return (spec.max ? delta : Math.abs(delta)) <= spec.tol + 1e-6;
}

// Largest single-frame move as a share of the whole path, at 60 frames per second.
// A smooth glide stays near 0.2. A teleport is 1.
export function jump(samples) {
  if (!samples?.length) return NaN; // Something that never appeared is not smooth.
  let worst = 0;
  const ys = samples.map(([, y]) => y);
  const travel = Math.max(...ys) - Math.min(...ys);
  if (travel < 4) return 0;
  for (let i = 1; i < samples.length; i++) {
    const frames = Math.max(1, (samples[i][0] - samples[i - 1][0]) / (1000 / 60));
    worst = Math.max(worst, Math.abs(ys[i] - ys[i - 1]) / frames / travel);
  }
  return round(worst);
}

export const round = value => Math.round(value * 100) / 100;

// The larger horizontal gap between a box and what it contains.
export const inset = ([x, , w], [a, , c]) => round(Math.max(Math.abs(a - x), Math.abs(x + w - (a + c))));
