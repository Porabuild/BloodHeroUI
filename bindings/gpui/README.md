# PoraUI

PoraUI is a UI library for Rust desktop applications. It brings the PoraUI
design system to Rust, built on GPUI, the GPU-accelerated framework behind the
Zed editor. It runs on Windows, macOS and Linux from one codebase.

It implements every component PoraUI documents; the gallery and
website show one page per component, except that a few pages cover a
component together with its group or slot siblings. Beyond PoraUI it adds
desktop extensions — `VirtualList`, `TreeView`, `ContextMenu`, `MenuBar`,
`ResizablePanelGroup`, `TitleBar`, `Sidebar`, `CommandPalette`, `HoverCard`,
i18n, theme files with hot reload and a test kit — listed at
<https://porabuild.com/poraui/gpui/docs/extensions>.

```rust
use poraui_gpui::*;

impl Render for MyApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        app_focus_root(div()
            .size_full()
            .bg(cx.colors().background)
            .child(
                Button::new("save")
                    .label("Save changes")
                    .variant(Variant::Primary)
                    .on_press(cx.listener(|this, _, _, cx| this.save(cx))),
            ), window, cx)
    }
}
```

## Installation

Prerequisites: Rust 1.101 and the platform tooling GPUI needs (Xcode on macOS;
Wayland/X11 dev packages on Linux; nothing extra on Windows).

`poraui-gpui` is published on crates.io. Add it with `cargo add poraui-gpui`, or:

```toml
[dependencies]
poraui-gpui = "0.17"
```

That is the whole list. A git or path dependency on this repository works the same way. `poraui-gpui` is a facade: it depends on the official published
`gpui` and `gpui_platform` crates (`=0.3.0`) and re-exports them, so
`use poraui_gpui::*;` **is** GPUI and `poraui_gpui::application()` opens the
platform. Ordinary apps using PoraUI components and `poraui_gpui::actions!` do
not add `gpui` or `gpui_platform` to `[dependencies]` — a second copy of
GPUI is how versions drift apart. (Downstream crates that directly invoke GPUI
proc-macros such as `#[gpui::test]` or `#[derive(IntoElement)]` also list
`gpui = "=0.3.0"` in `[dev-dependencies]` or `[dependencies]` because
`gpui-macros 0.3.0` expands to `::gpui::...` paths.) The unrelated crates.io
`gpui` 0.2.2 crate is an older library.

Each layer is also reachable by name, and each is a Cargo feature:

| Path | Crate | Feature |
| --- | --- | --- |
| `poraui_gpui::*` | `gpui` | always |
| `poraui_gpui::platform`, `poraui_gpui::application` | `gpui_platform` | always |
| `poraui_gpui::core` | `poraui-gpui-core` | `core` (via `theme`) |
| `poraui_gpui::theme` | `poraui-gpui-theme` | `theme` (via `components`) |
| `poraui_gpui::components`, `poraui_gpui::*` | `poraui-gpui-components` | `components` (default) |
| `poraui_gpui::web` | `gpui_platform` | always, `cfg(wasm)` only |

Two more features only forward to GPUI: `test-support`
(`gpui/test-support` + `gpui_platform/test-support`, for your own
`#[gpui::test]`) and `profiler` (`gpui/profiler`); `multithreaded` forwards
`gpui_platform/multithreaded`, GPUI's multi-threaded web platform (wasm32
only — it needs a nightly toolchain and a cross-origin-isolated page, and is
off by default). `serde` forwards
`poraui-gpui-theme/serde` and is off by default: it is the sparse
`ThemeDocument` JSON applied through `ThemeBuilder`, not a dump of a
resolved `Theme`.

Then, inside `application().run(..)`:

1. Register the embedded icons with
   `poraui_gpui::application().with_assets(HeroGpuiAssets)`, or
   `HeroGpuiAssets::with_fallback(MyAppAssets)` when the app has assets of its
   own.
2. Initialize the enabled layers with `poraui_gpui::init(cx)` before opening a
   window. That is `ThemeProvider::init(cx)`; call
   `ThemeProvider::init_with(theme, cx)` instead to start from a custom theme.
3. Wrap the root element with `app_focus_root(root, window, cx)` so Tab and
   focus-visible behavior work across components.
4. Set the background, foreground and font family on the root view from
   tokens.

The whole program, with `poraui-gpui` as its only dependency:

```rust
use poraui_gpui::*;

actions!(demo, [Quit]);

struct Hello;

impl Render for Hello {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        app_focus_root(
            div()
                .size_full()
                .bg(cx.colors().background)
                .text_color(cx.colors().foreground)
                .font_family("Helvetica")
                .child(Button::new("save").label("Save changes")),
            window,
            cx,
        )
    }
}

fn main() {
    application().with_assets(HeroGpuiAssets).run(|cx: &mut App| {
        poraui_gpui::init(cx);
        let bounds = Bounds::centered(None, size(px(1280.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Hello),
        )
        .detach_and_log_err(cx);
    });
}
```

That program is a doctest in `crates/poraui/src/lib.rs`, so
`cargo test --doc -p poraui-gpui` compiles it rather than this file asserting that
it would. `actions!` is PoraUI's own copy of GPUI's macro: the upstream one
expands its derive as `::gpui::Action`, which requires a direct `gpui`
dependency. Eight names — `ColorSpace`,
`FontWeight`, `Menu`, `MenuItem`, `Orientation`, `Size`, `Surface` and
`TextAlign` — exist in both GPUI and PoraUI; at `poraui-gpui`'s root the
PoraUI spelling wins, and GPUI's keep the `gpui::` path (`gpui::Size`).

## Examples

Small runnable crates under `examples/` use only the `poraui-gpui` facade:

```bash
cargo run -p poraui-gpui-example-hello-button     # one button, one counter
cargo run -p poraui-gpui-example-form             # validated Form with TextFields
cargo run -p poraui-gpui-example-theme-switch     # runtime light/dark switching
cargo run -p poraui-gpui-example-desktop-workbench # MenuBar + OS menus, ResizablePanelGroup, Table, Sheet
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution rules.

## Gallery

A desktop gallery ships with the library and documents every component:

```bash
cargo run -p poraui-gpui-gallery   # open the component gallery
cargo install --path gallery --locked  # install the gallery CLI from this checkout
cargo install poraui-gpui-gallery  # or install the published gallery CLI
```

There is no setup step: a fresh clone builds with plain `cargo` against the
published `gpui` and `gpui_platform` crates, with no `[patch.crates-io]`
overrides, vendored sources or git hooks.

`PORAUI_GPUI_PAGE` and `PORAUI_GPUI_THEME` select the page and appearance;
`PORAUI_GPUI_WINDOW_SIZE` sets the window size.

## Documentation

- Website: <https://porabuild.com/poraui/gpui> — every component page embeds
  PoraUI compiled to WebAssembly, running live next to its Rust code, and
  [`/docs/extensions`](https://porabuild.com/poraui/gpui/docs/extensions) lists
  every PoraUI extension, generated from `llms.txt`.
- `llms.txt` at the repository root: the full component API reference for
  agents. It is served verbatim at
  <https://porabuild.com/poraui/gpui/llms.txt>.
- [`docs/migration-0.17.md`](docs/migration-0.17.md): upgrading from 0.16
  to 0.17, with before/after code for each breaking change.
- [`docs/migration-0.16.md`](docs/migration-0.16.md): upgrading from 0.15
  to 0.16, with before/after code for each breaking change.
- [`docs/migration-0.15.md`](docs/migration-0.15.md): upgrading from 0.14
  to 0.15, with before/after code for each breaking change.
- [`docs/migration-0.13.md`](docs/migration-0.13.md): upgrading from 0.12
  to 0.13, with before/after code for each breaking change.
- [`docs/migration-0.11.md`](docs/migration-0.11.md): upgrading from 0.10
  to 0.11, with before/after code for each breaking change.
- `AGENTS.md` and `docs/agents/`: the contributor and agent guides.

## Verification

Audit tooling under `.shots/` checks the implementation against the upstream
design system. See `docs/agents/parity.md` for what each audit reads and what
it proves. The lint gate is `bash .shots/lint.sh`.

## License

Apache-2.0. This library derives component behavior, design tokens, styles,
and documentation structure from PoraUI, Copyright 2025 NextUI Inc., also
Apache-2.0. See `LICENSE` and `NOTICE`.
