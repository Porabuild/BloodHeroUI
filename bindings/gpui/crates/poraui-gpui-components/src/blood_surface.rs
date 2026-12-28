//! Blood-canonical POD display-list painter, `NativeSlot` mounter, and
//! interactive host event forwarder for GPUI.
//!
//! Paints a [`poraui_surface_rs::Frame`] emitted by Blood's canonical
//! `poraui.surface_ffi` (`Quad`, `Tri`, `Stroke`, `TextRun`, `ClipRect`,
//! `NativeSlotRect`, `A11yNode`, UTF-8 text & names) directly onto GPUI's
//! native GPU painter (`Window::paint_quad`, `Window::paint_path`,
//! `Window::text_system().shape_line`, and `Window::with_content_mask`) with
//! proper base/overlay Z-ordering, mounts host-owned native GPUI children into
//! Blood-computed `NativeSlot` clip bounds with isolated input, blocks clicks
//! beneath Blood overlay popups, publishes Blood accessibility nodes, and
//! forwards real GPUI mouse, wheel, and keyboard events into Blood with
//! persistent window-level pointer capture.

pub use poraui_surface_rs as surface;
#[cfg(feature = "blood-surface-ffi")]
pub use poraui_surface_rs::ffi::LiveBloodSurface;
pub use poraui_surface_rs::BloodInput;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    bounds, canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, size,
    AnyElement, App, Background, BorderStyle, Bounds, ContentMask, Corners, DispatchPhase, Edges,
    ElementId, FocusHandle, FontWeight, Hsla, IntoElement, KeyDownEvent, Modifiers, MouseButton,
    MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, RenderOnce, Rgba, SharedString,
    TextAlign, TextRun as GpuiRun, Window,
};
use poraui_surface_rs::{keys, Frame, NativeSlotRect, Quad, Stroke, TextRun, Tri};

use crate::a11y::{ControlA11y, ControlState, Role, Toggled};

/// Convert GPUI [`Modifiers`] into Blood's `ui.tokens.MOD_*` wire bitmask.
#[must_use]
pub const fn gpui_mods_to_blood(mods: Modifiers) -> u32 {
    let mut out = 0u32;
    if mods.shift {
        out |= keys::MOD_SHIFT;
    }
    if mods.alt {
        out |= keys::MOD_ALT;
    }
    if mods.control {
        out |= keys::MOD_CTRL;
    }
    if mods.platform {
        out |= keys::MOD_SUPER;
    }
    out
}

/// Translate a GPUI [`KeyDownEvent`] into a Blood `(key_code, mods)` pair for `HostEventKind::Key`.
#[must_use]
pub fn gpui_key_to_blood(ev: &KeyDownEvent) -> Option<(u32, u32)> {
    let key = ev.keystroke.key.as_str();
    let mods = ev.keystroke.modifiers;
    let code = match key {
        "tab" => keys::KEY_TAB,
        "enter" | "return" => keys::KEY_ENTER,
        "escape" => keys::KEY_ESCAPE,
        "space" => keys::KEY_SPACE,
        "backspace" => keys::KEY_BACKSPACE,
        "delete" => keys::KEY_DELETE,
        "insert" => keys::KEY_INSERT,
        "left" => keys::KEY_LEFT,
        "right" => keys::KEY_RIGHT,
        "up" => keys::KEY_UP,
        "down" => keys::KEY_DOWN,
        "home" => keys::KEY_HOME,
        "end" => keys::KEY_END,
        "pageup" => keys::KEY_PAGE_UP,
        "pagedown" => keys::KEY_PAGE_DOWN,
        "menu" | "contextmenu" => keys::KEY_MENU,
        _ => {
            if let Some(rest) = key.strip_prefix('f') {
                if let Ok(n) = rest.parse::<u32>() {
                    if (1..=12).contains(&n) {
                        return Some((keys::KEY_F1 + (n - 1), gpui_mods_to_blood(mods)));
                    }
                }
            }
            let has_shortcut_mod = mods.control || mods.platform || mods.alt;
            if has_shortcut_mod && key.chars().count() == 1 {
                key.chars().next()? as u32
            } else if let Some(ch) = ev
                .keystroke
                .key_char
                .as_deref()
                .and_then(|s| s.chars().next())
                .filter(|c| !c.is_control())
            {
                ch as u32
            } else if key.chars().count() == 1 {
                key.chars().next()? as u32
            } else {
                return None;
            }
        }
    };
    Some((code, gpui_mods_to_blood(mods)))
}

fn srgb_to_hsla(rgba: [f32; 4]) -> Hsla {
    Rgba {
        r: rgba[0],
        g: rgba[1],
        b: rgba[2],
        a: rgba[3],
    }
    .into()
}

fn rect_to_bounds(origin: Point<Pixels>, r: [f32; 4]) -> Bounds<Pixels> {
    bounds(
        point(origin.x + px(r[0]), origin.y + px(r[1])),
        size(px(r[2].max(0.0)), px(r[3].max(0.0))),
    )
}

fn paint_quad(origin: Point<Pixels>, q: &Quad, window: &mut Window) {
    if q.rect[2] <= 0.0 || q.rect[3] <= 0.0 {
        return;
    }

    let b = rect_to_bounds(origin, q.rect);
    let corners = Corners {
        top_left: px(q.radii[0]),
        top_right: px(q.radii[1]),
        bottom_right: px(q.radii[2]),
        bottom_left: px(q.radii[3]),
    };

    if let Some((start_srgb, end_srgb, vertical)) = q.gradient_stops_srgb() {
        if start_srgb[3] <= 0.001 && end_srgb[3] <= 0.001 {
            return;
        }
        let angle = if vertical { 180.0 } else { 90.0 };
        let bg: Background = linear_gradient(
            angle,
            linear_color_stop(srgb_to_hsla(start_srgb), 0.0),
            linear_color_stop(srgb_to_hsla(end_srgb), 1.0),
        );
        let draw = |window: &mut Window| {
            window.paint_quad(gpui::quad(
                b,
                corners,
                bg,
                Edges::default(),
                gpui::transparent_black(),
                BorderStyle::Solid,
            ));
        };
        if q.has_clip() {
            let mask = ContentMask {
                bounds: rect_to_bounds(origin, q.clip),
            };
            window.with_content_mask(Some(mask), draw);
        } else {
            draw(window);
        }
        return;
    }

    let fill_rgba = q.fill_srgb();
    let border_rgba = q.border_srgb();
    let has_fill = fill_rgba[3] > 0.001;
    let has_border = q.border_w > 0.0 && border_rgba[3] > 0.001;
    if !has_fill && !has_border {
        return;
    }

    let border_widths = if has_border {
        Edges::all(px(q.border_w))
    } else {
        Edges::default()
    };
    let draw = |window: &mut Window| {
        window.paint_quad(gpui::quad(
            b,
            corners,
            srgb_to_hsla(fill_rgba),
            border_widths,
            srgb_to_hsla(border_rgba),
            BorderStyle::Solid,
        ));
    };

    if q.has_clip() {
        let mask = ContentMask {
            bounds: rect_to_bounds(origin, q.clip),
        };
        window.with_content_mask(Some(mask), draw);
    } else {
        draw(window);
    }
}

fn paint_tri(origin: Point<Pixels>, tri: &Tri, window: &mut Window) {
    let max_alpha = tri.ink_a[3].max(tri.ink_b[3]).max(tri.ink_c[3]);
    if max_alpha <= 0.001 {
        return;
    }
    let avg = [
        (tri.ink_a[0] + tri.ink_b[0] + tri.ink_c[0]) / 3.0,
        (tri.ink_a[1] + tri.ink_b[1] + tri.ink_c[1]) / 3.0,
        (tri.ink_a[2] + tri.ink_b[2] + tri.ink_c[2]) / 3.0,
        (tri.ink_a[3] + tri.ink_b[3] + tri.ink_c[3]) / 3.0,
    ];
    let color = srgb_to_hsla(poraui_surface_rs::premul_linear_to_srgb(avg));
    if color.a <= 0.001 {
        return;
    }
    let mut builder = PathBuilder::fill();
    builder.move_to(point(origin.x + px(tri.a[0]), origin.y + px(tri.a[1])));
    builder.line_to(point(origin.x + px(tri.b[0]), origin.y + px(tri.b[1])));
    builder.line_to(point(origin.x + px(tri.c[0]), origin.y + px(tri.c[1])));
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_stroke(origin: Point<Pixels>, frame: &Frame, st: &Stroke, window: &mut Window) {
    let color = srgb_to_hsla(st.ink_srgb());
    if color.a <= 0.001 {
        return;
    }
    let mut builder = PathBuilder::stroke(px(st.width()));
    if st.kind == 2 {
        let pts = st.sample_polyline(1.5);
        if pts.len() < 2 {
            return;
        }
        builder.move_to(point(origin.x + px(pts[0][0]), origin.y + px(pts[0][1])));
        for pt in &pts[1..] {
            builder.line_to(point(origin.x + px(pt[0]), origin.y + px(pt[1])));
        }
    } else {
        let p0 = point(origin.x + px(st.p0[0]), origin.y + px(st.p0[1]));
        let ctrl = point(origin.x + px(st.ctrl[0]), origin.y + px(st.ctrl[1]));
        let p1 = point(origin.x + px(st.p1[0]), origin.y + px(st.p1[1]));
        builder.move_to(p0);
        if st.kind == 1 {
            builder.curve_to(p1, ctrl);
        } else {
            builder.line_to(p1);
        }
    }
    let Ok(path) = builder.build() else {
        return;
    };
    if let Some(clip) = frame.clip_rect(st.clip_ix) {
        if clip.rect[2] > 0.0 && clip.rect[3] > 0.0 {
            let mask = ContentMask {
                bounds: rect_to_bounds(origin, clip.rect),
            };
            window.with_content_mask(Some(mask), |window| {
                window.paint_path(path, color);
            });
            return;
        }
    }
    window.paint_path(path, color);
}

fn paint_text_run(
    origin: Point<Pixels>,
    frame: &Frame,
    run: &TextRun,
    window: &mut Window,
    cx: &mut App,
) {
    if (run.rgba & 0xff) == 0 {
        return;
    }
    let text = frame.text_of(run);
    if text.is_empty() {
        return;
    }
    let mut font = window.text_style().font();
    font.weight = match run.face() {
        1 => FontWeight::MEDIUM,
        2 => FontWeight::SEMIBOLD,
        3 => FontWeight::BOLD,
        _ => FontWeight::NORMAL,
    };
    let font_size = px(run.size_pt.max(1.0));
    let color = srgb_to_hsla(run.color_srgb());
    let gpui_run = GpuiRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped =
        window
            .text_system()
            .shape_line(text.to_owned().into(), font_size, &[gpui_run], None);
    let pos = point(origin.x + px(run.x()), origin.y + px(run.y()));
    let line_height = px(run.rect[3].max(run.size_pt * 1.2));
    let (align, align_width) = match run.align() {
        1 => (TextAlign::Center, Some(px(run.rect[2].max(0.0)))),
        2 => (TextAlign::Right, Some(px(run.rect[2].max(0.0)))),
        _ => (TextAlign::Left, None),
    };
    if run.has_clip() {
        let mask = ContentMask {
            bounds: rect_to_bounds(origin, run.clip),
        };
        window.with_content_mask(Some(mask), |window| {
            let _ = shaped.paint(pos, line_height, align, align_width, window, cx);
        });
    } else {
        let _ = shaped.paint(pos, line_height, align, align_width, window, cx);
    }
}

fn gpui_a11y_role(role: u32) -> Role {
    match role {
        1 => Role::Grid,
        2 => Role::Region,
        3 => Role::List,
        4 => Role::ListItem,
        5 => Role::Heading,
        6 => Role::Label,
        7 => Role::Button,
        8 => Role::TextInput,
        9 => Role::Switch,
        10 => Role::Dialog,
        12 => Role::RadioButton,
        13 => Role::Image,
        _ => Role::Group,
    }
}

fn mount_native_slot(slot: &NativeSlotRect, child: AnyElement) -> Option<AnyElement> {
    let [cx, cy, cw, ch] = slot.clipped_bounds()?;
    let [x, y, w, h] = slot.rect;

    let mut inner = div()
        .absolute()
        .left(px(x - cx))
        .top(px(y - cy))
        .w(px(w))
        .h(px(h))
        .overflow_hidden();
    if slot.radii[0] > 0.0 {
        inner = inner.rounded_tl(px(slot.radii[0]));
    }
    if slot.radii[1] > 0.0 {
        inner = inner.rounded_tr(px(slot.radii[1]));
    }
    if slot.radii[2] > 0.0 {
        inner = inner.rounded_br(px(slot.radii[2]));
    }
    if slot.radii[3] > 0.0 {
        inner = inner.rounded_bl(px(slot.radii[3]));
    }

    // Isolate native slot pointer, wheel, and keyboard events from bubbling into Blood's root.
    Some(
        div()
            .absolute()
            .left(px(cx))
            .top(px(cy))
            .w(px(cw))
            .h(px(ch))
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_move(|_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_key_down(|_, _, cx| cx.stop_propagation())
            .child(inner.child(child))
            .into_any_element(),
    )
}

type InputCallback = Rc<dyn Fn(BloodInput, &mut Window, &mut App)>;

/// GPUI component that paints a complete Blood-canonical [`Frame`] directly on
/// GPUI's native GPU pipeline, mounts native GPUI children into Blood-computed
/// [`NativeSlotRect`] bounds, publishes Blood accessibility nodes, and forwards
/// pointer, wheel, and keyboard input with persistent capture.
#[must_use]
#[derive(IntoElement)]
pub struct BloodSurfaceView {
    frame: Arc<Frame>,
    focus_handle: Option<FocusHandle>,
    on_input: Option<InputCallback>,
    slots: Vec<(u32, AnyElement)>,
}

impl BloodSurfaceView {
    /// Construct a GPUI view backed by a Blood-canonical POD [`Frame`] (or shared `Arc<Frame>`).
    pub fn new(frame: impl Into<Arc<Frame>>) -> Self {
        Self {
            frame: frame.into(),
            focus_handle: None,
            on_input: None,
            slots: Vec::new(),
        }
    }

    /// Attach a [`FocusHandle`] so clicking the surface focuses it and keyboard
    /// events forward into Blood via [`Self::on_input`].
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Attach a host input callback receiving surface-local pointer, scroll,
    /// and keyboard events translated to [`BloodInput`].
    pub fn on_input(
        mut self,
        handler: impl Fn(BloodInput, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_input = Some(Rc::new(handler));
        self
    }

    /// Mount a native GPUI child element inside Blood's laid-out `NativeSlot`
    /// matching `slot_id`.
    pub fn slot(mut self, slot_id: u32, child: impl IntoElement + 'static) -> Self {
        self.slots.push((slot_id, child.into_any_element()));
        self
    }
}

impl RenderOnce for BloodSurfaceView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let w = px(self.frame.width.max(1.0));
        let h = px(self.frame.height.max(1.0));
        let pressed_id = if let Some(ref handle) = self.focus_handle {
            ElementId::from((ElementId::from(handle), "blood-surface-pressed"))
        } else {
            ElementId::Name(SharedString::from(format!(
                "blood-surface-pressed-{}",
                self.frame.name
            )))
        };
        let pressed_state =
            poraui_gpui_core::element_id::own_state(window, cx, &pressed_id, |_window, _cx| false);
        let origin_cell = Rc::new(Cell::new(point(px(0.0), px(0.0))));
        let paint_origin = Rc::clone(&origin_cell);
        let has_overlay_primitives = self.frame.quads.iter().any(Quad::is_overlay)
            || self.frame.tris.iter().any(Tri::is_overlay)
            || self.frame.strokes.iter().any(Stroke::is_overlay)
            || self.frame.runs.iter().any(TextRun::is_overlay);
        let a11y_nodes: Vec<_> = self
            .frame
            .a11y
            .iter()
            .enumerate()
            .filter_map(|(i, node)| {
                let [x, y, nw, nh] = node.rect;
                if nw <= 0.0 || nh <= 0.0 {
                    return None;
                }
                let name = self.frame.a11y_accessible_name(node).to_owned();
                let value = self.frame.a11y_value(node).to_owned();
                Some((i, [x, y, nw, nh], node.role, node.flags, name, value))
            })
            .collect();
        let frame_arc = self.frame;
        let base_frame = Arc::clone(&frame_arc);
        let capture_cb = self.on_input.clone();
        let capture_pressed = pressed_state.clone();
        let capture_origin = Rc::clone(&origin_cell);

        // 1. Base Blood paint layer + window-level pointer capture for drag/release
        // so PointerUp & outer PointerMove always reach Blood across repaints and slots.
        let base_layer = canvas(
            move |b, _, _| {
                paint_origin.set(b.origin);
                b
            },
            move |b, _, window, cx| {
                let origin = b.origin;
                for q in &base_frame.quads {
                    if !q.is_overlay() {
                        paint_quad(origin, q, window);
                    }
                }
                for tri in &base_frame.tris {
                    if !tri.is_overlay() {
                        paint_tri(origin, tri, window);
                    }
                }
                for st in &base_frame.strokes {
                    if !st.is_overlay() {
                        paint_stroke(origin, &base_frame, st, window);
                    }
                }
                for run in &base_frame.runs {
                    if !base_frame.is_run_in_overlay(run) {
                        paint_text_run(origin, &base_frame, run, window, cx);
                    }
                }

                if let Some(ref cb) = capture_cb {
                    let move_cb = Rc::clone(cb);
                    let move_pressed = capture_pressed.clone();
                    let move_origin = Rc::clone(&capture_origin);
                    window.on_mouse_event(move |ev: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture && *move_pressed.read(cx) {
                            let o = move_origin.get();
                            move_cb(
                                BloodInput::PointerMove {
                                    x: f32::from(ev.position.x - o.x),
                                    y: f32::from(ev.position.y - o.y),
                                },
                                window,
                                cx,
                            );
                        }
                    });

                    let up_cb = Rc::clone(cb);
                    let up_pressed = capture_pressed.clone();
                    let up_origin = Rc::clone(&capture_origin);
                    window.on_mouse_event(move |ev: &MouseUpEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture
                            && ev.button == MouseButton::Left
                            && *up_pressed.read(cx)
                        {
                            up_pressed.update(cx, |is_down, _| *is_down = false);
                            let o = up_origin.get();
                            up_cb(
                                BloodInput::PointerUp {
                                    x: f32::from(ev.position.x - o.x),
                                    y: f32::from(ev.position.y - o.y),
                                    mods: gpui_mods_to_blood(ev.modifiers),
                                },
                                window,
                                cx,
                            );
                        }
                    });
                }
            },
        )
        .w(w)
        .h(h);

        let mut root = div()
            .relative()
            .w(w)
            .h(h)
            .overflow_hidden()
            .child(base_layer);

        // Publish Blood's semantic accessibility nodes without blocking pointer delivery.
        for (i, [x, y, nw, nh], role, flags, name, value) in a11y_nodes {
            let mut node_el = div()
                .id(("blood-a11y", i))
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(nw))
                .h(px(nh))
                .role(gpui_a11y_role(role));
            if !name.is_empty() {
                node_el = node_el.aria_label(SharedString::from(name.clone()));
            }
            if !value.is_empty() && value != name {
                node_el = node_el.aria_value(SharedString::from(value));
            }
            let disabled = (flags & poraui_surface_rs::A11Y_FLAG_DISABLED) != 0;
            let read_only = (flags & poraui_surface_rs::A11Y_FLAG_READ_ONLY) != 0;
            if disabled || read_only {
                node_el = node_el.a11y_state(ControlState {
                    disabled,
                    read_only,
                    ..ControlState::default()
                });
            }
            if (flags & poraui_surface_rs::A11Y_FLAG_CHECKED) != 0 {
                node_el = node_el.aria_toggled(Toggled::True);
            }
            if (flags & poraui_surface_rs::A11Y_FLAG_EXPANDED) != 0 {
                node_el = node_el.aria_expanded(true);
            }
            if (flags & poraui_surface_rs::A11Y_FLAG_SELECTED) != 0 {
                node_el = node_el.aria_selected(true);
            }
            root = root.child(node_el);
        }

        if let Some(ref handle) = self.focus_handle {
            root = root.track_focus(handle);
        }

        if let Some(ref cb) = self.on_input {
            let move_cb = Rc::clone(cb);
            let move_origin = Rc::clone(&origin_cell);
            let move_pressed = pressed_state.clone();
            let down_cb = Rc::clone(cb);
            let down_origin = Rc::clone(&origin_cell);
            let down_focus = self.focus_handle.clone();
            let down_pressed = pressed_state.clone();
            let scroll_cb = Rc::clone(cb);
            let key_cb = Rc::clone(cb);
            let key_focus = self.focus_handle.clone();

            root = root
                .on_mouse_move(move |ev, window, cx| {
                    // When pressed, window-level Capture handler already forwarded this move.
                    if *move_pressed.read(cx) {
                        return;
                    }
                    let o = move_origin.get();
                    move_cb(
                        BloodInput::PointerMove {
                            x: f32::from(ev.position.x - o.x),
                            y: f32::from(ev.position.y - o.y),
                        },
                        window,
                        cx,
                    );
                })
                .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                    if let Some(ref handle) = down_focus {
                        if !window.default_prevented() {
                            window.focus(handle, cx);
                        }
                    }
                    down_pressed.update(cx, |is_down, _| *is_down = true);
                    let o = down_origin.get();
                    down_cb(
                        BloodInput::PointerDown {
                            x: f32::from(ev.position.x - o.x),
                            y: f32::from(ev.position.y - o.y),
                            mods: gpui_mods_to_blood(ev.modifiers),
                        },
                        window,
                        cx,
                    );
                })
                .on_scroll(move |ev, window, cx| {
                    let delta = ev.delta.pixel_delta(px(20.0));
                    // Negate GPUI content-direction pixel delta to match Blood's scroll-offset sign.
                    scroll_cb(
                        BloodInput::Scroll {
                            dx: -f32::from(delta.x),
                            dy: -f32::from(delta.y),
                            mods: gpui_mods_to_blood(ev.modifiers),
                        },
                        window,
                        cx,
                    );
                })
                .on_key_down(move |ev, window, cx| {
                    if let Some(ref handle) = key_focus {
                        if !handle.is_focused(window) {
                            return;
                        }
                    }
                    if let Some((key_code, mods)) = gpui_key_to_blood(ev) {
                        key_cb(BloodInput::KeyDown { key_code, mods }, window, cx);
                    }
                });
        }

        // 2. Partition host NativeSlot children into base vs overlay layers.
        let mut overlay_slots = Vec::new();
        for (slot_id, child) in self.slots {
            if let Some(slot_rect) = frame_arc.slots.iter().find(|s| s.slot_id == slot_id) {
                if slot_rect.is_overlay() {
                    overlay_slots.push((slot_rect.clone(), child));
                } else if let Some(mounted) = mount_native_slot(slot_rect, child) {
                    root = root.child(mounted);
                }
            }
        }

        // 3. Overlay Blood paint layer + hit blockers (sit above non-overlay NativeSlots
        // so popups/modals intercept clicks instead of letting them fall through to slots).
        if has_overlay_primitives {
            if let Some(ref cb) = self.on_input {
                for q in frame_arc.quads.iter().filter(|q| q.is_overlay()) {
                    let [qx, qy, qw, qh] = q.rect;
                    if qw <= 0.0 || qh <= 0.0 {
                        continue;
                    }
                    let o_down = Rc::clone(cb);
                    let o_down_origin = Rc::clone(&origin_cell);
                    let o_down_pressed = pressed_state.clone();
                    let o_down_focus = self.focus_handle.clone();
                    let o_move = Rc::clone(cb);
                    let o_move_origin = Rc::clone(&origin_cell);
                    let o_move_pressed = pressed_state.clone();
                    let o_scroll = Rc::clone(cb);

                    root = root.child(
                        div()
                            .absolute()
                            .left(px(qx))
                            .top(px(qy))
                            .w(px(qw))
                            .h(px(qh))
                            .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                                cx.stop_propagation();
                                if let Some(ref handle) = o_down_focus {
                                    window.focus(handle, cx);
                                }
                                o_down_pressed.update(cx, |is_down, _| *is_down = true);
                                let o = o_down_origin.get();
                                o_down(
                                    BloodInput::PointerDown {
                                        x: f32::from(ev.position.x - o.x),
                                        y: f32::from(ev.position.y - o.y),
                                        mods: gpui_mods_to_blood(ev.modifiers),
                                    },
                                    window,
                                    cx,
                                );
                            })
                            .on_mouse_move(move |ev, window, cx| {
                                cx.stop_propagation();
                                if *o_move_pressed.read(cx) {
                                    return;
                                }
                                let o = o_move_origin.get();
                                o_move(
                                    BloodInput::PointerMove {
                                        x: f32::from(ev.position.x - o.x),
                                        y: f32::from(ev.position.y - o.y),
                                    },
                                    window,
                                    cx,
                                );
                            })
                            .on_scroll(move |ev, window, cx| {
                                cx.stop_propagation();
                                let delta = ev.delta.pixel_delta(px(20.0));
                                o_scroll(
                                    BloodInput::Scroll {
                                        dx: -f32::from(delta.x),
                                        dy: -f32::from(delta.y),
                                        mods: gpui_mods_to_blood(ev.modifiers),
                                    },
                                    window,
                                    cx,
                                );
                            }),
                    );
                }
            }

            let overlay_frame = Arc::clone(&frame_arc);
            let overlay_layer = canvas(
                move |b, _, _| b,
                move |b, _, window, cx| {
                    let origin = b.origin;
                    for q in &overlay_frame.quads {
                        if q.is_overlay() {
                            paint_quad(origin, q, window);
                        }
                    }
                    for tri in &overlay_frame.tris {
                        if tri.is_overlay() {
                            paint_tri(origin, tri, window);
                        }
                    }
                    for st in &overlay_frame.strokes {
                        if st.is_overlay() {
                            paint_stroke(origin, &overlay_frame, st, window);
                        }
                    }
                    for run in &overlay_frame.runs {
                        if overlay_frame.is_run_in_overlay(run) {
                            paint_text_run(origin, &overlay_frame, run, window, cx);
                        }
                    }
                },
            )
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .w(w)
            .h(h);
            root = root.child(overlay_layer);
        }

        // 4. Overlay NativeSlots.
        for (slot_rect, child) in overlay_slots {
            if let Some(mounted) = mount_native_slot(&slot_rect, child) {
                root = root.child(mounted);
            }
        }

        root
    }
}
