#!/usr/bin/env python3
"""Generate the native and WebAssembly registry from the reviewed component catalogue."""

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "gallery/scenes.blood"
CATALOG = json.loads((ROOT / "docs/catalog.json").read_text())
SHELL = [
    "overview",
    "buttons",
    "buttons-extras",
    "surfaces",
    "surfaces-extras",
    "forms",
    "forms-inputs",
    "navigation",
    "navigation-extras",
    "colors",
    "dates",
    "charts",
    "overlays",
    "states",
    "rune-kit-interop",
    "modal-open",
    "alert-dialog-open",
    "drawer-open",
    "popover-open",
    "tooltip-open",
    "hover-card-open",
    "dropdown-open",
    "select-open",
    "combobox-open",
    "toast-open",
    "command-palette-open",
]
STATES = [
    "dropdown-open",
    "select-open",
    "combobox-open",
    "autocomplete-open",
    "tooltip-open",
    "toast-open",
    "colorpicker-open",
    "datepicker-open",
    "daterangepicker-open",
    "button-variants",
    "input-states",
    "checkbox-states",
    "switch-states",
    "tabs-secondary",
    "alert-statuses",
    "badge-variants",
    "chip-variants",
    "slider-states",
    "linechart-inspect",
    "barchart-layouts",
]
TILES = sorted(
    [entry["slug"] for entry in CATALOG],
    key=lambda s: (s in ("heroicon", "hovercard", "commandpalette"), s),
)
FOCUSED = sorted(TILES + ["theme-preview"])
SCENES = (
    SHELL
    + ["tile:" + s for s in TILES]
    + ["state:" + s for s in STATES]
    + ["focused:" + s for s in FOCUSED]
)


def generate():
    assert len(set(SCENES)) == len(SCENES) == 211
    assert {e["state"] for e in CATALOG if "state" in e} == set(STATES)
    result = [
        "// Generated from docs/catalog.json by scripts/scenes.py.",
        "namespace gallery",
        "",
        f"priv const SCENES: [str; {len(SCENES)}] = [",
    ]
    result.extend('    "' + s + '",' for s in SCENES)
    result += ["]", "", "priv fn state_part(name: str) -> str {", "    match name {"]
    result.extend(
        f'        "{e["state"]}" => "{e["slug"]}"' for e in CATALOG if "state" in e
    )
    result += [
        '        _ => ""',
        "    }",
        "}",
        "",
        "priv fn demo(s: Model, mut v: ui.View<Msg>) {",
        "    match s.part {",
    ]
    result.extend(
        f'        "{e["slug"]}" => demo_{e["function"]}(s, mut v)' for e in CATALOG
    )
    result += [
        '        "theme-preview" => demo_theme_preview(s, mut v)',
        "        _ => ()",
        "    }",
        "}",
        "",
    ]
    return "\n".join(result)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--check", action="store_true")
    if p.parse_args().check:
        if OUT.read_text() != generate():
            raise SystemExit("Scene registry drift. Run scripts/scenes.py")
    else:
        OUT.write_text(generate())
    print(f"{len(SHELL)} shell + {len(TILES)} tiles + {len(STATES)} states + {len(FOCUSED)} focused = {len(SCENES)} scenes")
