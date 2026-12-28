#!/usr/bin/env python3
"""Generate typed Rust prop builders targeting `poraui_surface_rs::WidgetTree`
directly from `blood --json map --sig --docs` over `bindings/blood/packages/components`.

Usage:
  # Refresh schema + generated Rust directly from Blood compiler:
  python scripts/gen_surface_builders.py --blood <path/to/blood>

  # Refresh generated Rust from an existing blood --json map dump:
  python scripts/gen_surface_builders.py --map <path/to/blood_full_map.json>

  # Regenerate or verify zero drift in CI using the committed filtered schema:
  python scripts/gen_surface_builders.py --check
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
BLOOD_DIR = REPO_ROOT / "bindings" / "blood"
SCHEMA_PATH = REPO_ROOT / "core" / "poraui-surface-rs" / "schema" / "blood_components_map.json"
OUT_RS = REPO_ROOT / "core" / "poraui-surface-rs" / "src" / "generated.rs"

FAMILY_MODULES = {
    "packages/components/buttons": "buttons",
    "packages/components/forms": "forms",
    "packages/components/display": "display",
    "packages/components/overlays": "overlays",
    "packages/components/charts": "charts",
    "packages/components/colors": "colors",
    "packages/components/dates": "dates",
}

# Mapping from Blood `poraui.<fn>` component name to the `NodeKind` lowered by `surface_ffi`.
LOWERED_NODE_KINDS: dict[str, str] = {
    # Buttons
    "poraui.button": "Button",
    "poraui.chip": "Chip",
    "poraui.kbd": "Kbd",
    "poraui.link": "Link",
    "poraui.toggle_button": "ToggleButton",
    "poraui.tabs": "Tabs",
    "poraui.disclosure": "Disclosure",
    # Forms
    "poraui.switch": "Switch",
    "poraui.checkbox": "Checkbox",
    "poraui.input": "Input",
    "poraui.slider": "Slider",
    "poraui.progress_bar": "ProgressBar",
    "poraui.meter": "Meter",
    # Display
    "poraui.text": "Text",
    "poraui.heading": "Text",
    "poraui.card": "Card",
    "poraui.alert": "Alert",
    "poraui.avatar": "Avatar",
    "poraui.separator": "Separator",
    "poraui.spinner": "Spinner",
    "poraui.skeleton": "Skeleton",
    "poraui.code": "Code",
    "poraui.table": "Table",
    # Overlays
    "poraui.select": "Select",
    "poraui.dropdown": "Dropdown",
    "poraui.modal": "Modal",
    "poraui.toast": "Toast",
    # Charts
    "poraui.bar_chart": "BarChart",
    "poraui.line_chart": "LineChart",
    "poraui.area_chart": "AreaChart",
    "poraui.donut_chart": "DonutChart",
    "poraui.sparkline": "Sparkline",
    # Colors
    "poraui.color_swatch": "ColorSwatch",
    "poraui.color_swatch_picker": "ColorSwatchPicker",
    "poraui.color_area": "ColorArea",
    "poraui.color_slider": "ColorSlider",
    "poraui.color_field": "ColorField",
    "poraui.color_picker": "ColorPicker",
    # Dates
    "poraui.calendar": "Calendar",
    "poraui.range_calendar": "RangeCalendar",
    "poraui.date_field": "DateField",
    "poraui.time_field": "TimeField",
    "poraui.date_picker": "DatePicker",
    "poraui.date_range_picker": "DateRangePicker",
}


def rust_str(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def normalize_doc(doc: str) -> str:
    return " ".join(doc.strip().split())


def extract_components_schema(raw_map: dict[str, Any]) -> dict[str, Any]:
    entries: list[dict[str, Any]] = []
    for item in raw_map.get("sigs", []):
        mod = item.get("module", "").replace("\\", "/")
        if mod not in FAMILY_MODULES:
            continue
        if item.get("kind") != "fn" or item.get("visibility") != "pub":
            continue
        sig = item.get("sig", "")
        if "ui.View<" not in sig:
            continue
        name = item["name"]
        entries.append(
            {
                "name": name,
                "family": FAMILY_MODULES[mod],
                "file": item.get("file", "").replace("\\", "/"),
                "doc": normalize_doc(item.get("doc") or ""),
                "sig": " ".join(sig.split()),
                "node_kind": LOWERED_NODE_KINDS.get(name),
            }
        )
    entries.sort(key=lambda e: (e["family"], e["name"]))
    seen_names = {e["name"] for e in entries}
    missing = sorted(k for k in LOWERED_NODE_KINDS if k not in seen_names)
    if missing:
        raise RuntimeError(
            "LOWERED_NODE_KINDS references Blood components missing from map: "
            + ", ".join(missing)
        )
    return {
        "schema_version": 1,
        "source": "blood --json map --sig --docs (packages/components/*)",
        "component_count": len(entries),
        "lowered_count": sum(1 for e in entries if e["node_kind"] is not None),
        "components": entries,
    }


def load_raw_map_from_blood(blood_exe: str) -> dict[str, Any]:
    try:
        proc = subprocess.run(
            [blood_exe, "--json", "map", "--sig", "--docs"],
            cwd=str(BLOOD_DIR),
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
    except OSError as exc:
        raise RuntimeError(f"failed to invoke `{blood_exe}`: {exc}") from exc
    if proc.returncode != 0:
        raise RuntimeError(f"blood --json map failed ({proc.returncode}): {proc.stderr.strip()}")
    try:
        return json.loads(proc.stdout)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"invalid JSON from `{blood_exe} --json map`: {exc}") from exc


def render_builder_code(by_name: dict[str, dict[str, Any]]) -> str:
    def doc_for(blood_name: str, fallback: str) -> str:
        entry = by_name.get(blood_name)
        raw_doc = entry["doc"] if entry and entry.get("doc") else fallback
        doc = normalize_doc(raw_doc) or fallback
        file_ref = entry["file"] if entry else ""
        sig = entry["sig"] if entry else ""
        lines = [f"/// {doc}"]
        if file_ref:
            lines.append("///")
            lines.append(f"/// Generated from Blood `{blood_name}` (`{file_ref}`).")
        if sig:
            lines.append(f"/// Blood signature: `{sig}`")
        return "\n".join(lines)

    return f'''
// ---------------------------------------------------------------------------
// Buttons family (`packages/components/buttons`)
// ---------------------------------------------------------------------------

{doc_for("poraui.button", "Canonical Pora.UI button.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ButtonBuilder {{
    action_id: u32,
    label: String,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    pending: bool,
    full_width: bool,
}}

impl ButtonBuilder {{
    /// Create a new button builder targeting Blood `poraui.button`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            variant: ButtonVariant::Primary,
            size: ControlSize::Md,
            disabled: false,
            pending: false,
            full_width: false,
        }}
    }}

    /// Set the button visual hierarchy variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {{
        self.variant = variant;
        self
    }}

    /// Set the button control density.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Disable input and dim the button.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Show a pending spinner and block duplicate activations.
    pub fn pending(mut self, pending: bool) -> Self {{
        self.pending = pending;
        self
    }}

    /// Stretch the button to the parent's full width.
    pub fn full_width(mut self, full_width: bool) -> Self {{
        self.full_width = full_width;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.button_with_flags(
            parent,
            self.action_id,
            self.label,
            self.variant,
            self.size,
            self.disabled,
            self.pending,
            self.full_width,
        )
    }}
}}

{doc_for("poraui.chip", "Compact status or tag chip.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ChipBuilder {{
    label: String,
    color: SemanticColor,
    variant: ChipVariant,
    size: ControlSize,
    disabled: bool,
}}

impl ChipBuilder {{
    /// Create a new chip builder targeting Blood `poraui.chip`.
    pub fn new(label: impl Into<String>) -> Self {{
        Self {{
            label: label.into(),
            color: SemanticColor::Default,
            variant: ChipVariant::Soft,
            size: ControlSize::Md,
            disabled: false,
        }}
    }}

    /// Set the semantic color role.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Set the chip fill variant.
    pub fn variant(mut self, variant: ChipVariant) -> Self {{
        self.variant = variant;
        self
    }}

    /// Set the chip control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Dim and mark the chip disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.chip(
            parent,
            self.label,
            self.color,
            self.variant,
            self.size,
            self.disabled,
        )
    }}
}}

{doc_for("poraui.kbd", "Compact keyboard shortcut display.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct KbdBuilder {{
    chord: String,
}}

impl KbdBuilder {{
    /// Create a new keyboard shortcut badge targeting Blood `poraui.kbd`.
    pub fn new(chord: impl Into<String>) -> Self {{
        Self {{
            chord: chord.into(),
        }}
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.kbd(parent, self.chord)
    }}
}}

{doc_for("poraui.link", "Inline link action.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct LinkBuilder {{
    action_id: u32,
    label: String,
    color: SemanticColor,
    disabled: bool,
}}

impl LinkBuilder {{
    /// Create a new link builder targeting Blood `poraui.link`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            color: SemanticColor::Accent,
            disabled: false,
        }}
    }}

    /// Set the link semantic color role.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Disable link activation.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.link(
            parent,
            self.action_id,
            self.label,
            self.color,
            self.disabled,
        )
    }}
}}

{doc_for("poraui.toggle_button", "Pressable toggle button with selection state.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ToggleButtonBuilder {{
    action_id: u32,
    label: String,
    selected: bool,
    variant: ButtonVariant,
    size: ControlSize,
    disabled: bool,
    controlled: bool,
}}

impl ToggleButtonBuilder {{
    /// Create a new toggle button builder targeting Blood `poraui.toggle_button`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            selected: false,
            variant: ButtonVariant::Secondary,
            size: ControlSize::Md,
            disabled: false,
            controlled: false,
        }}
    }}

    /// Set initial or controlled selected state.
    pub fn selected(mut self, selected: bool) -> Self {{
        self.selected = selected;
        self
    }}

    /// Force Blood to adopt [`Self::selected`] on every tree re-commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Set visual variant.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {{
        self.variant = variant;
        self
    }}

    /// Set control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Disable toggle interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.toggle_button(
            parent,
            self.action_id,
            self.label,
            self.selected,
            self.variant,
            self.size,
            self.disabled,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.tabs", "Segmented or underlined tab bar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct TabsBuilder {{
    action_id: u32,
    active: u32,
    orientation: Orientation,
    size: ControlSize,
    secondary: bool,
    disabled: bool,
    controlled: bool,
    item_width: f32,
    items: Vec<(String, String, bool)>,
}}

impl TabsBuilder {{
    /// Create a new tabs builder targeting Blood `poraui.tabs`.
    pub fn new(action_id: u32) -> Self {{
        Self {{
            action_id,
            active: 0,
            orientation: Orientation::Horizontal,
            size: ControlSize::Md,
            secondary: false,
            disabled: false,
            controlled: false,
            item_width: 0.0,
            items: Vec::new(),
        }}
    }}

    /// Add one tab item (`key`, `label`).
    pub fn tab(mut self, key: impl Into<String>, label: impl Into<String>) -> Self {{
        self.items.push((key.into(), label.into(), false));
        self
    }}

    /// Add one disabled tab item (`key`, `label`).
    pub fn tab_disabled(mut self, key: impl Into<String>, label: impl Into<String>) -> Self {{
        self.items.push((key.into(), label.into(), true));
        self
    }}

    /// Set initial or controlled active tab index.
    pub fn active(mut self, active: u32) -> Self {{
        self.active = active;
        self
    }}

    /// Set orientation (`Horizontal` or `Vertical`).
    pub fn orientation(mut self, orientation: Orientation) -> Self {{
        self.orientation = orientation;
        self
    }}

    /// Set control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Render an accent underline style instead of a raised segment pill.
    pub fn secondary(mut self, secondary: bool) -> Self {{
        self.secondary = secondary;
        self
    }}

    /// Disable the entire tab group.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt [`Self::active`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Optional uniform tab width in logical points (`0.0` = natural label advance).
    pub fn item_width(mut self, width: f32) -> Self {{
        self.item_width = width;
        self
    }}

    /// Lower this builder and its tab items into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let id = tree.tabs(
            parent,
            self.action_id,
            self.active,
            self.orientation,
            self.size,
            self.secondary,
            self.disabled,
            self.controlled,
            self.item_width,
        );
        for (idx, (k, lbl, dis)) in self.items.into_iter().enumerate() {{
            tree.select_option(id, &k, &lbl, idx as u32 == self.active, dis);
        }}
        id
    }}
}}

{doc_for("poraui.disclosure", "Expandable disclosure container.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct DisclosureBuilder {{
    action_id: u32,
    title: String,
    expanded: bool,
    disabled: bool,
    plain: bool,
    controlled: bool,
    content_height: f32,
    trigger_height: f32,
    width: f32,
}}

impl DisclosureBuilder {{
    /// Create a new disclosure builder targeting Blood `poraui.disclosure`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            expanded: false,
            disabled: false,
            plain: false,
            controlled: false,
            content_height: 64.0,
            trigger_height: 36.0,
            width: 0.0,
        }}
    }}

    /// Set initial or controlled expansion state.
    pub fn expanded(mut self, expanded: bool) -> Self {{
        self.expanded = expanded;
        self
    }}

    /// Disable toggling.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Opt out of pill surface background.
    pub fn plain(mut self, plain: bool) -> Self {{
        self.plain = plain;
        self
    }}

    /// Force Blood to adopt [`Self::expanded`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Set expanded body viewport height in points.
    pub fn content_height(mut self, height: f32) -> Self {{
        self.content_height = height;
        self
    }}

    /// Set trigger button height in points.
    pub fn trigger_height(mut self, height: f32) -> Self {{
        self.trigger_height = height;
        self
    }}

    /// Optional width hint in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Lower this disclosure container into `tree` under `parent`.
    /// Push expanded body children under the returned [`NodeId`].
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.disclosure(
            parent,
            self.action_id,
            self.title,
            self.expanded,
            self.disabled,
            self.plain,
            self.controlled,
            self.content_height,
            self.trigger_height,
            self.width,
        )
    }}
}}

// ---------------------------------------------------------------------------
// Forms family (`packages/components/forms`)
// ---------------------------------------------------------------------------

{doc_for("poraui.switch", "Controlled toggle switch.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct SwitchBuilder {{
    action_id: u32,
    label: String,
    checked: bool,
    disabled: bool,
    controlled: bool,
}}

impl SwitchBuilder {{
    /// Create a new switch builder targeting Blood `poraui.switch`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            checked: false,
            disabled: false,
            controlled: false,
        }}
    }}

    /// Set initial or controlled checked state.
    pub fn checked(mut self, checked: bool) -> Self {{
        self.checked = checked;
        self
    }}

    /// Disable interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt [`Self::checked`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        if self.controlled {{
            tree.switch_controlled(
                parent,
                self.action_id,
                self.label,
                self.checked,
                self.disabled,
            )
        }} else {{
            tree.switch(
                parent,
                self.action_id,
                self.label,
                self.checked,
                self.disabled,
            )
        }}
    }}
}}

{doc_for("poraui.checkbox", "Controlled checkbox.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct CheckboxBuilder {{
    action_id: u32,
    label: String,
    checked: bool,
    color: SemanticColor,
    size: ControlSize,
    disabled: bool,
    invalid: bool,
    controlled: bool,
}}

impl CheckboxBuilder {{
    /// Create a new checkbox builder targeting Blood `poraui.checkbox`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            checked: false,
            color: SemanticColor::Accent,
            size: ControlSize::Md,
            disabled: false,
            invalid: false,
            controlled: false,
        }}
    }}

    /// Set initial or controlled checked state.
    pub fn checked(mut self, checked: bool) -> Self {{
        self.checked = checked;
        self
    }}

    /// Set semantic accent color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Set control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Disable interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Mark checkbox invalid.
    pub fn invalid(mut self, invalid: bool) -> Self {{
        self.invalid = invalid;
        self
    }}

    /// Force Blood to adopt [`Self::checked`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.checkbox(
            parent,
            self.action_id,
            self.label,
            self.checked,
            self.color,
            self.size,
            self.disabled,
            self.invalid,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.input", "Single-line text input.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct InputBuilder {{
    action_id: u32,
    placeholder: String,
    value: String,
    size: ControlSize,
    width: f32,
    disabled: bool,
    invalid: bool,
    controlled: bool,
}}

impl InputBuilder {{
    /// Create a new input builder targeting Blood `poraui.input`.
    pub fn new(action_id: u32, placeholder: impl Into<String>) -> Self {{
        Self {{
            action_id,
            placeholder: placeholder.into(),
            value: String::new(),
            size: ControlSize::Md,
            width: 0.0,
            disabled: false,
            invalid: false,
            controlled: false,
        }}
    }}

    /// Set initial or controlled text value.
    pub fn value(mut self, value: impl Into<String>) -> Self {{
        self.value = value.into();
        self
    }}

    /// Set input density.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Optional explicit width in points (`0.0` = fill parent).
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Disable editing.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Show danger outline and invalid semantics.
    pub fn invalid(mut self, invalid: bool) -> Self {{
        self.invalid = invalid;
        self
    }}

    /// Force Blood to adopt [`Self::value`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.input(
            parent,
            self.action_id,
            &self.placeholder,
            &self.value,
            self.size,
            self.width,
            self.disabled,
            self.invalid,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.slider", "Interactive numeric range slider.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct SliderBuilder {{
    action_id: u32,
    label: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    controlled: bool,
}}

impl SliderBuilder {{
    /// Create a new slider builder targeting Blood `poraui.slider`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            value: 50.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: 256.0,
            controlled: false,
        }}
    }}

    /// Set initial or controlled numeric value.
    pub fn value(mut self, value: f32) -> Self {{
        self.value = value;
        self
    }}

    /// Set numeric bounds `(min, max)`.
    pub fn range(mut self, min: f32, max: f32) -> Self {{
        self.min = min;
        self.max = max;
        self
    }}

    /// Set discrete step increment (`0.0` = continuous).
    pub fn step(mut self, step: f32) -> Self {{
        self.step = step;
        self
    }}

    /// Set track width in logical points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Force Blood to adopt [`Self::value`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.slider(
            parent,
            self.action_id,
            self.label,
            self.value,
            self.min,
            self.max,
            self.step,
            self.width,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.progress_bar", "Determinate or indeterminate linear progress bar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ProgressBarBuilder {{
    label: String,
    value: Option<f32>,
    color: SemanticColor,
    width: f32,
    height: f32,
    show_value: bool,
    disabled: bool,
}}

impl ProgressBarBuilder {{
    /// Create a new determinate progress bar builder targeting Blood `poraui.progress_bar`.
    pub fn new(label: impl Into<String>, value: Option<f32>) -> Self {{
        Self {{
            label: label.into(),
            value,
            color: SemanticColor::Accent,
            width: 256.0,
            height: 8.0,
            show_value: true,
            disabled: false,
        }}
    }}

    /// Set semantic fill color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Set track dimensions `(width, height)`.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Show or hide the percentage readout.
    pub fn show_value(mut self, show: bool) -> Self {{
        self.show_value = show;
        self
    }}

    /// Dim and mark disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.progress_bar(
            parent,
            self.label,
            self.value,
            self.color,
            self.width,
            self.height,
            self.show_value,
            self.disabled,
        )
    }}
}}

{doc_for("poraui.meter", "Bounded scalar gauge meter.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct MeterBuilder {{
    label: String,
    value: f32,
    color: SemanticColor,
    width: f32,
    height: f32,
    show_value: bool,
    disabled: bool,
}}

impl MeterBuilder {{
    /// Create a new meter builder targeting Blood `poraui.meter`.
    pub fn new(label: impl Into<String>, value: f32) -> Self {{
        Self {{
            label: label.into(),
            value,
            color: SemanticColor::Success,
            width: 256.0,
            height: 8.0,
            show_value: true,
            disabled: false,
        }}
    }}

    /// Set semantic color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Set track dimensions `(width, height)`.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Show or hide the percentage readout.
    pub fn show_value(mut self, show: bool) -> Self {{
        self.show_value = show;
        self
    }}

    /// Dim and mark disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.meter(
            parent,
            self.label,
            self.value,
            self.color,
            self.width,
            self.height,
            self.show_value,
            self.disabled,
        )
    }}
}}

// ---------------------------------------------------------------------------
// Display family (`packages/components/display`)
// ---------------------------------------------------------------------------

{doc_for("poraui.card", "Themed container card.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct CardBuilder {{
    level: SurfaceLevel,
    gap: f32,
    padding: f32,
    width: f32,
    w_fill: bool,
    bordered: bool,
}}

impl CardBuilder {{
    /// Create a new card builder targeting Blood `poraui.card`.
    pub fn new() -> Self {{
        Self {{
            level: SurfaceLevel::Default,
            gap: 12.0,
            padding: 16.0,
            width: 0.0,
            w_fill: true,
            bordered: true,
        }}
    }}

    /// Set surface elevation level.
    pub fn level(mut self, level: SurfaceLevel) -> Self {{
        self.level = level;
        self
    }}

    /// Set spacing between children.
    pub fn gap(mut self, gap: f32) -> Self {{
        self.gap = gap;
        self
    }}

    /// Set inner padding in points.
    pub fn padding(mut self, padding: f32) -> Self {{
        self.padding = padding;
        self
    }}

    /// Set explicit card width in points (clears fill-parent width).
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self.w_fill = false;
        self
    }}

    /// Enable or disable the semantic outline border.
    pub fn bordered(mut self, bordered: bool) -> Self {{
        self.bordered = bordered;
        self
    }}

    /// Lower this card container into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.card(
            parent,
            self.level,
            self.gap,
            self.padding,
            self.width,
            self.w_fill,
            self.bordered,
        )
    }}
}}

impl Default for CardBuilder {{
    fn default() -> Self {{
        Self::new()
    }}
}}

{doc_for("poraui.alert", "Inline status announcement banner.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct AlertBuilder {{
    title: String,
    description: String,
    color: SemanticColor,
    dismiss_action_id: Option<u32>,
}}

impl AlertBuilder {{
    /// Create a new alert builder targeting Blood `poraui.alert`.
    pub fn new(title: impl Into<String>) -> Self {{
        Self {{
            title: title.into(),
            description: String::new(),
            color: SemanticColor::Default,
            dismiss_action_id: None,
        }}
    }}

    /// Set supporting description copy.
    pub fn description(mut self, description: impl Into<String>) -> Self {{
        self.description = description.into();
        self
    }}

    /// Set semantic status color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Enable a dismiss button emitting `ActionKind::OverlayDismiss` with `action_id`.
    pub fn dismissible(mut self, action_id: u32) -> Self {{
        self.dismiss_action_id = Some(action_id);
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.alert(
            parent,
            &self.title,
            &self.description,
            self.color,
            self.dismiss_action_id,
        )
    }}
}}

{doc_for("poraui.avatar", "Circular initials avatar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct AvatarBuilder {{
    name: String,
    color: SemanticColor,
    size: f32,
    ring: f32,
    soft: bool,
}}

impl AvatarBuilder {{
    /// Create a new avatar builder targeting Blood `poraui.avatar`.
    pub fn new(name: impl Into<String>) -> Self {{
        Self {{
            name: name.into(),
            color: SemanticColor::Default,
            size: 40.0,
            ring: 0.0,
            soft: false,
        }}
    }}

    /// Set fallback semantic color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Set avatar diameter in points.
    pub fn size(mut self, size: f32) -> Self {{
        self.size = size;
        self
    }}

    /// Set optional ring thickness.
    pub fn ring(mut self, ring: f32) -> Self {{
        self.ring = ring;
        self
    }}

    /// Use translucent soft fill instead of solid fill.
    pub fn soft(mut self, soft: bool) -> Self {{
        self.soft = soft;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.avatar(
            parent, self.name, self.color, self.size, self.ring, self.soft,
        )
    }}
}}

{doc_for("poraui.separator", "Horizontal or vertical visual divider.")}
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct SeparatorBuilder {{
    orientation: Orientation,
}}

impl SeparatorBuilder {{
    /// Create a horizontal separator builder targeting Blood `poraui.separator`.
    pub fn horizontal() -> Self {{
        Self {{
            orientation: Orientation::Horizontal,
        }}
    }}

    /// Create a vertical separator builder targeting Blood `poraui.separator`.
    pub fn vertical() -> Self {{
        Self {{
            orientation: Orientation::Vertical,
        }}
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.separator(parent, self.orientation)
    }}
}}

{doc_for("poraui.spinner", "Animated loading spinner.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct SpinnerBuilder {{
    label: String,
    color: SemanticColor,
    size: f32,
}}

impl SpinnerBuilder {{
    /// Create a new spinner builder targeting Blood `poraui.spinner`.
    pub fn new(label: impl Into<String>) -> Self {{
        Self {{
            label: label.into(),
            color: SemanticColor::Accent,
            size: 20.0,
        }}
    }}

    /// Set spinner semantic color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Set spinner diameter in points.
    pub fn size(mut self, size: f32) -> Self {{
        self.size = size;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.spinner(parent, self.label, self.color, self.size)
    }}
}}

{doc_for("poraui.skeleton", "Placeholder loading skeleton block.")}
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct SkeletonBuilder {{
    width: f32,
    height: f32,
}}

impl SkeletonBuilder {{
    /// Create a new skeleton builder targeting Blood `poraui.skeleton`.
    pub fn new(width: f32, height: f32) -> Self {{
        Self {{ width, height }}
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.skeleton(parent, self.width, self.height)
    }}
}}

{doc_for("poraui.code", "Inline monospace code pill.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct CodeBuilder {{
    value: String,
}}

impl CodeBuilder {{
    /// Create a new inline code builder targeting Blood `poraui.code`.
    pub fn new(value: impl Into<String>) -> Self {{
        Self {{
            value: value.into(),
        }}
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.code(parent, self.value)
    }}
}}

{doc_for("poraui.text", "Semantic body or muted text.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct TextBuilder {{
    value: String,
    role: TextRole,
}}

impl TextBuilder {{
    /// Create a body text builder targeting Blood `poraui.text`.
    pub fn body(value: impl Into<String>) -> Self {{
        Self {{
            value: value.into(),
            role: TextRole::Body,
        }}
    }}

    /// Create a muted secondary text builder targeting Blood `poraui.text`.
    pub fn muted(value: impl Into<String>) -> Self {{
        Self {{
            value: value.into(),
            role: TextRole::Muted,
        }}
    }}

    /// Create a section heading builder targeting Blood `poraui.heading`.
    pub fn heading(value: impl Into<String>) -> Self {{
        Self {{
            value: value.into(),
            role: TextRole::Heading,
        }}
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.text(parent, self.value, self.role)
    }}
}}

// ---------------------------------------------------------------------------
// Overlays family (`packages/components/overlays`)
// ---------------------------------------------------------------------------

{doc_for("poraui.select", "Single-selection menu picker.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct SelectBuilder {{
    action_id: u32,
    placeholder: String,
    width: f32,
    row_height: f32,
    visible_rows: u32,
    anchor: Option<(f32, f32)>,
    controlled: bool,
    options: Vec<(String, String, bool, bool)>,
}}

impl SelectBuilder {{
    /// Create a new select builder targeting Blood `poraui.select`.
    pub fn new(action_id: u32, placeholder: impl Into<String>) -> Self {{
        Self {{
            action_id,
            placeholder: placeholder.into(),
            width: 240.0,
            row_height: 36.0,
            visible_rows: 4,
            anchor: None,
            controlled: false,
            options: Vec::new(),
        }}
    }}

    /// Set trigger and popup width in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set option row height in points.
    pub fn row_height(mut self, height: f32) -> Self {{
        self.row_height = height;
        self
    }}

    /// Set maximum visible rows before scrolling.
    pub fn visible_rows(mut self, rows: u32) -> Self {{
        self.visible_rows = rows;
        self
    }}

    /// Anchor inside a full-size root `Stack` so the open popup uses `QUAD_OVERLAY`.
    pub fn anchor(mut self, x: f32, y: f32) -> Self {{
        self.anchor = Some((x, y));
        self
    }}

    /// Force Blood to synchronize selected option keys on every tree commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Add one option item (`key`, `label`, `selected`, `disabled`).
    pub fn option(
        mut self,
        key: impl Into<String>,
        label: impl Into<String>,
        selected: bool,
        disabled: bool,
    ) -> Self {{
        self.options
            .push((key.into(), label.into(), selected, disabled));
        self
    }}

    /// Lower this builder and its options into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let id = tree.select_with_options(
            parent,
            self.action_id,
            self.placeholder,
            self.width,
            self.row_height,
            self.visible_rows,
            self.anchor,
            self.controlled,
        );
        for (k, lbl, sel, dis) in self.options {{
            tree.select_option(id, &k, &lbl, sel, dis);
        }}
        id
    }}
}}

{doc_for("poraui.dropdown", "Action dropdown menu.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct DropdownBuilder {{
    action_id: u32,
    label: String,
    width: f32,
    row_height: f32,
    visible_rows: u32,
    anchor: Option<(f32, f32)>,
    controlled: bool,
    options: Vec<(String, String, bool)>,
}}

impl DropdownBuilder {{
    /// Create a new dropdown menu builder targeting Blood `poraui.dropdown`.
    pub fn new(action_id: u32, label: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            width: 220.0,
            row_height: 36.0,
            visible_rows: 5,
            anchor: None,
            controlled: false,
            options: Vec::new(),
        }}
    }}

    /// Set trigger width in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set menu row height in points.
    pub fn row_height(mut self, height: f32) -> Self {{
        self.row_height = height;
        self
    }}

    /// Set maximum visible menu rows before scrolling.
    pub fn visible_rows(mut self, rows: u32) -> Self {{
        self.visible_rows = rows;
        self
    }}

    /// Anchor inside a full-size root `Stack` for `QUAD_OVERLAY` popup layering.
    pub fn anchor(mut self, x: f32, y: f32) -> Self {{
        self.anchor = Some((x, y));
        self
    }}

    /// Force Blood to synchronize selection state on every tree commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Add one dropdown action item (`key`, `label`, `disabled`).
    pub fn item(
        mut self,
        key: impl Into<String>,
        label: impl Into<String>,
        disabled: bool,
    ) -> Self {{
        self.options.push((key.into(), label.into(), disabled));
        self
    }}

    /// Lower this builder and its items into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let id = tree.dropdown(
            parent,
            self.action_id,
            self.label,
            self.width,
            self.row_height,
            self.visible_rows,
            self.anchor,
            self.controlled,
        );
        for (k, lbl, dis) in self.options {{
            tree.select_option(id, &k, &lbl, false, dis);
        }}
        id
    }}
}}

{doc_for("poraui.modal", "Modal dialog overlay with backdrop and dismiss action.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ModalBuilder {{
    action_id: u32,
    title: String,
    width: f32,
    padding: f32,
    gap: f32,
    close_button: bool,
    dismiss_outside: bool,
    blur_backdrop: bool,
}}

impl ModalBuilder {{
    /// Create a new modal dialog builder targeting Blood `poraui.modal`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            width: 448.0,
            padding: 24.0,
            gap: 14.0,
            close_button: true,
            dismiss_outside: true,
            blur_backdrop: false,
        }}
    }}

    /// Set modal dialog width in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set inner dialog padding in points.
    pub fn padding(mut self, padding: f32) -> Self {{
        self.padding = padding;
        self
    }}

    /// Set spacing between dialog body children in points.
    pub fn gap(mut self, gap: f32) -> Self {{
        self.gap = gap;
        self
    }}

    /// Show or hide the close button.
    pub fn close_button(mut self, show: bool) -> Self {{
        self.close_button = show;
        self
    }}

    /// Permit or block outside scrim dismissal.
    pub fn dismiss_outside(mut self, allow: bool) -> Self {{
        self.dismiss_outside = allow;
        self
    }}

    /// Use blur backdrop treatment instead of opaque scrim.
    pub fn blur_backdrop(mut self, blur: bool) -> Self {{
        self.blur_backdrop = blur;
        self
    }}

    /// Lower this modal container into `tree` under `parent`.
    /// Push dialog body children under the returned [`NodeId`].
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.modal(
            parent,
            self.action_id,
            self.title,
            self.width,
            self.padding,
            self.gap,
            self.close_button,
            self.dismiss_outside,
            self.blur_backdrop,
        )
    }}
}}

{doc_for("poraui.toast", "Dismissible notification toast.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ToastBuilder {{
    action_id: u32,
    title: String,
    detail: String,
    color: SemanticColor,
}}

impl ToastBuilder {{
    /// Create a new toast builder targeting Blood `poraui.toast`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            detail: String::new(),
            color: SemanticColor::Success,
        }}
    }}

    /// Set supporting toast detail copy.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {{
        self.detail = detail.into();
        self
    }}

    /// Set semantic status color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = color;
        self
    }}

    /// Lower this builder into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.toast(
            parent,
            self.action_id,
            &self.title,
            &self.detail,
            self.color,
        )
    }}
}}

// ---------------------------------------------------------------------------
// Charts family (`packages/components/charts`)
// ---------------------------------------------------------------------------

{doc_for("poraui.bar_chart", "Cartesian bar chart.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct BarChartBuilder {{
    action_id: u32,
    title: String,
    categories: Vec<String>,
    width: f32,
    height: f32,
    series: Vec<(String, Vec<f32>)>,
}}

impl BarChartBuilder {{
    /// Create a new bar chart builder targeting Blood `poraui.bar_chart`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            categories: Vec::new(),
            width: 520.0,
            height: 200.0,
            series: Vec::new(),
        }}
    }}

    /// Set category axis labels.
    pub fn categories<I, S>(mut self, categories: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }}

    /// Set chart dimensions `(width, height)`.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Append one data series (`label`, `values`).
    pub fn series(mut self, label: impl Into<String>, values: &[f32]) -> Self {{
        self.series.push((label.into(), values.to_vec()));
        self
    }}

    /// Lower this chart and its series into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let cats: Vec<&str> = self.categories.iter().map(String::as_str).collect();
        let id = tree.bar_chart(
            parent,
            self.action_id,
            &self.title,
            &cats,
            self.width,
            self.height,
        );
        for (lbl, vals) in self.series {{
            tree.chart_series(id, &lbl, &vals);
        }}
        id
    }}
}}

{doc_for("poraui.line_chart", "Cartesian line chart.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct LineChartBuilder {{
    action_id: u32,
    title: String,
    categories: Vec<String>,
    width: f32,
    height: f32,
    series: Vec<(String, Vec<f32>)>,
}}

impl LineChartBuilder {{
    /// Create a new line chart builder targeting Blood `poraui.line_chart`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            categories: Vec::new(),
            width: 520.0,
            height: 200.0,
            series: Vec::new(),
        }}
    }}

    /// Set category axis labels.
    pub fn categories<I, S>(mut self, categories: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }}

    /// Set chart dimensions `(width, height)`.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Append one data series (`label`, `values`).
    pub fn series(mut self, label: impl Into<String>, values: &[f32]) -> Self {{
        self.series.push((label.into(), values.to_vec()));
        self
    }}

    /// Lower this chart and its series into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let cats: Vec<&str> = self.categories.iter().map(String::as_str).collect();
        let id = tree.line_chart(
            parent,
            self.action_id,
            &self.title,
            &cats,
            self.width,
            self.height,
        );
        for (lbl, vals) in self.series {{
            tree.chart_series(id, &lbl, &vals);
        }}
        id
    }}
}}

{doc_for("poraui.area_chart", "Cartesian area chart.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct AreaChartBuilder {{
    action_id: u32,
    title: String,
    categories: Vec<String>,
    width: f32,
    height: f32,
    series: Vec<(String, Vec<f32>)>,
}}

impl AreaChartBuilder {{
    /// Create a new area chart builder targeting Blood `poraui.area_chart`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            categories: Vec::new(),
            width: 520.0,
            height: 200.0,
            series: Vec::new(),
        }}
    }}

    /// Set category axis labels.
    pub fn categories<I, S>(mut self, categories: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }}

    /// Set chart dimensions `(width, height)`.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Append one data series (`label`, `values`).
    pub fn series(mut self, label: impl Into<String>, values: &[f32]) -> Self {{
        self.series.push((label.into(), values.to_vec()));
        self
    }}

    /// Lower this chart and its series into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let cats: Vec<&str> = self.categories.iter().map(String::as_str).collect();
        let id = tree.area_chart(
            parent,
            self.action_id,
            &self.title,
            &cats,
            self.width,
            self.height,
        );
        for (lbl, vals) in self.series {{
            tree.chart_series(id, &lbl, &vals);
        }}
        id
    }}
}}

{doc_for("poraui.donut_chart", "Ring donut chart with interactive legend.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct DonutChartBuilder {{
    action_id: u32,
    title: String,
    categories: Vec<String>,
    diameter: f32,
    thickness: f32,
    legend_width: f32,
    show_labels: bool,
    show_legend: bool,
    series: Vec<(String, Vec<f32>)>,
}}

impl DonutChartBuilder {{
    /// Create a new donut chart builder targeting Blood `poraui.donut_chart`.
    pub fn new(action_id: u32, title: impl Into<String>) -> Self {{
        Self {{
            action_id,
            title: title.into(),
            categories: Vec::new(),
            diameter: 180.0,
            thickness: 0.36,
            legend_width: 220.0,
            show_labels: false,
            show_legend: true,
            series: Vec::new(),
        }}
    }}

    /// Set slice labels.
    pub fn categories<I, S>(mut self, categories: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.categories = categories.into_iter().map(Into::into).collect();
        self
    }}

    /// Set outer ring diameter in points.
    pub fn diameter(mut self, diameter: f32) -> Self {{
        self.diameter = diameter;
        self
    }}

    /// Set ring thickness ratio (`0.1..0.9`).
    pub fn thickness(mut self, thickness: f32) -> Self {{
        self.thickness = thickness;
        self
    }}

    /// Set legend column width in points.
    pub fn legend_width(mut self, width: f32) -> Self {{
        self.legend_width = width;
        self
    }}

    /// Toggle share labels drawn on slices.
    pub fn show_labels(mut self, show: bool) -> Self {{
        self.show_labels = show;
        self
    }}

    /// Toggle legend switches.
    pub fn show_legend(mut self, show: bool) -> Self {{
        self.show_legend = show;
        self
    }}

    /// Append one slice data series (`label`, `values`).
    pub fn series(mut self, label: impl Into<String>, values: &[f32]) -> Self {{
        self.series.push((label.into(), values.to_vec()));
        self
    }}

    /// Lower this chart and its series into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let cats: Vec<&str> = self.categories.iter().map(String::as_str).collect();
        let id = tree.donut_chart(
            parent,
            self.action_id,
            &self.title,
            &cats,
            self.diameter,
            self.thickness,
            self.legend_width,
            self.show_labels,
            self.show_legend,
        );
        for (lbl, vals) in self.series {{
            tree.chart_series(id, &lbl, &vals);
        }}
        id
    }}
}}

{doc_for("poraui.sparkline", "Compact inline trend sparkline.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct SparklineBuilder {{
    label: String,
    width: f32,
    height: f32,
    stretch: bool,
    color: Option<SemanticColor>,
    values: Vec<f32>,
}}

impl SparklineBuilder {{
    /// Create a new sparkline builder targeting Blood `poraui.sparkline`.
    pub fn new(label: impl Into<String>, values: &[f32]) -> Self {{
        Self {{
            label: label.into(),
            width: 120.0,
            height: 32.0,
            stretch: false,
            color: None,
            values: values.to_vec(),
        }}
    }}

    /// Set sparkline dimensions `(width, height)`.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Grow to fill the parent width instead of stopping at `width`.
    pub fn stretch(mut self, stretch: bool) -> Self {{
        self.stretch = stretch;
        self
    }}

    /// Override the default chart series color.
    pub fn color(mut self, color: SemanticColor) -> Self {{
        self.color = Some(color);
        self
    }}

    /// Lower this sparkline into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let id = tree.sparkline(
            parent,
            &self.label,
            self.width,
            self.height,
            self.stretch,
            self.color,
        );
        tree.chart_series(id, &self.label, &self.values);
        id
    }}
}}

// ---------------------------------------------------------------------------
// Colors family (`packages/components/colors`)
// ---------------------------------------------------------------------------

{doc_for("poraui.color_swatch", "Circular color swatch.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ColorSwatchBuilder {{
    hex: String,
    size: f32,
}}

impl ColorSwatchBuilder {{
    /// Create a new color swatch builder targeting Blood `poraui.color_swatch`.
    pub fn new(hex: impl Into<String>) -> Self {{
        Self {{
            hex: hex.into(),
            size: 32.0,
        }}
    }}

    /// Set swatch diameter in logical points.
    pub fn size(mut self, size: f32) -> Self {{
        self.size = size;
        self
    }}

    /// Lower this swatch into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.color_swatch(parent, self.hex, self.size)
    }}
}}

{doc_for("poraui.color_swatch_picker", "Selectable grid of color swatches.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ColorSwatchPickerBuilder {{
    action_id: u32,
    selected_hex: String,
    palette: Vec<String>,
    controlled: bool,
}}

impl ColorSwatchPickerBuilder {{
    /// Create a new color swatch picker builder targeting Blood `poraui.color_swatch_picker`.
    pub fn new(action_id: u32, selected_hex: impl Into<String>) -> Self {{
        Self {{
            action_id,
            selected_hex: selected_hex.into(),
            palette: Vec::new(),
            controlled: false,
        }}
    }}

    /// Set palette swatches as CSS hex strings (e.g. `["#BE1835", "#2563EB"]`).
    pub fn palette<I, S>(mut self, colors: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.palette = colors.into_iter().map(Into::into).collect();
        self
    }}

    /// Force Blood to adopt [`Self::selected_hex`] on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this swatch picker into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let refs: Vec<&str> = self.palette.iter().map(String::as_str).collect();
        tree.color_swatch_picker(
            parent,
            self.action_id,
            &self.selected_hex,
            &refs,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.color_area", "Two-dimensional saturation/brightness color area.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ColorAreaBuilder {{
    action_id: u32,
    hex: String,
    width: f32,
    height: f32,
    disabled: bool,
    controlled: bool,
}}

impl ColorAreaBuilder {{
    /// Create a new color area builder targeting Blood `poraui.color_area`.
    pub fn new(action_id: u32, hex: impl Into<String>) -> Self {{
        Self {{
            action_id,
            hex: hex.into(),
            width: 224.0,
            height: 160.0,
            disabled: false,
            controlled: false,
        }}
    }}

    /// Set plane dimensions `(width, height)` in points.
    pub fn size(mut self, width: f32, height: f32) -> Self {{
        self.width = width;
        self.height = height;
        self
    }}

    /// Disable drag and keyboard interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt the initial color on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this color area into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.color_area(
            parent,
            self.action_id,
            self.hex,
            self.width,
            self.height,
            self.disabled,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.color_slider", "Single-channel color slider.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ColorSliderBuilder {{
    action_id: u32,
    label: String,
    hex: String,
    channel: ColorChannel,
    space: ColorSpace,
    width: f32,
    show_label: bool,
    disabled: bool,
    controlled: bool,
}}

impl ColorSliderBuilder {{
    /// Create a new color slider builder targeting Blood `poraui.color_slider`.
    pub fn new(action_id: u32, label: impl Into<String>, hex: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            hex: hex.into(),
            channel: ColorChannel::Hue,
            space: ColorSpace::Hsb,
            width: 256.0,
            show_label: true,
            disabled: false,
            controlled: false,
        }}
    }}

    /// Select the edited color channel.
    pub fn channel(mut self, channel: ColorChannel) -> Self {{
        self.channel = channel;
        self
    }}

    /// Select the color coordinate space.
    pub fn space(mut self, space: ColorSpace) -> Self {{
        self.space = space;
        self
    }}

    /// Set slider width in logical points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Show or hide the label and value header.
    pub fn show_label(mut self, show: bool) -> Self {{
        self.show_label = show;
        self
    }}

    /// Disable interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt the initial color on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this color slider into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.color_slider(
            parent,
            self.action_id,
            &self.label,
            &self.hex,
            self.channel,
            self.space,
            self.width,
            self.show_label,
            self.disabled,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.color_field", "Editable hex color input field.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ColorFieldBuilder {{
    action_id: u32,
    label: String,
    hex: String,
    size: ControlSize,
    width: f32,
    disabled: bool,
    invalid: bool,
    controlled: bool,
}}

impl ColorFieldBuilder {{
    /// Create a new color field builder targeting Blood `poraui.color_field`.
    pub fn new(action_id: u32, label: impl Into<String>, hex: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            hex: hex.into(),
            size: ControlSize::Md,
            width: 200.0,
            disabled: false,
            invalid: false,
            controlled: false,
        }}
    }}

    /// Set control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Set explicit field width in logical points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Disable text editing.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Mark validation error state.
    pub fn invalid(mut self, invalid: bool) -> Self {{
        self.invalid = invalid;
        self
    }}

    /// Force Blood to adopt the initial color on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this color field into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.color_field(
            parent,
            self.action_id,
            &self.label,
            &self.hex,
            self.size,
            self.width,
            self.disabled,
            self.invalid,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.color_picker", "Anchored popover color picker panel.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct ColorPickerBuilder {{
    action_id: u32,
    label: String,
    hex: String,
    side: f32,
    width: f32,
    size: ControlSize,
    show_alpha: bool,
    disabled: bool,
    controlled: bool,
    anchor: Option<(f32, f32)>,
}}

impl ColorPickerBuilder {{
    /// Create a new color picker builder targeting Blood `poraui.color_picker`.
    pub fn new(action_id: u32, label: impl Into<String>, hex: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            hex: hex.into(),
            side: 192.0,
            width: 160.0,
            size: ControlSize::Md,
            show_alpha: true,
            disabled: false,
            controlled: false,
            anchor: None,
        }}
    }}

    /// Set saturation/brightness plane side length in points.
    pub fn side(mut self, side: f32) -> Self {{
        self.side = side;
        self
    }}

    /// Set trigger width in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set embedded hex field control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Show or hide the opacity channel slider.
    pub fn show_alpha(mut self, show: bool) -> Self {{
        self.show_alpha = show;
        self
    }}

    /// Disable opening and editing.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt the initial color on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Anchor inside a full-size root `Stack` for `QUAD_OVERLAY` popup layering.
    pub fn anchor(mut self, x: f32, y: f32) -> Self {{
        self.anchor = Some((x, y));
        self
    }}

    /// Lower this color picker into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.color_picker(
            parent,
            self.action_id,
            &self.label,
            &self.hex,
            self.side,
            self.width,
            self.size,
            self.show_alpha,
            self.disabled,
            self.controlled,
            self.anchor,
        )
    }}
}}

// ---------------------------------------------------------------------------
// Dates family (`packages/components/dates`)
// ---------------------------------------------------------------------------

{doc_for("poraui.calendar", "Standalone single-date month calendar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct CalendarBuilder {{
    action_id: u32,
    iso_date: String,
    cell: f32,
    disabled: bool,
    fixed_weeks: bool,
    controlled: bool,
}}

impl CalendarBuilder {{
    /// Create a new calendar builder targeting Blood `poraui.calendar` (`iso_date` = `"YYYY-MM-DD"`).
    pub fn new(action_id: u32, iso_date: impl Into<String>) -> Self {{
        Self {{
            action_id,
            iso_date: iso_date.into(),
            cell: 36.0,
            disabled: false,
            fixed_weeks: false,
            controlled: false,
        }}
    }}

    /// Set day cell pitch in points.
    pub fn cell(mut self, cell: f32) -> Self {{
        self.cell = cell;
        self
    }}

    /// Disable day selection and month navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Always display six week rows.
    pub fn fixed_weeks(mut self, fixed: bool) -> Self {{
        self.fixed_weeks = fixed;
        self
    }}

    /// Force Blood to adopt the selected date on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this calendar into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.calendar(
            parent,
            self.action_id,
            self.iso_date,
            self.cell,
            self.disabled,
            self.fixed_weeks,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.range_calendar", "Inclusive two-endpoint calendar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct RangeCalendarBuilder {{
    action_id: u32,
    start_iso: String,
    end_iso: String,
    cell: f32,
    disabled: bool,
    fixed_weeks: bool,
    controlled: bool,
}}

impl RangeCalendarBuilder {{
    /// Create a new range calendar builder targeting Blood `poraui.range_calendar`.
    pub fn new(action_id: u32, start_iso: impl Into<String>, end_iso: impl Into<String>) -> Self {{
        Self {{
            action_id,
            start_iso: start_iso.into(),
            end_iso: end_iso.into(),
            cell: 36.0,
            disabled: false,
            fixed_weeks: false,
            controlled: false,
        }}
    }}

    /// Set day cell pitch in points.
    pub fn cell(mut self, cell: f32) -> Self {{
        self.cell = cell;
        self
    }}

    /// Disable range selection and navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Always display six week rows.
    pub fn fixed_weeks(mut self, fixed: bool) -> Self {{
        self.fixed_weeks = fixed;
        self
    }}

    /// Force Blood to adopt the initial range on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this range calendar into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.range_calendar(
            parent,
            self.action_id,
            &self.start_iso,
            &self.end_iso,
            self.cell,
            self.disabled,
            self.fixed_weeks,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.date_field", "Segmented month/day/year input field.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct DateFieldBuilder {{
    action_id: u32,
    iso_date: String,
    size: ControlSize,
    width: f32,
    disabled: bool,
    invalid: bool,
    controlled: bool,
}}

impl DateFieldBuilder {{
    /// Create a new date field builder targeting Blood `poraui.date_field`.
    pub fn new(action_id: u32, iso_date: impl Into<String>) -> Self {{
        Self {{
            action_id,
            iso_date: iso_date.into(),
            size: ControlSize::Md,
            width: 180.0,
            disabled: false,
            invalid: false,
            controlled: false,
        }}
    }}

    /// Set control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Set field width in logical points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Disable segment editing.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Mark validation error styling.
    pub fn invalid(mut self, invalid: bool) -> Self {{
        self.invalid = invalid;
        self
    }}

    /// Force Blood to adopt the initial date on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this date field into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.date_field(
            parent,
            self.action_id,
            self.iso_date,
            self.size,
            self.width,
            self.disabled,
            self.invalid,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.time_field", "Segmented hour/minute/second clock field.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct TimeFieldBuilder {{
    action_id: u32,
    iso_time: String,
    size: ControlSize,
    width: f32,
    twelve_hour: bool,
    seconds: bool,
    disabled: bool,
    invalid: bool,
    controlled: bool,
}}

impl TimeFieldBuilder {{
    /// Create a new time field builder targeting Blood `poraui.time_field` (`"HH:MM"` or `"HH:MM:SS"`).
    pub fn new(action_id: u32, iso_time: impl Into<String>) -> Self {{
        Self {{
            action_id,
            iso_time: iso_time.into(),
            size: ControlSize::Md,
            width: 150.0,
            twelve_hour: false,
            seconds: false,
            disabled: false,
            invalid: false,
            controlled: false,
        }}
    }}

    /// Set control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Set field width in logical points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Enable 12-hour AM/PM display.
    pub fn twelve_hour(mut self, twelve_hour: bool) -> Self {{
        self.twelve_hour = twelve_hour;
        self
    }}

    /// Include a seconds segment.
    pub fn seconds(mut self, seconds: bool) -> Self {{
        self.seconds = seconds;
        self
    }}

    /// Disable segment editing.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Mark validation error styling.
    pub fn invalid(mut self, invalid: bool) -> Self {{
        self.invalid = invalid;
        self
    }}

    /// Force Blood to adopt the initial time on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Lower this time field into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.time_field(
            parent,
            self.action_id,
            self.iso_time,
            self.size,
            self.width,
            self.twelve_hour,
            self.seconds,
            self.disabled,
            self.invalid,
            self.controlled,
        )
    }}
}}

{doc_for("poraui.date_picker", "Editable date input with popover calendar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct DatePickerBuilder {{
    action_id: u32,
    label: String,
    iso_date: String,
    width: f32,
    cell: f32,
    size: ControlSize,
    disabled: bool,
    controlled: bool,
    anchor: Option<(f32, f32)>,
}}

impl DatePickerBuilder {{
    /// Create a new date picker builder targeting Blood `poraui.date_picker`.
    pub fn new(action_id: u32, label: impl Into<String>, iso_date: impl Into<String>) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            iso_date: iso_date.into(),
            width: 220.0,
            cell: 32.0,
            size: ControlSize::Md,
            disabled: false,
            controlled: false,
            anchor: None,
        }}
    }}

    /// Set trigger field width in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set calendar day cell pitch in points.
    pub fn cell(mut self, cell: f32) -> Self {{
        self.cell = cell;
        self
    }}

    /// Set input control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Disable editing and popover opening.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt the initial date on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Anchor inside a full-size root `Stack` for `QUAD_OVERLAY` popup layering.
    pub fn anchor(mut self, x: f32, y: f32) -> Self {{
        self.anchor = Some((x, y));
        self
    }}

    /// Lower this date picker into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.date_picker(
            parent,
            self.action_id,
            &self.label,
            &self.iso_date,
            self.width,
            self.cell,
            self.size,
            self.disabled,
            self.controlled,
            self.anchor,
        )
    }}
}}

{doc_for("poraui.date_range_picker", "Editable date range input with popover calendar.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct DateRangePickerBuilder {{
    action_id: u32,
    label: String,
    start_iso: String,
    end_iso: String,
    width: f32,
    cell: f32,
    size: ControlSize,
    disabled: bool,
    controlled: bool,
    anchor: Option<(f32, f32)>,
}}

impl DateRangePickerBuilder {{
    /// Create a new date range picker builder targeting Blood `poraui.date_range_picker`.
    pub fn new(
        action_id: u32,
        label: impl Into<String>,
        start_iso: impl Into<String>,
        end_iso: impl Into<String>,
    ) -> Self {{
        Self {{
            action_id,
            label: label.into(),
            start_iso: start_iso.into(),
            end_iso: end_iso.into(),
            width: 280.0,
            cell: 32.0,
            size: ControlSize::Md,
            disabled: false,
            controlled: false,
            anchor: None,
        }}
    }}

    /// Set trigger field width in points.
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set calendar day cell pitch in points.
    pub fn cell(mut self, cell: f32) -> Self {{
        self.cell = cell;
        self
    }}

    /// Set input control size.
    pub fn size(mut self, size: ControlSize) -> Self {{
        self.size = size;
        self
    }}

    /// Disable editing and popover opening.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt the initial range on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Anchor inside a full-size root `Stack` for `QUAD_OVERLAY` popup layering.
    pub fn anchor(mut self, x: f32, y: f32) -> Self {{
        self.anchor = Some((x, y));
        self
    }}

    /// Lower this date range picker into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        tree.date_range_picker(
            parent,
            self.action_id,
            &self.label,
            &self.start_iso,
            &self.end_iso,
            self.width,
            self.cell,
            self.size,
            self.disabled,
            self.controlled,
            self.anchor,
        )
    }}
}}

// ---------------------------------------------------------------------------
// Table (`packages/components/display/table.blood`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct TableRowSpec {{
    key: String,
    cells: Vec<String>,
    selected: bool,
    disabled: bool,
    danger: bool,
    status: Option<SemanticColor>,
}}

{doc_for("poraui.table", "Sortable virtualized data table.")}
#[must_use]
#[derive(Clone, Debug)]
pub struct TableBuilder {{
    action_id: u32,
    width: f32,
    row_height: f32,
    visible_rows: u32,
    checkmarks: bool,
    multi_select: bool,
    disabled: bool,
    controlled: bool,
    columns: Vec<(String, f32, bool)>,
    rows: Vec<TableRowSpec>,
}}

impl TableBuilder {{
    /// Create a new table builder targeting Blood `poraui.table`.
    pub fn new(action_id: u32) -> Self {{
        Self {{
            action_id,
            width: 0.0,
            row_height: 40.0,
            visible_rows: 6,
            checkmarks: true,
            multi_select: false,
            disabled: false,
            controlled: false,
            columns: Vec::new(),
            rows: Vec::new(),
        }}
    }}

    /// Set explicit table width in points (`0.0` fills parent width).
    pub fn width(mut self, width: f32) -> Self {{
        self.width = width;
        self
    }}

    /// Set row height in points.
    pub fn row_height(mut self, height: f32) -> Self {{
        self.row_height = height;
        self
    }}

    /// Set visible row count for virtualization.
    pub fn visible_rows(mut self, rows: u32) -> Self {{
        self.visible_rows = rows;
        self
    }}

    /// Show or hide selection checkmarks.
    pub fn checkmarks(mut self, show: bool) -> Self {{
        self.checkmarks = show;
        self
    }}

    /// Enable multi-row selection mode.
    pub fn multi_select(mut self, multi: bool) -> Self {{
        self.multi_select = multi;
        self
    }}

    /// Disable row selection and column sorting.
    pub fn disabled(mut self, disabled: bool) -> Self {{
        self.disabled = disabled;
        self
    }}

    /// Force Blood to adopt selected row keys on every commit.
    pub fn controlled(mut self, controlled: bool) -> Self {{
        self.controlled = controlled;
        self
    }}

    /// Add one column (`title`, `width = 0.0` for fill, `sortable`).
    pub fn column(mut self, title: impl Into<String>, width: f32, sortable: bool) -> Self {{
        self.columns.push((title.into(), width, sortable));
        self
    }}

    /// Add one selectable row (`key`, cell values, `selected`, optional trailing badge `status`).
    pub fn row<I, S>(
        mut self,
        key: impl Into<String>,
        cells: I,
        selected: bool,
        status: Option<SemanticColor>,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.rows.push(TableRowSpec {{
            key: key.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            selected,
            disabled: false,
            danger: false,
            status,
        }});
        self
    }}

    /// Add one row with explicit `disabled` and `danger` flags.
    pub fn row_with_flags<I, S>(
        mut self,
        key: impl Into<String>,
        cells: I,
        selected: bool,
        disabled: bool,
        danger: bool,
        status: Option<SemanticColor>,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {{
        self.rows.push(TableRowSpec {{
            key: key.into(),
            cells: cells.into_iter().map(Into::into).collect(),
            selected,
            disabled,
            danger,
            status,
        }});
        self
    }}

    /// Lower this table, its columns, and its rows into `tree` under `parent`.
    pub fn push(self, tree: &mut WidgetTree, parent: NodeId) -> NodeId {{
        let id = tree.table(
            parent,
            self.action_id,
            self.width,
            self.row_height,
            self.visible_rows,
            self.checkmarks,
            self.multi_select,
            self.disabled,
            self.controlled,
        );
        for (title, w, sortable) in self.columns {{
            tree.table_column(id, title, w, sortable);
        }}
        for row in self.rows {{
            let refs: Vec<&str> = row.cells.iter().map(String::as_str).collect();
            tree.table_row(
                id,
                &row.key,
                &refs,
                row.selected,
                row.disabled,
                row.danger,
                row.status,
            );
        }}
        id
    }}
}}
'''


def render_rust(schema: dict[str, Any]) -> str:
    comps = schema["components"]
    by_name = {c["name"]: c for c in comps}
    meta_rows = []
    for c in comps:
        nk = f"Some(NodeKind::{c['node_kind']})" if c.get("node_kind") else "None"
        meta_rows.append(
            "    BloodComponentMeta {\n"
            f"        name: {rust_str(c['name'])},\n"
            f"        family: {rust_str(c['family'])},\n"
            f"        source_file: {rust_str(c['file'])},\n"
            f"        doc: {rust_str(c['doc'])},\n"
            f"        blood_sig: {rust_str(c['sig'])},\n"
            f"        node_kind: {nk},\n"
            "    },"
        )
    meta_block = "\n".join(meta_rows)
    builders = render_builder_code(by_name)
    return (
        "// @generated by scripts/gen_surface_builders.py from `blood --json map --sig --docs`.\n"
        "// Do not edit by hand; re-run `python scripts/gen_surface_builders.py`.\n\n"
        "//! Generated Blood component catalog and typed Rust prop builders targeting\n"
        "//! [`crate::WidgetTree`] across all 7 Pora.UI component families\n"
        "//! (Buttons, Forms, Display + Table, Overlays, Charts, Colors, Dates).\n\n"
        "use crate::tree::{\n"
        "    ButtonVariant, ChipVariant, ColorChannel, ColorSpace, ControlSize, NodeId, NodeKind,\n"
        "    Orientation, SemanticColor, SurfaceLevel, TextRole, WidgetTree,\n"
        "};\n\n"
        "/// Metadata for one public Blood `ui.View` component extracted from `blood --json map`.\n"
        "#[derive(Clone, Copy, Debug, Eq, PartialEq)]\n"
        "pub struct BloodComponentMeta {\n"
        "    /// Fully qualified Blood symbol name (e.g., `\"poraui.button\"`).\n"
        "    pub name: &'static str,\n"
        "    /// Component family directory (`buttons`, `forms`, `display`, `overlays`, `charts`, `colors`, `dates`).\n"
        "    pub family: &'static str,\n"
        "    /// Blood package-relative source path.\n"
        "    pub source_file: &'static str,\n"
        "    /// Canonical Blood doc comment.\n"
        "    pub doc: &'static str,\n"
        "    /// Exact Blood function signature reported by `blood --json map --sig`.\n"
        "    pub blood_sig: &'static str,\n"
        "    /// Retained `WidgetTree` [`NodeKind`] if lowered by `poraui.surface_ffi`.\n"
        "    pub node_kind: Option<NodeKind>,\n"
        "}\n\n"
        f"/// Complete catalog of all {len(comps)} public Blood `ui.View` component entry points\n"
        "/// extracted from `bindings/blood/packages/components` via `blood --json map --sig --docs`.\n"
        "pub const BLOOD_COMPONENTS: &[BloodComponentMeta] = &[\n"
        f"{meta_block}\n"
        "];\n"
        f"{builders}"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blood", help="Path to `blood` CLI executable to run `blood --json map --sig --docs`.")
    parser.add_argument("--map", help="Path to a pre-generated `blood --json map --sig --docs` JSON file.")
    parser.add_argument("--check", action="store_true", help="Verify generated files are up to date without writing.")
    args = parser.parse_args()

    try:
        if args.blood:
            raw_map = load_raw_map_from_blood(args.blood)
            schema = extract_components_schema(raw_map)
        elif args.map:
            with open(args.map, "r", encoding="utf-8") as f:
                raw_map = json.load(f)
            schema = extract_components_schema(raw_map)
        else:
            if not SCHEMA_PATH.exists():
                print(
                    f"ERROR: {SCHEMA_PATH} does not exist; pass --blood or --map first.",
                    file=sys.stderr,
                )
                return 2
            with open(SCHEMA_PATH, "r", encoding="utf-8") as f:
                schema = json.load(f)
            # Re-apply LOWERED_NODE_KINDS so --check catches edits to LOWERED_NODE_KINDS without --blood.
            for comp in schema.get("components", []):
                comp["node_kind"] = LOWERED_NODE_KINDS.get(comp["name"])
            seen_names = {c["name"] for c in schema.get("components", [])}
            missing = sorted(k for k in LOWERED_NODE_KINDS if k not in seen_names)
            if missing:
                raise RuntimeError(
                    "LOWERED_NODE_KINDS references Blood components missing from schema: "
                    + ", ".join(missing)
                )
            schema["lowered_count"] = sum(
                1 for c in schema.get("components", []) if c.get("node_kind") is not None
            )
    except (OSError, RuntimeError, json.JSONDecodeError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1

    schema_text = json.dumps(schema, indent=2, ensure_ascii=False) + "\n"
    rs_text = render_rust(schema)

    if args.check:
        ok = True
        if not SCHEMA_PATH.exists() or SCHEMA_PATH.read_text(encoding="utf-8") != schema_text:
            print(f"DRIFT: {SCHEMA_PATH} is out of date.", file=sys.stderr)
            ok = False
        if not OUT_RS.exists() or OUT_RS.read_text(encoding="utf-8") != rs_text:
            print(
                f"DRIFT: {OUT_RS} is out of date. Run `python scripts/gen_surface_builders.py`.",
                file=sys.stderr,
            )
            ok = False
        if not ok:
            return 1
        print(
            f"OK: {OUT_RS.relative_to(REPO_ROOT)} matches {SCHEMA_PATH.relative_to(REPO_ROOT)} "
            f"({schema['component_count']} Blood components, {schema['lowered_count']} lowered components, 43 Rust builders)."
        )
        return 0

    SCHEMA_PATH.parent.mkdir(parents=True, exist_ok=True)
    SCHEMA_PATH.write_text(schema_text, encoding="utf-8", newline="\n")
    OUT_RS.write_text(rs_text, encoding="utf-8", newline="\n")
    print(
        f"Generated {SCHEMA_PATH.relative_to(REPO_ROOT)} and {OUT_RS.relative_to(REPO_ROOT)} "
        f"({schema['component_count']} Blood components, {schema['lowered_count']} lowered components, 43 Rust builders)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
