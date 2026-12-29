//! Mode A GPUI example: embed a whole Blood module (`poraui.studio_demo`) as a
//! fast compiled backend + canonical UI driver with a native GPUI `NativeSlot`.

use std::sync::Arc;

use poraui_gpui::components::bridge::protocol::studio_demo::{
    QueryStatsRequest, RpcClient, SetQueryRequest, SetRegionRequest,
};
use poraui_gpui::{
    app_focus_root, application, div, prelude::*, px, size, slot_element, App, Bounds, Context,
    Entity, IntoElement, PoraGpuiView, PoraUiGpuiAssets, Render, RenderTier, Window, WindowBounds,
    WindowOptions,
};

struct StudioApp {
    studio: Entity<PoraGpuiView>,
}

impl StudioApp {
    fn new(lib_path: String, cx: &mut Context<'_, Self>) -> Self {
        let studio = cx.new(|cx| {
            let mut view =
                PoraGpuiView::open(&lib_path, 960.0, 640.0, 1.0, RenderTier::GpuPixels, cx)
                    .expect("load poraui_studio_demo cdylib");
            view.set_slot_builder(
                Arc::new(|slot, _, _| {
                    (slot.slot_id == 1).then(|| {
                        slot_element(
                            div()
                                .size_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child("Native GPUI widget mounted inside Blood NativeSlot #1"),
                        )
                    })
                }),
                cx,
            );
            view.inner().update(cx, |inner, _| {
                let mut rpc = RpcClient::new(inner.session_mut());
                let _ = rpc.set_region(&SetRegionRequest {
                    zone: "eu-west".into(),
                });
                let _ = rpc.set_query(&SetQueryRequest {
                    query: "api".into(),
                });
                if let Ok(stats) = rpc.query_stats(&QueryStatsRequest {}) {
                    println!(
                        "Blood backend filtered {}/{} rows (avg={}ms, p95={}ms)",
                        stats.stats.filtered,
                        stats.stats.total,
                        stats.stats.avg_latency_ms,
                        stats.stats.p95_latency_ms,
                    );
                }
            });
            view
        });
        Self { studio }
    }
}

impl Render for StudioApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        app_focus_root(self.studio.clone(), window, cx)
    }
}

fn main() {
    let Ok(lib_path) = std::env::var("BLOOD_BRIDGE_STUDIO_LIB") else {
        eprintln!(
            "Set BLOOD_BRIDGE_STUDIO_LIB to a built poraui_studio_demo cdylib to launch Mode A in GPUI."
        );
        return;
    };
    application()
        .with_assets(PoraUiGpuiAssets)
        .run(move |cx: &mut App| {
            poraui_gpui::init(cx);
            let bounds = Bounds::centered(None, size(px(1024.), px(700.)), cx);
            let path = lib_path;
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|cx| StudioApp::new(path, cx)),
            )
            .detach_and_log_err(cx);
        });
}
