# BloodHeroUI

[HeroUI v3.2.7](https://www.heroui.com) design system built on the [Blood](https://github.com/anomalyco/blood) programming language (`pkg/ui`), designed for native GPU desktop applications across **macOS (Metal)**, **Windows (D3D12)**, and **Linux (Vulkan / `wgpu-native`)**.

BloodHeroUI brings the full HeroUI v3 component catalog, OKLCH/OKLab semantic theme tokens, embedded Lucide SVG icons (`lucide-static` v1.31.0 rasterized via `pkg/svg`), and a headless visual parity gallery to Blood — matching the design language and parity standards of sibling libraries [`RuneHeroUI`](https://github.com/Porabuild/RuneHeroUI) and [`HeroGPUI`](https://github.com/Porabuild/HeroGPUI).

## Planned Scope

- **Core (`core/`):** HeroUI v3 semantic vocabularies (`Color`, `Variant`, `Size`, `Radius`), OKLCH/OKLab color math & live soft/hover mixing, validation, selection, formatting, and civil date/time primitives.
- **Theming & Icons (`theme/`):** `Theme` / `ThemeBuilder`, Light & Dark OKLCH palettes, skins, JSON `ThemeDocument`, `ui.kit` token interop, and 245 embedded Lucide SVG icons uploaded as 2× Retina textures via `pkg/svg` (consistent across macOS, Windows, and Linux).
- **Components (`components/`):** All **66 HeroUI v3.2.7 parity tiles** across `display`, `buttons`, `forms`, `overlays`, `colors`, and `dates`, plus `HeroIcon`, `HoverCard`, and `CommandPalette`.
- **Headless Gallery & Parity Harness (`gallery/`):** 10-category interactive gallery, 66 `tile:<slug>` scenes (132 light/dark renders), 18 `state:<name>` scenes (36 overlay/forced-state renders), and automated headless PNG snapshot capture (`SurfaceMode.Headless` → `present_offscreen` → `read_pixels` → `image.png_encode`).
- **Cross-Platform Verification:** macOS (Metal), Windows x86-64 (D3D12 + DirectWrite), and Linux (Vulkan / `wgpu-native`) CI and visual parity checks.

## Status

Initial repository setup. Implementation in progress.

## License

Licensed under the [Apache License, Version 2.0](LICENSE) (with Lucide icon notices under ISC / MIT).
