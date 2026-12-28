#!/usr/bin/env python3
"""One schema produces the typed palette, sparse JSON record and resolver."""

import argparse
from pathlib import Path

OUTPUT = Path(__file__).resolve().parents[1] / "packages/theme/tokens.blood"
# Entries may depend on previously resolved tokens. Live derivations belong in theme.blood.
COLORS = {
    "background": (
        "Page background",
        "if dark { poraui.core.oklch(0.145, 0.004, 320.0) } else { poraui.core.oklch(0.973, 0.002, 85.0) }",
    ),
    "foreground": (
        "Primary text",
        "if dark { poraui.core.oklch(0.9851, 0.0, 0.0) } else { eclipse }",
    ),
    "muted": (
        "Secondary text",
        "if dark { poraui.core.oklch(0.70, 0.01, 255.0) } else { poraui.core.oklch(0.52, 0.01, 286.0) }",
    ),
    "scrollbar": ("Scroll track thumb", "poraui.core.with_alpha(foreground, 0.15)"),
    "surface": (
        "Card background",
        "if dark { poraui.core.oklch(0.185, 0.006, 320.0) } else { white }",
    ),
    "surface_foreground": ("Card text", "foreground"),
    "surface_secondary": (
        "Secondary surface",
        "if dark { poraui.core.oklch(0.2195, 0.0077, 285.74) } else { poraui.core.oklch(0.955, 0.003, 286.0) }",
    ),
    "surface_tertiary": (
        "Tertiary surface",
        "if dark { poraui.core.oklch(0.2074, 0.0118, 285.32) } else { poraui.core.oklch(0.94, 0.003, 286.0) }",
    ),
    "overlay": (
        "Floating surface",
        "if dark { poraui.core.oklch(0.215, 0.006, 320.0) } else { poraui.core.oklch(0.99, 0.002, 286.0) }",
    ),
    "overlay_foreground": ("Floating surface text", "foreground"),
    "overlay_hairline": (
        "Dark panel inset hairline",
        "poraui.core.with_alpha(white, if dark { 0.10 } else { 0.0 })",
    ),
    "segment": (
        "Selected tab background",
        "if dark { poraui.core.oklch(0.3057, 0.0073, 274.73) } else { poraui.core.oklch(0.975, 0.002, 286.0) }",
    ),
    "segment_foreground": ("Selected tab text", "foreground"),
    "default": (
        "Neutral fill",
        "if dark { poraui.core.oklch(0.2624, 0.0093, 285.74) } else { poraui.core.oklch(0.86, 0.004, 286.0) }",
    ),
    "default_foreground": ("Neutral text", "foreground"),
    "fill": (
        "Translucent inset fill for tab tracks and secondary fields",
        "poraui.core.with_alpha(foreground, if dark { 0.065 } else { 0.075 })",
    ),
    "fill_hover": (
        "Hovered translucent inset fill",
        "poraui.core.with_alpha(foreground, if dark { 0.10 } else { 0.11 })",
    ),
    "accent": ("Primary action", "d.preset.accent(dark)"),
    "accent_foreground": (
        "Primary action text",
        "if d.accent.is_none() && (d.preset == .Default || d.preset == .BloodRed) { white } else if d.accent.is_none() && d.preset == .Poracode { if dark { poraui.core.oklch(0.1491, 0.0171, 284.13) } else { white } } else { poraui.core.readable_color(accent) }",
    ),
    "success": (
        "Positive status",
        "if dark { poraui.core.oklch(0.74, 0.15, 150.0) } else { poraui.core.oklch(0.45, 0.16, 150.0) }",
    ),
    "success_foreground": (
        "Success text",
        "if d.success.is_some() { poraui.core.readable_color(success) } else if dark { eclipse } else { snow }",
    ),
    "warning": (
        "Caution status",
        "if dark { poraui.core.oklch(0.80, 0.13, 85.0) } else { poraui.core.oklch(0.50, 0.14, 78.0) }",
    ),
    "warning_foreground": (
        "Warning text",
        "if d.warning.is_some() { poraui.core.readable_color(warning) } else if dark { eclipse } else { snow }",
    ),
    "danger": (
        "Destructive status",
        "if dark { poraui.core.oklch(0.64, 0.21, 30.0) } else { poraui.core.oklch(0.56, 0.22, 30.0) }",
    ),
    "danger_foreground": (
        "Destructive text",
        "if d.danger.is_some() { poraui.core.readable_color(danger) } else { snow }",
    ),
    "field": ("Text input fill", "surface"),
    "field_foreground": ("Text input ink", "foreground"),
    "field_placeholder": (
        "Input placeholder",
        "if dark { poraui.core.oklch(0.6839, 0.0043, 286.28) } else { poraui.core.oklch(0.4542, 0.0048, 286.21) }",
    ),
    "field_border": ("Resting input outline", "poraui.core.RgbaColor { a: 0.0 }"),
    "border": (
        "Control outline",
        "if dark { poraui.core.oklch(0.31, 0.006, 286.0) } else { poraui.core.oklch(0.8402, 0.0055, 286.28) }",
    ),
    "separator": (
        "Section divider",
        "if dark { poraui.core.oklch(0.30, 0.006, 286.0) } else { poraui.core.oklch(0.88, 0.004, 286.0) }",
    ),
    "focus": ("Keyboard focus ring", "accent"),
    "link": ("Link text", "foreground"),
    "backdrop": (
        "Modal scrim",
        "poraui.core.RgbaColor { a: if dark { 0.6 } else { 0.5 } }",
    ),
}
SIZES = {
    "spacing": ("Spacing unit in points", "4.0", 0, 64),
    "radius": ("Base radius in points", "8.0", 0, 128),
    "field_radius": ("Field radius in points", "radius * 1.5", 0, 192),
    "border_width": ("Border width in points", "1.0", 0, 16),
    "field_border_width": ("Input border width in points", "0.0", 0, 16),
    "disabled_opacity": ("Opacity of disabled controls", "0.5", 0, 1),
    "ring_offset": ("Focus ring offset in points", "2.0", 0, 16),
    "tabs_hover_opacity": ("Tab hover opacity", "0.7", 0, 1),
    "font_xs": ("Caption size in points", "12.0", 6, 96),
    "font_sm": ("Control label size in points", "14.0", 6, 96),
    "font_md": ("Body size in points", "16.0", 6, 96),
    "font_lg": ("Heading size in points", "20.0", 6, 160),
    "font_xl": ("Title size in points", "30.0", 6, 192),
    "line_height": ("Body line-height ratio", "1.5", 1, 4),
}
TIMES = {
    "tooltip_delay_ms": 1500,
    "tooltip_close_delay_ms": 500,
    "tooltip_cooldown_ms": 500,
    "long_press_ms": 500,
    "hover_fade_ms": 100,
}


def generate():
    fields = []
    for name, (desc, expr) in COLORS.items():
        fields.append((name, desc, "poraui.core.RgbaColor", f"d.{name} ?? {expr}"))
    for role in ["default", "accent", "success", "warning", "danger"]:
        fields.append(
            (
                role + "_hover",
                role.title() + " hover override",
                "Option<poraui.core.RgbaColor>",
                f"d.{role}_hover",
            )
        )
    for name, (desc, default, lo, hi) in SIZES.items():
        fields.append(
            (
                name,
                desc + f", default {default}",
                "f32",
                f"bounded(d.{name} ?? {default}, {default}, {lo}.0, {hi}.0)",
            )
        )
    for name, value in TIMES.items():
        fields.append(
            (
                name,
                name.replace("_ms", "").replace("_", " ").capitalize()
                + f", default {value} ms",
                "u64",
                f"std.num.min(d.{name} ?? {value}, 60000)",
            )
        )
    lines = [
        "// Generated by scripts/theme_tokens.py. Edit the schema to update both records.",
        "namespace poraui.theme",
        "",
    ]
    for sparse in (False, True):
        lines += (
            [
                "/// Sparse JSON source. Omitted values follow the base preset and its live dependencies.",
                "@derive(Eq, std.Json)",
                "pub struct ThemeDocument {",
            ]
            if sparse
            else [
                "/// Resolved theme tokens, borrowed by every component.",
                "@derive(Eq, Hash)",
                "pub struct Theme {",
            ]
        )
        for name, ty, default, desc in [
            ("appearance", "Appearance", ".Light", "Color scheme"),
            ("preset", "Preset", ".Default", "Accent family"),
            ("vibrant", "bool", "false", "Higher chroma soft labels"),
            ("cursor_policy", "CursorPolicy", ".Auto", "Global pointer cursor policy"),
            ("scroll_behavior", "ScrollBehavior", ".Smooth", "Global scroll interpolation"),
        ]:
            lines += [
                f"    /// {desc}, default {default}.",
                f"    pub {name}: {ty}" + (f" = {default}" if sparse else ""),
            ]
        for name, desc, ty, _ in fields:
            if sparse:
                opt = ty if ty.startswith("Option") else f"Option<{ty}>"
                lines += [
                    "    /// " + desc + ". Absent by default.",
                    f"    @std.Json(omit_empty: true) pub {name}: {opt} = .None",
                ]
            else:
                lines += ["    /// " + desc + ".", f"    pub {name}: {ty}"]
        lines += ["}", ""]
    lines += [
        "/// Resolve base tokens in dependency order. Numeric overrides are bounded before layout.",
        "pub fn ThemeDocument.resolve(d: ThemeDocument) -> Theme {",
        "    let dark = d.appearance == .Dark",
        "    let white = poraui.core.RgbaColor { r: 1.0, g: 1.0, b: 1.0 }",
        "    let snow = poraui.core.oklch(0.9911, 0.0, 0.0)",
        "    let eclipse = poraui.core.oklch(0.2103, 0.0059, 285.89)",
    ]
    for name, _, ty, expr in fields:
        lines.append(f"    let {name}: {ty} = {expr}")
    lines += [
        "    Theme {",
        "        appearance: d.appearance, preset: d.preset, vibrant: d.vibrant",
        "        cursor_policy: d.cursor_policy, scroll_behavior: d.scroll_behavior",
    ]
    for i in range(0, len(fields), 4):
        lines.append("        " + ", ".join(a[0] for a in fields[i : i + 4]))
    lines += ["    }", "}", ""]
    lines += [
        "/// Capture differences against a skin, excluding dependent defaults.",
        "pub fn ThemeDocument.from_theme(t: Theme) -> ThemeDocument {",
        "    let d = ThemeDocument { appearance: t.appearance, preset: t.preset, vibrant: t.vibrant, cursor_policy: t.cursor_policy, scroll_behavior: t.scroll_behavior }",
        "    let dark = t.is_dark()",
        "    let white = poraui.core.RgbaColor { r: 1.0, g: 1.0, b: 1.0 }",
        "    let snow = poraui.core.oklch(0.9911, 0.0, 0.0)",
        "    let eclipse = poraui.core.oklch(0.2103, 0.0059, 285.89)",
    ]
    for name in [
        "foreground",
        "surface",
        "accent",
        "success",
        "danger",
        "warning",
        "radius",
    ]:
        lines.append(f"    let {name} = t.{name}")
    for name, _, ty, _ in fields:
        if ty.startswith("Option"):
            lines.append(f"    d.{name} = t.{name}")
        else:
            expr = (
                COLORS[name][1]
                if name in COLORS
                else SIZES[name][1]
                if name in SIZES
                else str(TIMES[name])
            )
            lines.append(
                f"    if t.{name} != ({expr}) {{ d.{name} = .Some(t.{name}) }}"
            )
    lines += ["    move d", "}", ""]
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    if parser.parse_args().check:
        if OUTPUT.read_text() != generate():
            raise SystemExit("Theme schema drift. Run scripts/theme_tokens.py")
    else:
        OUTPUT.write_text(generate())
