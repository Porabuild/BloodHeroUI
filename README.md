# BloodHeroUI

[Documentation](https://porabuild.com/bloodheroui) · [Component gallery](https://porabuild.com/bloodheroui/docs/components) · [Downloads](https://github.com/Porabuild/BloodHeroUI/releases) · [Agent reference](llms.txt)

Build [Blood](https://github.com/anomalyco/blood) apps with 82 typed controls, including charts, 245 Lucide icons and shared themes across macOS, Windows, Linux and the web.

## Start with an agent

> Build [describe your app] in Blood with BloodHeroUI. Read https://porabuild.com/bloodheroui/llms.txt and use its package.blood example and hero.* APIs. Run the app and verify its main workflows.

[Try the gallery](https://porabuild.com/bloodheroui/gallery/index.html) · [See the examples](https://porabuild.com/bloodheroui/docs/examples)

![Blood Red on Metal in light and dark modes](docs/images/gallery-appearances.png)

## Use the library

A desktop app can use the following `package.blood`. Keep all three source paths on the same tag. The application owns the window host and callback grant.

```blood
Package {
    name: "sample_button"
    entry: "sample_button.main"
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "ui.app", source: .Blood, allow_ffi: true }
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.2.0", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.2.0", path: "packages/theme" } }
        Dep { name: "hero", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.2.0", path: "packages/components" } }
    ]
}
```

Save this as `main.blood`. Run `blood pkg lock`, `blood load .`, `blood check`, `blood lint` and `blood run`. For first-time host prerequisites (Xcode Command Line Tools on macOS, Visual Studio Build Tools + LLVM on Windows, or distro packages + `wgpu-native 29.0.1.1` on Linux), see the [platform quick starts](docs/platforms.md).

```blood
namespace sample_button

@derive(Copy)
priv enum Msg { Act }
priv struct Model {
    theme: hero.theme.Theme
    on: bool = false
}

priv fn draw(s: Model, mut v: ui.View<Msg>) {
    let t = s.theme
    hero.page(mut v, "page", t) { mut v =>
        v.col("sample", ui.Box { w: .Fixed(360.0), gap: 12.0, align: .Center }) { mut v =>
            hero.button(mut v, "save", if s.on { "Saved" } else { "Save" }, t, hero.Button { icon: .Some(.Check) }, Msg.Act)
        }
    }
}

priv fn on(mut s: Model, move msg: Msg, mut _cmds: ui.Cmds<Msg>) {
    match msg { .Act => s.on = !s.on }
}

/// Open this example.
pub fn main() -> u8 {
    provide { ui.WindowHost } {
        let model = Model { theme: hero.theme.Theme.skin(.Dark, .BloodRed) }
        ui.app.run("BloodHeroUI", 560.0, 480.0, move model, draw, on)
    }
}
```

Blood resolves qualified names without import statements. `hero.core.Color` describes intent. `hero.core.RgbaColor` holds linear color values. `hero.ink` converts them for the GPU without a second transfer function.

The website opens in Blood Red. Pass `--accent blood-red` for the same palette in the gallery and all four examples. Native `hero.theme.Theme.light()` and `hero.theme.Theme.dark()` use the default blue. An explicit `?accent=default-blue` selects it in a web embed.

For a pure library, a scene test, a capture-enabled app or a terminal pane, copy the corresponding [standalone manifest and example](docs/agents/installation.md). Blood checks both the permissions a downloaded package declares and the ones your application grants it.

## Run the gallery

Use the matching Blood 0.0.25 release and Clang 16 or newer (Clang 19+ recommended on Linux). Keep the compiler store and package cache outside this directory. On Linux, run the [Quick Start setup](docs/platforms.md#linux-x86-64-and-arm64) once to install distro GUI/font/Vulkan packages and `wgpu-native 29.0.1.1` (`python3 scripts/linux/setup.py`) — stock `blood build` / `blood run` needs no Rust or release tooling.

```sh
export BLOOD_DB="$(mktemp -d)/store"
blood pkg fetch
blood load .
blood build gallery.main -o blood-heroui-gallery
./blood-heroui-gallery --list-scenes
./blood-heroui-gallery --scene focused:button --theme dark --accent blood-red --snap button.png
./blood-heroui-gallery --accent blood-red
```

Use `blood build hello.main`, `blood build form.main`, `blood build theme_switch.main` or `blood build workspace.main` for a standalone app. All accept the [same capture arguments](docs/agents/headless-gallery.md).

### Maintainer release builds & CI

For the optimized native release (which on Linux adds the AccessKit AT-SPI accessibility bridge, Wayland `text-input-v3` bindings and X11 window lifetime fixes via Clang 19+, `wayland-protocols`, Cargo and Rust 1.89+), run `python3 scripts/build_release.py gallery.main -o gallery-app`. See the [platform instructions](docs/platforms.md) for maintainer release and CI dependencies across Linux, Windows D3D12 and macOS, the [rendering architecture](docs/architecture.md), and the [frame timing results](docs/performance.md).

## Packages

| Path | Package | Use |
| --- | --- | --- |
| `packages/core` | `hero.core` | Color math, Unicode filtering, validation, selection and civil dates. No system permissions. |
| `packages/theme` | `hero.theme` | Typed tokens, seven presets, sparse JSON and SVG data. No system permissions. |
| `packages/components` | `hero` | Direct `ui.View` emission, native input, graphics, motion and accessibility |
| `packages/scene` | `hero.scene` | Headless scene tests, stable paths and spring reservation. No filesystem, process or environment access |
| `packages/headless` | `hero.capture` | Window entry points, offscreen PNGs, motion traces and video. Requires explicit host permissions |
| `adapters/terminal` | `hero.terminal` | Optional terminal palette, isolated from the core and theme capability sets |
| `gallery` | `gallery` | Desktop gallery and zero-import `ui.web` application |
| `benchmarks` | `benchmarks` | Release measurements for six virtualized collection controls |
| `checks` | `checks` | Text-free GPU verification for every icon at both backing scales |

## Development

[Workflow](docs/agents/workflow.md) · [Components](docs/agents/components.md) · [Headless capture](docs/agents/headless-gallery.md) · [Performance](docs/performance.md) · [Parity matrix](docs/parity.md) · [Verification](docs/verification.md)

Run `blood check`, `blood lint` and `blood test --guard` before release. Generate documentation with `python3 scripts/docs.py`. The [full offline reference](llms-full.txt) includes a runnable program for every component. See [components](docs/agents/components.md#upstream-blood-0025-engine-limits-u1u8) for the eight proved upstream Blood 0.0.25 engine limits (`U1–U8`).

## Agents

Install [the downstream skill](skills/blood-heroui/SKILL.md) with `gh skill install Porabuild/BloodHeroUI blood-heroui --agent codex --scope user` or copy its directory into your agent's skill directory. Repository contributors should start with [AGENTS.md](AGENTS.md).

## License

[Apache-2.0](LICENSE). See [third-party notices](NOTICE) for Lucide, Feather, Blood, Wayland and the Linux accessibility adapter.
