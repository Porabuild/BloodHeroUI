# Components

Each view takes a mutable `ui.View<Msg>`, a stable key, borrowed state, and typed options where useful. Public actions take `move Msg` or a scoped message factory. Keep effects such as persistence, links or clipboard writes in the owning application. Derive controls from the live model so native rendering, scripted input and browser stages stay consistent.

## Input and accessibility

The focus target must own a visible ring on non-text controls. Set `Style.focus_for` on the shape that should outline that action. Editable text fields intentionally omit `focus_for` in Blood 0.0.23 because the engine's `focus_is_visible` returns `true` for editable fields even on pointer clicks (see **U2** below). Named icons and spinners use a semantic group because a bare canvas is a spacer. A checkbox uses `v.describe_switch` and the native lowercase `mixed` value for indeterminate state. Actions that cannot be used must carry `ui.DISABLED`.

Use a native button for the full interactive target. Give icon actions a useful name. Mark visual children decorative. `v.describe_heading()` belongs on a text node and `v.describe_switch(checked)` on a button node. Disabled and pending actions must reject pointer and keyboard input. Announce busy and invalid descriptions alongside the available native flags.

Attach `v.on_key` to the focused control immediately after declaring it. Keep application shortcuts at the root and avoid intercepting editor text. Save exact trigger IDs for overlays. Mount blocking layers last in a viewport-sized stack, route keyboard dismissals through `hero.OverlayState.dismiss`, and route pointer dismissals through `hero.OverlayState.dismiss_quiet` (avoiding **U1** click focus rings; `hero.PickerEvent.Dismiss` and `hero.DateEvent.Dismiss` handle this automatically for pickers and date popovers). Test focus restoration and an outside press through the real hit tree.

Preserve the editable text while reporting state. The validation bit `hero.INVALID` is separate from the field value. An editor remains revision-checked even when invalid. Reject old owners and hidden fields. When presenting searches use `hero.command_query_id` for the initial query and `hero.Item { heading: true, … }` for a section label. The section disappears when all its actions are filtered out.

## Color and motion

Use semantic `hero.core.Color` roles and convert `hero.core.RgbaColor` through `hero.ink`. For a translucent CSS paint over a known surface, use `hero.for_blend` to compensate for the GPU's linear blending. Keep native text colors distinct from surface fills.

Use a scoped `v.spring` for shared numerical state or `v.spring_size()` on a fixed-size viewport. Avoid driving the same property through two simultaneous transitions. Indeterminate strokes are the only intentional permanent wake source. Check reduced motion and verify unmounting removes those wakeups.

## New and updated HeroUI 3.2.9 controls

- **Grouped controls**: `hero.toggle_button_group` (`hero.ToggleButtonGroup`, `hero.ToggleGroupEvent`) supports attached/detached layout, horizontal/vertical axes, separators, `icon_only`, and roving arrow/Home/End focus. `hero.disclosure_group` (`hero.DisclosureGroup`, `hero.DisclosureGroupEvent`) coordinates single or multiple expanded panels with Up/Down/Home/End focus. `hero.switch_group` (`hero.SwitchGroup`) arranges switches vertically or horizontally with label, description, error and `hero.INVALID` propagation.
- **Empty states and year selection**: `hero.empty_state` (`hero.EmptyState`) renders centered optional icon, title, description and action slots (transparent by default; `.Default`/`.Secondary`/`.Tertiary` use boxed 24pt padding). `hero.calendar_year_picker` (`hero.CalendarYearPicker`, `hero.YearPickerEvent`, `hero.year_picker_change`) provides a virtualized 3-column grid (1900–2099 default). `hero.calendar_with_year_picker` and `hero.range_calendar_with_year_picker` add a spring-animated header toggle to `hero.calendar` and `hero.range_calendar`.
- **OTP, disclosure and progress**: `hero.input_otp` defaults to `000 - 000` grouping for 6-digit codes; use `hero.input_otp_grouped` to pick an explicit group size (`0` disables separators). Standalone `hero.disclosure` defaults to a 36pt capsule pill trigger (`plain: true` opts out); `hero.accordion` stays borderless/transparent. `disabled` on `hero.Progress` and `hero.ProgressCircle` dims and marks `hero.progress_bar`, `hero.meter` and `hero.progress_circle` disabled for assistive technology.
- **Icon rotation**: Blood 0.0.23's GPU slab (`slab.blood:1290`) disables node rotation (`rotation_supported = false`). Use `hero.hero_icon_rotated` or `hero.paint_icon_rotated` for clockwise vector rotation around the icon center instead of `ui.Style.rotation`.
- **RTL layout**: Blood 0.0.23 `ui.directed_slot` automatically swaps leaf `Style.pad` (`left`/`right`) in RTL, while NOT swapping `CornerRadii` or container `Box.pad`, and skips mirroring `text_align` when explicitly set (**U5**). Keep logical insets on leaf nodes (`button_box`, `text`) so text does not double-flip onto icons, and manually flip `CornerRadii`, explicit `text_align`, horizontal arrow keys, icon rotation angles and container `Box.pad`.
- **v0.1.3 control contracts**: `hero.Alert` `radius` is `Option<f32> = .None` (defaults to `t.capped(t.radius * 3.0)` so `Base radius` propagates automatically). `hero.Card` `clip: bool = false` lets cards clip rounded children when needed (kept `false` by default so focus rings and shadows stay visible). `hero.accordion_with_focus` adds ArrowDown/ArrowUp/Home/End roving focus alongside `hero.accordion`. `hero.combo_box` uses a `width - 32 pt` editable leaf plus a separate `28 × 28` chevron toggle button. `hero.search_field` switches to a non-overlapping row when non-empty and enabled so clicking `×` never hits the `<input>` overlay. `hero.color_area` paints a single opaque `48 × 4` vertical gradient plane (no bottom-corner AA bleed), and `hero.color_slider` uses 12 overlapping HSB bands with concentric `thumb_r = 10.0` travel.

## Upstream Blood 0.0.23 engine limits (`U1–U6`)

These six behaviors are confirmed in the pinned Blood 0.0.23 packages and cannot be fixed purely inside BloodHeroUI:

- **U1 (`cmds.focus` forces keyboard modality)**: `ui/routing/ephemera.blood:291-298` (`Ephemera.focus_to`) unconditionally sets `e.pointer_focus = false`, so every `cmds.focus(...)` call (`ui/step.blood:551-569, 3583-3590`) shows a keyboard ring after mouse clicks. *Workaround*: gate `cmds.focus` to keyboard input only (`hero.OverlayState.dismiss_quiet`, `from_key`, `focus_target`).
- **U2 (Editable fields show GPU focus ring on click)**: `ui/routing/projection.blood:924-932` (`focus_is_visible`) returns `true` whenever `field_flags(decl, i).1` is true, ignoring `eph.pointer_focus`. *Workaround*: omit `focus_for` on editable text fields.
- **U3 (Hardcoded focus ring ink and geometry)**: `ui/gpu/encode.blood:487,925-928` always emits `FOCUS_OUTSET = 3.5`, `border_w = 1.5`, and `theme_palette(theme).text` at `0.80` alpha, ignoring `t.focus`.
- **U4 (Scalar `border_w`, no `pressed_scale` or `text_decoration`)**: `ui/slab/slab.blood:372` supports only a uniform `border_w: f32` (no per-side borders; outline `hero.button_group` works around this with a single outer border and internal hairlines). `ui/slab/slab.blood:404-415` has no `pressed_scale` or `text_decoration`.
- **U5 (`directed_slot` skips explicit RTL `text_align`)**: `ui/view.blood:565-575` only mirrors `.Left` to `.Right` when `st.text_align == .None`. *Workaround*: pass `if v.rtl() { .Right } else { .Left }` explicitly.
- **U6 (`ui.kit.switch` black thumb on crimson track in light mode)**: `pkg/ui/kit/switch.blood:94-97` sets `thumb_color = t.text` from `kit_theme(.Light)` → `ui.Theme.light()` (`view.blood:3138-3148`, `text: 0x18181b` vs `accent: 0xdc2626`, `1.66:1`). `ui.tokens.Theme` only has `.Dark | .Light`, so `hero.kit(t)` cannot change only the switch thumb without flipping every `ui.kit` widget dark.

## Collections

Pass all `hero.ListEvent` values to `hero.Collection.apply`. Focus notifications bind the native ring without changing selection. Keep the revision current when changing caller-owned columns or message factories. The collection tracks data replacements, projection changes and selection edits itself.

Retain `hero.Collection` and compiled queries in model state. Per-row membership uses `hero.core.SelectedKeys.contains`. Filter on input changes, keeping the visible index projection separate from the source. Never clone the item or selected set inside a row loop. Supply a memo revision only when it represents every external input and callback. Header, selection, search, scroll or theme changes must invalidate the correct content. See the [performance procedure](../../.claude/skills/performance/SKILL.md).
