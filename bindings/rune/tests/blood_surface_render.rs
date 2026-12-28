//! Integration tests proving Blood-canonical POD `Frame`s (`Button`, `Select`,
//! `BarChart`, `Composite`) render natively inside Rune's `Runtime`.

#![cfg(feature = "blood-surface")]

use poraui_rune::blood_surface::render_frame;
use poraui_rune::blood_surface::surface::{Frame, Scene};
use rune::{Cx, El, Env, Runtime};

fn run_frame_in_rune(frame: Frame) -> Runtime<Frame> {
    fn view(frame: &Frame, _: &mut Cx<Frame>) -> El {
        render_frame(frame)
    }
    let size = (frame.width, frame.height);
    let mut rt = Runtime::new(frame, view, size, Env::new(false, 1.0));
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);
    rt
}

#[test]
fn rune_paints_blood_canonical_button_select_barchart_and_composite_frames() {
    for scene in [
        Scene::Button,
        Scene::Select,
        Scene::BarChart,
        Scene::Composite,
    ] {
        let frame = Frame::canonical_fixture(scene);
        let expected_quads = frame
            .quads
            .iter()
            .filter(|q| {
                q.rect[2] > 0.0
                    && q.rect[3] > 0.0
                    && (q.fill_linear()[3] > 0.001
                        || (q.border_w > 0.0 && q.border_linear()[3] > 0.001))
            })
            .count();
        let expected_runs = frame
            .runs
            .iter()
            .filter(|r| (r.rgba & 0xff) != 0 && !frame.text_of(r).is_empty())
            .count();
        let first_quad_rect = frame.quads[0].rect;

        let rt = run_frame_in_rune(frame);
        let els = rt.elements();

        let painted_quads = els
            .iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("blood-quad-"))
            })
            .count();
        let painted_runs = els
            .iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("blood-run-"))
            })
            .count();
        assert_eq!(painted_quads, expected_quads, "{scene:?} quad count");
        assert_eq!(painted_runs, expected_runs, "{scene:?} text run count");

        let q0 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("blood-quad-0"))
            .expect("first blood quad laid out in Rune");
        assert!((q0.rect[2] - first_quad_rect[2]).abs() < 0.5);
        assert!((q0.rect[3] - first_quad_rect[3]).abs() < 0.5);

        let a11y_json = rt.accessibility_json().to_string();
        if scene == Scene::Button {
            assert!(
                a11y_json.contains("\"button\"") && a11y_json.contains("Save changes"),
                "expected Blood button role & label in Rune a11y tree: {a11y_json}"
            );
        } else if scene == Scene::BarChart {
            assert!(
                a11y_json.contains("Orders") && a11y_json.contains("Returns"),
                "expected Blood BarChart series labels in Rune a11y tree: {a11y_json}"
            );
        }
    }
}

#[cfg(feature = "blood-surface-ffi")]
#[test]
fn rune_paints_live_blood_surface_dll_frames_and_reflects_clicks() {
    use poraui_rune::blood_surface::surface::HostEventKind;
    use poraui_rune::blood_surface::surface::ffi::BloodSurface;

    if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
        assert!(
            BloodSurface::is_linked(),
            "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
        );
    }
    let Some(mut surf) = BloodSurface::try_open(520.0, 120.0, Scene::Button, false, 0) else {
        return;
    };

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

    let rt = run_frame_in_rune(after);
    let a11y_json = rt.accessibility_json().to_string();
    assert!(
        a11y_json.contains("blood-a11y-0")
            && a11y_json.contains("\"button\"")
            && a11y_json.contains("Saved (1)"),
        "expected updated Blood button a11y target in Rune runtime tree: {a11y_json}"
    );
}
