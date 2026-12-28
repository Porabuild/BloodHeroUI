//! Blood-canonical POD display-list painter, `NativeSlot` mounter, and
//! interactive host event forwarder for Rune.
//!
//! Translates a [`poraui_surface_rs::Frame`] emitted by Blood's canonical
//! `poraui.surface_ffi` (`Quad`, `Tri`, `Stroke`, `TextRun`, `A11yNode`,
//! `NativeSlotRect`, UTF-8 text & names) directly into a native [`rune::El`]
//! scene tree with proper base/overlay Z-ordering, native vector `Shape`
//! rendering, two-axis clipping, host-owned `NativeSlot` child mounting, and
//! pointer, wheel, and keyboard forwarding into Blood's runtime.

pub use poraui_surface_rs as surface;
pub use poraui_surface_rs::BloodInput;
#[cfg(feature = "blood-surface-ffi")]
pub use poraui_surface_rs::ffi::LiveBloodSurface;

use std::f32::consts::{FRAC_PI_2, PI};

use poraui_surface_rs::{Frame, NativeSlotRect, Quad, TextRun, keys, unpremul_linear};
use rune::{
    Align, Color, Drag, El, Key, KeyEvent, Mods, Phase, PointerEvent, Shape, TextStyle, Tx,
    WheelEvent, canvas, el, text,
};

/// Convert Rune modifier flags into Blood's `ui.tokens.MOD_*` wire bitmask.
#[must_use]
pub const fn rune_mods_to_blood(mods: Mods) -> u32 {
    let mut out = 0u32;
    if mods.shift {
        out |= keys::MOD_SHIFT;
    }
    if mods.alt {
        out |= keys::MOD_ALT;
    }
    if mods.ctrl {
        out |= keys::MOD_CTRL;
    }
    if mods.logo {
        out |= keys::MOD_SUPER;
    }
    if mods.cmd && !mods.ctrl && !mods.logo {
        #[cfg(target_os = "macos")]
        {
            out |= keys::MOD_SUPER;
        }
        #[cfg(not(target_os = "macos"))]
        {
            out |= keys::MOD_CTRL;
        }
    }
    out
}

/// Translate a Rune [`KeyEvent`] into one or more Blood `(key_code, mods)` pairs
/// (preserving all characters on multi-character IME/composed commits).
#[must_use]
pub fn rune_key_events_to_blood(ev: &KeyEvent) -> Vec<(u32, u32)> {
    let mods = rune_mods_to_blood(ev.mods);
    match &ev.key {
        Key::Tab => vec![(keys::KEY_TAB, mods)],
        Key::Enter => vec![(keys::KEY_ENTER, mods)],
        Key::Escape => vec![(keys::KEY_ESCAPE, mods)],
        Key::Backspace => vec![(keys::KEY_BACKSPACE, mods)],
        Key::Delete => vec![(keys::KEY_DELETE, mods)],
        Key::Insert => vec![(keys::KEY_INSERT, mods)],
        Key::Left => vec![(keys::KEY_LEFT, mods)],
        Key::Right => vec![(keys::KEY_RIGHT, mods)],
        Key::Up => vec![(keys::KEY_UP, mods)],
        Key::Down => vec![(keys::KEY_DOWN, mods)],
        Key::Home => vec![(keys::KEY_HOME, mods)],
        Key::End => vec![(keys::KEY_END, mods)],
        Key::PageUp => vec![(keys::KEY_PAGE_UP, mods)],
        Key::PageDown => vec![(keys::KEY_PAGE_DOWN, mods)],
        Key::ContextMenu => vec![(keys::KEY_MENU, mods)],
        Key::Function(n) if (1..=12).contains(n) => vec![(keys::KEY_F1 + u32::from(*n - 1), mods)],
        Key::Text(s) => s.chars().map(|ch| (ch as u32, mods)).collect(),
        Key::Command(c) => {
            let cmd_mods = if mods == 0 {
                #[cfg(target_os = "macos")]
                {
                    keys::MOD_SUPER
                }
                #[cfg(not(target_os = "macos"))]
                {
                    keys::MOD_CTRL
                }
            } else {
                mods
            };
            vec![(*c as u32, cmd_mods)]
        }
        _ => Vec::new(),
    }
}

/// Translate a Rune [`KeyEvent`] into a single Blood `(key_code, mods)` pair for `HostEventKind::Key`.
#[must_use]
pub fn rune_key_to_blood(ev: &KeyEvent) -> Option<(u32, u32)> {
    rune_key_events_to_blood(ev).into_iter().next()
}

fn linear_color(rgba: [f32; 4]) -> Color {
    Color {
        r: rgba[0],
        g: rgba[1],
        b: rgba[2],
        a: rgba[3],
    }
}

fn wrap_clipped(key: String, clip: [f32; 4], child: El) -> El {
    el().key(key)
        .size(clip[2].max(0.0), clip[3].max(0.0))
        .absolute(clip[0], clip[1])
        .clip_rounded(0.0)
        .a11y_hidden()
        .child(child)
}

fn paint_quad(index: usize, q: &Quad) -> Option<El> {
    let [x, y, w, h] = q.rect;
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let (local_x, local_y) = if q.has_clip() {
        (x - q.clip[0], y - q.clip[1])
    } else {
        (x, y)
    };
    if let Some((start, end, vertical)) = q.gradient_stops_linear() {
        if start[3] <= 0.001 && end[3] <= 0.001 {
            return None;
        }
        let angle = if vertical { PI } else { FRAC_PI_2 };
        let mut node = el()
            .key(format!("blood-quad-{index}"))
            .size(w, h)
            .absolute(local_x, local_y)
            .linear_gradient(
                angle,
                [(0.0, linear_color(start)), (1.0, linear_color(end))],
            )
            .a11y_hidden();
        if q.radii.iter().any(|&r| r > 0.0) {
            node = node.corners(q.radii);
        }
        return Some(if q.has_clip() {
            wrap_clipped(format!("blood-quad-clip-{index}"), q.clip, node)
        } else {
            node
        });
    }
    let fill = q.fill_linear();
    let border = q.border_linear();
    let has_fill = fill[3] > 0.001;
    let has_border = q.border_w > 0.0 && border[3] > 0.001;
    if !has_fill && !has_border {
        return None;
    }
    let mut node = el()
        .key(format!("blood-quad-{index}"))
        .size(w, h)
        .absolute(local_x, local_y)
        .a11y_hidden();
    if has_fill {
        node = node.fill(linear_color(fill));
    }
    if has_border {
        node = node.border(q.border_w, linear_color(border));
    }
    if q.radii.iter().any(|&r| r > 0.0) {
        node = node.corners(q.radii);
    }
    if q.has_clip() {
        Some(wrap_clipped(
            format!("blood-quad-clip-{index}"),
            q.clip,
            node,
        ))
    } else {
        Some(node)
    }
}

fn build_vector_layer(frame: &Frame, key: &str, overlay: bool) -> Option<El> {
    let mut shape = Shape::new();
    let mut tri_pts = Vec::with_capacity(frame.tris.len() * 3);
    let mut tri_colors = Vec::with_capacity(frame.tris.len());
    for tri in &frame.tris {
        if tri.is_overlay() != overlay {
            continue;
        }
        let max_alpha = tri.ink_a[3].max(tri.ink_b[3]).max(tri.ink_c[3]);
        if max_alpha <= 0.001 {
            continue;
        }
        let avg = [
            (tri.ink_a[0] + tri.ink_b[0] + tri.ink_c[0]) / 3.0,
            (tri.ink_a[1] + tri.ink_b[1] + tri.ink_c[1]) / 3.0,
            (tri.ink_a[2] + tri.ink_b[2] + tri.ink_c[2]) / 3.0,
            (tri.ink_a[3] + tri.ink_b[3] + tri.ink_c[3]) / 3.0,
        ];
        let linear = unpremul_linear(avg);
        if linear[3] <= 0.001 {
            continue;
        }
        tri_pts.push(tri.a);
        tri_pts.push(tri.b);
        tri_pts.push(tri.c);
        tri_colors.push(linear_color(linear));
    }
    if !tri_colors.is_empty() {
        shape = shape.triangles(tri_pts, tri_colors);
    }

    for st in &frame.strokes {
        if st.is_overlay() != overlay {
            continue;
        }
        let ink = st.ink_linear();
        if ink[3] <= 0.001 {
            continue;
        }
        let pts = st.sample_polyline(1.5);
        if pts.len() >= 2 {
            shape = shape.stroke(pts, st.width(), linear_color(ink));
        }
    }

    if shape.is_empty() {
        return None;
    }
    Some(
        canvas(shape)
            .key(key)
            .size(frame.width.max(1.0), frame.height.max(1.0))
            .absolute(0.0, 0.0)
            .a11y_hidden(),
    )
}

fn paint_text_run(index: usize, frame: &Frame, run: &TextRun) -> Option<El> {
    if (run.rgba & 0xff) == 0 {
        return None;
    }
    let slice = frame.text_of(run);
    if slice.is_empty() {
        return None;
    }
    let color = linear_color(run.color_linear());
    let weight = match run.face() {
        1 => 500.0,
        2 => 600.0,
        3 => 700.0,
        _ => 400.0,
    };
    let mut style = TextStyle::new(run.size_pt.max(1.0), weight);
    if run.face() == 4 {
        style = style.mono();
    }
    let (local_x, local_y) = if run.has_clip() {
        (run.x() - run.clip[0], run.y() - run.clip[1])
    } else {
        (run.x(), run.y())
    };
    let align = match run.align() {
        1 => Align::Center,
        2 => Align::End,
        _ => Align::Start,
    };
    let node = el()
        .key(format!("blood-run-{index}"))
        .size(run.rect[2].max(1.0), run.rect[3].max(1.0))
        .absolute(local_x, local_y)
        .a11y_hidden()
        .child(text(slice).w_full().font(style).color(color).align(align));
    if run.has_clip() {
        Some(wrap_clipped(
            format!("blood-run-clip-{index}"),
            run.clip,
            node,
        ))
    } else {
        Some(node)
    }
}

fn a11y_role_name(role: u32) -> &'static str {
    match role {
        1 => "grid",
        2 => "region",
        3 => "list",
        4 => "listitem",
        5 => "heading",
        6 => "label",
        7 => "button",
        8 => "textbox",
        9 => "switch",
        10 => "dialog",
        12 => "radio",
        13 => "img",
        _ => "group",
    }
}

fn mount_native_slot(slot: &NativeSlotRect, child: El) -> Option<El> {
    let [cx, cy, cw, ch] = slot.clipped_bounds()?;
    let [x, y, w, h] = slot.rect;
    let mut inner = el()
        .key(format!("blood-slot-inner-{}", slot.slot_id))
        .size(w, h)
        .absolute(x - cx, y - cy);
    inner = if slot.radii.iter().any(|&r| r > 0.0) {
        inner.clip_corners(slot.radii)
    } else {
        inner.clip_rounded(0.0)
    };
    Some(
        el().key(format!("blood-slot-{}", slot.slot_id))
            .size(cw, ch)
            .absolute(cx, cy)
            .clip_rounded(0.0)
            .child(inner.child(child)),
    )
}

fn build_frame_tree(
    root_key: &str,
    frame: &Frame,
    mut slots: impl FnMut(&NativeSlotRect) -> Option<El>,
    mut overlay_blocker: impl FnMut(usize, &Quad) -> Option<El>,
) -> El {
    let mut root = el()
        .key(root_key)
        .size(frame.width.max(1.0), frame.height.max(1.0))
        .clip_rounded(0.0);

    // 1. Base Blood primitives (non-overlay quads, vector tris/strokes, base text runs).
    for (i, q) in frame.quads.iter().enumerate() {
        if !q.is_overlay() {
            if let Some(node) = paint_quad(i, q) {
                root = root.child(node);
            }
        }
    }
    if let Some(vectors) = build_vector_layer(frame, "blood-vectors-base", false) {
        root = root.child(vectors);
    }
    for (i, run) in frame.runs.iter().enumerate() {
        if !frame.is_run_in_overlay(run) {
            if let Some(node) = paint_text_run(i, frame, run) {
                root = root.child(node);
            }
        }
    }

    // 2. Non-overlay NativeSlots (sit beneath Blood dropdown/modal overlays).
    for slot in frame.slots.iter().filter(|s| !s.is_overlay()) {
        if let Some(child) = slots(slot) {
            if let Some(mounted) = mount_native_slot(slot, child) {
                root = root.child(mounted);
            }
        }
    }

    // 3. Overlay Blood primitives (open Select popups, menus, dialogs) + hit blockers
    // so clicks on overlays over a base NativeSlot go to Blood instead of falling through.
    for (i, q) in frame.quads.iter().enumerate() {
        if q.is_overlay() {
            if let Some(node) = paint_quad(i, q) {
                root = root.child(node);
            }
            if let Some(blocker) = overlay_blocker(i, q) {
                root = root.child(blocker);
            }
        }
    }
    if let Some(vectors) = build_vector_layer(frame, "blood-vectors-overlay", true) {
        root = root.child(vectors);
    }
    for (i, run) in frame.runs.iter().enumerate() {
        if frame.is_run_in_overlay(run) {
            if let Some(node) = paint_text_run(i, frame, run) {
                root = root.child(node);
            }
        }
    }

    // 4. Overlay NativeSlots (sit above Blood overlay layer).
    for slot in frame.slots.iter().filter(|s| s.is_overlay()) {
        if let Some(child) = slots(slot) {
            if let Some(mounted) = mount_native_slot(slot, child) {
                root = root.child(mounted);
            }
        }
    }

    // 5. Blood semantic accessibility targets.
    for (i, a11y) in frame.a11y.iter().enumerate() {
        let [x, y, w, h] = a11y.rect;
        if w <= 0.0 || h <= 0.0 {
            continue;
        }
        let name = frame.a11y_accessible_name(a11y);
        let value = frame.a11y_value(a11y);
        let mut target = el()
            .key(format!("blood-a11y-{i}"))
            .size(w, h)
            .absolute(x, y)
            .role(a11y_role_name(a11y.role));
        if !name.is_empty() {
            target = target.label(name);
        }
        if !value.is_empty() && value != name {
            target = target.a11y_value(value);
        }
        if a11y.is_disabled() {
            target = target.disabled(true);
        }
        if a11y.is_checked() {
            target = target.checked(true);
        }
        if a11y.is_expanded() {
            target = target.expanded(true);
        }
        root = root.child(target);
    }

    root
}

/// Render a Blood-canonical POD [`Frame`] into a native [`rune::El`] subtree.
#[must_use]
pub fn render_frame(frame: &Frame) -> El {
    let key = format!("blood-surface-{}", frame.name);
    build_frame_tree(&key, frame, |_| None, |_, _| None)
}

/// Render a Blood-canonical POD [`Frame`] and mount native Rune children into
/// any visible [`NativeSlotRect`] emitted by Blood.
#[must_use]
pub fn render_frame_with_slots(
    frame: &Frame,
    slots: impl FnMut(&NativeSlotRect) -> Option<El>,
) -> El {
    let key = format!("blood-surface-{}", frame.name);
    build_frame_tree(&key, frame, slots, |_, _| None)
}

/// Render an interactive Blood-canonical [`Frame`] inside Rune with a unique
/// element key, native `NativeSlot` child mounting, overlay hit blockers, and
/// host pointer, wheel, and keyboard forwarding.
#[must_use]
pub fn render_interactive_frame_with_key<S: 'static>(
    surface_key: impl Into<String>,
    frame: &Frame,
    slots: impl FnMut(&NativeSlotRect) -> Option<El>,
    on_input: impl Fn(&mut S, BloodInput) + Clone + 'static,
) -> El {
    let root_key = surface_key.into();
    let move_cb = on_input.clone();
    let drag_cb = on_input.clone();
    let wheel_cb = on_input.clone();
    let overlay_cb = on_input.clone();
    let drag_focus_key = root_key.clone();
    let overlay_focus_key = root_key.clone();
    let key_cb = on_input;

    build_frame_tree(&root_key, frame, slots, move |i, q| {
        let [qx, qy, qw, qh] = q.rect;
        if qw <= 0.0 || qh <= 0.0 {
            return None;
        }
        let o_move = overlay_cb.clone();
        let o_drag = overlay_cb.clone();
        let o_wheel = overlay_cb.clone();
        let focus_k = overlay_focus_key.clone();
        Some(
            el().key(format!("blood-overlay-hit-{i}"))
                .size(qw, qh)
                .absolute(qx, qy)
                .hit()
                .a11y_hidden()
                .on_press(|_: &mut S| {})
                .on_pointer_move_local(move |s: &mut S, p: PointerEvent, _tx: &mut Tx| {
                    o_move(
                        s,
                        BloodInput::PointerMove {
                            x: qx + p.x,
                            y: qy + p.y,
                        },
                    );
                })
                .on_drag(
                    move |s: &mut S, drag: &mut Drag, tx: &mut Tx| match drag.phase {
                        Phase::Down => {
                            tx.focus(focus_k.clone(), false);
                            o_drag(
                                s,
                                BloodInput::PointerDown {
                                    x: qx + drag.x,
                                    y: qy + drag.y,
                                    mods: rune_mods_to_blood(drag.press_mods),
                                },
                            );
                        }
                        Phase::Move => {
                            o_drag(
                                s,
                                BloodInput::PointerMove {
                                    x: qx + drag.x,
                                    y: qy + drag.y,
                                },
                            );
                        }
                        Phase::Up => {
                            o_drag(
                                s,
                                BloodInput::PointerUp {
                                    x: qx + drag.x,
                                    y: qy + drag.y,
                                    mods: rune_mods_to_blood(drag.press_mods),
                                },
                            );
                        }
                    },
                )
                .on_wheel(move |s: &mut S, ev: WheelEvent, _tx: &mut Tx| {
                    o_wheel(
                        s,
                        BloodInput::Scroll {
                            dx: -ev.dx,
                            dy: -ev.dy,
                            mods: rune_mods_to_blood(ev.mods),
                        },
                    );
                    true
                }),
        )
    })
    .focusable(true)
    .on_pointer_move_local(move |s: &mut S, p: PointerEvent, _tx: &mut Tx| {
        move_cb(s, BloodInput::PointerMove { x: p.x, y: p.y });
    })
    .on_drag(
        move |s: &mut S, drag: &mut Drag, tx: &mut Tx| match drag.phase {
            Phase::Down => {
                tx.focus(drag_focus_key.clone(), false);
                drag_cb(
                    s,
                    BloodInput::PointerDown {
                        x: drag.x,
                        y: drag.y,
                        mods: rune_mods_to_blood(drag.press_mods),
                    },
                );
            }
            Phase::Move => {
                drag_cb(
                    s,
                    BloodInput::PointerMove {
                        x: drag.x,
                        y: drag.y,
                    },
                );
            }
            Phase::Up => {
                // Always emit PointerUp even if cancelled so Blood's pointer capture never sticks.
                drag_cb(
                    s,
                    BloodInput::PointerUp {
                        x: drag.x,
                        y: drag.y,
                        mods: rune_mods_to_blood(drag.press_mods),
                    },
                );
            }
        },
    )
    .on_wheel(move |s: &mut S, ev: WheelEvent, _tx: &mut Tx| {
        wheel_cb(
            s,
            BloodInput::Scroll {
                dx: -ev.dx,
                dy: -ev.dy,
                mods: rune_mods_to_blood(ev.mods),
            },
        );
        true
    })
    .on_key(move |s: &mut S, ev: &KeyEvent, _tx: &mut Tx| {
        // Leave Tab focus traversal and OS Command chords available to Rune / app shell.
        if matches!(ev.key, Key::Tab | Key::Command(_)) {
            return false;
        }
        let mapped = rune_key_events_to_blood(ev);
        if mapped.is_empty() {
            return false;
        }
        for (key_code, mods) in mapped {
            key_cb(s, BloodInput::KeyDown { key_code, mods });
        }
        true
    })
}

/// Render an interactive Blood-canonical [`Frame`] inside Rune using the default
/// surface key (`blood-surface-{frame.name}`). Use [`render_interactive_frame_with_key`]
/// when mounting multiple surfaces simultaneously.
#[must_use]
pub fn render_interactive_frame<S: 'static>(
    frame: &Frame,
    slots: impl FnMut(&NativeSlotRect) -> Option<El>,
    on_input: impl Fn(&mut S, BloodInput) + Clone + 'static,
) -> El {
    render_interactive_frame_with_key(
        format!("blood-surface-{}", frame.name),
        frame,
        slots,
        on_input,
    )
}
