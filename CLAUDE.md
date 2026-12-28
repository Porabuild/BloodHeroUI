# BloodHeroUI contributor guide

Use Blood 0.0.25 and the toolchain guide. Inspect `git status --short` and preserve unrelated edits. Run `blood guide ui`, `blood guide packages`, `blood guide testing`, `blood guide style` and `blood guide perf` for the installed compiler's contracts.

- Read [workflow](docs/agents/workflow.md) for capability boundaries, verification and generated files.
- Use [standalone installations](docs/agents/installation.md) for exact dependency manifests and runnable examples outside this workspace.
- Read [components](docs/agents/components.md) for stable IDs, keyboard ownership, motion and selection.
- Read [headless gallery](docs/agents/headless-gallery.md) for scripts, screenshots, Wasm and replay.
- Read [performance](.claude/skills/performance/SKILL.md) for releases, list work and allocation budgets.
- Use [llms.txt](llms.txt) for public call shapes and [llms-full.txt](llms-full.txt) for full examples. `blood map --sig --docs 'hero.*'` reads the compiler index.

Keep the store outside this checkout, avoid symlinks, and use one heavy build at a time. Run the smallest relevant test target first. The final gate is `blood check`, `blood lint` with zero findings, `blood test --guard`, the release builds and the scripts in CI. Keep assertions and budgets intact. Audit keyboard, disabled input, stale events, motion interruption, retained caches and cleanup when changing behavior. Report any remaining gaps explicitly.
