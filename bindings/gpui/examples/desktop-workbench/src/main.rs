//! Runnable entry point for the desktop workbench example.
//!
//! ```sh
//! cargo run -p poraui-gpui-example-desktop-workbench
//! ```

use poraui_gpui::*;
use poraui_gpui_example_desktop_workbench::{install_workbench_theme, Workbench};

fn main() {
    application()
        .with_assets(PoraUiGpuiAssets)
        .run(|cx: &mut App| {
            init(cx);
            install_workbench_theme(cx);
            let bar = Workbench::build_menu_bar();
            cx.set_menus(Workbench::os_menus(&bar));
            let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Workbench::new()),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
