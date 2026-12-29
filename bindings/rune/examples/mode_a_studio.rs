//! Mode A example: embed a whole Blood module (`poraui.studio_demo`) inside Rune
//! as a fast compiled backend + canonical UI driver with a native Rune `NativeSlot`.
//!
//! Run with a compiled `poraui_studio_demo` cdylib:
//!
//! ```sh
//! BLOOD_BRIDGE_STUDIO_LIB=/path/to/poraui_studio_demo.dll cargo run --example mode_a_studio
//! ```

use poraui_rune::bridge::protocol::studio_demo::{
    QueryStatsRequest, RpcClient, SetQueryRequest, SetRegionRequest,
};
use poraui_rune::rune::{col, text};
use poraui_rune::{BloodInput, PoraSurface, RenderTier};

fn main() {
    let Ok(lib_path) = std::env::var("BLOOD_BRIDGE_STUDIO_LIB") else {
        eprintln!(
            "Set BLOOD_BRIDGE_STUDIO_LIB to a built poraui_studio_demo cdylib to run live Mode A."
        );
        return;
    };

    let mut surface = PoraSurface::open(&lib_path, 960.0, 640.0, 1.0, RenderTier::GpuPixels, 1)
        .expect("load poraui_studio_demo cdylib");

    // Drive Blood's compiled fast backend over typed binary RPCs.
    {
        let mut rpc = RpcClient::new(surface.session_mut());
        let _ = rpc
            .set_region(&SetRegionRequest {
                zone: "eu-west".into(),
            })
            .expect("apply region filter RPC");
        let _ = rpc
            .set_query(&SetQueryRequest {
                query: "api".into(),
            })
            .expect("apply query filter RPC");
        let reply = rpc
            .query_stats(&QueryStatsRequest {})
            .expect("query stats RPC");
        println!(
            "Blood backend filtered {}/{} rows (avg={}ms, p95={}ms, unhealthy={})",
            reply.stats.filtered,
            reply.stats.total,
            reply.stats.avg_latency_ms,
            reply.stats.p95_latency_ms,
            reply.stats.unhealthy,
        );
    }

    let _ = surface
        .dispatch_input(16_000_000, &BloodInput::Tick, None)
        .expect("tick studio module");

    // Mount a native Rune element directly inside Blood's NativeSlot #1 portal.
    let _view = surface.view("studio-root", |slot| {
        (slot.slot_id == 1)
            .then(|| col().child(text("Native Rune widget hosted inside Blood NativeSlot #1")))
    });

    let frame = surface.frame();
    println!(
        "Rendered Mode A studio: {} quads, {} text runs, {} native slots, GPU pixels={:?}",
        frame.quads.len(),
        frame.runs.len(),
        frame.slots.len(),
        surface
            .session()
            .pixels()
            .map(|p| (p.width, p.height, p.format))
    );
}
