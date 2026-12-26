For Blood 0.0.23. This release includes 69 typed components, 245 Lucide icons, four standalone examples, 182 gallery scenes and a zero-import WebAssembly build.

Version 0.1.2 fixes pixel differences on hardware D3D12 by using Blood’s original quad and vibrancy shaders. WARP retains the software rendering optimizations. Windows UI Automation editing and GPU fence tracing remain available on both paths.

- [Documentation and live gallery](https://porabuild.com/bloodheroui)
- [Setup and runtime dependencies](https://github.com/Porabuild/BloodHeroUI/blob/v0.1.2/docs/platforms.md)
- [Performance and frame timing methodology](https://github.com/Porabuild/BloodHeroUI/blob/v0.1.2/docs/performance.md)
- [Agent reference](https://porabuild.com/bloodheroui/llms.txt)

Verify downloaded assets against `SHA256SUMS.txt`. The binaries are unsigned developer tools. Linux requires wgpu-native 29 and a Vulkan ICD. On macOS and Linux, make the verified file executable before launching it. Run the gallery with `--list-scenes` for the full registry or `--scene focused:button --theme dark --snap button.png` for a headless capture.

The website and browser gallery open in Blood Red. Desktop apps retain the HeroUI blue by default. Launch with `--accent blood-red` or choose `hero.theme.Theme.skin(.Light, .BloodRed)` to match the website.

The Windows release supports editing through UI Automation. Linux includes an AT-SPI bridge for desktop sessions, Wayland text-input bindings and handling for X11 windows destroyed during resize. Use the release builder in the platform guide to reproduce these host features.

The published timing study uses offscreen replays on the named devices. The primary Windows results now come from a Ryzen 7 9800X3D and GeForce RTX 5080. The Windows VM results remain archived. The Linux guest uses software Vulkan. Replay timings measure frame budget headroom, not display refresh.
