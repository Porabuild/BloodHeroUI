# PoraUI v0.6.0

Closes the highest-impact component, accessibility, localization, and overlay adoption gaps with decoupled Menu/ContextMenu/Submenu, NavRow, auto-height custom Disclosure/DisclosureGroup, Text truncation/tabular digits, localized poraui.Strings, InlineAlert live roles, Modal/Drawer/Popover parity, rich Chip/StatusDot/Card/Tabs/AlertDialog/TooltipState/CopyButton/Progress/CommandPalette, SettingsRow, SplitButton, Heatmap chart, and full Lucide 1.98.0 sync across all 368 vendored icons.

## Upgrade Summary

- **Version:** `v0.5.0` → `v0.6.0` ([compare](https://github.com/Porabuild/PoraUI/compare/v0.5.0...v0.6.0))
- **Blood toolchain:** `0.0.30` (unchanged)
- **Package manifests (`package.blood`):** Update `tag: "v0.5.0"` → `tag: "v0.6.0"` for all `poraui*` Git dependencies. Package capabilities, FFI flags, and grants are unchanged.
- **Public API delta:** `0` breaking, `104` added, `65` non-breaking changes.

## Breaking Changes

None.

## New

- **Decoupled Menu, ContextMenu & Submenu:** Added a decoupled floating menu and context-menu family anchored to either a `Rect` or viewport `Point`, supporting composable sections, separators, action/checkbox/radio items (`stays_open`, `tone`, `disabled`, `shortcut`), custom leading/trailing slots, hover-flyout and compact-sheet drill-down submenus, full keyboard navigation (`Up`/`Down`/`Home`/`End`/`Right`/`Left`/`Escape`), right-click + `Shift+F10` trigger helper, `fade_exit: false` instant unmount, and reduced-motion support.
- **NavRow / ListItem action row primitive:** Added `poraui.nav_row`, `poraui.nav_row_slots`, and `poraui.nav_row_with_actions` as a single semantic hit-target row primitive with `Sm`/`Md` densities, distinct rest/hover/pressed/active/selected/disabled states, inset `:focus-visible` ring (zero click focus-ring leak), reduced-motion-aware `press_scale`, truncated start-aligned labels, optional subtitles/hints, and hover-revealed secondary actions.
- **Localized Strings table (poraui.Strings):** Added `poraui.Strings` with English defaults and `*_localized` entry points across forms, lists, overlays, pickers, alerts, empty states, and toasts so caller-supplied translations replace all built-in English UI and accessibility labels.
- **StatusDot, removable Chip & wrapping TagGroup:** Added `poraui.status_dot` with reduced-motion-aware pulse halo (`decorative()` when unnamed, `READ_ONLY` when named), `poraui.removable_chip` with accessible trailing remove button and `ChipSize.Xs` (18pt / 10pt), and `poraui.tag_group_with` for automatic multi-row wrapping.
- **CopyButton, SplitButton, SettingsRow & Heatmap chart:** Added `poraui.copy_button` (swapping `.Copy`/`.Check` with success tint and polite live announcement), `poraui.split_button` (paired primary + chevron menu button with shared `ButtonEdge` and divider), `poraui.toolbar_with` (`Elevated`/`Flat`/`Pill`), responsive `poraui.setting_row` / `poraui.switch_row` (auto-stacking below 420pt), and the `poraui.heatmap` calendar activity chart with 5-level OKLab intensity ramp, keyboard cell navigation, hover readout, and legend.
- **TooltipState dwell/cooldown timer machine:** Added `poraui.TooltipState` and `poraui.tooltip_trigger` honoring `Theme.tooltip_delay_ms`, `tooltip_close_delay_ms`, and `tooltip_cooldown_ms` for consistent hover dwell, warm cooldown, and immediate keyboard focus reveal.
- **GroupedList, StackedMeter & Collection.replace_preserving_view:** Added `poraui.grouped_list` for flat hairline divided rows, `poraui.stacked_meter` for multi-segment proportional gauges, `poraui.progress_circle_with_center` for custom center content, and `poraui.Collection.replace_preserving_view` to preserve active row and scroll offset across async list refreshes.

## Changed

- **Auto-height & custom-header Disclosure / DisclosureGroup:** Extended `poraui.Disclosure` and `poraui.DisclosureGroup` with `auto_height`, `chevron` placement (`Leading`/`Trailing`/`HoverOnly`/`None`), instant reduced-motion chevron snapping, `poraui.disclosure_custom`, and closure-bodied `poraui.disclosure_group_with`.
- **Text truncation, tabular digits, heading & code extensions:** Extended `poraui.Text` with `truncate` (`Wrap`/`Clip`/`EllipsisEnd`/`EllipsisStart`), `max_lines`, `tabular_digits`, `letter_spacing`, and `trim` while preserving the full untruncated string for assistive technology; added wrapping/aligned `poraui.heading_box` (with `poraui.heading` delegating) and `poraui.code_sized` (with `poraui.code` delegating).
- **Input, SearchField, NumberField & InlineAlert parity:** Extended `poraui.Input` with `mono`, `align`, and `borderless`; added `input_named`, `input_with_events` (`on_enter`/`on_blur`/`on_escape`), `search_field_named`, and `number_field_with` (`decrease_label`/`increase_label`/`show_steppers`); stabilized clearable/search container trees across empty/non-empty toggles; and extended `poraui.InlineAlert` with `role: LiveRole`, `layout`, `flat_single_line`, and default `tone` surface derivation.
- **Modal, Drawer, Popover, AlertDialog, CommandPalette & ToastRegion parity:** Extended `Panel` (keeping `@derive(Copy)`) with `immediate_focus`, `header_icon_color`, `swipe_to_dismiss`, `drag_threshold`, `corner_radii`, full-viewport safe-area insets on side drawers, and `modal_with_subtitle` / `drawer_with_subtitle`; extended `Popover` and `TooltipMetrics` with `fade_exit` (preserving entrance curves), `gap`, `auto_height` (bottom-aligned above anchor on `Top*` and flipped placements), `frost`, `bordered`, and `elevation`; extended `AlertDialog` with `panel`, `icon`, `tone`, `cancel_variant`, `pending`, `disabled`, and `alert_dialog_with_body`; added composable `command_palette_with` slots with `CommandPalette.strings`; and added responsive `ToastRegion` + `toast_region_with_actions`.
- **Rich Chip, Card, Tabs, Progress, Table, Kbd, Button & ToggleButtonGroup extensions:** Extended `Chip` (`radius`/`bordered`/`tint`/`dot`/`chip_size`), `Card` (`elevated: false` flat hairline mode, `radius`/`insets`/`border_box_inset`/`orientation`), `Tabs` (icon/hint badges, unlimited tabs, `label`/`full_width`/`scrollable`/`closable`/`active_face`/`separators` + `tabs_custom` with Delete and middle-click), `Progress`/`ProgressCircle` (fill sizing, custom colors, `animated`/`zero_dot`), `Table` (`TableAlign.Right`, `table_with_cells` + row actions), `Kbd` (`Sm`/mono/radius via `kbd_with`), `Button.stroke_width`, `ToggleButtonGroup` (`min_height`/`read_only`), `Avatar.fill`, `separator_with` (`length`/`color`), and `scroll_shadow_box` (`ui.Sizing.Fill`).
- **Lucide 1.98.0 full icon sync:** Synced all 368 vendored Lucide SVGs in `assets/lucide/` cleanly to upstream Lucide `1.98.0` (preserving all 368 `IconName` variants with zero renames or removals), updated `poraui.theme.LUCIDE_VERSION` to `"1.98.0"`, and regenerated `packages/theme/icons.blood` with updated asset digest verification.

## Fixed

- **SearchField container stability:** Clearable `poraui.input` and `poraui.search_field` now retain a single stable `v.row` container tree when toggling between empty and non-empty values instead of swapping `v.stack` and `v.row`, preventing focus and IME disruption.
- **Drawer full-viewport gutter & reduced-motion overlay transitions:** Honored `Panel.full_viewport` and `safe_*` insets on `.Left`/`.Right`/`.Top`/`.Bottom` drawers without reserving a 32pt gutter, and snapped overlay entrance/exit transitions immediately under reduced motion.

## Public API Diff (`v0.5.0` → `v0.6.0`)

### Added (104)

- **poraui (104):** `poraui.ChipSize`, `poraui.Collection.replace_preserving_view`, `poraui.CommandPalette`, `poraui.DisclosureChevron`, `poraui.Heatmap`, `poraui.HeatmapCell`, `poraui.HeatmapData`, `poraui.HeatmapEvent`, `poraui.HeatmapState`, `poraui.HeatmapState.apply`, `poraui.InputEvents`, `poraui.InputLabels`, `poraui.Kbd`, `poraui.KbdSize`, `poraui.LiveRole`, `poraui.Menu`, `poraui.MenuAnchor`, `poraui.MenuEvent`, `poraui.MenuItem`, `poraui.MenuItemKind`, `poraui.MenuState`, `poraui.MenuState.apply`, `poraui.MenuState.new`, `poraui.MenuState.open_at`, `poraui.MenuTone`, `poraui.MeterSegment`, `poraui.NavRow`, `poraui.NavRowRole`, `poraui.NavRowSize`, `poraui.NumberField`, `poraui.SettingsRow`, `poraui.StatusDot`, `poraui.Strings`, `poraui.Strings.english`, `poraui.TableAlign`, `poraui.TagGroup`, `poraui.ToastRegion`, `poraui.Toolbar`, `poraui.ToolbarVariant`, `poraui.TooltipEvent`, `poraui.TooltipState`, `poraui.TooltipState.apply`, `poraui.TooltipState.new`, `poraui.Truncate`, `poraui.alert_dialog_with_body`, `poraui.alert_localized`, `poraui.code_sized`, `poraui.command_palette_with`, `poraui.context_menu_trigger`, `poraui.copy_button`, `poraui.disclosure_custom`, `poraui.disclosure_group_with`, `poraui.drawer_localized`, `poraui.drawer_with_subtitle`, `poraui.dropdown_localized`, `poraui.empty_state_localized`, `poraui.field_error_localized`, `poraui.form_localized`, `poraui.grouped_list`, `poraui.heading_box`, `poraui.heatmap`, `poraui.input_named`, `poraui.input_with_events`, `poraui.kbd_with`, `poraui.list_box_localized`, `poraui.menu`, `poraui.menu_item`, `poraui.menu_item_custom`, `poraui.menu_item_custom_localized`, `poraui.menu_localized`, `poraui.menu_section`, `poraui.menu_separator`, `poraui.menu_submenu`, `poraui.menu_submenu_localized`, `poraui.modal_localized`, `poraui.modal_with_subtitle`, `poraui.nav_row`, `poraui.nav_row_pressable`, `poraui.nav_row_pressable_slots`, `poraui.nav_row_slots`, `poraui.nav_row_with_actions`, `poraui.nav_row_with_actions_localized`, `poraui.number_field_with`, `poraui.popover_localized`, `poraui.progress_circle_with_center`, `poraui.removable_chip`, `poraui.scroll_shadow_box`, `poraui.search_field_named`, `poraui.select_localized`, `poraui.separator_with`, `poraui.setting_row`, `poraui.setting_row_with`, `poraui.split_button`, `poraui.stacked_meter`, `poraui.status_dot`, `poraui.switch_row`, `poraui.table_with_cells`, `poraui.tabs_custom`, `poraui.tag_group_with`, `poraui.toast_localized`, `poraui.toast_region_with`, `poraui.toast_region_with_actions`, `poraui.toolbar_with`, `poraui.tooltip_trigger`

### Changed (Non-Breaking) (65)

- `poraui.AlertDialog`: added optional field `cancel_variant: poraui.core.Variant = .Tertiary`
- `poraui.AlertDialog`: added optional field `disabled: bool = false`
- `poraui.AlertDialog`: added optional field `icon: Option<poraui.theme.IconName> = .None`
- `poraui.AlertDialog`: added optional field `panel: Option<Panel> = .None`
- `poraui.AlertDialog`: added optional field `pending: bool = false`
- `poraui.AlertDialog`: added optional field `tone: Option<poraui.core.Color> = .None`
- `poraui.Avatar`: added optional field `fill: Option<poraui.core.RgbaColor> = .None`
- `poraui.Button`: added optional field `stroke_width: f32 = 2.0`
- `poraui.Card`: added optional field `border_box_inset: bool = false`
- `poraui.Card`: added optional field `elevated: bool = true`
- `poraui.Card`: added optional field `insets: Option<ui.Insets> = .None`
- `poraui.Card`: added optional field `orientation: poraui.core.Orientation = .Vertical`
- `poraui.Card`: added optional field `radius: Option<f32> = .None`
- `poraui.Chip`: added optional field `bordered: bool = false`
- `poraui.Chip`: added optional field `chip_size: Option<ChipSize> = .None`
- `poraui.Chip`: added optional field `dot: Option<poraui.core.RgbaColor> = .None`
- `poraui.Chip`: added optional field `radius: poraui.core.Radius = .Full`
- `poraui.Chip`: added optional field `tint: Option<poraui.core.RgbaColor> = .None`
- `poraui.Disclosure`: added optional field `auto_height: bool = false`
- `poraui.Disclosure`: added optional field `chevron: DisclosureChevron = .Trailing`
- `poraui.DisclosureGroup`: added optional field `auto_height: bool = true`
- `poraui.DisclosureGroup`: added optional field `chevron: DisclosureChevron = .Trailing`
- `poraui.InlineAlert`: added optional field `flat_single_line: bool = true`
- `poraui.InlineAlert`: added optional field `layout: ui.Box = ui.Box { w: .Fill }`
- `poraui.InlineAlert`: added optional field `role: LiveRole = .Auto`
- `poraui.InlineAlert`: added optional field `tone: poraui.core.Color = .Default`
- `poraui.InlineAlert`: added default on field `ink`: `poraui.core.RgbaColor { a: 0.0 }`
- `poraui.InlineAlert`: added default on field `surface`: `ui.Style {}`
- `poraui.Input`: added optional field `align: ui.TextAlign = .Left`
- `poraui.Input`: added optional field `borderless: bool = false`
- `poraui.Input`: added optional field `mono: bool = false`
- `poraui.Panel`: added optional field `corner_radii: Option<ui.CornerRadii> = .None`
- `poraui.Panel`: added optional field `drag_threshold: f32 = 64.0`
- `poraui.Panel`: added optional field `header_icon_color: Option<poraui.core.Color> = .None`
- `poraui.Panel`: added optional field `immediate_focus: bool = false`
- `poraui.Panel`: added optional field `swipe_to_dismiss: bool = true`
- `poraui.Popover`: added optional field `auto_height: bool = false`
- `poraui.Popover`: added optional field `bordered: bool = true`
- `poraui.Popover`: added optional field `fade_exit: bool = true`
- `poraui.Popover`: added optional field `frost: bool = false`
- `poraui.Popover`: added optional field `gap: f32 = 8.0`
- `poraui.Progress`: added optional field `fill_color: Option<poraui.core.RgbaColor> = .None`
- `poraui.Progress`: added optional field `sizing: Option<ui.Sizing> = .None`
- `poraui.Progress`: added optional field `track_color: Option<poraui.core.RgbaColor> = .None`
- `poraui.ProgressCircle`: added optional field `animated: bool = true`
- `poraui.ProgressCircle`: added optional field `fill_color: Option<poraui.core.RgbaColor> = .None`
- `poraui.ProgressCircle`: added optional field `track_color: Option<poraui.core.RgbaColor> = .None`
- `poraui.ProgressCircle`: added optional field `zero_dot: bool = false`
- `poraui.TableColumn`: added optional field `align: TableAlign = .Left`
- `poraui.Tabs`: added optional field `active_face: u8 = ui.FACE_MEDIUM`
- `poraui.Tabs`: added optional field `closable: bool = false`
- `poraui.Tabs`: added optional field `full_width: bool = false`
- `poraui.Tabs`: added optional field `label: str = ""`
- `poraui.Tabs`: added optional field `scrollable: bool = false`
- `poraui.Tabs`: added optional field `separators: bool = false`
- `poraui.Text`: added optional field `letter_spacing: f32 = 0.0`
- `poraui.Text`: added optional field `max_lines: u64 = 0`
- `poraui.Text`: added optional field `tabular_digits: bool = false`
- `poraui.Text`: added optional field `trim: ui.TextTrim = .None`
- `poraui.Text`: added optional field `truncate: Truncate = .Wrap`
- `poraui.ToggleButtonGroup`: added optional field `min_height: f32 = 0.0`
- `poraui.ToggleButtonGroup`: added optional field `read_only: bool = false`
- `poraui.TooltipMetrics`: added optional field `bordered: bool = true`
- `poraui.TooltipMetrics`: added optional field `elevation: Option<poraui.theme.Elevation> = .None`
- `poraui.TooltipMetrics`: added optional field `frost: bool = false`
