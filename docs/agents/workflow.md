# Workflow

Pin the compiler with `workspace.blood`. A typical shell uses `export BLOOD_DB="$(mktemp -d)/store" BLOOD_JOBS=3 BLOOD_THREADS=3`. Keep that directory for the session. Fetch packages once with `blood pkg fetch` and bind the workspace with `blood load .`.

Components live in `hero`. Use `hero.core` for data and math, `hero.theme` for tokens, `hero.capture` for rendering tools and `hero.terminal` for the optional pane adapter. Git dependencies must own the namespaces they declare. Core and theme have empty capability sets. The component package depends on Blood's UI runtime. The headless library requests effects from its caller. Only executable entry points provide the OS and window layers. Keep PTY, HTTP and transport grants on the optional terminal path.

## Change and verify

- For a source change, run `blood test --guard path/to/file_tests.blood` and the corresponding `blood check` and `blood lint` targets.
- For dates, filtering or color math, add seeded property cases and run `python3 scripts/fuzz.py --cases 512`. The native guard and VM tape provider are separate compiler modes.
- For a dependency change, run `python3 scripts/check_consumer.py` to install the README as an external Git dependency.
- For public APIs, document the declaration, fields and defaults. Update `scripts/snippets.py` and `docs/catalog.json` if the call shape changes. Regenerate with `python3 scripts/docs.py` and run `python3 scripts/docs.py --check --link`.
- For tokens, edit `scripts/theme_tokens.py` and regenerate. For icons, regenerate from `assets/lucide` with `scripts/sync_lucide.py`. Preserve notices and verify both generators with `--check`.
- For the gallery, edit its demos and update `scripts/scenes.py` before regenerating. Check the entire binary registry against the declared scenes.
- Before a release, run the workspace guard, lint, check, native builds and Wasm verification. Archive measurements from each actual host. Review [the platform notes](../platforms.md).

The web documentation consumes the compiler-derived catalog. Use `python3 scripts/stage_site.py --site ../porabuild-website --docs` to refresh the raw text endpoints, manifest, program sources, checksums and catalog. Keep real screenshots distinct from reference captures.
