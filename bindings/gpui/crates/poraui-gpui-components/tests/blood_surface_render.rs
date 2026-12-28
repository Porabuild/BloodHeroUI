//! Integration tests proving Blood-canonical POD `Frame`s (`Button`, `Select`,
//! `BarChart`, `Composite`, and Phase 2 dynamic `WidgetTree` + `NativeSlot`)
//! paint natively inside GPUI's headless `TestAppContext` with real mouse and
//! keyboard forwarding.

use std::sync::Arc;

use gpui::{
    div, point, prelude::*, px, Context, FocusHandle, Modifiers, MouseButton, Render,
    TestAppContext, Window,
};
use poraui_gpui_components::blood_surface::surface::{keys, Frame, Scene};
use poraui_gpui_components::blood_surface::{BloodInput, BloodSurfaceView};
use poraui_gpui_theme::ThemeProvider;

struct SurfaceHost {
    frame: Arc<Frame>,
}

impl Render for SurfaceHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) -> impl IntoElement {
        BloodSurfaceView::new(Arc::clone(&self.frame))
    }
}

#[gpui::test]
fn gpui_paints_blood_canonical_button_select_barchart_composite_and_dynamic_frames(
    cx: &mut TestAppContext,
) {
    cx.update(ThemeProvider::init);

    for scene in [
        Scene::Button,
        Scene::Select,
        Scene::BarChart,
        Scene::Composite,
        Scene::Dynamic,
    ] {
        let frame = Frame::canonical_fixture(scene);
        assert!(!frame.quads.is_empty(), "{scene:?} has Blood quads");
        assert!(!frame.runs.is_empty(), "{scene:?} has Blood text runs");

        let (view, visual_cx) = cx.add_window_view(|_window, _cx| SurfaceHost {
            frame: Arc::new(frame),
        });
        visual_cx.run_until_parked();
        visual_cx.update(|window, cx| {
            window.refresh();
            let _ = view.read(cx);
        });
        visual_cx.run_until_parked();
    }

    // Also paint the Phase 3 five-family showcase fixture (Buttons, Forms, Display, Overlays, Charts).
    let five = Frame::canonical_five_families_fixture();
    assert!(five.quads.len() >= 20);
    assert!(!five.strokes.is_empty());
    let (view, visual_cx) = cx.add_window_view(|_window, _cx| SurfaceHost {
        frame: Arc::new(five),
    });
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        window.refresh();
        let _ = view.read(cx);
    });
    visual_cx.run_until_parked();

    // Also paint the Phase 4 specialized showcase fixture (Colors, Dates, and Table).
    let spec = Frame::canonical_specialized_families_fixture();
    assert!(spec.quads.len() >= 40);
    let (view, visual_cx) = cx.add_window_view(|_window, _cx| SurfaceHost {
        frame: Arc::new(spec),
    });
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        window.refresh();
        let _ = view.read(cx);
    });
    visual_cx.run_until_parked();
}

#[gpui::test]
fn gpui_mounts_native_slot_and_forwards_mouse_and_keyboard_inputs(cx: &mut TestAppContext) {
    cx.update(ThemeProvider::init);

    struct InteractiveFixtureHost {
        frame: Frame,
        focus: FocusHandle,
        inputs: Vec<BloodInput>,
        slot_clicks: u32,
    }

    impl Render for InteractiveFixtureHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let entity = cx.entity().downgrade();
            let slot_entity = cx.entity().downgrade();
            BloodSurfaceView::new(self.frame.clone())
                .focus_handle(self.focus.clone())
                .on_input(move |input, _window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        this.inputs.push(input);
                        cx.notify();
                    });
                })
                .slot(
                    77,
                    div().id("gpui-native-slot-77").size_full().on_mouse_down(
                        MouseButton::Left,
                        move |_ev, _window, cx| {
                            cx.stop_propagation();
                            let _ = slot_entity.update(cx, |this, cx| {
                                this.slot_clicks += 1;
                                cx.notify();
                            });
                        },
                    ),
                )
        }
    }

    let frame = Frame::canonical_fixture(Scene::Dynamic);
    let slot = frame
        .slot(77)
        .expect("NativeSlot 77 in Dynamic fixture")
        .clone();
    let (view, visual_cx) = cx.add_window_view(|_window, cx| InteractiveFixtureHost {
        frame,
        focus: cx.focus_handle(),
        inputs: Vec::new(),
        slot_clicks: 0,
    });
    visual_cx.run_until_parked();

    // Click inside Blood's computed NativeSlot 77 bounds -> reaches native GPUI child
    // WITHOUT leaking PointerDown/PointerUp into Blood's input callback!
    let slot_pt = point(
        px(slot.rect[0] + slot.rect[2] * 0.5),
        px(slot.rect[1] + slot.rect[3] * 0.5),
    );
    visual_cx.simulate_click(slot_pt, Modifiers::none());
    visual_cx.run_until_parked();
    let (slot_clicks, leaked_inputs) =
        visual_cx.update(|_w, cx| (view.read(cx).slot_clicks, view.read(cx).inputs.clone()));
    assert_eq!(
        slot_clicks, 1,
        "native GPUI child inside NativeSlot 77 received click"
    );
    assert!(
        leaked_inputs.is_empty(),
        "NativeSlot click must not leak into Blood input stream: {leaked_inputs:?}"
    );

    // Click on Blood surface area -> forwards PointerDown + PointerUp and focuses surface!
    visual_cx.simulate_click(point(px(40.0), px(60.0)), Modifiers::none());
    visual_cx.run_until_parked();
    visual_cx.simulate_keystrokes("enter");
    visual_cx.run_until_parked();

    let inputs = visual_cx.update(|_w, cx| view.read(cx).inputs.clone());
    assert!(
        inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerDown { .. })),
        "expected PointerDown from GPUI, got {inputs:?}"
    );
    assert!(
        inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerUp { .. })),
        "expected PointerUp from GPUI, got {inputs:?}"
    );
    assert!(
        inputs.iter().any(|i| matches!(
            i,
            BloodInput::KeyDown {
                key_code: keys::KEY_ENTER,
                ..
            }
        )),
        "expected KEY_ENTER from GPUI, got {inputs:?}"
    );
}

#[gpui::test]
fn gpui_preserves_pointer_up_across_repaints_and_blocks_clicks_under_overlay_popup(
    cx: &mut TestAppContext,
) {
    use poraui_gpui_components::blood_surface::surface::{Quad, QUAD_OVERLAY};

    cx.update(ThemeProvider::init);

    struct OverlayAndCaptureHost {
        frame: Frame,
        focus: FocusHandle,
        inputs: Vec<BloodInput>,
        slot_clicks: u32,
    }

    impl Render for OverlayAndCaptureHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let entity = cx.entity().downgrade();
            let slot_entity = cx.entity().downgrade();
            BloodSurfaceView::new(self.frame.clone())
                .focus_handle(self.focus.clone())
                .on_input(move |input, _window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        this.inputs.push(input);
                        cx.notify();
                    });
                })
                .slot(
                    77,
                    div().id("gpui-overlay-slot-77").size_full().on_mouse_down(
                        MouseButton::Left,
                        move |_ev, _window, cx| {
                            cx.stop_propagation();
                            let _ = slot_entity.update(cx, |this, cx| {
                                this.slot_clicks += 1;
                                cx.notify();
                            });
                        },
                    ),
                )
        }
    }

    let mut frame = Frame::canonical_fixture(Scene::Dynamic);
    let slot = frame.slot(77).expect("NativeSlot 77").clone();
    // Place an overlay popup directly on top of NativeSlot 77.
    frame.quads.push(Quad {
        rect: slot.rect,
        clip: [0.0; 4],
        radii: [8.0; 4],
        border_w: 1.0,
        fill: [1.0, 1.0, 1.0, 1.0],
        border_color: [0.2, 0.2, 0.2, 1.0],
        shadow_blur: 0.0,
        shadow_dy: 0.0,
        flags: QUAD_OVERLAY,
    });
    let (view, visual_cx) = cx.add_window_view(|_window, cx| OverlayAndCaptureHost {
        frame,
        focus: cx.focus_handle(),
        inputs: Vec::new(),
        slot_clicks: 0,
    });
    visual_cx.run_until_parked();

    // 1. Clicking over NativeSlot 77 while an overlay popup covers it MUST reach Blood
    // and MUST NOT fall through to the hidden NativeSlot child!
    let covered_pt = point(
        px(slot.rect[0] + slot.rect[2] * 0.5),
        px(slot.rect[1] + slot.rect[3] * 0.5),
    );
    visual_cx.simulate_click(covered_pt, Modifiers::none());
    visual_cx.run_until_parked();
    let (slot_clicks, inputs_after_overlay) =
        visual_cx.update(|_w, cx| (view.read(cx).slot_clicks, view.read(cx).inputs.clone()));
    assert_eq!(
        slot_clicks, 0,
        "hidden NativeSlot beneath overlay popup must not receive click"
    );
    assert!(
        inputs_after_overlay
            .iter()
            .any(|i| matches!(i, BloodInput::PointerDown { .. })),
        "overlay popup click must deliver PointerDown to Blood: {inputs_after_overlay:?}"
    );
    assert!(
        inputs_after_overlay
            .iter()
            .any(|i| matches!(i, BloodInput::PointerUp { .. })),
        "overlay popup click must deliver PointerUp to Blood: {inputs_after_overlay:?}"
    );

    // 2. Press inside Blood surface, force a full repaint, then release OUTSIDE the surface ->
    // persistent capture MUST still deliver PointerUp to Blood!
    visual_cx.update(|_w, cx| view.update(cx, |this, _| this.inputs.clear()));
    visual_cx.simulate_mouse_down(
        point(px(20.0), px(20.0)),
        MouseButton::Left,
        Modifiers::none(),
    );
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        view.update(cx, |_, cx| cx.notify());
        window.refresh();
    });
    visual_cx.run_until_parked();
    visual_cx.simulate_mouse_up(
        point(px(900.0), px(900.0)),
        MouseButton::Left,
        Modifiers::none(),
    );
    visual_cx.run_until_parked();
    let drag_inputs = visual_cx.update(|_w, cx| view.read(cx).inputs.clone());
    assert!(
        drag_inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerUp { .. })),
        "PointerUp released outside after repaint must reach Blood: {drag_inputs:?}"
    );
}

#[cfg(feature = "blood-surface-ffi")]
#[gpui::test]
fn gpui_drives_live_dynamic_blood_tree_with_mouse_keyboard_actions_and_native_slot(
    cx: &mut TestAppContext,
) {
    use poraui_gpui_components::blood_surface::surface::ffi::BloodSurface;
    use poraui_gpui_components::blood_surface::surface::{ActionEvent, ActionKind, WidgetTree};
    use poraui_gpui_components::blood_surface::LiveBloodSurface;

    if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
        assert!(
            BloodSurface::is_linked(),
            "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
        );
    }
    let Some(mut live) = LiveBloodSurface::try_open(680.0, 520.0, Scene::Dynamic, false, 0) else {
        return;
    };
    live.commit_tree(&WidgetTree::demo_dashboard(0, "blood"));

    cx.update(ThemeProvider::init);

    struct LiveDynamicGpuiHost {
        live: LiveBloodSurface,
        focus: FocusHandle,
        clicks: u32,
        selected_engine: String,
        actions: Vec<ActionEvent>,
        native_slot_clicks: u32,
    }

    impl Render for LiveDynamicGpuiHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let entity = cx.entity().downgrade();
            let slot_entity = cx.entity().downgrade();
            BloodSurfaceView::new(self.live.frame_arc())
                .focus_handle(self.focus.clone())
                .on_input(move |input, _window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        let drained = this.live.apply_input(input);
                        let mut needs_recommit = false;
                        for act in drained {
                            if act.action_id == 101 && act.kind == ActionKind::ButtonPress {
                                this.clicks += 1;
                                needs_recommit = true;
                            } else if act.action_id == 301 && act.kind == ActionKind::SelectChange {
                                this.selected_engine = act.payload.clone();
                            }
                            this.actions.push(act);
                        }
                        if needs_recommit {
                            let tree =
                                WidgetTree::demo_dashboard(this.clicks, &this.selected_engine);
                            this.live.commit_tree(&tree);
                        }
                        cx.notify();
                    });
                })
                .slot(
                    77,
                    div().id("live-gpui-slot-77").size_full().on_mouse_down(
                        MouseButton::Left,
                        move |_ev, _window, cx| {
                            cx.stop_propagation();
                            let _ = slot_entity.update(cx, |this, cx| {
                                this.native_slot_clicks += 1;
                                cx.notify();
                            });
                        },
                    ),
                )
        }
    }

    let (view, visual_cx) = cx.add_window_view(|_window, cx| LiveDynamicGpuiHost {
        live,
        focus: cx.focus_handle(),
        clicks: 0,
        selected_engine: "blood".to_owned(),
        actions: Vec::new(),
        native_slot_clicks: 0,
    });
    visual_cx.run_until_parked();

    // 1. Click Blood's dynamic "Run build" primary button through GPUI's VisualTestContext!
    let run_rect = visual_cx.update(|_w, cx| {
        let f = view.read(cx).live.frame();
        f.a11y
            .iter()
            .find(|n| f.a11y_label(n) == "Run build")
            .expect("Run build a11y target")
            .rect
    });
    visual_cx.simulate_click(
        point(
            px(run_rect[0] + run_rect[2] * 0.5),
            px(run_rect[1] + run_rect[3] * 0.5),
        ),
        Modifiers::none(),
    );
    visual_cx.run_until_parked();

    let (clicks, has_built_1) = visual_cx.update(|_w, cx| {
        let this = view.read(cx);
        let f = this.live.frame();
        (
            this.clicks,
            f.runs.iter().any(|r| f.text_of(r) == "Built (1)"),
        )
    });
    assert_eq!(clicks, 1);
    assert!(has_built_1, "expected Blood dynamic tree label 'Built (1)'");

    // 2. Send GPUI keyboard "enter" -> forwards KEY_ENTER to Blood -> activates focused button again!
    visual_cx.simulate_keystrokes("enter");
    visual_cx.run_until_parked();
    let (clicks, has_built_2) = visual_cx.update(|_w, cx| {
        let this = view.read(cx);
        let f = this.live.frame();
        (
            this.clicks,
            f.runs.iter().any(|r| f.text_of(r) == "Built (2)"),
        )
    });
    assert_eq!(clicks, 2);
    assert!(has_built_2, "expected Blood dynamic tree label 'Built (2)'");

    // 3. Click Blood's dynamic "Live reload" Switch -> drains SwitchToggle(value=0)!
    let sw_rect = visual_cx.update(|_w, cx| {
        let f = view.read(cx).live.frame();
        f.a11y
            .iter()
            .find(|n| f.a11y_label(n) == "Live reload")
            .expect("Live reload switch target")
            .rect
    });
    visual_cx.simulate_click(
        point(
            px(sw_rect[0] + sw_rect[2] * 0.5),
            px(sw_rect[1] + sw_rect[3] * 0.5),
        ),
        Modifiers::none(),
    );
    visual_cx.run_until_parked();
    let toggled = visual_cx.update(|_w, cx| {
        view.read(cx)
            .actions
            .iter()
            .any(|a| a.action_id == 201 && a.kind == ActionKind::SwitchToggle && a.value == 0)
    });
    assert!(
        toggled,
        "expected SwitchToggle action from GPUI mouse click"
    );

    // 4. Click Blood's dynamic BarChart "Orders" legend -> drains ChartToggle!
    let orders_rect = visual_cx.update(|_w, cx| {
        let f = view.read(cx).live.frame();
        f.a11y
            .iter()
            .find(|n| f.a11y_label(n) == "Orders")
            .expect("Orders legend a11y target")
            .rect
    });
    visual_cx.simulate_click(
        point(
            px(orders_rect[0] + orders_rect[2] * 0.5),
            px(orders_rect[1] + orders_rect[3] * 0.5),
        ),
        Modifiers::none(),
    );
    visual_cx.run_until_parked();
    let chart_toggled = visual_cx.update(|_w, cx| {
        view.read(cx).actions.iter().any(|a| {
            a.action_id == 401
                && a.kind == ActionKind::ChartToggle
                && a.value == 0
                && a.payload == "Orders"
        })
    });
    assert!(
        chart_toggled,
        "expected ChartToggle('Orders') from GPUI click"
    );

    // 5. Open Blood's dynamic Select via GPUI click, then click "Rune Binding" in the opened popup!
    let sel_rect = visual_cx.update(|_w, cx| {
        let f = view.read(cx).live.frame();
        f.a11y
            .iter()
            .find(|n| {
                let lbl = f.a11y_label(n);
                lbl.contains("Target engine") || lbl.contains("Blood (Canonical)")
            })
            .expect("Select trigger a11y target")
            .rect
    });
    visual_cx.simulate_click(
        point(
            px(sel_rect[0] + sel_rect[2] * 0.5),
            px(sel_rect[1] + sel_rect[3] * 0.5),
        ),
        Modifiers::none(),
    );
    visual_cx.run_until_parked();
    let (rox, roy) = visual_cx.update(|_w, cx| {
        let f = view.read(cx).live.frame();
        let r = f
            .runs
            .iter()
            .find(|r| f.text_of(r) == "Rune Binding")
            .expect("opened Select popup renders 'Rune Binding' text run");
        (r.rect[0] + r.rect[2] * 0.5, r.rect[1] + r.rect[3] * 0.5)
    });
    visual_cx.simulate_mouse_move(point(px(rox), px(roy)), None, Modifiers::none());
    visual_cx.run_until_parked();
    visual_cx.simulate_click(point(px(rox), px(roy)), Modifiers::none());
    visual_cx.run_until_parked();
    let selected_engine = visual_cx.update(|_w, cx| view.read(cx).selected_engine.clone());
    assert_eq!(
        selected_engine, "rune",
        "expected GPUI Select popup click to emit SelectChange('rune')"
    );

    // 6. Click inside native GPUI child mounted in Blood's NativeSlot 77!
    let slot_rect = visual_cx.update(|_w, cx| {
        view.read(cx)
            .live
            .frame()
            .slot(77)
            .expect("NativeSlot 77")
            .rect
    });
    visual_cx.simulate_click(
        point(
            px(slot_rect[0] + slot_rect[2] * 0.5),
            px(slot_rect[1] + slot_rect[3] * 0.5),
        ),
        Modifiers::none(),
    );
    visual_cx.run_until_parked();
    let native_clicks = visual_cx.update(|_w, cx| view.read(cx).native_slot_clicks);
    assert_eq!(native_clicks, 1);

    // 7. Verify BarChart data runs are present in the live dynamic Blood frame rendered in GPUI!
    let has_chart = visual_cx.update(|_w, cx| {
        let f = view.read(cx).live.frame();
        f.runs.iter().any(|r| f.text_of(r) == "Orders")
            && f.runs.iter().any(|r| f.text_of(r) == "Q1")
    });
    assert!(has_chart, "expected Blood BarChart series & categories");
}

#[cfg(feature = "blood-surface-ffi")]
#[gpui::test]
fn gpui_drives_phase3_five_families_generated_builders_end_to_end(cx: &mut TestAppContext) {
    use poraui_gpui_components::blood_surface::surface::ffi::BloodSurface;
    use poraui_gpui_components::blood_surface::surface::{ActionEvent, ActionKind, WidgetTree};
    use poraui_gpui_components::blood_surface::LiveBloodSurface;

    if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
        assert!(
            BloodSurface::is_linked(),
            "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
        );
    }
    let Some(mut live) = LiveBloodSurface::try_open(860.0, 720.0, Scene::Dynamic, false, 0) else {
        return;
    };
    live.commit_tree(&WidgetTree::demo_five_families());

    cx.update(ThemeProvider::init);

    struct FiveFamilyGpuiHost {
        live: LiveBloodSurface,
        focus: FocusHandle,
        actions: Vec<ActionEvent>,
    }

    impl Render for FiveFamilyGpuiHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let entity = cx.entity().downgrade();
            BloodSurfaceView::new(self.live.frame_arc())
                .focus_handle(self.focus.clone())
                .on_input(move |input, _window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        let drained = this.live.apply_input(input);
                        this.actions.extend(drained);
                        cx.notify();
                    });
                })
        }
    }

    let (view, visual_cx) = cx.add_window_view(|_window, cx| FiveFamilyGpuiHost {
        live,
        focus: cx.focus_handle(),
        actions: Vec::new(),
    });
    visual_cx.run_until_parked();

    let click_target = |visual_cx: &mut gpui::VisualTestContext, label: &str| {
        let rect = visual_cx.update(|_w, cx| {
            let f = view.read(cx).live.frame();
            f.a11y
                .iter()
                .find(|n| {
                    let l = f.a11y_label(n);
                    let v = f.a11y_value(n);
                    l == label || l.contains(label) || v == label || v.contains(label)
                })
                .unwrap_or_else(|| panic!("missing a11y target '{label}'"))
                .rect
        });
        let pt = point(px(rect[0] + rect[2] * 0.5), px(rect[1] + rect[3] * 0.5));
        visual_cx.simulate_mouse_move(pt, None, Modifiers::none());
        visual_cx.run_until_parked();
        visual_cx.simulate_click(pt, Modifiers::none());
        visual_cx.run_until_parked();
    };

    // Buttons family: Tabs, ToggleButton, Link, Disclosure
    click_target(visual_cx, "Metrics");
    click_target(visual_cx, "Pin panel");
    click_target(visual_cx, "Docs");
    click_target(visual_cx, "Build diagnostics");

    // Forms family: Checkbox, Input + keystroke, Slider
    click_target(visual_cx, "Enable cache");
    click_target(visual_cx, "Filter components");
    visual_cx.simulate_keystrokes("p");
    visual_cx.run_until_parked();
    click_target(visual_cx, "Opacity");

    // Display & Overlays: Alert & Toast dismiss
    click_target(visual_cx, "Dismiss alert");
    click_target(visual_cx, "Dismiss notification");

    let (actions, has_strokes, has_charts) = visual_cx.update(|_w, cx| {
        let this = view.read(cx);
        let f = this.live.frame();
        (
            this.actions.clone(),
            !f.strokes.is_empty(),
            f.runs.iter().any(|r| f.text_of(r) == "Frame time")
                && f.runs.iter().any(|r| f.text_of(r) == "Share"),
        )
    });

    assert!(
        actions.iter().any(|a| a.action_id == 501
            && a.kind == ActionKind::TabChange
            && a.payload == "metrics"),
        "expected TabChange('metrics'), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 502 && a.kind == ActionKind::SwitchToggle && a.value == 1),
        "expected ToggleButton SwitchToggle(1), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 503 && a.kind == ActionKind::ButtonPress),
        "expected Link ButtonPress(503), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 504 && a.kind == ActionKind::DisclosureToggle && a.value == 1),
        "expected DisclosureToggle(1), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 601 && a.kind == ActionKind::SwitchToggle && a.value == 0),
        "expected Checkbox SwitchToggle(0), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 602 && a.kind == ActionKind::TextChange && a.payload == "p"),
        "expected Input TextChange('p'), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 603 && a.kind == ActionKind::SliderChange),
        "expected SliderChange(603), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 701 && a.kind == ActionKind::OverlayDismiss),
        "expected Alert OverlayDismiss(701), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 702 && a.kind == ActionKind::OverlayDismiss),
        "expected Toast OverlayDismiss(702), got {actions:?}"
    );
    assert!(has_strokes, "expected Blood chart strokes painted in GPUI");
    assert!(has_charts, "expected LineChart + DonutChart labels in GPUI");
}

#[cfg(feature = "blood-surface-ffi")]
#[gpui::test]
fn gpui_drives_phase4_colors_dates_and_table_end_to_end(cx: &mut TestAppContext) {
    use poraui_gpui_components::blood_surface::surface::ffi::BloodSurface;
    use poraui_gpui_components::blood_surface::surface::{ActionEvent, ActionKind, WidgetTree};
    use poraui_gpui_components::blood_surface::LiveBloodSurface;

    if std::env::var_os("PORAUI_BLOOD_SURFACE_LIB_DIR").is_some() {
        assert!(
            BloodSurface::is_linked(),
            "PORAUI_BLOOD_SURFACE_LIB_DIR is set but poraui_surface_ffi was not linked"
        );
    }
    let Some(mut live) = LiveBloodSurface::try_open(920.0, 760.0, Scene::Dynamic, false, 0) else {
        return;
    };
    live.commit_tree(&WidgetTree::demo_specialized_families());

    cx.update(ThemeProvider::init);

    struct SpecializedGpuiHost {
        live: LiveBloodSurface,
        focus: FocusHandle,
        actions: Vec<ActionEvent>,
    }

    impl Render for SpecializedGpuiHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
            let entity = cx.entity().downgrade();
            BloodSurfaceView::new(self.live.frame_arc())
                .focus_handle(self.focus.clone())
                .on_input(move |input, _window, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        let drained = this.live.apply_input(input);
                        this.actions.extend(drained);
                        cx.notify();
                    });
                })
        }
    }

    let (view, visual_cx) = cx.add_window_view(|_window, cx| SpecializedGpuiHost {
        live,
        focus: cx.focus_handle(),
        actions: Vec::new(),
    });
    visual_cx.run_until_parked();

    let click_target = |visual_cx: &mut gpui::VisualTestContext, label: &str| {
        let rect = visual_cx.update(|_w, cx| {
            let f = view.read(cx).live.frame();
            f.a11y
                .iter()
                .find(|n| f.a11y_label(n) == label || f.a11y_value(n) == label)
                .or_else(|| {
                    f.a11y.iter().find(|n| {
                        f.a11y_label(n).contains(label) || f.a11y_value(n).contains(label)
                    })
                })
                .unwrap_or_else(|| panic!("missing a11y target '{label}'"))
                .rect
        });
        let pt = point(px(rect[0] + rect[2] * 0.5), px(rect[1] + rect[3] * 0.5));
        visual_cx.simulate_mouse_move(pt, None, Modifiers::none());
        visual_cx.run_until_parked();
        visual_cx.simulate_click(pt, Modifiers::none());
        visual_cx.run_until_parked();
    };

    // Colors family: ColorSwatchPicker & ColorSlider
    click_target(visual_cx, "#2563EB");
    click_target(visual_cx, "Hue");

    // Dates family: Calendar + DateField ArrowUp + TimeField ArrowUp
    click_target(visual_cx, "2026-12-15");
    click_target(visual_cx, "Day");
    visual_cx.simulate_keystrokes("up");
    visual_cx.run_until_parked();
    click_target(visual_cx, "Hour");
    visual_cx.simulate_keystrokes("up");
    visual_cx.run_until_parked();

    // Table: row pick + column header sort
    click_target(visual_cx, "Rune");
    click_target(visual_cx, "Engine");

    let actions = visual_cx.update(|_w, cx| view.read(cx).actions.clone());
    assert!(
        actions.iter().any(|a| a.action_id == 1001
            && a.kind == ActionKind::ColorChange
            && a.payload == "#2563EB"),
        "expected ColorChange('#2563EB'), got {actions:?}"
    );
    assert!(
        actions
            .iter()
            .any(|a| a.action_id == 1003 && a.kind == ActionKind::ColorChange),
        "expected ColorSlider ColorChange(1003), got {actions:?}"
    );
    assert!(
        actions.iter().any(|a| a.action_id == 1101
            && a.kind == ActionKind::DateChange
            && a.payload == "2026-12-15"),
        "expected Calendar DateChange('2026-12-15'), got {actions:?}"
    );
    assert!(
        actions.iter().any(|a| a.action_id == 1103
            && a.kind == ActionKind::DateChange
            && a.payload == "2026-12-29"),
        "expected DateField DateChange('2026-12-29'), got {actions:?}"
    );
    assert!(
        actions.iter().any(|a| a.action_id == 1104
            && a.kind == ActionKind::TimeChange
            && a.payload == "10:30"),
        "expected TimeField TimeChange('10:30'), got {actions:?}"
    );
    assert!(
        actions.iter().any(|a| a.action_id == 1201
            && a.kind == ActionKind::SelectChange
            && a.payload == "rune"),
        "expected Table row SelectChange('rune'), got {actions:?}"
    );
    assert!(
        actions.iter().any(|a| a.action_id == 1201
            && a.kind == ActionKind::TableSort
            && a.value == 0
            && a.payload == "asc"),
        "expected Table header TableSort(0, 'asc'), got {actions:?}"
    );
}
