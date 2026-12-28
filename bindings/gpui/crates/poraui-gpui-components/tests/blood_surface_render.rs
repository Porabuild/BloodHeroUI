//! Integration tests proving Blood-canonical POD `Frame`s (`Button`, `Select`,
//! `BarChart`, `Composite`, and Phase 2 dynamic `WidgetTree` + `NativeSlot`)
//! paint natively inside GPUI's headless `TestAppContext` with real mouse and
//! keyboard forwarding.

use gpui::{
    div, point, prelude::*, px, Context, FocusHandle, Modifiers, MouseButton, Render,
    TestAppContext, Window,
};
use poraui_gpui_components::blood_surface::surface::{keys, Frame, Scene};
use poraui_gpui_components::blood_surface::{BloodInput, BloodSurfaceView};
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

        let (view, visual_cx) = cx.add_window_view(|_window, _cx| SurfaceHost { frame });
        visual_cx.run_until_parked();
        visual_cx.update(|window, cx| {
            window.refresh();
            let _ = view.read(cx);
        });
        visual_cx.run_until_parked();
    }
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
            BloodSurfaceView::new(self.live.frame().clone())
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
