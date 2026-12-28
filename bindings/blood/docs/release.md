# PoraUI v0.2.0

A native, GPU-drawn Charts family: line, area, bar, pie, donut, radar, radial and sparkline, with theme-derived colors, crosshairs and tooltips, legend switches, keyboard reading, spoken summaries and motion on every platform.

## Upgrade Summary

- **Version:** `v0.1.6` → `v0.2.0` ([compare](https://github.com/Porabuild/PoraUI/compare/v0.1.6...v0.2.0))
- **Blood toolchain:** `0.0.23` → `0.0.25` (update `workspace.blood` toolchain)
- **Package manifests (`package.blood`):** Update `tag: "v0.1.6"` → `tag: "v0.2.0"` for all `hero*` Git dependencies. Manifest changes: `poraui` (added deps: `Dep { name: "motion", source: .Blood }`).
- **Public API delta:** `1` breaking, `70` added, `0` non-breaking changes.

## Breaking Changes

- **`workspace.blood`:** Updated the pinned Blood toolchain from `0.0.23` to `0.0.25`, added the split `motion` package dependency to `poraui` (`packages/components/package.blood`) and `gallery`, and migrated spring tokens and curves from `ui.motion.*` to `motion.*` (`ui.motion.Track` remains in `ui`). **Migration:** Install Blood `0.0.25`, update `workspace.blood` to `toolchain: "0.0.25"`, and run `blood pkg update` (or `blood pkg lock` for new projects).
- **`poraui.theme_spec`:** Removed `poraui.theme_spec` because Blood `0.0.24`/`0.0.25` removed `ui.tokens.ThemeSpec` from `ui.tokens`. **Migration:** Use `poraui.ui_theme(t)` for `ui.Theme` or `poraui.kit(t)` for `ui.tokens.Theme` instead of `poraui.theme_spec(t)`.

## New

- **`poraui.line_chart`:** Added `line_chart`, `area_chart` and `bar_chart` with smooth, straight or stepped curves, optional points, grid, axes and legend, a hover crosshair and a tooltip. `stack` adds series up or stretches every category to 100%. Charts shrink to their container, `stretch` fills it, and `aspect` lets the height follow. Line thickness, bar width, corner radius and gridline count are options. Bars also run sideways with `horizontal` and share the plot with any series marked `line: true`. `values` writes the numbers on bars and lines, and `dashed: true` marks a forecast. `zoom` lets a reader drag a range, pan it and reset it with pointer, touch, wheel or keys, sideways bars included.
- **`poraui.donut_chart`:** Added `pie_chart` and `donut_chart` with a center total, a readout with each value and share, optional labels on the slices and a legend that recomputes the shares when a slice is hidden.
- **`poraui.radar_chart`:** Added `radar_chart`, which compares a few shapes across three or more measures. The grid is straight or round, with optional numbers on its rings.
- **`poraui.radial_chart`:** Added `radial_chart` for progress rings, concentric rings and gauges. `sweep` opens the ring into a gauge or a half circle, and the center reads out the value.
- **`poraui.sparkline`:** Added `sparkline`, a small trend line for rows and stat cards with an optional area and endpoint.
- **`poraui.available_width`:** Added `available_width` and `available_height`, which tell a view how much room a child has before layout runs. `height: poraui.FILL` makes a chart fill its panel. `columns` sets charts or cards side by side and drops columns as the container narrows.
- **`poraui.ChartData`:** Added `ChartData`, which prepares labels, totals and a spoken summary once so redraws allocate nothing. `ChartData.update` glides to new values, and `NaN` marks a missing point. `with_unit`, `with_titles`, `with_range` and `with_targets` add units, axis titles, a fixed range and reference lines. `with_notes` adds a remark to a category in the tooltip and the spoken readout. `with_colors` gives a slice or ring its own color.
- **`poraui.ChartState`:** Added `ChartState` and `ChartEvent`. One event covers pointer hover, touch scrubbing, arrow keys, Home, End, Page Up, Page Down, Escape and the legend switches. It also carries the zoomed range, which your own buttons can set.
- **`poraui.theme.Theme.chart`:** Added eight chart colors derived from the active preset in OKLCH. Every one reaches 3:1 contrast against the surface and the page in both modes, custom accents included. Blood Red and Rose use their own warm order. Tests pin the values in both appearances.
- **`poraui.core.ChartScale`:** Added tested chart math in `poraui.core`: round axis steps, value formatting and curves that never overshoot a data point.
- **`scripts/wasm_triangles.py`:** Added triangle drawing to the staged Wasm renderer for WebGPU and Canvas 2D. Blood 0.0.25 leaves it out, which would hide area fills, bars and slices in a browser. Sites that host the gallery must also serve the new `triangles.js`.
- **`scripts/build_wasm.py`:** Browser builds now pass Option or Alt along with the wheel, so it zooms a chart there too. Command and Control still zoom the page.

## Changed

- **`gallery/demos/charts.blood`:** Added a Charts category with eight live demos, 37 examples and two state scenes. The gallery now has 82 components and 211 scenes.
- **`scripts/audit_states_motion.mjs`:** Extended the Wasm motion audit to every chart entrance, legend switch and data change, and to triangle geometry.

## Fixed

- **`scripts/build_wasm.py`:** Fixed text in fields being nearly invisible in light mode when the web host runs inside a page. The host used one fixed light color for typed text. It now follows the theme, and the caret follows the preset.
- **`poraui.command_palette`:** Fixed long descriptions in `command_palette`, `dropdown`, `select` and `list_box` running into the next row in a narrow window. They now stay on one line, and still wrap when `row_height` is 60 or more.

## Public API Diff (`v0.1.6` → `v0.2.0`)

### Breaking (1)

- `poraui.theme_spec`: removed public `fn`

### Added (70)

- **hero (50):** `poraui.CHART_LIMIT`, `poraui.Chart`, `poraui.ChartData`, `poraui.ChartData.category`, `poraui.ChartData.len`, `poraui.ChartData.name`, `poraui.ChartData.new`, `poraui.ChartData.note`, `poraui.ChartData.series`, `poraui.ChartData.set_colors`, `poraui.ChartData.set_notes`, `poraui.ChartData.set_range`, `poraui.ChartData.set_targets`, `poraui.ChartData.summary`, `poraui.ChartData.text`, `poraui.ChartData.update`, `poraui.ChartData.value`, `poraui.ChartData.with_colors`, `poraui.ChartData.with_notes`, `poraui.ChartData.with_range`, `poraui.ChartData.with_targets`, `poraui.ChartData.with_titles`, `poraui.ChartData.with_unit`, `poraui.ChartEvent`, `poraui.ChartSeries`, `poraui.ChartState`, `poraui.ChartState.apply`, `poraui.ChartState.is_visible`, `poraui.ChartState.is_zoomed`, `poraui.ChartState.new`, `poraui.ChartState.window`, `poraui.ChartTarget`, `poraui.Columns`, `poraui.FILL`, `poraui.Pie`, `poraui.Radar`, `poraui.Radial`, `poraui.Sparkline`, `poraui.Stacking`, `poraui.area_chart`, `poraui.available_height`, `poraui.available_width`, `poraui.bar_chart`, `poraui.columns`, `poraui.donut_chart`, `poraui.line_chart`, `poraui.pie_chart`, `poraui.radar_chart`, `poraui.radial_chart`, `poraui.sparkline`
- **poraui.core (16):** `poraui.core.ChartCurve`, `poraui.core.ChartFormat`, `poraui.core.ChartFormat.text`, `poraui.core.ChartFormat.text_with`, `poraui.core.ChartScale`, `poraui.core.ChartScale.nice`, `poraui.core.ChartScale.ratio`, `poraui.core.ChartScale.tick`, `poraui.core.ChartScale.ticks`, `poraui.core.ChartScale.within`, `poraui.core.chart_band`, `poraui.core.chart_end_tangent`, `poraui.core.chart_hermite`, `poraui.core.chart_hermite_slope`, `poraui.core.chart_nearest`, `poraui.core.chart_tangent`
- **poraui.theme (4):** `poraui.theme.CHART_COLORS`, `poraui.theme.Theme.chart`, `poraui.theme.Theme.chart_grid`, `poraui.theme.Theme.chart_wash`
