# Components

Each view takes a mutable `ui.View<Msg>`, a stable key, borrowed state, and typed options where useful. Public actions take `move Msg` or a scoped message factory. Keep effects such as persistence, links or clipboard writes in the owning application. Derive controls from the live model so native rendering, scripted input and browser stages stay consistent.

## Input and accessibility

The focus target must own a visible ring. Set `Style.focus_for` on the shape that should outline that action. Named icons and spinners use a semantic group because a bare canvas is a spacer. A checkbox uses `v.describe_switch` and the native lowercase `mixed` value for indeterminate state. Actions that cannot be used must carry `ui.DISABLED`.

Use a native button for the full interactive target. Give icon actions a useful name. Mark visual children decorative. `v.describe_heading()` belongs on a text node and `v.describe_switch(checked)` on a button node. Disabled and pending actions must reject pointer and keyboard input. Announce busy and invalid descriptions alongside the available native flags.

Attach `v.on_key` to the focused control immediately after declaring it. Keep application shortcuts at the root and avoid intercepting editor text. Save exact trigger IDs for overlays. Mount blocking layers last in a viewport-sized stack and route every dismissal through `hero.OverlayState.dismiss`. Test focus restoration and an outside press through the real hit tree.

Preserve the editable text while reporting state. The validation bit `hero.INVALID` is separate from the field value. An editor remains revision-checked even when invalid. Reject old owners and hidden fields. When presenting searches use `hero.command_query_id` for the initial query and `hero.Item { heading: true, … }` for a section label. The section disappears when all its actions are filtered out.

## Color and motion

Use semantic `hero.core.Color` roles and convert `hero.core.RgbaColor` through `hero.ink`. For a translucent CSS paint over a known surface, use `hero.for_blend` to compensate for the GPU's linear blending. Keep native text colors distinct from surface fills.

Use a scoped `v.spring` for shared numerical state or `v.spring_size()` on a fixed-size viewport. Avoid driving the same property through two simultaneous transitions. Indeterminate strokes are the only intentional permanent wake source. Check reduced motion and verify unmounting removes those wakeups.

## New and updated HeroUI 3.2.9 controls

- **Grouped controls**: `hero.toggle_button_group` (`hero.ToggleButtonGroup`, `hero.ToggleGroupEvent`) supports attached/detached layout, horizontal/vertical axes, separators, `icon_only`, and roving arrow/Home/End focus. `hero.disclosure_group` (`hero.DisclosureGroup`, `hero.DisclosureGroupEvent`) coordinates single or multiple expanded panels with Up/Down/Home/End focus. `hero.switch_group` (`hero.SwitchGroup`) arranges switches vertically or horizontally with label, description, error and `hero.INVALID` propagation.
- **Empty states and year selection**: `hero.empty_state` (`hero.EmptyState`) renders centered optional icon, title, description and action slots (transparent by default; `.Default`/`.Secondary`/`.Tertiary` use boxed 24pt padding). `hero.calendar_year_picker` (`hero.CalendarYearPicker`, `hero.YearPickerEvent`, `hero.year_picker_change`) provides a virtualized 3-column grid (1900–2099 default). `hero.calendar_with_year_picker` and `hero.range_calendar_with_year_picker` add a spring-animated header toggle to `hero.calendar` and `hero.range_calendar`.
- **OTP, disclosure and progress**: `hero.input_otp` defaults to `000 - 000` grouping for 6-digit codes; use `hero.input_otp_grouped` to pick an explicit group size (`0` disables separators). Standalone `hero.disclosure` defaults to a 36pt capsule pill trigger (`plain: true` opts out); `hero.accordion` stays borderless/transparent. `disabled` on `hero.Progress` and `hero.ProgressCircle` dims and marks `hero.progress_bar`, `hero.meter` and `hero.progress_circle` disabled for assistive technology.
- **Icon rotation**: Blood 0.0.23's GPU slab (`slab.blood:1290`) disables node rotation (`rotation_supported = false`). Use `hero.hero_icon_rotated` or `hero.paint_icon_rotated` for clockwise vector rotation around the icon center instead of `ui.Style.rotation`.
- **RTL layout**: Blood 0.0.23 `ui.directed_slot` automatically swaps leaf `Style.pad` (`left`/`right`) in RTL, while NOT swapping `CornerRadii` or container `Box.pad`. Keep logical insets on leaf nodes (`button_box`, `text`) so text does not double-flip onto icons, and manually flip `CornerRadii`, horizontal arrow keys, icon rotation angles and container `Box.pad`.

## Collections

Pass all `hero.ListEvent` values to `hero.Collection.apply`. Focus notifications bind the native ring without changing selection. Keep the revision current when changing caller-owned columns or message factories. The collection tracks data replacements, projection changes and selection edits itself.

Retain `hero.Collection` and compiled queries in model state. Per-row membership uses `hero.core.SelectedKeys.contains`. Filter on input changes, keeping the visible index projection separate from the source. Never clone the item or selected set inside a row loop. Supply a memo revision only when it represents every external input and callback. Header, selection, search, scroll or theme changes must invalidate the correct content. See the [performance procedure](../../.claude/skills/performance/SKILL.md).
