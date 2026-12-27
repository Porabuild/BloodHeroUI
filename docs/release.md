# BloodHeroUI v0.2.0

A native, GPU-drawn Charts family: line, area, bar, pie, donut and sparkline, with theme-derived colors, crosshairs and tooltips, legend switches, keyboard reading, spoken summaries and motion on every platform.

## Upgrade Summary

- **Version:** `v0.1.6` → `v0.2.0` ([compare](https://github.com/Porabuild/BloodHeroUI/compare/v0.1.6...v0.2.0))
- **Blood toolchain:** `0.0.23` (unchanged)
- **Package manifests (`package.blood`):** Update `tag: "v0.1.6"` → `tag: "v0.2.0"` for all `hero*` Git dependencies. Package capabilities, FFI flags, and grants are unchanged.
- **Public API delta:** `0` breaking, `62` added, `0` non-breaking changes.

## Breaking Changes

None.

## New

- **`hero.line_chart`:** Added `line_chart`, `area_chart` and `bar_chart` (`.Grouped` or `.Stacked`) with smooth or straight curves, optional points, grid, axes and legend, a hover crosshair and a tooltip. Charts shrink to their container, `stretch` fills it, and `aspect` lets the height follow. Line thickness, bar width, corner radius and gridline count are options. Bars also run sideways with `horizontal`, write their numbers with `values`, and share the plot with any series marked `line: true`. `zoom` lets a reader drag a range, pan it and reset it with pointer, touch or keys.
- **`hero.donut_chart`:** Added `pie_chart` and `donut_chart` with a center total, a readout with each value and share and a legend that recomputes the shares when a slice is hidden.
- **`hero.sparkline`:** Added `sparkline`, a small trend line for rows and stat cards with an optional area and endpoint.
- **`hero.available_width`:** Added `available_width`, which tells a view how wide a child can be before layout runs, and `columns`, which sets charts or cards side by side and drops columns as the container narrows.
- **`hero.ChartData`:** Added `ChartData`, which prepares labels, totals and a spoken summary once so redraws allocate nothing. `ChartData.update` glides to new values, and `NaN` marks a missing point. `with_unit`, `with_titles`, `with_range` and `with_targets` add units, axis titles, a fixed range and reference lines. `with_notes` adds a remark to a category in the tooltip and the spoken readout.
- **`hero.ChartState`:** Added `ChartState` and `ChartEvent`. One event covers pointer hover, touch scrubbing, arrow keys, Home, End, Page Up, Page Down, Escape and the legend switches. It also carries the zoomed range, which your own buttons can set.
- **`hero.theme.Theme.chart`:** Added eight chart colors derived from the active preset in OKLCH. Blood Red and Rose use their own warm order. Tests pin the values in both appearances.
- **`hero.core.ChartScale`:** Added tested chart math in `hero.core`: round axis steps, value formatting and curves that never overshoot a data point.
- **`scripts/wasm_triangles.py`:** Added triangle drawing to the staged Wasm renderer for WebGPU and Canvas 2D. Blood 0.0.23 leaves it out, which would hide area fills, bars and slices in a browser. Sites that host the gallery must also serve the new `triangles.js`.

## Changed

- **`gallery/demos/charts.blood`:** Added a Charts category with six live demos, 23 examples and two state scenes. The gallery now has 80 components and 207 scenes.
- **`scripts/audit_states_motion.mjs`:** Extended the Wasm motion audit to every chart entrance, legend switch and data change, and to triangle geometry.

## Public API Diff (`v0.1.6` → `v0.2.0`)

### Added (62)

- **hero (42):** `hero.BarLayout`, `hero.CHART_LIMIT`, `hero.Chart`, `hero.ChartData`, `hero.ChartData.category`, `hero.ChartData.len`, `hero.ChartData.name`, `hero.ChartData.new`, `hero.ChartData.note`, `hero.ChartData.series`, `hero.ChartData.set_notes`, `hero.ChartData.set_range`, `hero.ChartData.set_targets`, `hero.ChartData.summary`, `hero.ChartData.text`, `hero.ChartData.update`, `hero.ChartData.value`, `hero.ChartData.with_notes`, `hero.ChartData.with_range`, `hero.ChartData.with_targets`, `hero.ChartData.with_titles`, `hero.ChartData.with_unit`, `hero.ChartEvent`, `hero.ChartSeries`, `hero.ChartState`, `hero.ChartState.apply`, `hero.ChartState.is_visible`, `hero.ChartState.is_zoomed`, `hero.ChartState.new`, `hero.ChartState.window`, `hero.ChartTarget`, `hero.Columns`, `hero.Pie`, `hero.Sparkline`, `hero.area_chart`, `hero.available_width`, `hero.bar_chart`, `hero.columns`, `hero.donut_chart`, `hero.line_chart`, `hero.pie_chart`, `hero.sparkline`
- **hero.core (16):** `hero.core.ChartCurve`, `hero.core.ChartFormat`, `hero.core.ChartFormat.text`, `hero.core.ChartFormat.text_with`, `hero.core.ChartScale`, `hero.core.ChartScale.nice`, `hero.core.ChartScale.ratio`, `hero.core.ChartScale.tick`, `hero.core.ChartScale.ticks`, `hero.core.ChartScale.within`, `hero.core.chart_band`, `hero.core.chart_end_tangent`, `hero.core.chart_hermite`, `hero.core.chart_hermite_slope`, `hero.core.chart_nearest`, `hero.core.chart_tangent`
- **hero.theme (4):** `hero.theme.CHART_COLORS`, `hero.theme.Theme.chart`, `hero.theme.Theme.chart_grid`, `hero.theme.Theme.chart_wash`
