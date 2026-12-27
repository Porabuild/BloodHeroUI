#!/usr/bin/env python3
"""Validate docs/examples/*.json and generate gallery/examples_registry.blood."""

from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

from scenes import CATALOG, ROOT

EXAMPLES_DIR = ROOT / "docs/examples"
REGISTRY_PATH = ROOT / "gallery/examples_registry.blood"
REQUIRED_KEYS = {"id", "title", "description", "scene", "fn", "code"}
ID_RE = re.compile(r"^[a-z0-9][a-z0-9-]*$")
FN_RE = re.compile(r"^[a-z_][a-z0-9_]*$")


def load_examples(*, allow_partial: bool = False) -> dict[str, list[dict[str, str]]]:
    """Read and validate all docs/examples/*.json files."""
    catalog_slugs = {entry["slug"] for entry in CATALOG}
    files = sorted(EXAMPLES_DIR.glob("*.json")) if EXAMPLES_DIR.is_dir() else []
    merged: dict[str, list[dict[str, str]]] = {}
    seen_fns: dict[str, str] = {}
    seen_scenes: set[str] = set()

    for path in files:
        data = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(data, dict):
            raise ValueError(f"{path.name}: expected a JSON object mapping slug -> examples[]")
        for slug, items in data.items():
            if slug not in catalog_slugs:
                raise ValueError(f"{path.name}: unknown component slug {slug!r}")
            if slug in merged:
                raise ValueError(f"{path.name}: duplicate component slug {slug!r}")
            if not isinstance(items, list) or not items:
                raise ValueError(f"{path.name}: {slug!r} must be a non-empty list")
            seen_ids: set[str] = set()
            clean_items: list[dict[str, str]] = []
            for idx, item in enumerate(items):
                if not isinstance(item, dict):
                    raise ValueError(f"{path.name}: {slug}[{idx}] must be an object")
                missing = REQUIRED_KEYS - set(item)
                if missing:
                    raise ValueError(f"{path.name}: {slug}[{idx}] missing keys {sorted(missing)}")
                for key in REQUIRED_KEYS:
                    if not isinstance(item[key], str) or not item[key].strip():
                        raise ValueError(f"{path.name}: {slug}[{idx}].{key} must be a non-empty string")
                ex_id = item["id"]
                if not ID_RE.match(ex_id):
                    raise ValueError(f"{path.name}: {slug}[{idx}].id {ex_id!r} must match {ID_RE.pattern}")
                if ex_id in seen_ids:
                    raise ValueError(f"{path.name}: duplicate example id {ex_id!r} in {slug!r}")
                seen_ids.add(ex_id)
                scene = item["scene"]
                expected_scene = f"example:{slug}:{ex_id}"
                if scene != expected_scene:
                    raise ValueError(f"{path.name}: {slug}[{idx}].scene must be {expected_scene!r}, got {scene!r}")
                if scene in seen_scenes:
                    raise ValueError(f"{path.name}: duplicate scene {scene!r}")
                seen_scenes.add(scene)
                fn_name = item["fn"]
                if not FN_RE.match(fn_name):
                    raise ValueError(f"{path.name}: {slug}[{idx}].fn {fn_name!r} must match {FN_RE.pattern}")
                if fn_name in seen_fns:
                    raise ValueError(f"{path.name}: duplicate fn {fn_name!r} (already used by {seen_fns[fn_name]})")
                seen_fns[fn_name] = scene
                clean_items.append(
                    {
                        "id": ex_id,
                        "title": item["title"],
                        "description": item["description"],
                        "scene": scene,
                        "fn": fn_name,
                        "code": item["code"],
                    }
                )
            merged[slug] = clean_items

    if not allow_partial:
        missing_slugs = sorted(catalog_slugs - set(merged))
        if missing_slugs:
            raise ValueError(f"Missing component examples for {len(missing_slugs)} slug(s): {missing_slugs[:8]}")
    return merged


def ordered_entries(examples: dict[str, list[dict[str, str]]]) -> list[dict[str, str]]:
    """Return example entries ordered by docs/catalog.json order."""
    entries: list[dict[str, str]] = []
    for item in CATALOG:
        entries.extend(examples.get(item["slug"], ()))
    return entries


def render_registry(examples: dict[str, list[dict[str, str]]]) -> str:
    """Render gallery/examples_registry.blood source text."""
    entries = ordered_entries(examples)
    if not entries:
        return (
            "// Generated from docs/examples/*.json by scripts/component_examples.py.\n"
            "namespace gallery\n"
            "\n"
            "priv const EXAMPLE_SCENES: [str; 0] = []\n"
            "\n"
            "priv fn is_example_scene(_scene: str) -> bool { false }\n"
            "\n"
            "priv fn draw_example(s: Model, mut v: ui.View<Msg>, _scene: str) {\n"
            "    demo(s, mut v)\n"
            "}\n"
        )
    lines = [
        "// Generated from docs/examples/*.json by scripts/component_examples.py.",
        "namespace gallery",
        "",
        f"priv const EXAMPLE_SCENES: [str; {len(entries)}] = [",
    ]
    for entry in entries:
        lines.append(f'    "{entry["scene"]}",')
    lines.extend(
        [
            "]",
            "",
            "priv fn is_example_scene(scene: str) -> bool {",
            "    for name in EXAMPLE_SCENES { if name == scene { return true } }",
            "    false",
            "}",
            "",
            "priv fn draw_example(s: Model, mut v: ui.View<Msg>, scene: str) {",
            "    match scene {",
        ]
    )
    for entry in entries:
        lines.append(f'        "{entry["scene"]}" => {entry["fn"]}(s, mut v)')
    lines.extend(
        [
            "        _ => demo(s, mut v)",
            "    }",
            "}",
            "",
        ]
    )
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if gallery/examples_registry.blood is out of date")
    parser.add_argument("--allow-partial", action="store_true", help="Allow a subset of the 74 catalog components")
    args = parser.parse_args()
    examples = load_examples(allow_partial=args.allow_partial)
    body = render_registry(examples)
    if args.check:
        if not REGISTRY_PATH.exists() or REGISTRY_PATH.read_text(encoding="utf-8") != body:
            raise SystemExit(
                f"Drift in {REGISTRY_PATH.relative_to(ROOT)}. Run python3 scripts/component_examples.py"
            )
    else:
        REGISTRY_PATH.write_text(body, encoding="utf-8")
    total = sum(len(items) for items in examples.values())
    print(f"{len(examples)}/{len(CATALOG)} components · {total} examples -> {REGISTRY_PATH.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
