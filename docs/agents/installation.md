# Standalone packages

Use one example per directory outside the library workspace. Save its manifest as `package.blood` and its implementation as `main.blood`. Install Blood 0.0.23, keep `BLOOD_DB` outside the directory, run `blood pkg lock` and commit the resulting `package.lock`. Then run `blood load .`, `blood check`, `blood lint` and `blood run`. For Linux host setup see [platforms](https://github.com/Porabuild/BloodHeroUI/blob/main/docs/platforms.md).

The core and theme manifests have no OS capabilities or FFI. The hostless scene harness needs the official UI library and its relayout callback, with an empty OS capability set. The optional CLI uses a host window, reads arguments and scripts, writes images and runs FFmpeg for videos. Its Git dependency must declare the delegated window and system effects. Adding those flags to ordinary controls is unnecessary.

The terminal demonstration only resolves colors. Its optional runtime has PTY and network dependencies. Review the terminal grants before adding that tier. Other examples do not grant the terminal graph.

## Civil dates

```blood
Package {
    name: "civil"
    entry: "civil.main"
    caps: []
    deps: [
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
    ]
}
```

```blood
namespace civil

/// Return zero when the installed package behaves as expected.
pub fn main() -> u8 {
    if hero.core.DateValue.parse("2000-02-29").is_some() && hero.core.DateValue.parse("1900-02-29").is_none() { 0 } else { 1 }
}
```

## Theme tokens

```blood
Package {
    name: "colors"
    entry: "colors.main"
    caps: []
    deps: [
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/theme" } }
    ]
}
```

```blood
namespace colors

/// Return zero when the installed package behaves as expected.
pub fn main() -> u8 {
    if hero.theme.Theme.dark().is_dark() && !hero.theme.Theme.light().is_dark() { 0 } else { 1 }
}
```

## Hostless interaction test

```blood
Package {
    name: "controls"
    entry: "controls.main"
    caps: []
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "hero.scene", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/scene" } }
    ]
}
```

```blood
namespace controls

@derive(Copy)
priv enum Msg { Act }
@derive(Copy)
priv struct Model { clicked: bool = false }

impl ui.App<Msg> for Model {
    fn draw(_s: Model, mut v: ui.View<Msg>) {
        v.button_box("tap", "Activate", .Fixed(100.0), .Fixed(36.0), v.style(ui.Style {}), Msg.Act)
    }

    fn on(mut s: Model, msg: Msg, mut _cmds: ui.Cmds<Msg>) {
        match msg { .Act => s.clicked = true }
    }
}

/// Check hit testing and semantics without a filesystem or a native window.
pub fn main() -> u8 {
    let h = hero.scene.Harness.open<Model, Msg>(Model {}, 240.0, 100.0, false)
    h.redraw()
    if !h.speak("tap").contains("Activate") { return 1 }
    if !h.click("tap") || !h.model.clicked { return 2 }
    0
}
```

## Terminal palette

```blood
Package {
    name: "shellcolors"
    entry: "shellcolors.main"
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/theme" } }
        Dep { name: "ui.terminal", source: .Blood, allow_ffi: true, caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler] }
        Dep { name: "hero.terminal", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "adapters/terminal" }, caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler] }
    ]
    grants: [
        Grant { via: ["ui.terminal", "http"], caps: [.Clock, .Fs, .Net, .Process, .Random, .Scheduler] }
        Grant { via: ["ui.terminal", "pty"], allow_ffi: true }
        Grant { via: ["ui.terminal", "http", "schedule"], caps: [.Clock] }
        Grant { via: ["ui.terminal", "http", "tls"], caps: [.Fs] }
        Grant { via: ["ui.terminal", "http", "tls.io"], caps: [.Fs, .Net] }
    ]
}
```

```blood
namespace shellcolors

/// Return zero when the installed package behaves as expected.
pub fn main() -> u8 {
    if hero.terminal.palette(hero.theme.Theme.dark()).bg != hero.terminal.palette(hero.theme.Theme.light()).bg { 0 } else { 1 }
}
```

## Capture the hello example

```blood
Package {
    name: "hello"
    entry: "hello.main"
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/theme" } }
        Dep { name: "hero", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/components" } }
        Dep { name: "hero.scene", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/scene" } }
        Dep { name: "hero.capture", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/headless" }, allow_ffi: true, caps: [.Env, .Fs, .Process, .Stdio] }
    ]
}
```

Save [the program](https://porabuild.com/bloodheroui/agent-files/hello.blood) as `main.blood`. Run `blood run hello.main -- --scene on --theme light --accent blood-red --snap hello.png`.

## Capture the form example

```blood
Package {
    name: "form"
    entry: "form.main"
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/theme" } }
        Dep { name: "hero", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/components" } }
        Dep { name: "hero.scene", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/scene" } }
        Dep { name: "hero.capture", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/headless" }, allow_ffi: true, caps: [.Env, .Fs, .Process, .Stdio] }
    ]
}
```

Save [the program](https://porabuild.com/bloodheroui/agent-files/form.blood) as `main.blood`. Run `blood run form.main -- --scene filled --theme light --accent blood-red --snap form.png`.

## Capture the theme_switch example

```blood
Package {
    name: "theme_switch"
    entry: "theme_switch.main"
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/theme" } }
        Dep { name: "hero", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/components" } }
        Dep { name: "hero.scene", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/scene" } }
        Dep { name: "hero.capture", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/headless" }, allow_ffi: true, caps: [.Env, .Fs, .Process, .Stdio] }
    ]
}
```

Save [the program](https://porabuild.com/bloodheroui/agent-files/theme_switch.blood) as `main.blood`. Run `blood run theme_switch.main -- --scene default --theme light --accent blood-red --snap theme_switch.png`.

## Capture the workspace example

```blood
Package {
    name: "workspace"
    entry: "workspace.main"
    deps: [
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
        Dep { name: "hero.core", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/core" } }
        Dep { name: "hero.theme", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/theme" } }
        Dep { name: "hero", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/components" } }
        Dep { name: "hero.scene", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/scene" } }
        Dep { name: "hero.capture", source: .Git { url: "https://github.com/Porabuild/BloodHeroUI.git", tag: "v0.1.3", path: "packages/headless" }, allow_ffi: true, caps: [.Env, .Fs, .Process, .Stdio] }
    ]
}
```

Save [the program](https://porabuild.com/bloodheroui/agent-files/workspace.blood) as `main.blood`. Run `blood run workspace.main -- --scene projects --theme light --accent blood-red --snap workspace.png`.
