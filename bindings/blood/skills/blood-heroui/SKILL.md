---
name: blood-heroui
description: Build and verify Blood desktop or WebAssembly views using BloodHeroUI components, semantic themes, controlled input, Lucide icons and the headless harness.
---

# BloodHeroUI

Use this skill when the app depends on `hero` or the user requests BloodHeroUI. The public namespace is `hero`. Blood resolves qualified names without imports. Use the consumer's toolchain and lockfile. The reference targets 0.0.25.

## Establish the call shape

- Inspect `package.blood`. A typical app consumes `hero.core`, `hero.theme` and `hero` from the same Git tag. The [manifest example](https://github.com/Porabuild/BloodHeroUI#use-the-library) includes the host callback grant.
- Read `blood map --sig --docs 'hero.*'` and `blood show --docs hero.Button` in the consumer workspace. The [short reference](https://porabuild.com/bloodheroui/llms.txt) indexes the components. The [full reference](https://porabuild.com/bloodheroui/llms-full.txt) includes complete apps.
- A minimal app keeps input state in the model and emits into the current view.

```blood
namespace sample_switch

@derive(Copy)
priv enum Msg { Act }
priv struct Model {
    theme: hero.theme.Theme
    on: bool = false
}

priv fn draw(s: Model, mut v: ui.View<Msg>) {
    let t = s.theme
    hero.page(mut v, "page", t) { mut v =>
        v.col("sample", ui.Box { w: .Fixed(360.0), gap: 12.0, align: .Center }) { mut v =>
            hero.switch(mut v, "lights", "Studio lights", s.on, t, hero.Choice { color: .Success }, Msg.Act)
        }
    }
}

priv fn on(mut s: Model, move msg: Msg, mut _cmds: ui.Cmds<Msg>) {
    match msg { .Act => s.on = !s.on }
}

/// Open this example.
pub fn main() -> u8 {
    provide { ui.WindowHost } {
        let model = Model { theme: hero.theme.Theme.skin(.Dark, .BloodRed) }
        ui.app.run("BloodHeroUI", 560.0, 480.0, move model, draw, on)
    }
}
```

## Keep the app in control

Resolve `hero.theme.ThemeDocument` on model changes. `hero.core.Color` describes intent. `hero.core.RgbaColor` is a linear pixel. Convert with `hero.ink` when using a Blood style. For glyphs use `hero.hero_icon` with a named Lucide variant (or `hero.hero_icon_rotated` / `hero.paint_icon_rotated` for rotation, since Blood 0.0.25 sets `rotation_supported = false` in its GPU slab). Supply a real label on the action around a decorative icon.

The library exposes 82 components across seven families, including `hero.toggle_button_group`, `hero.disclosure_group`, `hero.switch_group`, `hero.empty_state`, and `hero.calendar_year_picker` (plus `hero.calendar_with_year_picker` and `hero.range_calendar_with_year_picker`). `hero.input_otp` defaults to `000 - 000` grouping for 6 digits (`hero.input_otp_grouped` customizes group size). Standalone `hero.disclosure` defaults to a 36pt capsule pill trigger (`plain: true` opts out). `hero.progress_bar`, `hero.meter`, and `hero.progress_circle` support `disabled: true`.

In RTL layouts, Blood 0.0.25 `ui.directed_slot` mirrors leaf `Style.pad` automatically but does NOT mirror `CornerRadii`, container `Box.pad`, or explicit `text_align` (**U5**); keep logical insets on leaves and flip `CornerRadii`, explicit `text_align`, horizontal arrow keys, icon rotation, and container `Box.pad` explicitly.

In v0.1.4–v0.1.6, `hero.alert_with_action` adds an inline right-aligned action slot inside `hero.Alert` cards, `hero.Alert` `radius` is `Option<f32> = .None` (defaults to `t.capped(t.radius * 3.0)`), `hero.Card` `clip: bool = false` allows rounded child clipping, `hero.accordion_with_focus` adds ArrowDown/ArrowUp/Home/End roving focus, `hero.CalendarYearPicker` `height` defaults to `224.0`, light-mode disabled `hero.button` variants maintain readable contrast (`>= 3.5:1`), solid `button_group`/unselected `toggle_button_group`/`range_calendar` paint unified backing quads (zero 1px seams), `hero.range_calendar` keeps 0pt dead hover gap between week rows, `hero.list_box` separates non-table rows by `4pt`, horizontal `hero.tabs` keeps identical height across pill and underline variants, `hero.progress_circle` keeps its text readout steady during arc motion, `hero.command_palette` renders a concentric rounded search bar, and `hero.core.inter_advance_bytes` / `hero.core.inter_advance_str` supply zero-alloc proportional Inter glyph advances for Wasm `InterText` and `NoHostText` fallbacks. Editable text fields intentionally omit `focus_for` (**U2**), and pointer dismissals use `hero.OverlayState.dismiss_quiet`, `hero.PickerEvent.Dismiss`, or `hero.DateEvent.Dismiss` (**U1**). Known upstream Blood 0.0.25 limits **U1–U8** (including **U6**, `ui.kit.switch` rendering a dark thumb on crimson in light mode) are documented in `docs/agents/components.md`.

Charts are `hero.line_chart`, `hero.area_chart`, `hero.bar_chart`, `hero.pie_chart`, `hero.donut_chart`, `hero.radar_chart`, `hero.radial_chart` and `hero.sparkline`. Build a `hero.ChartData` when the data changes and keep it in the model beside a `hero.ChartState`. Apply every `hero.ChartEvent` with `s.chart.apply(event)`. Call `hero.ChartData.update` to glide to new values. Pass `NaN` for a missing point. Series take theme colors by position, so keep their order stable and set `ChartSeries.color` only to express a status. Add units, axis titles, a fixed range or reference lines with `with_unit`, `with_titles`, `with_range` and `with_targets`. Charts shrink to their container. Pass `stretch: true` to fill it, `height: hero.FILL` to fill a panel, and place side-by-side charts in `hero.columns` rather than a row. `stack: .Sum` stacks bars or areas and `stack: .Share` stretches them to 100%. Use `curve: .Step` for prices and limits, and `dashed: true` on a `ChartSeries` for a forecast. For a gauge, pass one category to `hero.radial_chart` with `sweep: 270.0` and set the full value with `with_range`. For bars, `horizontal: true` suits long names, `values: true` writes the numbers, and `line: true` on a `ChartSeries` draws it over the bars. `zoom: true` adds range selection to line, area and upright bar charts, and `.Zoom { from, to, glide: true }` sets the range from a button. Add a remark to a category with `with_notes`.

Use stable keys. Pass `move Msg` once, or a scoped factory when the control emits user input. For lists, keep `hero.Collection` in the model. Call search on query edits and apply its events with the same command sink. A memo revision must cover configuration, callbacks and external row data.

Mount overlays after regular content inside a viewport stack. Record the trigger, call `hero.OverlayState.show`, route keyboard dismissal through `hero.OverlayState.dismiss`, and route pointer dismissal through `hero.OverlayState.dismiss_quiet`. Keep URL opening, network effects and persistence in the application.

## Verify the result

Run a focused guard test. Exercise pointer, Tab, arrow navigation, Escape and disabled behavior as appropriate. For a visual change, inspect a native screenshot in both appearances. Use `hero.scene.Harness` for layout and routing without OS capabilities. Add `hero.capture` for GPU captures, scripts and video. Copy the [tested manifest](https://porabuild.com/bloodheroui/agent-files/installation.md) for your tier. Run `blood check`, `blood lint` and the app build before shipping.
