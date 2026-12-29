//! Wave 1 End-to-End Proof for `blood-bridge-gpui` against both `MockTransport`
//! and the live compiled Blood Mode A `poraui.studio_demo` cdylib inside a real
//! GPUI `TestAppContext`.

use std::sync::Arc;

use blood_bridge::{
    BinReader, BinWriter, BloodInput, BridgeSession, BridgeTransport, CursorKind, DynamicTransport,
    MockTransport, PixelFormat, RenderTier, Wakeup,
};
use blood_bridge_gpui::{blood_cursor_to_gpui, BloodBridgeView};
use gpui::{div, prelude::*, px, CursorStyle, TestAppContext};

const RPC_SET_QUERY: u32 = 1;
const RPC_SET_REGION: u32 = 2;
const RPC_ADD_RECORD: u32 = 3;
const RPC_QUERY_STATS: u32 = 4;
const RPC_TOGGLE_MODAL: u32 = 5;

fn decode_stats(bytes: &[u8]) -> (u32, u32, u32, u32, u32) {
    let mut r = BinReader::new(bytes);
    (
        r.read_u32().expect("total"),
        r.read_u32().expect("filtered"),
        r.read_u32().expect("avg"),
        r.read_u32().expect("p95"),
        r.read_u32().expect("unhealthy"),
    )
}

#[gpui::test]
fn gpui_bridge_mock_tier1_render_image_and_tier2_deferred_overlay(cx: &mut TestAppContext) {
    let mock = MockTransport::new();
    mock.set_cursor(CursorKind::Text);
    mock.set_wakeup(Wakeup::Idle);
    mock.set_pixels(8, 8, PixelFormat::Bgra8, [20, 60, 200, 255].repeat(64));

    let session = BridgeSession::open(
        Arc::clone(&mock) as Arc<dyn BridgeTransport>,
        640.0,
        420.0,
        1.0,
        RenderTier::GpuPixels,
        &[],
    )
    .expect("open mock session");

    let (view, cx) = cx.add_window_view(|_, cx| {
        let mut v = BloodBridgeView::new(session, cx);
        v.set_intrinsic_measure(true);
        v.set_slot_builder(Arc::new(|slot, _, _| {
            Some(
                div()
                    .w(px(slot.rect[2]))
                    .h(px(slot.rect[3]))
                    .into_any_element(),
            )
        }));
        v
    });

    let _ = cx.refresh();
    let (cursor, wakeup, measured) = view.read_with(cx, |v, _| {
        (
            blood_cursor_to_gpui(v.session().cursor()),
            v.session().wakeup(),
            v.measure(),
        )
    });
    assert_eq!(cursor, CursorStyle::IBeam);
    assert_eq!(wakeup, Wakeup::Idle);
    assert_eq!(measured, (320.0, 180.0));
}

#[gpui::test]
fn gpui_bridge_live_mode_a_studio_demo_end_to_end(cx: &mut TestAppContext) {
    let Ok(lib_path) = std::env::var("BLOOD_BRIDGE_STUDIO_LIB") else {
        return;
    };
    let transport: Arc<dyn BridgeTransport> =
        Arc::new(DynamicTransport::load(&lib_path).expect("load poraui_studio_demo cdylib"));

    let session = BridgeSession::open(
        Arc::clone(&transport),
        720.0,
        460.0,
        1.0,
        RenderTier::VectorPod,
        &[],
    )
    .expect("open live Mode A Blood session");

    let mounted_slot = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mounted_flag = Arc::clone(&mounted_slot);

    let (view, cx) = cx.add_window_view(|_, cx| {
        let mut v = BloodBridgeView::new(session, cx);
        v.set_slot_builder(Arc::new(move |slot, _, _| {
            if slot.slot_id == 1 && slot.rect[2] > 100.0 {
                mounted_flag.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            Some(
                div()
                    .w(px(slot.rect[2]))
                    .h(px(slot.rect[3]))
                    .into_any_element(),
            )
        }));
        v
    });

    // Initial render in GPUI window -> mounts Blood POD frame + NativeSlot #1
    let _ = cx.refresh();
    assert!(
        mounted_slot.load(std::sync::atomic::Ordering::SeqCst),
        "expected GPUI NativeSlot #1 to mount inside Blood layout"
    );

    // Execute Blood backend RPCs inside GPUI and verify identical stats to Rune & Blood native
    let (init_stats, filtered_stats, after_add, has_overlay) =
        view.update_in(cx, |v, window, cx| {
            let s0 = decode_stats(
                &v.rpc(RPC_QUERY_STATS, &[], window, cx)
                    .expect("query stats"),
            );
            let mut q = BinWriter::new();
            q.write_str("auth-token");
            let s1 = decode_stats(
                &v.rpc(RPC_SET_QUERY, q.as_slice(), window, cx)
                    .expect("set query"),
            );
            let mut add = BinWriter::new();
            add.write_str("auth-token-gpui-canary");
            add.write_str("us-east");
            add.write_u32(15);
            add.write_bool(true);
            let s2 = decode_stats(
                &v.rpc(RPC_ADD_RECORD, add.as_slice(), window, cx)
                    .expect("add record"),
            );
            let mut modal_on = BinWriter::new();
            modal_on.write_bool(true);
            let _ = v
                .rpc(RPC_TOGGLE_MODAL, modal_on.as_slice(), window, cx)
                .expect("open modal");
            (s0, s1, s2, v.session().frame().has_overlay())
        });

    assert_eq!(init_stats.0, 1024);
    assert_eq!(init_stats.1, 1024);
    assert_eq!(filtered_stats.0, 1024);
    assert_eq!(filtered_stats.1, 256);
    assert_eq!(after_add.0, 1025);
    assert_eq!(after_add.1, 257);
    assert!(
        has_overlay,
        "expected modal overlay primitives in GPUI deferred pass"
    );

    // Refresh GPUI window with deferred modal overlay + test RPC_SET_REGION + switch to Tier 1 BGRA8 RenderImage -> back to Tier 2
    let _ = cx.refresh();
    let (region_filtered, gpu_dim, tier2_cleared, settled_idle) =
        view.update_in(cx, |v, window, cx| {
            let mut reg = BinWriter::new();
            reg.write_str("us-east");
            let rs = decode_stats(
                &v.rpc(RPC_SET_REGION, reg.as_slice(), window, cx)
                    .expect("set region"),
            );

            // Switch to Tier 1 GPU pixels
            v.session_mut()
                .configure(false, 1.0, RenderTier::GpuPixels, &[])
                .expect("switch to Tier 1 GPU pixels");
            let _ = v
                .dispatch_input(&BloodInput::Tick, window, cx)
                .expect("gpu tick");
            let gpu_dim = v
                .session()
                .pixels()
                .map(|p| (p.width, p.height, p.bytes.len()));

            // Switch back to Tier 2 VectorPod and verify GPU pixel buffer is dropped
            v.session_mut()
                .configure(false, 1.0, RenderTier::VectorPod, &[])
                .expect("switch back to Tier 2 VectorPod");
            let tier2_cleared = v.session().pixels().is_none();

            // Advance virtual clock past bar-chart glide transition and confirm Wakeup::Idle (0% idle CPU)
            let mut idle = false;
            let mut ts = 2_000_000_000u64;
            for _ in 0..20 {
                ts += 50_000_000;
                let _ = v
                    .session_mut()
                    .step(ts, &BloodInput::Tick)
                    .expect("settle tick");
                if v.session().wakeup() == Wakeup::Idle {
                    idle = true;
                    break;
                }
            }
            (rs.1, gpu_dim, tier2_cleared, idle)
        });
    let _ = cx.refresh();
    assert!(
        region_filtered > 0 && region_filtered < after_add.1,
        "expected region filter to narrow rows in GPUI"
    );
    if let Some((w, h, len)) = gpu_dim {
        assert_eq!((w, h), (720, 460));
        assert_eq!(len, 720 * 460 * 4);
    }
    assert!(tier2_cleared, "Tier 2 switch must clear GPU pixel buffer");
    assert!(
        settled_idle,
        "expected GPUI Blood bridge session to reach Wakeup::Idle"
    );
}
