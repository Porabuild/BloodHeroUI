# Workflow

Pin the compiler with `workspace.blood`. A typical shell uses `export BLOOD_DB="$(mktemp -d)/store" BLOOD_JOBS=3 BLOOD_THREADS=3`. Keep that directory for the session. Fetch packages once with `blood pkg fetch` and bind the workspace with `blood load .`.

Components live in `hero`. Use `hero.core` for data and math, `hero.theme` for tokens, `hero.scene` for headless tests, `hero.capture` for recording and `hero.terminal` for the optional pane adapter. Git dependencies must own the namespaces they declare. Core and theme need neither FFI nor OS capabilities. Only executable entry points provide the OS and window layers. Keep PTY, HTTP and transport grants on the optional terminal path. See [installation](installation.md) for the corresponding Git manifests.

## Change and verify

- For a source change, run `blood test --guard path/to/file_tests.blood` and the corresponding `blood check` and `blood lint` targets.
- For dates, filtering or color math, add seeded property cases and run `python3 scripts/fuzz.py --cases 512`. The native guard and VM tape provider are separate compiler modes.
- For a dependency change, run `python3 scripts/check_consumer.py` to install each tier from Git into an unrelated directory. Add `--published` to verify the remote tag after release.
- For public APIs, document the declaration, fields and defaults. Update `scripts/snippets.py` and `docs/catalog.json` if the call shape changes. Regenerate with `python3 scripts/docs.py` and run `python3 scripts/docs.py --check --link`.
- For tokens, edit `scripts/theme_tokens.py` and regenerate (dark `overlay_hairline` is `0.10`, dark `surface_ring` is `0.07`, and `Theme.soft_foreground` binary-searches dark inks to `>= 4.5:1` across all 7 presets × vibrant modes). For icons, regenerate from `assets/lucide` with `scripts/sync_lucide.py`. Use `hero.hero_icon_rotated` or `hero.paint_icon_rotated` when rotating glyphs because Blood 0.0.23 disables node rotation on GPU backends (`rotation_supported = false`). Preserve notices and verify both generators with `--check`.
- For the gallery, edit its demos and update `scripts/scenes.py` before regenerating (currently 74 components and 192 scenes). Check the entire binary registry against the declared scenes.
- Before changing focus, borders, RTL text alignment or `ui.kit` interop, review the six proved upstream Blood 0.0.23 engine limits (`U1–U6`) in [components](components.md#upstream-blood-0023-engine-limits-u1u6).
- Before a release, run the workspace guard, lint, check, native builds and Wasm verification. Archive measurements from each actual host. Review [the platform notes](../platforms.md).

## Mandatory Parity & Anti-Blindspot Gates (Beyond Static Rest Frames)

Static rest-state screenshots miss hover geometry, mid-animation overlap, corner AA fringing, and SPA viewport regressions. Every UI change and release pass must verify all five dynamic axes:

1. **Interactive hover, multi-select & variant-toggle parity:** Run `python3 scripts/audit_parity.py --bin ./gallery-app --out /tmp/audit --jobs 4` (parallelized across 4 workers) to capture and inspect *hovered* crops (`accordion`, `toolbar`, `list_box` multi-select, `tabs` pill vs underline, `command-palette-open`), `overlays` shell dropdown without blur/tray, mid-animation strips (`progresscircle`, `pagination`, `toast`), and rendered `ColorArea` bottom-corner pixel checks (`maxRGB <= 35`). Verify multi-selected adjacent rows keep HeroUI's `4pt` gap (`list_box_tests.blood`), variant toggles (`tabs` pill ↔ underline) keep `0.0pt` height drift (`buttons_tests.blood`), and pointer sweeps across calendar week rows have `0pt` dead hover gap (`calendar_year_picker_tests.blood`).
2. **Mid-animation frame checks (16ms–200ms, never settled-only):** Never put `transition` on dynamically-keyed layout-shifting controls (`pagination` page buttons) or `fade_exit: true` on stacked items with canvas icons (`toast`) or `slide_text` on updating counters (`progress_circle`). Inspect mid-transition frames (`t = 32ms, 64ms, 128ms`) whenever motion or dynamic lists change.
3. **Pixel-edge & Wasm text-wrap verification:** Do not rely solely on scene-slab assertions for rounded clips or Wasm text. Verify actual rendered pixels at rounded corners (catching dual-pass SDF `α(1-α)` fringing like `color_area` bottom corners) and verify centered/RTL multiline `paintLines` wrapping in `scripts/check_wasm.mjs` (`focused:emptystate`).
4. **Full-shell gallery & SPA navigation torture test:** Exercise the full `?category=*` shell pages (including clicking `Overlays` pickers, `Navigation` tabs/accordion/pagination, `Colors`, `Dates`) AND drive client-side SPA navigation across 5+ component routes in Playwright (`Porabuild/website/tests/bloodheroui.spec.ts`) asserting `#surface` matches `.viewport` (`±2px`, never shrunk to `300×150` after garage `moveBefore`).
5. **Single live renderer on website:** Keep interactive previews, stacked component examples, `/docs/examples`, and `/docs/components` tiles 100% Wasm-rendered (live iframe + `captureBatch` stills + themed loading skeleton) with zero static macOS PNG swaps.

The web documentation consumes the compiler-derived catalog. Use `python3 scripts/stage_site.py --site ../porabuild-website --docs` to refresh the raw text endpoints, manifest, program sources, checksums and catalog. Keep real screenshots distinct from reference captures.
