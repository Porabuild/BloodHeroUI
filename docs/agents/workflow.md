# Workflow

Pin the compiler with `workspace.blood`. A typical shell uses `export BLOOD_DB="$(mktemp -d)/store" BLOOD_JOBS=3 BLOOD_THREADS=3`. Keep that directory for the session. Fetch packages once with `blood pkg fetch` and bind the workspace with `blood load .`.

Components live in `hero`. Use `hero.core` for data and math, `hero.theme` for tokens, `hero.scene` for headless tests, `hero.capture` for recording and `hero.terminal` for the optional pane adapter. Git dependencies must own the namespaces they declare. Core and theme need neither FFI nor OS capabilities. Only executable entry points provide the OS and window layers. Keep PTY, HTTP and transport grants on the optional terminal path. See [installation](installation.md) for the corresponding Git manifests.

## Change and verify

- For a source change, run `blood test --guard path/to/file_tests.blood` and the corresponding `blood check` and `blood lint` targets.
- For dates, filtering or color math, add seeded property cases and run `python3 scripts/fuzz.py --cases 512`. The native guard and VM tape provider are separate compiler modes.
- For a dependency change, run `python3 scripts/check_consumer.py` to install each tier from Git into an unrelated directory. Add `--published` to verify the remote tag after release.
- For public APIs, document the declaration, fields and defaults. Update `scripts/snippets.py` and `docs/catalog.json` if the call shape changes. Regenerate with `python3 scripts/docs.py` and run `python3 scripts/docs.py --check --link`.
- For tokens, edit `scripts/theme_tokens.py` and regenerate (dark `overlay_hairline` is `0.10`, dark `surface_ring` is `0.07`, and `Theme.soft_foreground` binary-searches dark inks to `>= 4.5:1` across all 7 presets × vibrant modes). For icons, regenerate from `assets/lucide` with `scripts/sync_lucide.py`. Use `hero.hero_icon_rotated` or `hero.paint_icon_rotated` when rotating glyphs because Blood 0.0.23 disables node rotation on GPU backends (`rotation_supported = false`). Preserve notices and verify both generators with `--check`.
- For the gallery, edit its demos and update `scripts/scenes.py` before regenerating (currently 74 components and 192 scenes). Check the entire binary registry against the declared scenes.
- Before changing focus, borders, RTL text alignment or `ui.kit` interop, review the six proved upstream Blood 0.0.23 engine limits (`U1–U6`) in [components](components.md#upstream-blood-0023-engine-limits-u1u6).
- Before a release, run the workspace guard, lint, check, native builds and Wasm verification. Archive measurements from each actual host. Review [the platform notes](../platforms.md).

The web documentation consumes the compiler-derived catalog. Use `python3 scripts/stage_site.py --site ../porabuild-website --docs` to refresh the raw text endpoints, manifest, program sources, checksums and catalog. Keep real screenshots distinct from reference captures.
