//! Integration tests proving Blood-canonical POD `Frame`s (`Button`, `Select`,
//! `BarChart`, `Composite`) paint natively inside GPUI's headless `TestAppContext`.

use gpui::{prelude::*, Context, Render, TestAppContext, Window};
use poraui_gpui_components::blood_surface::surface::{Frame, Scene};
use poraui_gpui_components::blood_surface::BloodSurfaceView;
use poraui_gpui_theme::ThemeProvider;

struct SurfaceHost {
    frame: Frame,
}

impl Render for SurfaceHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        BloodSurfaceView::new(self.frame.clone())
    }
}

#[gpui::test]
fn gpui_paints_blood_canonical_button_select_barchart_and_composite_frames(
    cx: &mut TestAppContext,
) {
    cx.update(ThemeProvider::init);

    for scene in [
        Scene::Button,
        Scene::Select,
        Scene::BarChart,
        Scene::Composite,
    ] {
        let frame = Frame::canonical_fixture(scene);
        assert!(!frame.quads.is_empty(), "{scene:?} has Blood quads");
        assert!(!frame.runs.is_empty(), "{scene:?} has Blood text runs");

        let (view, visual_cx) = cx.add_window_view(|_window, _cx| SurfaceHost { frame });
        visual_cx.run_until_parked();
        visual_cx.update(|window, cx| {
            window.refresh();
            let _ = view.read(cx);
        });
        visual_cx.run_until_parked();
    }
}

#[cfg(feature = "blood-surface-ffi")]
#[gpui::test]
fn gpui_paints_live_blood_surface_dll_frames_and_updates_on_click(cx: &mut TestAppContext) {
    use poraui_gpui_components::blood_surface::surface::ffi::BloodSurface;
    use poraui_gpui_components::blood_surface::surface::HostEventKind;

    if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
        assert!(
            BloodSurface::is_linked(),
            "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
        );
    }
    let Some(mut surf) = BloodSurface::try_open(520.0, 120.0, Scene::Button, false, 0) else {
        return;
    };

    cx.update(ThemeProvider::init);

    surf.step(1_000_000, HostEventKind::Tick, 0, 0, 0);
    let before = surf.read_frame();
    let primary = before.a11y[0].rect;
    surf.click(
        2_000_000,
        primary[0] + primary[2] * 0.5,
        primary[1] + primary[3] * 0.5,
    );
    let after = surf.read_frame();
    assert_eq!(after.clicks, 1);
    assert!(after.runs.iter().any(|r| after.text_of(r) == "Saved (1)"));

    let (_view, visual_cx) = cx.add_window_view(|_window, _cx| SurfaceHost { frame: after });
    visual_cx.run_until_parked();
    visual_cx.update(|window, _cx| window.refresh());
    visual_cx.run_until_parked();
}
