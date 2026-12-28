use super::*;

fn app() -> Model {
    Model {
        title: "Local window".into(),
        scale: 2.0,
        width: 900.0,
        height: 480.0,
        ..Default::default()
    }
}

fn request(action: Action, target: NodeId) -> ActionRequest {
    ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node: target,
        data: None,
    }
}

#[test]
fn nested_window_relative_bounds_and_toggle_flags() {
    let mut m = app();
    let outer = Wire {
        id: 123,
        x: 20.0,
        y: 14.0,
        w: 200.0,
        h: 120.0,
        ..Default::default()
    };
    let check = Wire {
        id: 456,
        parent: 123,
        x: 12.0,
        y: 9.0,
        w: 95.0,
        h: 24.0,
        role: 9,
        label_len: 2,
        value_at: 2,
        value_len: 5,
        ..Default::default()
    };
    assert!(m.apply(&[outer, check], &[], b"ABmixed", 456, true));
    let tree = m.tree();
    let target = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
    assert_eq!(target.1.role(), Role::CheckBox);
    assert_eq!(target.1.toggled(), Some(Toggled::Mixed));
    assert_eq!(target.1.bounds(), Some(Rect::new(64.0, 46.0, 254.0, 94.0)));
    let press = request(Action::Click, target.0);
    assert_eq!(m.resolve_action(&press), Some((456, PRESS)));
    assert!(m.apply(
        &[Wire {
            flags: DISABLED,
            ..outer
        }],
        &[],
        b"",
        0,
        true
    ));
    assert_eq!(m.resolve_action(&press), None);
}

#[test]
fn removed_actions_cannot_reach_a_reused_blood_key() {
    let mut m = app();
    let src = Wire {
        id: 23,
        role: 7,
        label_len: 4,
        ..Default::default()
    };
    assert!(m.apply(&[src], &[], b"Save", 23, true));
    let first = m.tree().focus;
    let press = request(Action::Click, first);
    assert!(m.resolve_action(&press).is_some());
    assert!(m.apply(&[], &[23], b"", 0, true));
    assert_eq!(m.resolve_action(&press), None);
    assert!(m.apply(&[src], &[], b"Send", 23, true));
    let second = m.tree().focus;
    assert_ne!(first, second);
    assert_eq!(m.resolve_action(&press), None);
    assert_eq!(
        m.resolve_action(&request(Action::Click, second)),
        Some((23, PRESS))
    );
    m.closed = true;
    assert_eq!(m.resolve_action(&request(Action::Click, second)), None);
    assert_eq!(m.tree().nodes.len(), 1);
}

#[test]
fn missing_parents_and_cycles_stay_out_of_the_published_tree() {
    let mut m = app();
    let a = Wire {
        id: 1,
        parent: 2,
        role: 7,
        ..Default::default()
    };
    let b = Wire {
        id: 2,
        parent: 1,
        role: 7,
        ..Default::default()
    };
    assert!(m.apply(&[a], &[], b"", 1, true));
    assert_eq!(m.tree().nodes.len(), 1);
    assert!(m.apply(&[b], &[], b"", 2, true));
    assert_eq!(m.tree().nodes.len(), 1);
    assert!(m
        .resolve_action(&request(Action::Click, m.entries[&1].provider_id))
        .is_none());
}

#[test]
fn invalid_wire_values_do_not_remove_or_mutate_a_valid_node() {
    let mut m = app();
    let src = Wire {
        id: 77,
        role: 8,
        label_len: 4,
        ..Default::default()
    };
    assert!(m.apply(&[src], &[], b"Name", 77, true));
    for field in [
        Wire {
            label_at: u32::MAX,
            ..src
        },
        Wire { parent: 77, ..src },
        Wire { w: f32::NAN, ..src },
        Wire { id: 0, ..src },
    ] {
        assert!(!m.apply(&[field], &[77], b"Test", 0, true));
    }
    assert!(!m.apply(&[src], &[77], &[255; 4], 0, true));
    assert_eq!(m.entries[&77].label, "Name");
    assert_eq!(m.focus, 77);
    assert!(unsafe { borrowed::<u8>(std::ptr::null(), 1) }.is_none());
    assert!(unsafe { borrowed::<u8>(std::ptr::null(), 0) }
        .unwrap()
        .is_empty());
}

#[test]
fn text_is_never_interpreted_as_button_status() {
    let node = |role, flags, value: &str| {
        Entry {
            provider_id: NodeId(24),
            wire: Wire {
                id: 8,
                role,
                flags,
                ..Default::default()
            },
            label: "Name".into(),
            value: value.into(),
        }
        .exposed(Rect::new(0.0, 0.0, 80.0, 28.0))
    };
    for role in [4, 6, 8] {
        for flags in [0, DISABLED, READ_ONLY] {
            assert!(!node(role, flags, "Busy").is_busy());
            assert_eq!(node(role, flags, "Collapsed").is_expanded(), None);
            assert_eq!(node(role, flags, "Invalid").invalid(), None);
        }
    }
    assert!(node(7, DISABLED, "Busy").is_busy());
    assert!(!node(7, 0, "Busy").is_busy());
    assert_eq!(node(7, 0, "Collapsed").is_expanded(), Some(false));
    assert_eq!(node(8, EXPANDED, "Busy").is_expanded(), Some(true));
    assert_eq!(node(8, INVALID, "Ada").invalid(), Some(Invalid::True));
}

#[test]
fn text_ranges_count_utf8_and_only_the_focused_editor_can_change() {
    let mut m = app();
    let value = "Zoë 👋\r\n";
    let field = Wire {
        id: 1,
        role: 8,
        label_len: 4,
        value_at: 4,
        value_len: value.len() as u32,
        ..Default::default()
    };
    assert!(m.apply(&[field], &[], format!("Name{value}").as_bytes(), 1, true));
    let tree = m.tree();
    let run = tree
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextRun)
        .unwrap();
    assert_eq!(run.1.character_lengths(), &[1, 1, 2, 1, 4, 2]);
    assert_eq!(run.1.word_starts(), &[0, 4]);
    let change = |v: &str| ActionRequest {
        data: Some(ActionData::Value(v.into())),
        ..request(Action::SetValue, tree.focus)
    };
    assert_eq!(m.resolve_action(&change("Mira")), Some((1, REPLACE)));
    assert!(m.resolve_action(&change("a\0b")).is_none());
    assert!(m.resolve_action(&change(&"x".repeat(1024))).is_none());
    assert!(m.apply(&[], &[], b"", 0, true));
    assert!(m.resolve_action(&change("Mira")).is_none());
    assert!(m.apply(
        &[Wire {
            flags: READ_ONLY,
            ..field
        }],
        &[],
        format!("Name{value}").as_bytes(),
        1,
        true
    ));
    assert!(m.resolve_action(&change("Mira")).is_none());
}

#[test]
fn blood_025_radio_and_image_roles_expose_state_and_action_policy() {
    let mut m = app();
    let radio_on = Wire {
        id: 10,
        role: 12,
        flags: CHECKED,
        label_at: 0,
        label_len: 5,
        ..Default::default()
    };
    let radio_off = Wire {
        id: 11,
        role: 12,
        flags: DISABLED,
        label_at: 5,
        label_len: 4,
        ..Default::default()
    };
    let image = Wire {
        id: 12,
        role: 13,
        label_at: 9,
        label_len: 4,
        ..Default::default()
    };
    assert!(m.apply(&[radio_on, radio_off, image], &[], b"DailyIdleLogo", 0, true));
    let tree = m.tree();
    let find_by_label = |want: &str| {
        tree.nodes
            .iter()
            .find(|(_, n)| n.label() == Some(want))
            .unwrap()
    };
    let (on_id, on_node) = find_by_label("Daily");
    assert_eq!(on_node.role(), Role::RadioButton);
    assert_eq!(on_node.toggled(), Some(Toggled::True));
    assert_eq!(m.resolve_action(&request(Action::Click, *on_id)), Some((10, PRESS)));
    assert_eq!(m.resolve_action(&request(Action::Focus, *on_id)), Some((10, FOCUS)));

    let (off_id, off_node) = find_by_label("Idle");
    assert_eq!(off_node.role(), Role::RadioButton);
    assert_eq!(off_node.toggled(), Some(Toggled::False));
    assert!(m.resolve_action(&request(Action::Click, *off_id)).is_none());
    assert!(m.resolve_action(&request(Action::Focus, *off_id)).is_none());

    let (img_id, img_node) = find_by_label("Logo");
    assert_eq!(img_node.role(), Role::Image);
    assert!(m.resolve_action(&request(Action::Click, *img_id)).is_none());
    assert!(m.resolve_action(&request(Action::Focus, *img_id)).is_none());
}
