//! Integration tests proving Blood-canonical POD `Frame`s (`Button`, `Select`,
//! `BarChart`, `Composite`, and Phase 2 dynamic `WidgetTree` + `NativeSlot`)
//! render natively inside Rune's `Runtime` with live pointer and keyboard forwarding.

#![cfg(feature = "blood-surface")]

use poraui_rune::blood_surface::surface::{Frame, Scene, keys};
use poraui_rune::blood_surface::{
    BloodInput, render_frame, render_frame_with_slots, render_interactive_frame,
};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, el};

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
fn rune_paints_blood_canonical_button_select_barchart_composite_and_dynamic_frames() {
    for scene in [
        Scene::Button,
        Scene::Select,
        Scene::BarChart,
        Scene::Composite,
        Scene::Dynamic,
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

    // Also paint the Phase 3 five-family showcase fixture (Buttons, Forms, Display, Overlays, Charts).
    let five = Frame::canonical_five_families_fixture();
    let expected_five_runs = five
        .runs
        .iter()
        .filter(|r| (r.rgba & 0xff) != 0 && !five.text_of(r).is_empty())
        .count();
    let rt = run_frame_in_rune(five);
    let painted_runs = rt
        .elements()
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("blood-run-"))
        })
        .count();
    assert_eq!(painted_runs, expected_five_runs);
    let a11y_json = rt.accessibility_json().to_string();
    assert!(
        a11y_json.contains("Pin panel") && a11y_json.contains("Enable cache"),
        "expected Phase 3 five-family labels in Rune a11y tree: {a11y_json}"
    );

    // Also paint the Phase 4 specialized showcase fixture (Colors, Dates, and Table).
    let spec = Frame::canonical_specialized_families_fixture();
    let expected_spec_runs = spec
        .runs
        .iter()
        .filter(|r| (r.rgba & 0xff) != 0 && !spec.text_of(r).is_empty())
        .count();
    let rt_spec = run_frame_in_rune(spec);
    let painted_spec_runs = rt_spec
        .elements()
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("blood-run-"))
        })
        .count();
    assert_eq!(painted_spec_runs, expected_spec_runs);
}

#[test]
fn rune_mounts_native_slot_and_forwards_pointer_and_keyboard_inputs() {
    struct HostState {
        frame: Frame,
        inputs: Vec<BloodInput>,
        slot_clicks: u32,
    }

    fn view(state: &HostState, _: &mut Cx<HostState>) -> El {
        render_interactive_frame(
            &state.frame,
            |slot| {
                (slot.slot_id == 77).then(|| {
                    el().key("rune-native-slot-child")
                        .size(slot.rect[2], slot.rect[3])
                        .on_press(|s: &mut HostState| {
                            s.slot_clicks += 1;
                        })
                })
            },
            |s: &mut HostState, input| {
                s.inputs.push(input);
            },
        )
    }

    let frame = Frame::canonical_fixture(Scene::Dynamic);
    let slot = frame
        .slot(77)
        .expect("NativeSlot 77 in Dynamic fixture")
        .clone();
    let size = (frame.width, frame.height);
    let mut rt = Runtime::new(
        HostState {
            frame,
            inputs: Vec::new(),
            slot_clicks: 0,
        },
        view,
        size,
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    // Verify native Rune child was mounted at Blood's exact NativeSlot 77 bounds!
    let slot_el = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("blood-slot-77"))
        .expect("blood-slot-77 container laid out in Rune");
    assert!((slot_el.rect[0] - slot.rect[0]).abs() < 0.5);
    assert!((slot_el.rect[1] - slot.rect[1]).abs() < 0.5);
    assert!((slot_el.rect[2] - 240.0).abs() < 0.5);
    assert!((slot_el.rect[3] - 64.0).abs() < 0.5);

    // Click inside the native Rune child inside NativeSlot 77 -> hits Rune's native handler!
    let sx = slot.rect[0] + slot.rect[2] * 0.5;
    let sy = slot.rect[1] + slot.rect[3] * 0.5;
    rt.pointer_move(sx, sy);
    rt.pointer_down(sx, sy);
    rt.pointer_up(sx, sy);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.slot_clicks, 1);

    // Click on the Blood surface area -> forwards PointerDown/PointerUp AND focuses for keyboard!
    rt.pointer_move(40.0, 60.0);
    rt.pointer_down(40.0, 60.0);
    rt.pointer_up(40.0, 60.0);
    rt.frame(1.0 / 60.0);
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);

    let inputs = &rt.state.inputs;
    assert!(
        inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerDown { .. })),
        "expected PointerDown forwarded from Rune, got {inputs:?}"
    );
    assert!(
        inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerUp { .. })),
        "expected PointerUp forwarded from Rune, got {inputs:?}"
    );
    assert!(
        inputs.iter().any(|i| matches!(
            i,
            BloodInput::KeyDown {
                key_code: keys::KEY_ENTER,
                ..
            }
        )),
        "expected KEY_ENTER forwarded from Rune, got {inputs:?}"
    );

    // Wheel input over Blood content forwards BloodInput::Scroll!
    rt.wheel_event(rune::WheelEvent::new(0.0, -40.0).at(40.0, 60.0));
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state
            .inputs
            .iter()
            .any(|i| matches!(i, BloodInput::Scroll { dy, .. } if dy.abs() > 0.1)),
        "expected BloodInput::Scroll forwarded from Rune wheel, got {:?}",
        rt.state.inputs
    );

    // Overlay popup covering NativeSlot 77 MUST intercept clicks for Blood and NOT leak to the slot!
    rt.state.inputs.clear();
    rt.state.slot_clicks = 0;
    rt.state
        .frame
        .quads
        .push(poraui_rune::blood_surface::surface::Quad {
            rect: slot.rect,
            clip: [0.0; 4],
            radii: [8.0; 4],
            border_w: 1.0,
            fill: [1.0, 1.0, 1.0, 1.0],
            border_color: [0.2, 0.2, 0.2, 1.0],
            shadow_blur: 0.0,
            shadow_dy: 0.0,
            flags: poraui_rune::blood_surface::surface::QUAD_OVERLAY,
        });
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    rt.pointer_move(sx, sy);
    rt.pointer_down(sx, sy);
    rt.pointer_up(sx, sy);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rt.state.slot_clicks, 0,
        "hidden NativeSlot beneath overlay popup must not receive click in Rune"
    );
    assert!(
        rt.state
            .inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerDown { .. })),
        "overlay popup click must forward PointerDown to Blood in Rune: {:?}",
        rt.state.inputs
    );
    assert!(
        rt.state
            .inputs
            .iter()
            .any(|i| matches!(i, BloodInput::PointerUp { .. })),
        "overlay popup click must forward PointerUp to Blood in Rune: {:?}",
        rt.state.inputs
    );

    // Smoke-check non-interactive `render_frame_with_slots` helper and clipped NativeSlot intersection.
    let mut clipped_frame = rt.state.frame.clone();
    if let Some(s) = clipped_frame.slots.first_mut() {
        s.clip = [s.rect[0] + 10.0, s.rect[1] + 5.0, 100.0, 30.0];
        let clipped = s.clipped_bounds().expect("non-empty slot intersection");
        assert!((clipped[0] - (s.rect[0] + 10.0)).abs() < 0.5);
        assert!((clipped[2] - 100.0).abs() < 0.5);
        assert!((clipped[3] - 30.0).abs() < 0.5);
    }
    let _ = render_frame_with_slots(&clipped_frame, |s| Some(el().size(s.rect[2], s.rect[3])));
}

#[cfg(feature = "blood-surface-ffi")]
#[test]
fn rune_drives_live_dynamic_blood_tree_with_pointer_keyboard_actions_and_native_slot() {
    use poraui_rune::blood_surface::LiveBloodSurface;
    use poraui_rune::blood_surface::surface::ffi::BloodSurface;
    use poraui_rune::blood_surface::surface::{ActionEvent, ActionKind, WidgetTree};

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

    struct DynamicRuneApp {
        live: LiveBloodSurface,
        clicks: u32,
        selected_engine: String,
        actions: Vec<ActionEvent>,
        native_slot_clicks: u32,
    }

    fn view(app: &DynamicRuneApp, _: &mut Cx<DynamicRuneApp>) -> El {
        render_interactive_frame(
            app.live.frame(),
            |slot| {
                (slot.slot_id == 77).then(|| {
                    el().key("native-slot-77-btn")
                        .size(slot.rect[2], slot.rect[3])
                        .on_press(|s: &mut DynamicRuneApp| {
                            s.native_slot_clicks += 1;
                        })
                })
            },
            |s: &mut DynamicRuneApp, input| {
                let drained = s.live.apply_input(input);
                let mut needs_recommit = false;
                for act in drained {
                    if act.action_id == 101 && act.kind == ActionKind::ButtonPress {
                        s.clicks += 1;
                        needs_recommit = true;
                    } else if act.action_id == 301 && act.kind == ActionKind::SelectChange {
                        s.selected_engine = act.payload.clone();
                    }
                    s.actions.push(act);
                }
                if needs_recommit {
                    let tree = WidgetTree::demo_dashboard(s.clicks, &s.selected_engine);
                    s.live.commit_tree(&tree);
                }
            },
        )
    }

    let mut rt = Runtime::new(
        DynamicRuneApp {
            live,
            clicks: 0,
            selected_engine: "blood".to_owned(),
            actions: Vec::new(),
            native_slot_clicks: 0,
        },
        view,
        (680.0, 520.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    // 1. Click Blood's dynamic "Run build" primary button through Rune's Runtime pointer pipeline!
    let run_rect = {
        let f = rt.state.live.frame();
        f.a11y
            .iter()
            .find(|n| f.a11y_label(n) == "Run build")
            .expect("Run build a11y target")
            .rect
    };
    let bx = run_rect[0] + run_rect[2] * 0.5;
    let by = run_rect[1] + run_rect[3] * 0.5;
    rt.pointer_move(bx, by);
    rt.pointer_down(bx, by);
    rt.pointer_up(bx, by);
    rt.frame(1.0 / 60.0);

    assert_eq!(rt.state.clicks, 1);
    assert!(
        rt.state
            .live
            .frame()
            .runs
            .iter()
            .any(|r| rt.state.live.frame().text_of(r) == "Built (1)"),
        "expected dynamic tree re-commit to update label to 'Built (1)'"
    );

    // 2. Press Enter in Rune Runtime -> forwards KEY_ENTER to Blood -> activates focused button again!
    rt.key(KeyEvent {
        key: Key::Enter,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.clicks, 2);
    assert!(
        rt.state
            .live
            .frame()
            .runs
            .iter()
            .any(|r| rt.state.live.frame().text_of(r) == "Built (2)")
    );

    // 3. Click Blood's dynamic "Live reload" Switch -> drains SwitchToggle(value=0)!
    let sw_rect = {
        let f = rt.state.live.frame();
        f.a11y
            .iter()
            .find(|n| f.a11y_label(n) == "Live reload")
            .expect("Live reload switch target")
            .rect
    };
    let swx = sw_rect[0] + sw_rect[2] * 0.5;
    let swy = sw_rect[1] + sw_rect[3] * 0.5;
    rt.pointer_move(swx, swy);
    rt.pointer_down(swx, swy);
    rt.pointer_up(swx, swy);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state
            .actions
            .iter()
            .any(|a| a.action_id == 201 && a.kind == ActionKind::SwitchToggle && a.value == 0),
        "expected SwitchToggle action from Rune click, got {:?}",
        rt.state.actions
    );

    // 4. Click Blood's dynamic BarChart "Orders" legend -> drains ChartToggle!
    let orders_rect = {
        let f = rt.state.live.frame();
        f.a11y
            .iter()
            .find(|n| f.a11y_label(n) == "Orders")
            .expect("Orders legend a11y target")
            .rect
    };
    let ox = orders_rect[0] + orders_rect[2] * 0.5;
    let oy = orders_rect[1] + orders_rect[3] * 0.5;
    rt.pointer_move(ox, oy);
    rt.pointer_down(ox, oy);
    rt.pointer_up(ox, oy);
    rt.frame(1.0 / 60.0);
    assert!(
        rt.state.actions.iter().any(|a| a.action_id == 401
            && a.kind == ActionKind::ChartToggle
            && a.value == 0
            && a.payload == "Orders"),
        "expected ChartToggle('Orders') from Rune click, got {:?}",
        rt.state.actions
    );

    // 5. Open Blood's dynamic Select via Rune pointer click, then click "Rune Binding" in the opened popup!
    let sel_rect = {
        let f = rt.state.live.frame();
        f.a11y
            .iter()
            .find(|n| {
                let lbl = f.a11y_label(n);
                lbl.contains("Target engine") || lbl.contains("Blood (Canonical)")
            })
            .expect("Select trigger target")
            .rect
    };
    let slx = sel_rect[0] + sel_rect[2] * 0.5;
    let sly = sel_rect[1] + sel_rect[3] * 0.5;
    rt.pointer_move(slx, sly);
    rt.pointer_down(slx, sly);
    rt.pointer_up(slx, sly);
    rt.frame(1.0 / 60.0);

    let (rox, roy) = {
        let f = rt.state.live.frame();
        let r = f
            .runs
            .iter()
            .find(|r| f.text_of(r) == "Rune Binding")
            .expect("opened Select popup renders 'Rune Binding' text run");
        (r.rect[0] + r.rect[2] * 0.5, r.rect[1] + r.rect[3] * 0.5)
    };
    rt.pointer_move(rox, roy);
    rt.pointer_down(rox, roy);
    rt.pointer_up(rox, roy);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.selected_engine, "rune");

    // 6. Click inside the native Rune child mounted in Blood's NativeSlot 77!
    let slot_rect = rt.state.live.frame().slot(77).expect("NativeSlot 77").rect;
    let nsx = slot_rect[0] + slot_rect[2] * 0.5;
    let nsy = slot_rect[1] + slot_rect[3] * 0.5;
    rt.pointer_move(nsx, nsy);
    rt.pointer_down(nsx, nsy);
    rt.pointer_up(nsx, nsy);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.native_slot_clicks, 1);

    // 7. Verify BarChart labels, updated Select, and Rune A11y tree reflect the dynamic Blood tree!
    let a11y_json = rt.accessibility_json().to_string();
    assert!(a11y_json.contains("Built (2)"), "got {a11y_json}");
    assert!(a11y_json.contains("Orders"), "got {a11y_json}");
}

#[cfg(feature = "blood-surface-ffi")]
#[test]
fn rune_drives_phase3_five_families_generated_builders_end_to_end() {
    use poraui_rune::blood_surface::LiveBloodSurface;
    use poraui_rune::blood_surface::surface::ffi::BloodSurface;
    use poraui_rune::blood_surface::surface::{ActionEvent, ActionKind, WidgetTree};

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

    struct FiveFamilyRuneApp {
        live: LiveBloodSurface,
        actions: Vec<ActionEvent>,
    }

    fn view(app: &FiveFamilyRuneApp, _: &mut Cx<FiveFamilyRuneApp>) -> El {
        render_interactive_frame(
            app.live.frame(),
            |_| None,
            |s: &mut FiveFamilyRuneApp, input| {
                let drained = s.live.apply_input(input);
                s.actions.extend(drained);
            },
        )
    }

    let mut rt = Runtime::new(
        FiveFamilyRuneApp {
            live,
            actions: Vec::new(),
        },
        view,
        (860.0, 720.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let click_target = |rt: &mut Runtime<FiveFamilyRuneApp>, label: &str| {
        let rect = {
            let f = rt.state.live.frame();
            f.a11y
                .iter()
                .find(|n| {
                    let l = f.a11y_label(n);
                    let v = f.a11y_value(n);
                    l == label || l.contains(label) || v == label || v.contains(label)
                })
                .unwrap_or_else(|| panic!("missing a11y target '{label}'"))
                .rect
        };
        let x = rect[0] + rect[2] * 0.5;
        let y = rect[1] + rect[3] * 0.5;
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    };

    // Buttons family: Tabs, ToggleButton, Link, Disclosure
    click_target(&mut rt, "Metrics");
    click_target(&mut rt, "Pin panel");
    click_target(&mut rt, "Docs");
    click_target(&mut rt, "Build diagnostics");

    // Forms family: Checkbox, Input + keystroke, Slider
    click_target(&mut rt, "Enable cache");
    click_target(&mut rt, "Filter components");
    rt.key(KeyEvent {
        key: Key::Text("p".to_owned()),
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    click_target(&mut rt, "Opacity");

    // Display & Overlays: Alert & Toast dismiss
    click_target(&mut rt, "Dismiss alert");
    click_target(&mut rt, "Dismiss notification");

    let actions = &rt.state.actions;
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

    // Charts family: verify LineChart, DonutChart, and Sparkline strokes & labels painted in Rune.
    let f = rt.state.live.frame();
    assert!(!f.strokes.is_empty(), "expected chart vector strokes");
    assert!(f.runs.iter().any(|r| f.text_of(r) == "Frame time"));
    assert!(f.runs.iter().any(|r| f.text_of(r) == "Share"));
}

#[cfg(feature = "blood-surface-ffi")]
#[test]
fn rune_drives_phase4_colors_dates_and_table_end_to_end() {
    use poraui_rune::blood_surface::LiveBloodSurface;
    use poraui_rune::blood_surface::surface::ffi::BloodSurface;
    use poraui_rune::blood_surface::surface::{ActionEvent, ActionKind, WidgetTree};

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

    struct SpecializedRuneApp {
        live: LiveBloodSurface,
        actions: Vec<ActionEvent>,
    }

    fn view(app: &SpecializedRuneApp, _: &mut Cx<SpecializedRuneApp>) -> El {
        render_interactive_frame(
            app.live.frame(),
            |_| None,
            |s: &mut SpecializedRuneApp, input| {
                let drained = s.live.apply_input(input);
                s.actions.extend(drained);
            },
        )
    }

    let mut rt = Runtime::new(
        SpecializedRuneApp {
            live,
            actions: Vec::new(),
        },
        view,
        (920.0, 760.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    rt.settle_all();
    rt.frame(0.0);

    let click_target = |rt: &mut Runtime<SpecializedRuneApp>, label: &str| {
        let rect = {
            let f = rt.state.live.frame();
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
        };
        let x = rect[0] + rect[2] * 0.5;
        let y = rect[1] + rect[3] * 0.5;
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    };

    // Colors family: ColorSwatchPicker & ColorSlider
    click_target(&mut rt, "#2563EB");
    click_target(&mut rt, "Hue");

    // Dates family: Calendar + DateField ArrowUp + TimeField ArrowUp
    click_target(&mut rt, "2026-12-15");
    click_target(&mut rt, "Day");
    rt.key(KeyEvent {
        key: Key::Up,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
    click_target(&mut rt, "Hour");
    rt.key(KeyEvent {
        key: Key::Up,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);

    // Table: row pick + column header sort
    click_target(&mut rt, "Rune");
    click_target(&mut rt, "Engine");

    let actions = &rt.state.actions;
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
